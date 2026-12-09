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
//! # One thing it refuses rather than drops
//!
//! `extra_body` and `extra_headers` have nowhere to go here: a subprocess takes an
//! argv and a pipe, so there is no body to merge into and no header set to add to.
//! `validate` refuses both for this provider, and so does this adapter — reaching it
//! with either means a definition that skipped validation, and honouring nothing
//! quietly is the failure this whole provider is written to avoid.
//!
//! # Tools are the CLI's own agent loop
//!
//! A tool definition cannot be put in a request here. The CLI runs Claude Code's own
//! agent loop, so it is the CLI that offers tools to the model and executes the calls;
//! what it can be told is where the run's MCP servers are. `mcp_config` writes those
//! from `domain::tool::ToolDef`, `--mcp-config` names the file, and
//! `--strict-mcp-config` keeps every other source out — `.mcp.json` in the working
//! directory, `~/.claude.json`, a plugin — so a run's tools are the ones this project
//! declared and nothing picked up from wherever it was started.
//!
//! `--tools ""` turns the CLI's built-in tools off, and that is not tidiness: the run
//! starts the CLI with `--permission-mode bypassPermissions`, so a built-in `Bash`,
//! `Read` or `WebFetch` would run on whatever the run was given, which is exactly what
//! atoma's own tools exist to avoid. The flag cannot remove `EndConversation` while an
//! MCP tool remains; that residue is accepted rather than worked around, because it is
//! a tool that ends the conversation and gives the run nothing else.
//!
//! What atoma offers as definitions is therefore not sent, and the two sides' names
//! for the same tool differ: Claude Code calls an MCP tool `mcp__server__tool` and
//! atoma labels a prefixed server's tools `server__tool`, which is what
//! `claude_tool_name` holds together. Atoma's own in-process tools (`load_skill`) have
//! no server behind them and cannot be given to the CLI at all — those are named once,
//! in a warning, rather than dropped in silence.
//!
//! # The transcript is the history, and atoma carries its path
//!
//! The CLI keeps the conversation it answered as newline-delimited JSON under its
//! config directory. That file is its own format and stays that way: nothing here
//! parses it, and `session.json`'s `messages` carries the answers as every provider's
//! does. What atoma carries besides them is the path, in `Message::provider_items` —
//! one entry, `{"provider": "claude-code", "session_id": …, "transcript": …}` — so a run
//! handed that session can give the CLI back its own history with `--resume <path>`: by
//! path rather than by session id, which is what keeps this from depending on where the
//! CLI files its sessions under `$HOME`.
//!
//! `CLAUDE_CONFIG_DIR` is pointed at a directory inside the run's session directory, so
//! the transcript is written where somebody keeping the session already keeps it. Each
//! completion keeps the transcript the CLI just wrote at a path atoma chose, and a turn
//! that resumes sends only what the CLI does not already have.
//!
//! A session is resumable by this provider and no other. An entry tagged with another
//! provider is left alone here, and both other dialects drop one on their side -- the
//! chat-completions body removes it before the request is built, the Responses input
//! sends only the untagged items -- so a session that changed provider over its life
//! starts a fresh CLI session rather than failing. A `claude-code` pointer whose transcript has gone is the other
//! answer: an error, because a pointer that is there and names nothing is somebody
//! losing history rather than a session beginning.

use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

use crate::domain::ports::{DeltaHandler, FinishReason, LlmChoice, LlmPort, LlmResponse, LlmUsage};
use crate::domain::session::{provider_item_owner, Message, PROVIDER_ITEM_OWNER};
use crate::domain::tool::ToolDef;
use crate::infra::claude_hooks;
use crate::infra::credentials::Credentials;

/// The name in `ATOMA_PROVIDER`, in an agent definition's `provider:`, and the owner
/// this provider tags its `provider_items` entries with.
pub const NAME: &str = "claude-code";

/// Where the CLI is installed unless an operator says otherwise.
pub const DEFAULT_BINARY: &str = "/usr/local/bin/claude";

/// What moves it. Deliberately not `*_BASE_URL`: nothing here is a URL.
pub const BINARY_VAR: &str = "ATOMA_CLAUDE_BIN";

/// The credential this provider advertises, and the one the CLI reads it from.
pub const API_KEY_VAR: &str = "ANTHROPIC_API_KEY";

/// The subscription credential the CLI also accepts, as `api_key`'s fallback.
pub const OAUTH_VAR: &str = "CLAUDE_CODE_OAUTH_TOKEN";

/// The variable that moves the CLI's own config directory.
const CONFIG_DIR_VAR: &str = "CLAUDE_CONFIG_DIR";

/// The directory this provider keeps under the run's session directory: the CLI's own
/// state in `config/`, and the transcripts atoma hands back in `transcripts/`.
const SESSION_DIR_NAME: &str = "claude-code";

/// The key a `provider_items` entry keeps the transcript's path under, and the key it
/// keeps the CLI's own name for the session under.
const TRANSCRIPT_KEY: &str = "transcript";
const SESSION_ID_KEY: &str = "session_id";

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
    /// The run's tool servers, once the runner has handed them over, and the
    /// `--mcp-config` body generated from them. `None` means a run with no tool
    /// servers at all.
    servers: OnceLock<HandedServers>,
    /// Whether the tools that could not be carried have been named in a warning
    /// already. One line per run, not one per turn: the definitions are the same every
    /// time, and a warning repeated on each of a run's turns is a warning people learn
    /// to skip.
    warned_uncarried: AtomicBool,
    /// Where this run's session is kept, once the runner has said. `None` means the run
    /// keeps no session file: then this provider keeps no transcript either, resumes
    /// nothing, and records no pointer.
    session: OnceLock<SessionStore>,
}

/// Where a session's transcripts live, inside the directory atoma keeps the session in.
struct SessionStore {
    /// The directory the run's session file lives in. A pointer is recorded relative to
    /// it, so the transcript is part of what a session is rather than of where this
    /// machine put it.
    dir: PathBuf,
    /// `CLAUDE_CONFIG_DIR`: the CLI's own state, so the transcript it writes lands
    /// inside the session rather than in `~/.claude`, where nothing would know to keep
    /// it with the session it belongs to.
    config: PathBuf,
    /// The transcripts atoma hands back: one file per session, at a path atoma chose.
    ///
    /// A copy rather than the CLI's own file, because that one is filed under a
    /// directory named for the working directory — a name this provider would otherwise
    /// have to work out, and one that says where a run happened rather than which
    /// session it was.
    transcripts: PathBuf,
}

/// What the CLI is told about the run's servers, and where the names came from.
struct HandedServers {
    /// The `{"mcpServers": …}` body, written to a file per completion rather than kept
    /// in one for the run. See [`WrittenFile`] for why that lifetime is the only one
    /// that holds.
    config: Value,
    /// The `{"hooks": …}` body carrying the run's tool hooks as Claude Code hooks, or
    /// `None` when no server declares any. See [`crate::infra::claude_hooks`].
    settings: Option<Value>,
    /// The same servers, kept for the one thing that cannot be read back out of the
    /// body: telling atoma's tool names from Claude Code's.
    servers: Vec<ToolDef>,
}

