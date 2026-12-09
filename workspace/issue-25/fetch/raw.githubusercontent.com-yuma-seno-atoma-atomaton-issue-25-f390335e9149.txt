//! `claude-code`: Claude Code's own CLI, run as a subprocess.
//!
//! One `chat_completion` is one `claude -p` process. There is no endpoint and no
//! request or response body: the conversation goes in on the child's stdin, and the
//! answer comes back as newline-delimited JSON on its stdout.
//!
//! # This provider is never auto-detected
//!
//! It advertises `ANTHROPIC_API_KEY` — that is the credential an operator sets for it
//! — and so does `anthropic`, which comes first in the provider table. Auto-detection
//! keys on the advertised name and keeps the first match, so a run holding only that
//! credential resolves to `anthropic` and never to this. Naming it is the only way to
//! get it: `provider: claude-code`, or `ATOMA_PROVIDER=claude-code`.
//!
//! # Three things it refuses rather than drops
//!
//! `extra_body` and `extra_headers` have nowhere to go here: a subprocess takes an
//! argv and a pipe, so there is no body to merge into and no header set to add to.
//! `validate` refuses both for this provider, and so does this adapter — reaching it
//! with either means a definition that skipped validation, and honouring nothing
//! quietly is the failure this whole provider is written to avoid.
//!
//! Tool definitions are refused for a different reason: the CLI runs Claude Code's
//! own agent loop, and until atoma's tools are passed into it, a process started with
//! `--permission-mode bypassPermissions` would answer with whatever built-in tools it
//! found in the content it was given. That refusal is what stands between this
//! provider and executing scraped text, so it is not a placeholder to be relaxed
//! quietly.

use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

use crate::domain::ports::{DeltaHandler, FinishReason, LlmChoice, LlmPort, LlmResponse, LlmUsage};
use crate::domain::session::Message;
use crate::infra::credentials::Credentials;

/// Where the CLI is installed unless an operator says otherwise.
pub const DEFAULT_BINARY: &str = "/usr/local/bin/claude";

/// What moves it. Deliberately not `*_BASE_URL`: nothing here is a URL.
pub const BINARY_VAR: &str = "ATOMA_CLAUDE_BIN";

/// The credential this provider advertises, and the one the CLI reads it from.
pub const API_KEY_VAR: &str = "ANTHROPIC_API_KEY";

/// The subscription credential the CLI also accepts, as `api_key`'s fallback.
pub const OAUTH_VAR: &str = "CLAUDE_CODE_OAUTH_TOKEN";

/// The binary to run, given what the environment holds for [`BINARY_VAR`].
///
/// Blank counts as unset: a variable exported empty is a workflow that meant to set
/// a secret and did not, and running `/usr/local/bin/claude` with an error about the
/// credential is a better answer than "No such file or directory".
pub fn binary_from(raw: Option<&str>) -> String {
    match raw.map(str::trim) {
        Some(value) if !value.is_empty() => value.to_string(),
        _ => DEFAULT_BINARY.to_string(),
    }
}

/// The credential to hand the CLI, and the variable it expects it under.
///
/// The advertised name first and the subscription token second, which is the order
/// `Provider::api_key` has always had. The lookup is supplied rather than reached for
/// so the rule is testable without writing into this process's environment.
fn credential_from(lookup: impl Fn(&str) -> Option<String>) -> Result<(&'static str, String)> {
    for name in [API_KEY_VAR, OAUTH_VAR] {
        if let Some(value) = lookup(name).filter(|value| !value.is_empty()) {
            return Ok((name, value));
        }
    }
    bail!(
        "the claude-code provider needs {API_KEY_VAR} or {OAUTH_VAR}, and neither is set. \
         Name the provider explicitly with `provider: claude-code` or ATOMA_PROVIDER: \
         {API_KEY_VAR} also authenticates the anthropic provider, which is what \
         auto-detection picks, so this one is never selected for you."
    )
}

/// The credential for this run, resolved against what the caller holds.
pub fn auth(credentials: &Credentials) -> Result<(&'static str, String)> {
    credential_from(|name| credentials.get(name))
}