impl ClaudeCodeClient {
    pub fn new(binary: String, credential: (&'static str, String), ceiling: Duration) -> Self {
        ClaudeCodeClient {
            binary,
            credential,
            ceiling,
            servers: OnceLock::new(),
            warned_uncarried: AtomicBool::new(false),
            session: OnceLock::new(),
        }
    }

    /// Generate what the CLI is told about the run's servers, once.
    ///
    /// Failure here is a server the CLI cannot be told about, which is a configuration
    /// defect: the caller gets it before the run spends a turn, rather than as a run
    /// whose tools silently did nothing. That includes a tools file whose hooks exist
    /// but cannot be handed over — a run whose lists would not be enforced is a run
    /// that should not start.
    fn remember_tool_servers(&self, servers: &[ToolDef]) -> Result<()> {
        // Nothing to generate, and neither `--mcp-config` nor `--settings` is passed: a
        // run with no tool servers has no MCP tools to gate, which is a different
        // arrangement from a run whose servers all failed to load and worth keeping
        // distinguishable.
        if servers.is_empty() || self.servers.get().is_some() {
            return Ok(());
        }
        let config = mcp_config(servers)?;
        let settings = claude_hooks::settings(servers)?;
        tracing::info!(
            "claude-code: {} tool server(s) will be given to the CLI with --mcp-config",
            servers.len()
        );
        if settings.is_some() {
            tracing::info!(
                "claude-code: the run's tool hooks are given to the CLI with --settings"
            );
        }
        // The guard above is the only other writer, so this cannot lose; a loser would
        // simply drop the body it generated.
        let _ = self.servers.set(HandedServers {
            config,
            settings,
            servers: servers.to_vec(),
        });
        Ok(())
    }

    /// Name the offered tools Claude Code has no name for, once.
    ///
    /// Not a refusal: the runner always offers `load_skill`, so refusing would refuse
    /// every run of this provider. Silence was the other option and is worse — an agent
    /// told by its own instructions to call a tool the CLI does not have spends a turn
    /// finding out.
    fn warn_about_uncarried(&self, definitions: &[Value]) {
        // Empty when the run has no servers at all, which is not a reason to stay
        // quiet: every definition atoma offers is then one the CLI cannot be given.
        let servers: &[ToolDef] = self
            .servers
            .get()
            .map(|handed| handed.servers.as_slice())
            .unwrap_or_default();
        let uncarried: Vec<&str> = definitions
            .iter()
            .filter_map(definition_name)
            .filter(|name| claude_tool_name(name, servers).is_none())
            .collect();
        if uncarried.is_empty() || self.warned_uncarried.swap(true, Ordering::Relaxed) {
            return;
        }
        tracing::warn!(
            tools = %uncarried.join(", "),
            "claude-code reaches the model only through MCP servers, so these tools have \
             no name on its side: atoma's own in-process tools have no server behind them \
             and are unavailable to this provider, and a server with `unprefixed` is \
             reached as mcp__<server>__<tool> instead of its bare name"
        );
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
        if !extra_body.is_empty() {
            bail!(
                "the claude-code provider does not accept extra_body ({}): it runs a \
                 subprocess, so there is no request body to merge into.",
                extra_body.keys().cloned().collect::<Vec<_>>().join(", ")
            );
        }
        if let Some(definitions) = tools {
            self.warn_about_uncarried(definitions);
        }

        // Written for this completion, not for the run: see [`WrittenFile`]. Bound here
        // so each lives exactly as long as the child that reads it.
        let handed = self.servers.get();
        let config = handed
            .map(|handed| WrittenFile::write("mcp-config", &handed.config))
            .transpose()?;
        let settings = handed
            .and_then(|handed| handed.settings.as_ref())
            .map(|body| WrittenFile::write("settings", body))
            .transpose()?;

        let mut command = tokio::process::Command::new(&self.binary);
        command
            .arg("-p")
            .args(["--output-format", "stream-json"])
            .arg("--verbose")
            .arg("--include-partial-messages")
            .args(["--permission-mode", "bypassPermissions"])
            .args(["--model", model])
            // The CLI's own agent loop is the one that runs, so its built-in tools are
            // not this run's to offer: under `bypassPermissions` they would execute on
            // whatever the run was given, which is what atoma's own tools exist to
            // replace. `""` removes every one of them but `EndConversation`, which the
            // CLI keeps while an MCP tool remains -- accepted, and the one residue of
            // this flag.
            .args(["--tools", ""])
            // `.mcp.json` in the working directory, `~/.claude.json` and any plugin are
            // servers nobody here declared. A run's tools are the ones the tools file
            // lists and nothing else, which is also what keeps a repository atoma was
            // pointed at from adding tools to the run.
            .arg("--strict-mcp-config");
        if let Some(config) = config.as_ref() {
            command.arg("--mcp-config").arg(config.path());
        }
        // The run's hooks, in the CLI's own mechanism: see `infra::claude_hooks` for the
        // mapping and for the shim the handlers run. Absent when the tools file declares
        // no hook, in which case nothing is written and nothing is passed.
        if let Some(settings) = settings.as_ref() {
            command.arg("--settings").arg(settings.path());
        }
        // Not `--bare`: bare mode is exactly what refuses `--settings`, and that is the
        // flag the run's hooks travel in.
        if let Some(system) = system_prompt(messages) {
            command.arg("--system-prompt").arg(system);
        }

        // The history the CLI already has, from the last message that recorded one.
        // `--resume` with a path is documented, and a path rather than a session id is
        // what keeps this from depending on where the CLI files its sessions: the path
        // recorded is one atoma chose, inside the run's session directory, and it is
        // made absolute here.
        let resume = match (resume_point(messages), self.session.get()) {
            (Some((recorded, index)), Some(store)) => Some((store.resolved(recorded), index)),
            (Some((recorded, _)), None) => bail!(
                "claude-code: this session's last answer continues in the transcript \
                 {recorded}, and this run has no session directory to find it in. Pass \
                 --in-session or --out-session naming the session this continues."
            ),
            (None, _) => None,
        };
        if let Some((transcript, _)) = resume.as_ref() {
            if !transcript.is_file() {
                bail!(
                    "the claude-code session continues in the transcript at {}, and that \
                     file is not there. A transcript removed from the session, or a \
                     session whose provider changed, cannot be resumed: run without \
                     --in-session to start again, or put the file back.",
                    transcript.display()
                );
            }
            command.arg("--resume").arg(transcript);
        }

        // Both cleared first, then the one this run resolved: a value inherited from
        // the environment would otherwise sit beside the chosen one and the CLI, not
        // this adapter, would decide which wins.
        command
            .env_remove(API_KEY_VAR)
            .env_remove(OAUTH_VAR)
            .env(self.credential.0, &self.credential.1);

        // Inside the session directory rather than `~/.claude`: the transcript the CLI
        // writes is then in the place a caller keeps the session in, and the next turn
        // of this run reads it back from there.
        if let Some(session) = self.session.get() {
            command.env(CONFIG_DIR_VAR, &session.config);
        }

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
        //
        // On a resumed turn only what the CLI does not already have: everything up to
        // and including the message whose transcript is being continued is in that
        // transcript, and sending it again would put the conversation twice in a context
        // the CLI has already paid for.
        let prompt = render_prompt(&messages[resume.map_or(0, |(_, index)| index + 1)..]);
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
            return Ok(self.answered(result));
        }

        bail!(
            "{}",
            with_stderr(
                format!("claude -p exited with {status} without a result message"),
                stderr,
            )
        )
    }

    /// The response for a completion that answered, with the pointer a later turn or
    /// run resumes from.
    ///
    /// The transcript is kept before the pointer is recorded, and a transcript that
    /// could not be kept leaves the message without one: a path that names nothing
    /// would turn the next run's resume into an error about a file atoma itself failed
    /// to write.
    fn answered(&self, result: ResultMessage) -> LlmResponse {
        let session_id = result.session_id.clone();
        let mut response = result.into_response();
        let kept = match (self.session.get(), session_id) {
            (Some(store), Some(session_id)) => store
                .keep_transcript(&session_id)
                .map(|kept| (store, kept, session_id)),
            _ => None,
        };
        if let (Some(choice), Some((store, kept, session_id))) =
            (response.choices.first_mut(), kept)
        {
            choice.message.provider_items = Some(vec![pointer(store, &kept, &session_id)]);
        }
        response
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

impl SessionStore {
    /// The store for a run whose session file lives in `dir`.
    ///
    /// Both directories are created here, before the first turn: an unwritable session
    /// directory is worth failing on now rather than after a completion has been paid
    /// for and its transcript cannot be kept.
    fn for_dir(dir: &Path) -> Result<Self> {
        let dir = absolute(dir)?;
        let root = dir.join(SESSION_DIR_NAME);
        let store = SessionStore {
            dir,
            config: root.join("config"),
            transcripts: root.join("transcripts"),
        };
        for path in [&store.config, &store.transcripts] {
            std::fs::create_dir_all(path)
                .with_context(|| format!("claude-code: could not create {}", path.display()))?;
        }
        Ok(store)
    }

    /// Keep this completion's transcript, and say where it is now.
    ///
    /// `None`, with a warning, when there is nothing to keep or it would not copy. A
    /// turn that answered is not failed over the record of it: the session then has no
    /// pointer, which is the state every session was in before this existed, and a
    /// later `--in-session` run starts a fresh CLI session instead of resuming one.
    fn keep_transcript(&self, session_id: &str) -> Option<PathBuf> {
        let Some(name) = file_name_of(session_id) else {
            tracing::warn!(
                session = session_id,
                "claude-code: the CLI named a session that is not a file name; this \
                 session's transcript is not kept and it will not resume"
            );
            return None;
        };
        let kept = self.transcripts.join(format!("{name}.jsonl"));
        if let Some(written) = self.cli_transcript(name) {
            // Which of the two a resumed CLI appends to is checked against the real CLI
            // after merge (docs/configuration.md says so), so take the newer rather than
            // assume: a stale CLI copy must not overwrite the turns added to atoma's.
            if written_is_newer_than(&written, &kept) {
                if let Err(error) = std::fs::copy(&written, &kept) {
                    tracing::warn!(
                        %error,
                        transcript = %kept.display(),
                        "claude-code: could not keep this completion's transcript; the \
                         session will not resume"
                    );
                    return None;
                }
            }
        }
        kept.is_file().then_some(kept)
    }

    /// The path to record for `transcript`: relative to the session directory.
    ///
    /// A session outlives the machine it was written on -- it is restored into a fresh
    /// container as often as not -- so an absolute path in `session.json` would name a
    /// directory the next run does not have. The absolute form is made where it is
    /// needed, by [`SessionStore::resolved`].
    fn recorded(&self, transcript: &Path) -> String {
        transcript
            .strip_prefix(&self.dir)
            .unwrap_or(transcript)
            .to_string_lossy()
            .into_owned()
    }

    /// The file a recorded path names, in this run's session directory and absolute.
    ///
    /// `join` leaves an absolute path alone, so a pointer somebody wrote by hand still
    /// resolves. What `--resume` is given is this, never the recorded form: the CLI is
    /// another process and a relative path would be relative to its own working
    /// directory.
    fn resolved(&self, recorded: &str) -> PathBuf {
        self.dir.join(recorded)
    }

    /// The transcript the CLI filed for `session_id`, before any copy of atoma's.
    ///
    /// The one place this provider reads the CLI's on-disk layout, and it reads no
    /// content: the CLI files a session under a directory named for the working
    /// directory, so the file is looked for one level down rather than its name worked
    /// out. What comes back is copied away from it, so a layout that moves costs the
    /// next completion's copy and nothing else.
    fn cli_transcript(&self, name: &str) -> Option<PathBuf> {
        let file = format!("{name}.jsonl");
        let projects = std::fs::read_dir(self.config.join("projects")).ok()?;
        projects
            .flatten()
            .map(|entry| entry.path().join(&file))
            .find(|candidate| candidate.is_file())
    }
}

/// `dir` as an absolute path.
///
/// `--resume` and `CLAUDE_CONFIG_DIR` both name a place a subprocess is sent to, and a
/// relative path is relative to wherever that process was started.
fn absolute(dir: &Path) -> Result<PathBuf> {
    if dir.is_absolute() {
        return Ok(dir.to_path_buf());
    }
    let cwd =
        std::env::current_dir().context("claude-code: could not read the working directory")?;
    Ok(cwd.join(dir))
}

/// The CLI's session id, as a file name.
///
/// The id is joined into a path and comes from another program: a value carrying `/` or
/// `..` would name a file outside the session directory. A uuid is letters, digits and
/// dashes, and anything else is not a name this knows how to keep.
fn file_name_of(session_id: &str) -> Option<&str> {
    (!session_id.is_empty()
        && session_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-'))
    .then_some(session_id)
}

/// Whether `written` is at least as new as `kept`, and therefore the one to copy from.
///
/// A file that is not there has no stamp: `kept` absent means anything is newer than it,
/// `written` absent means nothing is.
fn written_is_newer_than(written: &Path, kept: &Path) -> bool {
    let stamp = |path: &Path| {
        std::fs::metadata(path)
            .and_then(|meta| meta.modified())
            .ok()
    };
    match (stamp(written), stamp(kept)) {
        (Some(written), Some(kept)) => written >= kept,
        (Some(_), None) => true,
        _ => false,
    }
}

/// The `provider_items` entry that names the transcript continuing this session.
///
/// `provider_items` is where a provider keeps what only it understands, and this is what
/// this provider understands: the path `--resume` takes as an argument, and the CLI's own
/// name for the session beside it so a person reading `session.json` can tell which one
/// it is. The format inside the file is the CLI's and stays that way — nothing here reads
/// it. See [`crate::domain::session::PROVIDER_ITEM_OWNER`] for the tag that keeps this
/// entry out of another dialect's request.
fn pointer(store: &SessionStore, transcript: &Path, session_id: &str) -> Value {
    serde_json::json!({
        PROVIDER_ITEM_OWNER: NAME,
        SESSION_ID_KEY: session_id,
        TRANSCRIPT_KEY: store.recorded(transcript),
    })
}

/// The transcript this turn continues, as it was recorded, and where the CLI's own
/// history ends in `messages`.
///
/// The last message that recorded one wins: a run's later turns record their own, and
/// the one worth resuming is the newest. `None` is a session this provider has not
/// written — a first run, or one written by another provider, which is not a failure:
/// the CLI starts fresh and the messages carry the conversation, as they always did.
fn resume_point(messages: &[Message]) -> Option<(&str, usize)> {
    for (index, message) in messages.iter().enumerate().rev() {
        for item in message.provider_items.iter().flatten().rev() {
            if provider_item_owner(item) != Some(NAME) {
                continue;
            }
            if let Some(transcript) = item.get(TRANSCRIPT_KEY).and_then(Value::as_str) {
                return Some((transcript, index));
            }
        }
    }
    None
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

    fn use_tool_servers(&self, servers: &[ToolDef]) -> Result<()> {
        self.remember_tool_servers(servers)
    }

    fn use_session_dir(&self, dir: &Path) -> Result<()> {
        let store = SessionStore::for_dir(dir)?;
        tracing::info!(
            "claude-code: this run's transcripts are kept under {}",
            store.transcripts.display()
        );
        // The guard above is the only other writer, so this cannot lose; a loser would
        // simply drop the second directory it was handed.
        let _ = self.session.set(store);
        Ok(())
    }
}

/// One file a completion hands the CLI (`--mcp-config`, `--settings`), removed when
/// this is dropped.
///
/// Written per completion rather than once per run, and that is the whole point. A run's
/// ordinary endings include `std::process::exit` — the soft stops are an iteration
/// ceiling, a runtime ceiling, a stop file and a repeated turn, and `main` answers every
/// one of them with `exit(2)`, which runs no destructors. A file kept for the run is
/// therefore a file that outlives it, holding what the tools file routes to each server:
/// credentials, as often as not.
///
/// These live exactly as long as the child that reads them. `ask` ends before the run
/// decides anything, so nothing that ends a run can reach them.
///
/// A process killed with SIGKILL mid-completion can still leave one behind, and no
/// arrangement of files prevents that: it is one file, named for its pid and the clock,
/// readable only by this user.
struct WrittenFile {
    path: PathBuf,
}

impl WrittenFile {
    /// Write `body` to a new file named for `kind`, so a leftover says which flag it was
    /// for.
    fn write(kind: &str, body: &Value) -> Result<Self> {
        let path = unique_path(kind)?;
        write_private(&path, &body.to_string())?;
        Ok(Self { path })
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for WrittenFile {
    fn drop(&mut self) {
        // Best effort. Removal is not allowed to turn an ending into an error, and a
        // file that could not be removed is worth a line rather than a failure.
        if let Err(error) = std::fs::remove_file(&self.path) {
            tracing::warn!(
                path = %self.path.display(),
                %error,
                "could not remove a file this completion wrote for the claude CLI; it stays readable to this user until it is deleted"
            );
        }
    }
}

/// The `--mcp-config` body for these servers: Claude Code's shape, not atoma's.
///
/// A server atoma starts is `command`/`args`/`env`. A server somebody else runs is
/// `type: http` with `url` and `headers`, which is the only kind Claude Code has that
/// takes headers. The key is the server's name, and that is what makes the two sides'
/// tool names line up: the CLI calls an MCP tool `mcp__<name>__<tool>`, and atoma
/// labels a prefixed server's tools `<name>__<tool>` — see [`claude_tool_name`].
///
/// A server atoma *starts* and then speaks HTTP to has no equivalent here: the CLI can
/// start a program and speak stdio to it, or connect to a url, not both. Refused rather
/// than written as one of the two, because a server that silently loses its transport is
/// a run whose tools do not work for a reason nothing said.
///
/// `request_timeout_secs` becomes the entry's per-server `timeout`, which is the nearest
/// thing Claude Code has: its clock bounds one tool call, where atoma's bounds every
/// request to the server. Two settings are not carried at all — `max_output_chars` and
/// `guess_severity_from_output` — because the CLI has no per-server setting for either;
/// `docs/configuration.md` says so where a person who set them will look.
pub fn mcp_config(servers: &[ToolDef]) -> Result<Value> {
    let mut entries = serde_json::Map::new();
    for server in servers {
        let mut entry = match server.url.as_deref() {
            Some(url) => {
                if !server.command.trim().is_empty() {
                    bail!(
                        "tool server '{}' is started by atoma and then spoken to over HTTP \
                         ({url}), and Claude Code has no way to express both: an MCP server \
                         there is either a command it starts over stdio or a url it connects \
                         to. Point the server at a url that is already running, or drop the \
                         url to let the CLI start it over stdio.",
                        server.name,
                    );
                }
                serde_json::json!({
                    "type": "http",
                    "url": url,
                    "headers": server.headers,
                })
            }
            None => serde_json::json!({
                "command": server.command,
                "args": server.args,
                "env": server.env,
            }),
        };
        // Milliseconds, because that is what the CLI reads. Written rather than left to
        // its default: a server that needs an hour on this side needs it there too, and
        // the CLI's own default for a call nobody bounded is about 28 hours.
        if let Some(secs) = server.request_timeout_secs {
            entry["timeout"] = Value::from(secs.saturating_mul(1000));
        }
        entries.insert(server.name.clone(), entry);
    }
    Ok(serde_json::json!({ "mcpServers": entries }))
}

/// What Claude Code calls a tool atoma offered as `name`, when the run's servers are
/// `servers`.
///
/// The CLI prefixes every MCP tool with the server it came from (`mcp__server__tool`),
/// and atoma's own label for the same tool is already `server__tool`, so the
/// correspondence is the `mcp__` in front — provided the server entry is keyed by the
/// name atoma gave it, which [`mcp_config`] does.
///
/// `None` for a name no server in the run accounts for. Two kinds arrive that way:
/// atoma's in-process tools (`load_skill`), which have no server to be reached through
/// and cannot be given to the CLI at all; and the tools of a server that sets
/// `unprefixed`, whose atoma names carry no server, so which name the CLI offers them
/// under is not derivable from a definition alone.
pub fn claude_tool_name(name: &str, servers: &[ToolDef]) -> Option<String> {
    let (server, _) = name.split_once("__")?;
    servers.iter().find(|def| def.name == server)?;
    Some(format!("mcp__{name}"))
}

/// A tool definition's name, as atoma offered it to the model.
fn definition_name(definition: &Value) -> Option<&str> {
    definition.pointer("/function/name").and_then(Value::as_str)
}

/// A path in the temp directory nothing else holds, for a file of `kind`.
///
/// The pid alone is not enough — a pid is reused, and `/tmp` outlives the processes
/// that wrote there — so the nanosecond clock is in the name as well and the file is
/// created with `create_new`, which is also what refuses a symlink planted at a
/// predictable path.
fn unique_path(kind: &str) -> Result<PathBuf> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    Ok(std::env::temp_dir().join(format!(
        "atoma-claude-{kind}-{}-{nanos}.json",
        std::process::id()
    )))
}

/// Write a file only this user can read.
///
/// A tools file's `env` carries what it routes to a server, and that is a credential as
/// often as not; the mode is what keeps it out of another account's reach for the life
/// of the run. On a platform with no mode the file is written with the default the
/// platform has, which is the best that can be said there.
fn write_private(path: &Path, body: &str) -> Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path).with_context(|| {
        format!(
            "failed to write the file this completion hands the subprocess at {}",
            path.display()
        )
    })?;
    file.write_all(body.as_bytes())
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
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
    /// The CLI's own name for the session it answered in.
    ///
    /// Kept because it is what the transcript is filed under, so it is where the copy
    /// atoma keeps starts from — and because it reads next to that path in
    /// `session.json`, which is what a person checking a resumable session looks at.
    #[serde(default)]
    session_id: Option<String>,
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
    /// Where a stub records the `CLAUDE_CONFIG_DIR` the CLI was run with.
    const CONFIG_DIR: &str = "config-dir";

    /// A tools file with both arrangements, and one server whose `env` routes a
    /// credential.
    const TOOLS_FILE: &str = r#"
stub:
  command: npx
  args: ["-y", "@modelcontextprotocol/server-stub", "."]
  request_timeout_secs: 3600
  env:
    GH_TOKEN: ${GH_TOKEN}

warehouse:
  url: https://mcp.internal.example.com/mcp
  headers:
    Authorization: "Bearer ${WAREHOUSE_TOKEN}"
"#;

    /// The servers a run would resolve from a tools file, loaded the way the runner
    /// loads them rather than constructed here.
    ///
    /// The loader is what expands an `env` template from the credentials, so a fixture
    /// written by hand would be testing the fixture.
    fn servers(dir: &Path, yaml: &str) -> Vec<ToolDef> {
        let path = dir.join("tools.yaml");
        std::fs::write(&path, yaml).unwrap();
        let credentials = dir.join("credentials.json");
        std::fs::write(
            &credentials,
            r#"{"GH_TOKEN": "gh-secret", "WAREHOUSE_TOKEN": "wh-secret"}"#,
        )
        .unwrap();
        let credentials = Credentials::from_file(&credentials).unwrap();
        let mut servers: Vec<ToolDef> =
            crate::infra::persistence::tool_def::load(&path, &credentials)
                .expect("the fixture is a valid tools file")
                .into_values()
                .collect();
        servers.sort_by(|a, b| a.name.cmp(&b.name));
        servers
    }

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
        crate::infra::test_scripts::write(
            &path,
            &format!(
                "#!/bin/sh\n\
                 printf '%s\\n' \"$@\" > '{dir}/{ARGS}'\n\
                 cat > '{dir}/{STDIN}'\n\
                 {body}\n",
                dir = dir.display(),
            ),
        );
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

    /// A session id of the shape the CLI reports, and a result message that carries one.
    const SESSION: &str = "3f6b1a3e-7c1d-4a2b-8f00-0c1d2e3f4a5b";

    fn result_for(session_id: &str) -> String {
        serde_json::json!({
            "type": "result",
            "subtype": "success",
            "is_error": false,
            "result": "Hello",
            "session_id": session_id,
        })
        .to_string()
    }

    /// What the CLI does with the config directory it is given: it files the session it
    /// just answered under `projects/<working directory>/<session>.jsonl`.
    ///
    /// A stub that said it had a session and left no file would be a CLI that does not
    /// exist, and the transcript is the whole of what a resume reads.
    fn files_a_transcript(dir: &Path, session_id: &str) -> String {
        format!(
            "mkdir -p \"$CLAUDE_CONFIG_DIR/projects/-a-working-directory\"\n\
             printf '%s\\n' '{{\"type\":\"user\",\"text\":\"the first question\"}}' > \
             \"$CLAUDE_CONFIG_DIR/projects/-a-working-directory/{session_id}.jsonl\"\n\
             printf '%s' \"$CLAUDE_CONFIG_DIR\" > '{dir}/{config}'\n",
            dir = dir.display(),
            config = CONFIG_DIR,
        )
    }

    /// The transcript a response points at, and the session id it names beside it.
    fn pointed_at(response: &LlmResponse) -> (PathBuf, String) {
        let item = response.choices[0]
            .message
            .provider_items
            .as_ref()
            .expect("the answer points at its transcript")[0]
            .clone();
        assert_eq!(item[PROVIDER_ITEM_OWNER], NAME, "{item}");
        (
            PathBuf::from(item[TRANSCRIPT_KEY].as_str().unwrap_or_default()),
            item[SESSION_ID_KEY]
                .as_str()
                .unwrap_or_default()
                .to_string(),
        )
    }

    /// A message carrying the pointer a restored session has, recorded the way a run
    /// records it: relative to the session directory.
    fn pointing_at(session_dir: &Path, transcript: &Path, session_id: &str) -> Message {
        let store = SessionStore::for_dir(session_dir).expect("a session directory");
        let mut message = Message::assistant(Some("the earlier answer"), None);
        message.provider_items = Some(vec![pointer(&store, transcript, session_id)]);
        message
    }

    /// The flags, the model, and the prompt replacement. `--bare` is asserted absent
    /// because it is the flag that would refuse the `--settings` the run's hooks travel
    /// in.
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

    /// `extra_body` is still refused; tool definitions are not, because they now have
    /// somewhere to go. A definition that skipped validation must not be obeyed with the
    /// setting dropped, which is what this refusal is for.
    #[tokio::test]
    async fn extra_body_is_refused_rather_than_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));