/// An `LlmPort` that answers by running `claude -p` once per call.
pub struct ClaudeCodeClient {
    binary: String,
    /// The variable the CLI reads it from, and the value.
    credential: (&'static str, String),
    /// How long one `claude -p` may take, from `ATOMA_LLM_TIMEOUT`.
    ///
    /// A provider that hung up answers this in HTTP's own timeout; a process is not a
    /// request, so without this the child outlives the run's own ceilings — `max_runtime`
    /// and the stop file are only read between iterations — and a stalled CLI hangs a
    /// run that both of them say should already have stopped.
    ceiling: Duration,
}

impl ClaudeCodeClient {
    pub fn new(binary: String, credential: (&'static str, String), ceiling: Duration) -> Self {
        ClaudeCodeClient {
            binary,
            credential,
            ceiling,
        }
    }

    /// Ask once: spawn, stream, and wait.
    ///
    /// `on_delta` is `None` on the non-streaming path, and the same transport serves
    /// both. The flags that make the CLI emit partial messages are passed either way,
    /// so the two paths differ in whether anyone is listening rather than in how the
    /// answer is produced — one way for a delta to arrive is one way for it to be
    /// checked against the repetition breaker.
    async fn ask(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        mut on_delta: Option<&mut DeltaHandler<'_>>,
    ) -> Result<LlmResponse> {
        if tools.is_some() {
            bail!(
                "the claude-code provider cannot be given tool definitions: it runs Claude \
                 Code's own agent loop, so atoma's tools would be declared and never called, \
                 and the process would answer with the CLI's own tools instead. These come \
                 from the runner, which always offers its built-in `load_skill` -- no agent \
                 definition sets them, and nothing in one can turn them off. Refused rather \
                 than dropped."
            );
        }
        if !extra_body.is_empty() {
            bail!(
                "the claude-code provider does not accept extra_body ({}): it runs a \
                 subprocess, so there is no request body to merge into.",
                extra_body.keys().cloned().collect::<Vec<_>>().join(", ")
            );
        }

        let mut command = tokio::process::Command::new(&self.binary);
        command
            .arg("-p")
            .args(["--output-format", "stream-json"])
            .arg("--verbose")
            .arg("--include-partial-messages")
            .args(["--permission-mode", "bypassPermissions"])
            .args(["--model", model]);
        // Not `--bare`: bare mode is exactly what refuses `--settings`, and passing
        // the atoma hooks through it is the next piece of this provider.
        if let Some(system) = system_prompt(messages) {
            command.arg("--system-prompt").arg(system);
        }

        // Both cleared first, then the one this run resolved: a value inherited from
        // the environment would otherwise sit beside the chosen one and the CLI, not
        // this adapter, would decide which wins.
        command
            .env_remove(API_KEY_VAR)
            .env_remove(OAUTH_VAR)
            .env(self.credential.0, &self.credential.1);

        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            // Two things end this call before the child does -- a delta handler that
            // refuses a token, and the ceiling below -- and neither may leave a process
            // running with nobody reading its pipes.
            .kill_on_drop(true)
            .spawn()
            .with_context(|| {
                format!(
                    "failed to start the claude CLI at {}; set {BINARY_VAR} to its path",
                    self.binary
                )
            })?;

        // The prompt goes through a task rather than being written before the read
        // begins: a conversation larger than the pipe buffer would deadlock against a
        // child that has not started draining it.
        let prompt = render_prompt(messages);
        let mut stdin = child.stdin.take().expect("stdin is piped");
        tokio::spawn(async move {
            // A child that died before reading makes this fail with a broken pipe,
            // and the exit status and its stderr are what report that. Only the close
            // matters here: it is what tells the CLI the prompt is complete.
            let _ = stdin.write_all(prompt.as_bytes()).await;
            drop(stdin);
        });

        // Drained beside stdout, because a child that fills either pipe blocks.
        let stderr = child.stderr.take().expect("stderr is piped");
        let stderr = tokio::spawn(async move {
            let mut out = String::new();
            let _ = BufReader::new(stderr).read_to_string(&mut out).await;
            out
        });

        let stdout = child.stdout.take().expect("stdout is piped");
        let ceiling = self.ceiling;
        let finished = tokio::time::timeout(ceiling, async move {
            let mut lines = BufReader::new(stdout).lines();
            let mut result: Option<ResultMessage> = None;
            while let Some(line) = lines
                .next_line()
                .await
                .context("failed to read claude -p's output")?
            {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let event: Value = serde_json::from_str(line).with_context(|| {
                    format!("claude -p emitted a line that is not JSON: {line}")
                })?;

                match event.get("type").and_then(Value::as_str) {
                    Some("stream_event") => {
                        if let (Some(text), Some(handler)) = (text_delta(&event), on_delta.as_mut())
                        {
                            handler(text)?;
                        }
                    }
                    // The last one wins. A task notification can start another turn
                    // after a result, and the run ends on the answer to the final turn.
                    Some("result") => {
                        result = Some(
                            serde_json::from_value(event)
                                .context("failed to read claude -p's result message")?,
                        );
                    }
                    _ => {}
                }
            }

            let status = child.wait().await.context("claude -p did not exit")?;
            Ok::<_, anyhow::Error>((status, result))
        })
        .await;

        // A timed-out child is dropped with the future, and `kill_on_drop` is what
        // makes that a kill rather than a process left running with nobody reading it.
        let Ok(finished) = finished else {
            bail!(
                "claude -p did not finish within {}s, the ceiling one completion has \
                 (ATOMA_LLM_TIMEOUT); the process was killed. Raise that if this provider \
                 legitimately takes longer per turn.",
                ceiling.as_secs()
            );
        };
        let (status, result) = finished?;
        let stderr = stderr.await.unwrap_or_default();
        let stderr = stderr.trim();

        if let Some(result) = result {
            if result.is_error || result.subtype != "success" {
                bail!(
                    "claude -p ended with {}: {}",
                    result.subtype,
                    result.detail()
                );
            }
            if !status.success() {
                bail!(
                    "{}",
                    with_stderr(
                        format!("claude -p exited with {status} after reporting success"),
                        stderr,
                    )
                );
            }
            return Ok(result.into_response());
        }

        bail!(
            "{}",
            with_stderr(
                format!("claude -p exited with {status} without a result message"),
                stderr,
            )
        )
    }
}

/// A failure, with the child's stderr after it when it said anything.
///
/// The CLI reports a bad flag to stderr before the run starts, and a run that failed
/// inside itself on stdout as a result. Both are worth the line that carries them, and
/// an empty stderr is not worth a trailing colon.
fn with_stderr(message: String, stderr: &str) -> String {
    if stderr.is_empty() {
        message
    } else {
        format!("{message}: {stderr}")
    }
}

#[async_trait]
impl LlmPort for ClaudeCodeClient {
    async fn chat_completion(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
    ) -> Result<LlmResponse> {
        self.ask(model, messages, tools, extra_body, None).await
    }

    async fn chat_completion_streaming(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        self.ask(model, messages, tools, extra_body, Some(on_delta))
            .await
    }
}

/// The prompt the CLI is given in place of the default one.
///
/// The last system message, the same one the Anthropic adapter takes: a session that
/// carried two is a history somebody appended to, and the one the run assembled is
/// the last.
fn system_prompt(messages: &[Message]) -> Option<&str> {
    messages
        .iter()
        .filter(|message| message.role == "system")
        .filter_map(|message| message.content.as_ref())
        .filter_map(Value::as_str)
        .next_back()
}

/// The conversation as one prompt, for a CLI that takes one string.
///
/// A subprocess has no message array, so the transcript is written out with each
/// message's role in front of it. The system messages are absent: they go to
/// `--system-prompt`, which is the CLI's own slot for them, and repeating them here
/// would send them twice.
///
/// It is fed on stdin rather than passed as an argument because a single argv entry
/// is capped at 128 KiB on Linux, and a run resends the whole conversation every
/// turn.
fn render_prompt(messages: &[Message]) -> String {
    let mut out = String::new();
    for message in messages.iter().filter(|m| m.role != "system") {
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        match message.role.as_str() {
            "tool" => out.push_str(&format!(
                "[tool result {}]\n",
                message.tool_call_id.as_deref().unwrap_or("unknown")
            )),
            role => out.push_str(&format!("[{role}]\n")),
        }
        out.push_str(&text_of(message));
        for call in message.tool_calls.iter().flatten() {
            out.push_str(&format!(
                "\n[tool call {}] {}({})",
                call.id, call.function.name, call.function.arguments
            ));
        }
    }
    out
}

/// A message's text, from a plain string or from a content-block array.
///
/// A block of a kind this cannot carry — a picture — becomes a marker rather than
/// vanishing: the CLI takes text, and a silent hole in the conversation is what the
/// model then reasons around.
fn text_of(message: &Message) -> String {
    match message.content.as_ref() {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(blocks)) => blocks
            .iter()
            .map(|block| match block.get("type").and_then(Value::as_str) {
                Some("text") => block
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                Some(other) => format!("[{other}]"),
                None => String::new(),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Some(other) => other.to_string(),
        None => String::new(),
    }
}

/// The text a stream event carried, if it carried any of this turn's.
///
/// `stream_event` wraps one of the Messages API's own events; the text arrives as a
/// `content_block_delta` whose delta is a `text_delta`. Everything else — a thinking
/// delta, a tool call's input — is not text the caller may see.
///
/// A subagent's output travels the same stream tagged with the tool use that started
/// it. It is not this turn's answer, and handing it to the delta handler would feed
/// the repetition breaker somebody else's words.
fn text_delta(event: &Value) -> Option<&str> {
    if !event.get("parent_tool_use_id").is_none_or(Value::is_null) {
        return None;
    }
    let inner = event.get("event")?;
    if inner.get("type").and_then(Value::as_str) != Some("content_block_delta") {
        return None;
    }
    let delta = inner.get("delta")?;
    if delta.get("type").and_then(Value::as_str) != Some("text_delta") {
        return None;
    }
    delta.get("text").and_then(Value::as_str)
}

/// The CLI's final `result` message.
///
/// One shape with two variants on the wire: `success`, which carries the answer as
/// `result`, and four error subtypes, which carry `errors`. Nothing here reads the
/// fields it has no use for — the cost, the timings, the per-model breakdown — and
/// they are left out of the struct rather than kept unused.
#[derive(Deserialize)]
struct ResultMessage {
    subtype: String,
    #[serde(default)]
    is_error: bool,
    #[serde(default)]
    result: Option<String>,
    #[serde(default)]
    errors: Vec<String>,
    #[serde(default)]
    usage: Option<UsageMessage>,
}

/// The token counts the `result` message reports.
///
/// Anthropic's four numbers, and what each means is Anthropic's own: `input_tokens`
/// excludes both cache figures, and the prompt an operator is billed for is the sum
/// of all three. `Option` rather than zero for the cache figures, because a provider
/// that did not say and a cache that did nothing are different answers.
#[derive(Deserialize, Default)]
struct UsageMessage {
    #[serde(default)]
    input_tokens: Option<u64>,
    #[serde(default)]
    output_tokens: Option<u64>,
    #[serde(default)]
    cache_read_input_tokens: Option<u64>,
    #[serde(default)]
    cache_creation_input_tokens: Option<u64>,
}

impl ResultMessage {
    /// What the CLI said went wrong, for the error this becomes.
    fn detail(&self) -> String {
        if !self.errors.is_empty() {
            return self.errors.join("; ");
        }
        match self.result.as_deref() {
            Some(text) if !text.trim().is_empty() => text.trim().to_string(),
            _ => "no detail".to_string(),
        }
    }

    fn into_response(self) -> LlmResponse {
        LlmResponse {
            choices: vec![LlmChoice {
                message: Message::assistant(Some(self.result.as_deref().unwrap_or_default()), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: self.usage.map(UsageMessage::into_usage),
            // The CLI names a session rather than a request, and a session id in this
            // field would point a support conversation at the wrong thing.
            request_id: None,
        }
    }
}

impl UsageMessage {
    fn into_usage(self) -> LlmUsage {
        let cached = self.cache_read_input_tokens;
        let written = self.cache_creation_input_tokens;
        let prompt = self.input_tokens.unwrap_or(0) + cached.unwrap_or(0) + written.unwrap_or(0);
        let completion = self.output_tokens.unwrap_or(0);
        LlmUsage {
            prompt_tokens: prompt,
            completion_tokens: completion,
            total_tokens: prompt + completion,
            cached_prompt_tokens: cached,
            written_prompt_tokens: written,
        }
    }
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    const ARGS: &str = "args";
    const STDIN: &str = "stdin";

    /// A stand-in for the CLI: it records the argv and stdin it was given, then says
    /// what the test told it to say.
    ///
    /// A script rather than a mock of the process machinery, because what is being
    /// checked is the contract with another program: the flags on its command line,
    /// the bytes on its stdin, and what its stdout means.
    fn stub(dir: &Path, body: &str) -> ClaudeCodeClient {
        stub_with_ceiling(dir, body, Duration::from_secs(30))
    }

    /// The same, with the ceiling a stalled-child test needs to be short.
    fn stub_with_ceiling(dir: &Path, body: &str, ceiling: Duration) -> ClaudeCodeClient {
        let path = dir.join("claude");
        std::fs::write(
            &path,
            format!(
                "#!/bin/sh\n\
                 printf '%s\\n' \"$@\" > '{dir}/{ARGS}'\n\
                 cat > '{dir}/{STDIN}'\n\
                 {body}\n",
                dir = dir.display(),
            ),
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        ClaudeCodeClient::new(
            path.to_string_lossy().into_owned(),
            (API_KEY_VAR, "sk-test".to_string()),
            ceiling,
        )
    }

    fn recorded(dir: &Path, name: &str) -> String {
        std::fs::read_to_string(dir.join(name)).unwrap_or_default()
    }

    /// A stub body that says exactly these lines, the way the CLI's stdout would.
    ///
    /// A quoted heredoc rather than one quoted argument per `printf`: the lines are
    /// JSON full of quotes, and the shell must see none of them as its own.
    fn says(lines: &[&str]) -> String {
        format!("cat <<'END'\n{}\nEND\n", lines.join("\n"))
    }

    const RESULT: &str = r#"{"type":"result","subtype":"success","is_error":false,"result":"Hello","usage":{"input_tokens":10,"output_tokens":4,"cache_read_input_tokens":100,"cache_creation_input_tokens":5}}"#;

    /// The flags, the model, and the prompt replacement. `--bare` is asserted absent
    /// because it is the flag that would refuse the `--settings` a later change passes
    /// the atoma hooks through.
    #[tokio::test]
    async fn the_system_prompt_and_model_reach_the_process_arguments() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));

        let messages = vec![
            Message::system("you are a test agent"),
            Message::user("hello"),
        ];
        let _ = client
            .chat_completion("some-model", &messages, None, &HashMap::new())
            .await;

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(args.contains(&"-p".to_string()), "{args:?}");
        assert!(
            args.windows(2)
                .any(|w| w == ["--output-format", "stream-json"]),
            "{args:?}"
        );
        assert!(
            args.windows(2)
                .any(|w| w == ["--permission-mode", "bypassPermissions"]),
            "{args:?}"
        );
        assert!(
            args.windows(2).any(|w| w == ["--model", "some-model"]),
            "{args:?}"
        );
        assert!(
            args.windows(2)
                .any(|w| w == ["--system-prompt", "you are a test agent"]),
            "{args:?}"
        );
        assert!(args.contains(&"--verbose".to_string()), "{args:?}");
        assert!(
            args.contains(&"--include-partial-messages".to_string()),
            "{args:?}"
        );
        assert!(!args.contains(&"--bare".to_string()), "{args:?}");
    }

    /// The conversation reaches the child on stdin, with the roles named, and without
    /// the system message it was already given as a flag.
    #[tokio::test]
    async fn the_conversation_arrives_on_stdin_without_the_system_message() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));

        let messages = vec![
            Message::system("the system prompt"),
            Message::user("first question"),
            Message::assistant(Some("first answer"), None),
            Message::user("second question"),
        ];
        let _ = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await;

        let stdin = recorded(dir.path(), STDIN);
        assert!(stdin.contains("first question"), "{stdin:?}");
        assert!(stdin.contains("[assistant]\nfirst answer"), "{stdin:?}");
        assert!(stdin.contains("[user]\nsecond question"), "{stdin:?}");
        assert!(
            !stdin.contains("the system prompt"),
            "the system prompt is a flag, not part of the transcript: {stdin:?}"
        );
    }