        let mut extra = HashMap::new();
        extra.insert("temperature".to_string(), Value::from(0.2));
        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &extra)
            .await
            .expect_err("extra_body has nowhere to go");
        assert!(error.to_string().contains("extra_body"), "{error}");
    }

    /// A run's tool servers become a file the CLI is pointed at, and nothing else about
    /// the command line changes: the definitions atoma carried are not refused, and the
    /// built-in tools are off.
    #[tokio::test]
    async fn the_tools_are_reached_through_the_config_and_the_built_ins_are_off() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));
        client
            .use_tool_servers(&servers(dir.path(), TOOLS_FILE))
            .expect("the servers are representable");

        // What the runner offers: atoma's built-in, and the definitions the servers
        // listed. Neither is put in a request body here, and none of them may be refused.
        let tools = vec![
            serde_json::json!({"type": "function", "function": {"name": "load_skill"}}),
            serde_json::json!({"type": "function", "function": {"name": "stub__echo"}}),
        ];
        client
            .chat_completion("m", &[Message::user("hi")], Some(&tools), &HashMap::new())
            .await
            .expect("the stub answered");

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();

        // `--tools ""` with an empty value, which is the spelling the CLI documents for
        // "no built-in tools". Named together because `--tools` without its value would
        // read as the default set.
        let tools_at = args
            .iter()
            .position(|arg| arg == "--tools")
            .unwrap_or_else(|| panic!("no --tools in {args:?}"));
        assert_eq!(
            args.get(tools_at + 1).map(String::as_str),
            Some(""),
            "built-in tools are off: {args:?}"
        );

        // The CLI's own sources of MCP servers are skipped, so the run's tools are the
        // ones the tools file declares.
        assert!(
            args.iter().any(|arg| arg == "--strict-mcp-config"),
            "{args:?}"
        );

        // What the file holds is the subject of `the_config_mirrors_the_tools_file`, and
        // how long it lives is the subject of the test after this one; the flag and its
        // value are the subject here.
        let config_at = args
            .iter()
            .position(|arg| arg == "--mcp-config")
            .unwrap_or_else(|| panic!("no --mcp-config in {args:?}"));
        assert!(
            !args
                .get(config_at + 1)
                .map(String::as_str)
                .unwrap_or_default()
                .is_empty(),
            "{args:?}"
        );

        // Under `bypassPermissions` an MCP tool runs without a prompt, which is the
        // arrangement the whole provider is built on. A per-tool permission flag would be
        // the opposite: it would allow the built-ins back and gate the MCP tools.
        assert!(
            !args.iter().any(|arg| arg == "--allowedTools"
                || arg == "--allowed-tools"
                || arg == "--disallowedTools"
                || arg == "--disallowed-tools"),
            "{args:?}"
        );
    }

    /// A run with no tool servers passes no config and still turns the built-ins off:
    /// nothing is a valid run, and the CLI's default toolset is never one.
    #[tokio::test]
    async fn a_run_without_servers_has_no_config_and_no_built_in_tools() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));
        client.use_tool_servers(&[]).expect("nothing to write");

        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(
            !args.iter().any(|arg| arg == "--mcp-config"),
            "there is nothing to point at: {args:?}"
        );
        assert!(
            !args.iter().any(|arg| arg == "--settings"),
            "there are no hooks to carry either: {args:?}"
        );
        assert!(
            args.iter().any(|arg| arg == "--strict-mcp-config"),
            "{args:?}"
        );
        assert!(args.windows(2).any(|w| w == ["--tools", ""]), "{args:?}");
    }

    /// A tools file that gates its tools, with a script the loader can find.
    fn hooked_tools(dir: &Path) -> String {
        let guard = dir.join("guard.sh");
        crate::infra::test_scripts::write(
            &guard,
            "#!/bin/sh\ncat > /dev/null\nprintf '{\"allow\": true}'\n",
        );
        format!(
            "\
stub:
  command: npx
  args: []
  hooks:
    tool_denylist: [\"write*\"]
    before_tool: {guard}
",
            guard = guard.display()
        )
    }

    /// The run's hooks reach the CLI as its own hook settings, and the file they travel in
    /// lives for the completion like the config does.
    ///
    /// What this pins is the handover: the flag, the value, and the body inside it. What
    /// the CLI then does with a `PreToolUse` hook is the CLI's to do, and the contract the
    /// handler answers in is covered in `infra::claude_hooks` and by
    /// `tests/claude_hooks_test.rs` running this binary.
    #[tokio::test]
    async fn the_run_hooks_reach_the_cli_as_settings() {
        let dir = tempfile::tempdir().unwrap();
        // The stub copies the file it was pointed at, so the body is read back rather
        // than the path assumed to hold anything.
        let copier = format!(
            r#"prev=
for arg in "$@"; do
  [ "$prev" = "--settings" ] && cp "$arg" '{dir}/settings'
  prev="$arg"
done
"#,
            dir = dir.path().display(),
        );
        let client = stub(dir.path(), &format!("{copier}{}", says(&[RESULT])));
        client
            .use_tool_servers(&servers(dir.path(), &hooked_tools(dir.path())))
            .expect("the servers are representable");

        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        let given: Value = serde_json::from_str(&recorded(dir.path(), "settings"))
            .expect("the CLI was given a JSON settings body");
        let matcher = given
            .pointer("/hooks/PreToolUse/0/matcher")
            .and_then(Value::as_str)
            .unwrap_or_default();
        assert_eq!(matcher, "mcp__stub__.*", "{given}");
        let command = given
            .pointer("/hooks/PreToolUse/0/hooks/0/command")
            .and_then(Value::as_str)
            .unwrap_or_default();
        assert!(
            command.contains("claude-hook --phase before --server 'stub'"),
            "{command}"
        );
        assert!(command.contains("--deny 'write*'"), "{command}");

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        let at = args
            .iter()
            .position(|arg| arg == "--settings")
            .unwrap_or_else(|| panic!("no --settings in {args:?}"));
        let path = PathBuf::from(&args[at + 1]);
        assert!(
            !path.exists(),
            "the completion takes its hooks with it: {}",
            path.display()
        );
        // The built-ins are still off: a hook is not a permission for the CLI's own tools.
        assert!(args.windows(2).any(|w| w == ["--tools", ""]), "{args:?}");
    }

    /// A warm turn: the model called a tool through the MCP server and answered from
    /// what came back.
    ///
    /// What atoma sees is the CLI's `result`; the `assistant`/`user` pair before it is
    /// the tool call and its result travelling inside the CLI's own loop, which is where
    /// the definitions and the result met. Two things could go wrong here and only one
    /// of them is visible in the answer — a tool event read as text would reach the
    /// delta handler and be counted as this turn's words by the repetition breaker — so
    /// both are asserted.
    #[tokio::test]
    async fn a_tool_call_and_its_result_are_part_of_the_turn_that_answers() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                r#"{"type":"system","subtype":"init","session_id":"s"}"#,
                r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"toolu_1","name":"mcp__stub__echo","input":{"text":"hi"}}]}}"#,
                r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"toolu_1","content":[{"type":"text","text":"echo: hi"}]}]}}"#,
                r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"the tool said echo: hi"}}}"#,
                r#"{"type":"result","subtype":"success","is_error":false,"result":"the tool said echo: hi","usage":{"input_tokens":10,"output_tokens":4}}"#,
            ]),
        );
        client
            .use_tool_servers(&servers(dir.path(), TOOLS_FILE))
            .expect("the servers are representable");

        let tools = vec![serde_json::json!({
            "type": "function",
            "function": {"name": "stub__echo"}
        })];
        let mut seen = String::new();
        let mut on_delta = |delta: &str| -> Result<()> {
            seen.push_str(delta);
            Ok(())
        };
        let response = client
            .chat_completion_streaming(
                "m",
                &[Message::user("echo hi")],
                Some(&tools),
                &HashMap::new(),
                &mut on_delta,
            )
            .await
            .expect("the stub answered");

        assert_eq!(seen, "the tool said echo: hi");
        assert_eq!(
            response.choices[0].message.content,
            Some(Value::from("the tool said echo: hi"))
        );
    }

    /// The config is what the tools file declares, in Claude Code's shape: a server
    /// atoma starts is a command with its arguments and environment, and a server
    /// somebody else runs is a url with its headers.
    #[test]
    fn the_config_mirrors_the_tools_file() {
        let dir = tempfile::tempdir().unwrap();
        let config = mcp_config(&servers(dir.path(), TOOLS_FILE)).expect("both are representable");

        let stub = &config["mcpServers"]["stub"];
        assert_eq!(stub["command"], Value::from("npx"), "{config}");
        assert_eq!(
            stub["args"],
            serde_json::json!(["-y", "@modelcontextprotocol/server-stub", "."]),
            "the arguments are passed through in order: {config}"
        );
        assert_eq!(
            stub["env"]["GH_TOKEN"],
            Value::from("gh-secret"),
            "the credential the entry routes is the value it was routed: {config}"
        );

        let warehouse = &config["mcpServers"]["warehouse"];
        assert_eq!(warehouse["type"], Value::from("http"), "{config}");
        assert_eq!(
            warehouse["url"],
            Value::from("https://mcp.internal.example.com/mcp"),
            "{config}"
        );
        assert_eq!(
            warehouse["headers"]["Authorization"],
            Value::from("Bearer wh-secret"),
            "{config}"
        );

        // atoma's `request_timeout_secs` in the milliseconds the CLI reads, and absent
        // where the tools file set none rather than written as the CLI's own default.
        assert_eq!(stub["timeout"], Value::from(3_600_000), "{config}");
        assert!(
            warehouse.get("timeout").is_none(),
            "nothing was set, so nothing is invented: {config}"
        );
    }

    /// Adding or removing a server in the tools file is what the config says, with no
    /// list of its own to keep in step.
    #[test]
    fn the_config_follows_what_the_tools_file_declares() {
        let dir = tempfile::tempdir().unwrap();
        let only_stub = r#"
stub:
  command: npx
  args: ["-y", "@modelcontextprotocol/server-stub"]
"#;
        let one = mcp_config(&servers(dir.path(), only_stub)).unwrap();
        assert_eq!(
            one.pointer("/mcpServers")
                .and_then(Value::as_object)
                .map(|entries| entries.keys().cloned().collect::<Vec<_>>()),
            Some(vec!["stub".to_string()]),
            "{one}"
        );

        let added = r#"
stub:
  command: npx
  args: ["-y", "@modelcontextprotocol/server-stub"]

echo:
  command: ./echo
  args: []
"#;
        let two = mcp_config(&servers(dir.path(), added)).unwrap();
        let names: Vec<&String> = two["mcpServers"]
            .as_object()
            .expect("an object")
            .keys()
            .collect();
        assert_eq!(names, vec!["echo", "stub"], "{two}");
    }

    /// The correspondence the CLI's `mcp__` prefix creates: atoma labels a tool
    /// `server__tool`, the config keys the entry by `server`, and Claude Code offers it
    /// as `mcp__server__tool`.
    #[test]
    fn a_tool_claude_code_offers_is_named_by_the_server_the_config_wrote() {
        let dir = tempfile::tempdir().unwrap();
        let servers = servers(dir.path(), TOOLS_FILE);

        assert_eq!(
            claude_tool_name("stub__echo", &servers),
            Some("mcp__stub__echo".to_string())
        );
        // atoma's own, which no server answers.
        assert_eq!(claude_tool_name("load_skill", &servers), None);
        assert_eq!(claude_tool_name("atoma_builtin__read", &servers), None);
        // A name whose server is not in the run: nothing would be listening for it.
        assert_eq!(claude_tool_name("elsewhere__echo", &servers), None);
    }

    /// A server atoma starts and then speaks HTTP to has no Claude Code equivalent, and
    /// the run says so instead of silently writing one of the two halves.
    #[test]
    fn a_server_started_and_spoken_to_over_http_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let both = r#"