    /// Each text delta reaches the handler as it arrives, in order.
    #[tokio::test]
    async fn text_deltas_reach_the_handler() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                r#"{"type":"system","subtype":"init","session_id":"s"}"#,
                r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hel"}}}"#,
                r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"lo"}}}"#,
                RESULT,
            ]),
        );

        let mut seen = String::new();
        let mut on_delta = |delta: &str| -> Result<()> {
            seen.push_str(delta);
            Ok(())
        };
        let response = client
            .chat_completion_streaming(
                "m",
                &[Message::user("hi")],
                None,
                &HashMap::new(),
                &mut on_delta,
            )
            .await
            .expect("the stub answered");

        assert_eq!(seen, "Hello");
        assert_eq!(
            response.choices[0].message.content,
            Some(Value::from("Hello"))
        );
    }

    /// A subagent's text is not this turn's answer, and the handler must not see it.
    #[tokio::test]
    async fn a_subagents_text_is_not_handed_to_the_handler() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                r#"{"type":"stream_event","parent_tool_use_id":"toolu_1","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"not mine"}}}"#,
                r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"mine"}}}"#,
                r#"{"type":"result","subtype":"success","is_error":false,"result":"mine"}"#,
            ]),
        );

        let mut seen = String::new();
        let mut on_delta = |delta: &str| -> Result<()> {
            seen.push_str(delta);
            Ok(())
        };
        client
            .chat_completion_streaming(
                "m",
                &[Message::user("hi")],
                None,
                &HashMap::new(),
                &mut on_delta,
            )
            .await
            .expect("the stub answered");

        assert_eq!(seen, "mine");
    }

    /// The result message becomes one choice: its text, `stop`, and the token counts
    /// with the cache figures kept apart from zero.
    ///
    /// The prompt a run resends is all three of Anthropic's input figures: its
    /// `input_tokens` excludes what came from and went into the cache.
    #[tokio::test]
    async fn the_result_becomes_a_response_with_usage_and_a_finish_reason() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));

        let response = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        let choice = &response.choices[0];
        assert_eq!(choice.message.role, "assistant");
        assert_eq!(choice.message.content, Some(Value::from("Hello")));
        assert_eq!(choice.finish_reason, Some(FinishReason::Stop));

        let usage = response.usage.expect("usage");
        assert_eq!(usage.prompt_tokens, 115);
        assert_eq!(usage.completion_tokens, 4);
        assert_eq!(usage.total_tokens, 119);
        assert_eq!(usage.cached_prompt_tokens, Some(100));
        assert_eq!(usage.written_prompt_tokens, Some(5));
        assert_eq!(response.request_id, None);
    }

    /// A usage object that says nothing about the cache is not a cache that missed.
    #[tokio::test]
    async fn an_absent_cache_figure_is_not_recorded_as_zero() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                r#"{"type":"result","subtype":"success","is_error":false,"result":"x","usage":{"input_tokens":10,"output_tokens":4}}"#,
            ]),
        );

        let response = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        let usage = response.usage.expect("usage");
        assert_eq!(usage.prompt_tokens, 10);
        assert_eq!(usage.cached_prompt_tokens, None);
        assert_eq!(usage.written_prompt_tokens, None);
    }

    /// A process that fails is an atoma error, and the exit status and its stderr are
    /// what it says. Without this the run would be handed an empty answer from a
    /// process that never produced one.
    #[tokio::test]
    async fn a_failing_process_is_reported_as_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), "echo 'the binary is broken' >&2\nexit 3");

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("a non-zero exit is not an answer");

        let error = error.to_string();
        assert!(error.contains('3'), "{error}");
        assert!(error.contains("the binary is broken"), "{error}");
    }

    /// The CLI's own account of a failed run is better than the exit status, and its
    /// error subtypes are the ones it documents.
    #[tokio::test]
    async fn an_error_result_is_reported_with_the_cli_reason() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                r#"{"type":"result","subtype":"error_during_execution","is_error":true,"errors":["missing authentication"]}"#,
            ]),
        );

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("an error result is not an answer");

        let error = error.to_string();
        assert!(error.contains("error_during_execution"), "{error}");
        assert!(error.contains("missing authentication"), "{error}");
    }

    /// A CLI that never finishes is bounded. The run's own ceilings are read between
    /// iterations, so a child left running here would hang a run that both of them say
    /// should already have stopped.
    #[tokio::test]
    async fn a_stalled_process_is_killed_at_the_completion_ceiling() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub_with_ceiling(dir.path(), "sleep 30", Duration::from_millis(100));

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("a process that never answers is not an answer");

        let error = error.to_string();
        assert!(error.contains("ATOMA_LLM_TIMEOUT"), "{error}");
        assert!(error.contains("killed"), "{error}");
    }

    /// A binary that is not there is an error naming the variable that moves it, not
    /// a bare "No such file or directory".
    #[tokio::test]
    async fn a_missing_binary_names_the_variable_that_moves_it() {
        let client = ClaudeCodeClient::new(
            "/nonexistent/claude".to_string(),
            (API_KEY_VAR, "sk-test".to_string()),
            Duration::from_secs(30),
        );

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("there is no such binary");

        let error = error.to_string();
        assert!(error.contains(BINARY_VAR), "{error}");
    }

    /// Both refusals exist so that a definition which skipped validation is not
    /// quietly obeyed with the setting dropped.
    #[tokio::test]
    async fn tools_and_extra_body_are_refused_rather_than_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));

        let tools = vec![serde_json::json!({
            "type": "function",
            "function": {"name": "read"}
        })];
        let error = client
            .chat_completion("m", &[Message::user("hi")], Some(&tools), &HashMap::new())
            .await
            .expect_err("tools are not wired yet");
        assert!(error.to_string().contains("tool definitions"), "{error}");

        let mut extra = HashMap::new();
        extra.insert("temperature".to_string(), Value::from(0.2));
        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &extra)
            .await
            .expect_err("extra_body has nowhere to go");
        assert!(error.to_string().contains("extra_body"), "{error}");
    }

    /// The binary is `/usr/local/bin/claude` unless an operator says otherwise, and an
    /// exported-but-empty variable is not an override.
    #[test]
    fn the_binary_defaults_and_follows_one_variable() {
        assert_eq!(binary_from(None), DEFAULT_BINARY);
        assert_eq!(binary_from(Some("  ")), DEFAULT_BINARY);
        assert_eq!(binary_from(Some("/opt/claude")), "/opt/claude");
        assert_eq!(binary_from(Some(" /opt/claude ")), "/opt/claude");
    }

    /// The advertised credential first, the subscription token second, and an error
    /// that says why this provider cannot be reached by auto-detection.
    #[test]
    fn the_credential_is_the_api_key_then_the_oauth_token() {
        let both = |name: &str| match name {
            API_KEY_VAR => Some("sk-ant".to_string()),
            OAUTH_VAR => Some("oauth".to_string()),
            _ => None,
        };
        assert_eq!(
            credential_from(both).unwrap(),
            (API_KEY_VAR, "sk-ant".to_string())
        );

        let only_oauth = |name: &str| (name == OAUTH_VAR).then(|| "oauth".to_string());
        assert_eq!(
            credential_from(only_oauth).unwrap(),
            (OAUTH_VAR, "oauth".to_string())
        );

        let error = credential_from(|_| None).unwrap_err().to_string();
        assert!(error.contains(API_KEY_VAR), "{error}");
        assert!(error.contains(OAUTH_VAR), "{error}");
        assert!(error.contains("provider: claude-code"), "{error}");
        assert!(error.contains("auto-detection"), "{error}");
    }
}