both:
  command: ./server
  args: []
  url: http://127.0.0.1:9411/mcp
"#;
        let error = mcp_config(&servers(dir.path(), both))
            .expect_err("the CLI cannot start a command and speak HTTP to it");
        let error = error.to_string();
        assert!(error.contains("both"), "{error}");
        assert!(error.contains("stdio"), "{error}");
    }

    /// The file the CLI reads the servers from exists for the completion and not after
    /// it.
    ///
    /// A soft stop ends a run with `std::process::exit`, which runs no destructors, so a
    /// file kept for the run is a file that outlives it -- holding what the tools file
    /// routes to each server, which is a credential as often as not. This is the
    /// lifetime that does hold: `ask` ends before the run decides anything.
    #[tokio::test]
    async fn the_config_file_lives_for_the_completion_and_not_after_it() {
        let dir = tempfile::tempdir().unwrap();
        // The stub copies whatever file it was pointed at, so the test can see what the
        // CLI was given rather than only that some path was passed.
        let copier = format!(
            r#"prev=
for arg in "$@"; do
  [ "$prev" = "--mcp-config" ] && cp "$arg" '{dir}/config'
  prev="$arg"
done
"#,
            dir = dir.path().display(),
        );
        let client = stub(dir.path(), &format!("{copier}{}", says(&[RESULT])));
        client
            .use_tool_servers(&servers(dir.path(), TOOLS_FILE))
            .expect("the servers are representable");

        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        // A completion given no config would satisfy the assertion below for the wrong
        // reason, so the config the child saw is checked first.
        let given: Value = serde_json::from_str(&recorded(dir.path(), "config"))
            .expect("the CLI was given a JSON config");
        assert_eq!(
            given.pointer("/mcpServers/stub/command"),
            Some(&Value::from("npx")),
            "{given}"
        );

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        let at = args
            .iter()
            .position(|arg| arg == "--mcp-config")
            .expect("--mcp-config was passed");
        let path = PathBuf::from(&args[at + 1]);
        assert!(
            !path.exists(),
            "the completion takes its config with it: {}",
            path.display()
        );
    }

    /// The file is readable only by this user. What it carries is a tools file's `env`,
    /// which is where a credential goes, and a mode of 0644 would put it in reach of
    /// every account on the machine for as long as the run lasts.
    #[test]
    fn the_config_file_is_private() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mcp.json");
        write_private(&path, "{\"mcpServers\":{}}").expect("the temp directory is writable");

        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "{mode:o}");
        assert!(
            write_private(&path, "{}").is_err(),
            "`create_new` refuses a path somebody else may have planted"
        );
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "{\"mcpServers\":{}}"
        );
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

    /// A completion's transcript is kept inside the run's session directory, and the
    /// answer points at it — the entry a later `--in-session` run resumes from.
    #[tokio::test]
    async fn a_completion_keeps_its_transcript_and_points_at_it() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let result = result_for(SESSION);
        // The transcript is written by the shell, then the answer is printed: `says`
        // is a heredoc, so what runs before it has to be outside it.
        let client = stub(
            dir.path(),
            &format!(
                "{}\n{}",
                files_a_transcript(dir.path(), SESSION),
                says(&[&result])
            ),
        );
        client
            .use_session_dir(&session_dir)
            .expect("the session directory is writable");

        let response = client
            .chat_completion(
                "m",
                &[
                    Message::system("the system prompt"),
                    Message::user("the first question"),
                ],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");

        // The CLI wrote into the session directory, not into `~/.claude`.
        assert_eq!(
            recorded(dir.path(), CONFIG_DIR),
            session_dir
                .join(SESSION_DIR_NAME)
                .join("config")
                .to_string_lossy(),
            "the CLI is told where its config directory is"
        );

        let (transcript, session_id) = pointed_at(&response);
        assert_eq!(session_id, SESSION);
        assert_eq!(
            transcript,
            PathBuf::from(SESSION_DIR_NAME)
                .join("transcripts")
                .join(format!("{SESSION}.jsonl")),
            "the pointer is relative to the session directory, so the session carries it"
        );
        let kept = std::fs::read_to_string(session_dir.join(&transcript))
            .expect("the pointer names a file in the session directory");
        assert!(
            kept.contains("the first question"),
            "the CLI's own bytes, kept as they were: {kept:?}"
        );
    }

    /// The CLI is told where to write its own state, which is what puts the transcript
    /// where somebody keeping the session already looks.
    #[tokio::test]
    async fn a_run_without_a_session_directory_keeps_no_transcript() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&result_for(SESSION)]));

        let response = client
            .chat_completion("m", &[Message::user("hello")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        assert!(
            response.choices[0].message.provider_items.is_none(),
            "a run with no session file has nowhere to keep a transcript"
        );
    }

    /// A restored session resumes the transcript the last message points at, by absolute
    /// path, and sends only what the CLI does not already have.
    #[tokio::test]
    async fn a_restored_session_resumes_the_transcript_by_path() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        // What an earlier run of this provider left behind, where its pointer says.
        let earlier = session_dir
            .join(SESSION_DIR_NAME)
            .join("transcripts")
            .join("8a1b2c3d.jsonl");
        std::fs::create_dir_all(earlier.parent().unwrap()).unwrap();
        std::fs::write(
            &earlier,
            "{\"type\":\"user\",\"text\":\"the first question\"}\n",
        )
        .unwrap();

        let result = result_for(SESSION);
        // The transcript is written by the shell, then the answer is printed: `says`
        // is a heredoc, so what runs before it has to be outside it.
        let client = stub(
            dir.path(),
            &format!(
                "{}\n{}",
                files_a_transcript(dir.path(), SESSION),
                says(&[&result])
            ),
        );
        client.use_session_dir(&session_dir).unwrap();

        let messages = vec![
            Message::system("the system prompt"),
            Message::user("the first question"),
            pointing_at(&session_dir, &earlier, "8a1b2c3d"),
            Message::user("the next question"),
        ];
        let _ = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(
            args.windows(2)
                .any(|w| w == ["--resume", earlier.to_string_lossy().as_ref()]),
            "the transcript is resumed by path: {args:?}"
        );

        let stdin = recorded(dir.path(), STDIN);
        assert!(stdin.contains("the next question"), "{stdin:?}");
        assert!(
            !stdin.contains("the first question"),
            "the CLI already has the history before the pointer: {stdin:?}"
        );
    }

    /// A pointer whose transcript has gone is an error naming the path, not a silent
    /// fresh start: nobody starts a session by losing one.
    #[tokio::test]
    async fn a_pointer_to_a_transcript_that_is_gone_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let gone = session_dir
            .join(SESSION_DIR_NAME)
            .join("transcripts")
            .join("weeks-ago.jsonl");
        let client = stub(dir.path(), &says(&[&result_for(SESSION)]));
        client.use_session_dir(&session_dir).unwrap();

        let error = client
            .chat_completion(
                "m",
                &[
                    Message::user("the first question"),
                    pointing_at(&session_dir, &gone, "8a1b2c3d"),
                    Message::user("the next question"),
                ],
                None,
                &HashMap::new(),
            )
            .await
            .expect_err("a transcript that is not there cannot be resumed")
            .to_string();

        assert!(error.contains(&*gone.to_string_lossy()), "{error}");
        assert!(error.contains("--in-session"), "{error}");
        assert!(
            recorded(dir.path(), ARGS).is_empty(),
            "no process is started for a session that cannot be resumed"
        );
    }

    /// A pointer in a run with no session directory says so rather than starting fresh:
    /// the pointer cannot be resolved, and a caller that asked to continue a session
    /// would otherwise be given a new one without being told.
    #[tokio::test]
    async fn a_pointer_with_no_session_directory_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&result_for(SESSION)]));
        let elsewhere = dir.path().join("elsewhere");

        let error = client
            .chat_completion(
                "m",
                &[
                    Message::user("the first question"),
                    pointing_at(&elsewhere, &elsewhere.join("x.jsonl"), "8a1b2c3d"),
                    Message::user("the next question"),
                ],
                None,
                &HashMap::new(),
            )
            .await
            .expect_err("a pointer needs a directory to resolve against")
            .to_string();

        assert!(error.contains("--in-session"), "{error}");
    }

    /// Another dialect's items are not a transcript this provider can continue: the
    /// chat-completions and Responses items a session may carry are left alone and this
    /// one starts a fresh CLI session.
    #[tokio::test]
    async fn another_providers_items_do_not_resume_this_one() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&result_for(SESSION)]));
        client.use_session_dir(dir.path()).unwrap();

        let mut foreign = Message::assistant(Some("an answer from elsewhere"), None);
        foreign.provider_items = Some(vec![
            serde_json::json!({"type": "reasoning", "id": "rs_1"}),
            serde_json::json!({"provider": "openai-responses", "id": "rs_2"}),
        ]);
        let messages = vec![Message::user("the first question"), foreign];

        let _ = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(
            !args.contains(&"--resume".to_string()),
            "nothing this provider wrote is there to resume: {args:?}"
        );
        let stdin = recorded(dir.path(), STDIN);
        assert!(
            stdin.contains("the first question"),
            "a fresh session is given the conversation atoma holds: {stdin:?}"
        );
    }

    /// A session id the CLI reports is joined into a path, so a value that is not a file
    /// name is refused rather than followed.
    #[test]
    fn a_session_id_that_is_not_a_file_name_is_not_kept() {
        assert_eq!(file_name_of(SESSION), Some(SESSION));
        assert_eq!(file_name_of(""), None);
        assert_eq!(file_name_of("../../etc/passwd"), None);
        assert_eq!(file_name_of("a/b"), None);
    }
}
