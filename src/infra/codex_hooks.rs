//! The one codex hook this provider writes: a tool that ended the session.
//!
//! atoma's own loop stops the moment a tool answers `_meta.session_ends: true`. On this
//! provider the loop is the CLI's, so a tool result goes to the CLI and never through
//! `McpRegistry::call_tool_with_hooks`, and the model then writes a closing message the
//! run has no use for -- the defect #164 is about. What the CLI offers is its own hook
//! events, and [`table`] writes one `PostToolUse` handler into the `config.toml` this
//! provider already generates for a run's servers.
//!
//! # What the handler does, and what it deliberately does not
//!
//! The CLI hands `PostToolUse` the tool's own result in `tool_response` ("MCP tools send
//! the MCP call result", <https://developers.openai.com/codex/hooks>), so an ending can be
//! declared in any of the slots a result may carry it in. The handler ([`Shim`]) reads the
//! result with the same search the claude-code handler runs — [`session_end_in`], shared
//! so both CLIs detect the same declarations — writes a marker file, and says nothing
//! about the ending. Saying nothing is the point: `PostToolUse` can answer `continue:
//! false` or `decision: "block"` and end the CLI's turn, and the ending is not the CLI's
//! to make -- the run ends in atoma, which reads the marker once the child exits
//! (`infra::llm::codex`) and returns the completion as `SessionEnded` with the trailing
//! message dropped.
//!
//! What it answers, when there is an answer, is the run's `after_tool` notices. The
//! scripts are carried on the handler's command line (`--after`), run in the payload
//! atoma's own after hooks receive, and their notices go out as
//! `hookSpecificOutput.additionalContext`, which the CLI adds to the model's context
//! beside the result it describes — the same route the claude-code handler answers in.
//!
//! The matcher is the MCP tool prefix, not a list of the tools that declare `session_ends`,
//! because every one of those declares it conditionally: `create_pr` only when it started a
//! validation, `launch_sub_agent` only when everything it was asked to start did,
//! `request_close_issue` only when the aggregation was not stuck. A name matched would end
//! a run on a `create_pr` that failed to dispatch -- the opposite of what the tool said.
//!
//! # The marker
//!
//! [`MARKER_FILE`] in the `CODEX_HOME` one completion gave the CLI: a directory this
//! provider knows the CLI writes, because the threads a resumed session carries are the
//! files it filed there. It is removed before each completion starts, so a marker is
//! always that completion's own answer and never the last one's.
//!
//! Whether the CLI runs a hook inside `--sandbox read-only`, and so whether this write is
//! permitted at all, is not something this repository can answer -- it is a property of a
//! CLI that is not in CI. A hook that cannot write is a detection that does not happen,
//! which is this provider's behaviour before this module existed: the run answers the
//! trailing message as an ordinary turn, exactly as it does today. It is not a false
//! ending, and nothing is substituted for the answer.

use anyhow::{Context, Result};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::infra::claude_hooks::session_end_in;
use crate::infra::hooks::run_after_hook;
use std::path::{Path, PathBuf};

/// The subcommand a generated handler runs.
pub const SHIM_COMMAND: &str = "codex-hook";

/// The marker file, inside the `CODEX_HOME` one completion gave the CLI.
///
/// The only channel between a hook the CLI runs and the atoma process that started it: the
/// hook writes it, and `infra::llm::codex` reads it after the child exits.
pub const MARKER_FILE: &str = "session-ended";

/// The event whose result is read.
const POST_TOOL_USE: &str = "PostToolUse";

/// The matcher covering every tool an MCP server of this run answers.
///
/// Anchored because a matcher is a regular expression: `mcp__.*` unanchored also matches a
/// tool whose name merely contains the prefix.
const MCP_TOOL_MATCHER: &str = "^mcp__.*$";

/// The `[hooks]` section for the CLI's `config.toml`, as TOML, with `after` naming the
/// run's `after_tool` scripts as `SERVER=SCRIPT` pairs the handler runs for that server's
/// calls.
///
/// A section of its own rather than part of the servers' body because the two are decided
/// at different times: the servers are the run's, rendered once, and this names the marker
/// of one completion, which is known only in the home that completion gave the CLI.
pub fn table_with_after(marker: &Path, after: &[String]) -> Result<String> {
    let shim = std::env::current_exe().context(
        "the codex provider writes a hook whose handler has to name this executable, and its \
         own path could not be read",
    )?;
    Ok(table_with(&shim, marker, after))
}

/// The same, with `shim` as the program the handler runs and `after` as the `after_tool`
/// scripts it runs for each call.
///
/// Split from [`table`] so the generated command line is a value a test can pin rather than
/// whatever path the test binary happens to have.
fn table_with(shim: &Path, marker: &Path, after: &[String]) -> String {
    let mut handler = toml::map::Map::new();
    handler.insert("type".to_string(), toml::Value::String("command".into()));
    handler.insert(
        "command".to_string(),
        toml::Value::String(command(shim, marker, after)),
    );

    let mut group = toml::map::Map::new();
    group.insert(
        "matcher".to_string(),
        toml::Value::String(MCP_TOOL_MATCHER.into()),
    );
    group.insert(
        "hooks".to_string(),
        toml::Value::Array(vec![handler.into()]),
    );

    let mut hooks = toml::map::Map::new();
    hooks.insert(
        POST_TOOL_USE.to_string(),
        toml::Value::Array(vec![group.into()]),
    );

    let mut root = toml::map::Map::new();
    root.insert("hooks".to_string(), toml::Value::Table(hooks));
    toml::to_string(&toml::Value::Table(root)).expect("every value here is a string")
}

/// The handler command: this binary, the subcommand, the marker to write, and the
/// `after_tool` scripts to run for each call.
///
/// The CLI runs a command hook through a shell — its own examples use `$(git rev-parse …)`
/// — so every path is one shell word. The scripts are named on the command line rather
/// than read back from the tools file, for the reason the claude-code handler gives: a
/// hook process cannot disagree with the run that generated it.
fn command(shim: &Path, marker: &Path, after: &[String]) -> String {
    let mut argv = format!(
        "{} {SHIM_COMMAND} --marker {}",
        quote(&shim.to_string_lossy()),
        quote(&marker.to_string_lossy())
    );
    for script in after {
        argv.push_str(" --after ");
        argv.push_str(&quote(script));
    }
    argv
}

/// A value as one shell word.
///
/// Single quotes with the closing quote closed, escaped and reopened: the one spelling that
/// holds for every byte a path can contain.
fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}

/// One generated handler's argv.
pub struct Shim {
    /// Where to leave the marker when a tool ended the session.
    pub marker: PathBuf,
    /// The run's `after_tool` scripts, as `SERVER=SCRIPT` pairs, in the order the tools
    /// file declared them.
    ///
    /// Carried on the generated command line rather than read from the tools file, so a
    /// hook process cannot disagree with the run that generated it. The server is named
    /// with the script because the handler's matcher covers every server at once — the
    /// tools that declare `session_ends` declare it conditionally, so one handler is what
    /// the config gets — and a script is its declaring server's business: atoma's own loop
    /// and the claude-code handler both run a server's after hooks only for that server's
    /// tools, and running one server's report script over another server's results would
    /// put a notice about the wrong call into the model's context. Empty is the common
    /// case: a run whose tools file declares no after hook.
    pub after: Vec<String>,
}

/// One `SERVER=SCRIPT` argument, split at the first `=`. A script path holding an `=` is
/// written with the server first, so the split is unambiguous — the same shape
/// `child_environment`-style `NAME=VALUE` arguments have everywhere else.
fn split_after(arg: &str) -> Option<(&str, &str)> {
    arg.split_once('=')
}

impl Shim {
    /// Answer one event from stdin, and return the exit status.
    ///
    /// Always 0, whatever happened. A `PostToolUse` hook that fails is one the CLI marks
    /// failed and reports on, and nothing here is worth putting that in a run's turn: a
    /// marker that could not be written costs the detection, and it says so on stderr
    /// rather than by failing.
    ///
    /// The answer, when there is one, is the JSON on stdout: any notice the after scripts
    /// produced goes out as `hookSpecificOutput.additionalContext`, which the CLI adds to
    /// the model's context beside the result it describes — the same route the claude-code
    /// handler answers in, and the same payload the scripts receive.
    pub async fn run(&self) -> i32 {
        let mut raw = Vec::new();
        let mut notice = None;
        match tokio::io::stdin().read_to_end(&mut raw).await {
            Ok(_) => {
                let event = serde_json::from_slice(&raw).unwrap_or(Value::Null);
                if ends_session(&event) {
                    self.mark();
                }
                notice = self.after_notices(&event).await;
            }
            Err(error) => {
                tracing::warn!(%error, "codex: could not read a hook event from stdin");
            }
        }
        if let Some(context) = notice {
            let mut stdout = tokio::io::stdout();
            let mut line = context.to_string();
            line.push('\n');
            if let Err(error) = stdout.write_all(line.as_bytes()).await {
                tracing::warn!(%error, "codex: could not answer a hook event");
            }
            // Flushed before the process ends for the reason the claude-code shim gives:
            // the process ends with `std::process::exit`, which runs no destructor, and a
            // buffered answer is an answer the CLI never reads.
            if let Err(error) = stdout.flush().await {
                tracing::warn!(%error, "codex: could not flush a hook answer");
            }
        }
        0
    }

    /// The notices the after scripts produced for one call, as the answer to write.
    ///
    /// Fail-open, like every after hook atoma runs: the call has already happened, and a
    /// script that crashes or times out costs its notice — `run_after_hook` turns that
    /// into "nothing to say" — rather than the call or the run.
    ///
    /// Only the scripts of the server the event's tool came from run — see [`Shim::after`]
    /// for why the server names each script. The payload is the one atoma's own after
    /// hooks receive, with `agent` empty: the CLI's event does not say who called. The
    /// tool is named as atoma labels one — `<server>__<tool>`, which is the CLI's
    /// `mcp__<server>__<tool>` without the prefix — and the result travels as the string
    /// atoma's own payload contract carries it in: an object `tool_response` is
    /// serialized once, which is also how a payload that serializes the result a second
    /// time would otherwise hide a declaration inside it.
    async fn after_notices(&self, event: &Value) -> Option<Value> {
        if self.after.is_empty() {
            return None;
        }
        let tool_name = event.get("tool_name").and_then(Value::as_str)?;
        let (server, tool) = tool_name.strip_prefix("mcp__")?.split_once("__")?;
        let mut payload = serde_json::json!({
            "agent": "",
            "tool": format!("{server}__{tool}"),
            "arguments": event.get("tool_input").cloned().unwrap_or(Value::Null),
        });
        match event.get("tool_response") {
            Some(Value::String(text)) => {
                payload["result"] = Value::from(text.clone());
            }
            Some(other) => payload["result"] = Value::from(other.to_string()),
            None => {}
        }

        let mut notices = Vec::new();
        for script in self.after.iter().filter_map(|arg| split_after(arg)) {
            if script.0 != server {
                continue;
            }
            if let Some(n) = run_after_hook(script.1, payload.clone()).await {
                notices.push(n);
            }
        }
        if notices.is_empty() {
            return None;
        }
        Some(serde_json::json!({
            "hookSpecificOutput": {
                "hookEventName": POST_TOOL_USE,
                "additionalContext": notices.join("\n\n"),
            },
        }))
    }

    /// Leave the marker the provider looks for, or say why it could not.
    fn mark(&self) {
        match std::fs::write(&self.marker, b"") {
            Ok(()) => tracing::info!(
                marker = %self.marker.display(),
                "codex: a tool ended the session; the run ends when the CLI exits"
            ),
            Err(error) => tracing::warn!(
                marker = %self.marker.display(),
                %error,
                "codex: a tool ended the session and the marker could not be written, so the \
                 run does not end here and the trailing message is answered as an ordinary turn"
            ),
        }
    }
}

/// Whether this event says a tool ended the session.
///
/// What a `PostToolUse` handler is given as `tool_response` is the tool's MCP call
/// result, and an ending can be declared in more than one place in one — see
/// [`crate::infra::claude_hooks::session_end_in`], which is the search this shares.
/// `_meta.session_ends` is atoma's declaration; `structuredContent.session_ends` is the
/// MCP specification's own slot, and a result may also carry the declaration serialized
/// inside a string. The search is [`crate::infra::claude_hooks::session_end_in`], which
/// this provider shares so both CLIs detect the same declarations in the same shapes.
fn ends_session(event: &Value) -> bool {
    event
        .get("tool_response")
        .is_some_and(|response| session_end_in(response).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// The handler is pinned down to the command line it writes: the flag table the CLI's
    /// documentation gives, the marker this completion reads back, and the executable the
    /// CLI is to run.
    #[test]
    fn the_hook_section_names_the_handler_and_the_marker() {
        let rendered = table_with(
            Path::new("/usr/local/bin/atoma"),
            Path::new("/tmp/run/codex/home/session-ended"),
            &[],
        );

        let parsed: toml::Value = toml::from_str(&rendered).expect("the section is valid TOML");
        let groups = parsed["hooks"][POST_TOOL_USE]
            .as_array()
            .expect("one matcher group");
        assert_eq!(groups.len(), 1, "{rendered}");
        assert_eq!(groups[0]["matcher"].as_str(), Some(MCP_TOOL_MATCHER));

        let handler = &groups[0]["hooks"][0];
        assert_eq!(handler["type"].as_str(), Some("command"));
        assert_eq!(
            handler["command"].as_str(),
            Some("'/usr/local/bin/atoma' codex-hook --marker '/tmp/run/codex/home/session-ended'"),
        );
    }

    /// The after scripts a run declared are named on the generated command line, one shell
    /// word each: the handler runs them because the run said to, not because a file it
    /// read back said so.
    #[test]
    fn the_command_line_carries_the_after_scripts() {
        let rendered = table_with(
            Path::new("/usr/local/bin/atoma"),
            Path::new("/tmp/run/codex/home/session-ended"),
            &[
                "files=/opt/hooks/report.sh".to_string(),
                "db=/tmp/it's here.sh".to_string(),
            ],
        );
        let command = {
            let parsed: toml::Value = toml::from_str(&rendered).expect("the section is valid TOML");
            parsed["hooks"][POST_TOOL_USE][0]["hooks"][0]["command"]
                .as_str()
                .expect("the command is a string")
                .to_string()
        };
        assert_eq!(
            command,
            "'/usr/local/bin/atoma' codex-hook --marker '/tmp/run/codex/home/session-ended' \
             --after 'files=/opt/hooks/report.sh' --after 'db=/tmp/it'\\''s here.sh'"
        );
    }

    /// A run's after_tool scripts reach the model: a notice-producing script is answered
    /// with `additionalContext`, which the CLI adds beside the result it describes. This is
    /// the route the claude-code handler answers in, and the parity #184 asks for. The
    /// result arrives as the MCP call result object the CLI documents, and the payload
    /// carries it as the string atoma's own after-hook contract does.
    #[tokio::test]
    async fn an_after_notice_is_answered_as_additional_context() {
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("notice.sh");
        std::fs::write(
            &script,
            r#"#!/bin/sh
cat > /dev/null; printf '{"notice": "the file changed underneath"}'
"#,
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

        let shim = Shim {
            marker: dir.path().join("marker"),
            after: vec![format!("files={}", script.to_string_lossy())],
        };
        let answer = shim
            .after_notices(&serde_json::json!({
                "tool_name": "mcp__files__read",
                "tool_input": {"path": "a.txt"},
                "tool_response": {"content": [{"type": "text", "text": "hello"}]},
            }))
            .await
            .expect("a notice is something to say");
        assert_eq!(
            answer.pointer("/hookSpecificOutput/hookEventName"),
            Some(&serde_json::json!("PostToolUse"))
        );
        assert_eq!(
            answer.pointer("/hookSpecificOutput/additionalContext"),
            Some(&serde_json::json!("the file changed underneath"))
        );
    }

    /// The payload a script receives is the one atoma's own after hooks receive: the tool
    /// keeps atoma's `<server>__<tool>` label, the result is the string of the MCP call
    /// result — serialized when the event carried it as an object, as it normally does —
    /// and the script is the declaring server's, matched against the event's server.
    #[tokio::test]
    async fn the_payload_names_the_tool_and_carries_the_result() {
        let dir = tempfile::tempdir().unwrap();
        let payload_path = dir.path().join("hook_payload.json");
        let script = dir.path().join("echo.sh");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\ncat > \"{}\"; printf '{{\"notice\":\"n\"}}'\n",
                payload_path.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let _ = std::fs::remove_file(&payload_path);

        let shim = Shim {
            marker: dir.path().join("marker"),
            after: vec![format!("files={}", script.to_string_lossy())],
        };
        let answer = shim
            .after_notices(&serde_json::json!({
                "tool_name": "mcp__files__read",
                "tool_input": {"path": "a.txt"},
                "tool_response": {"content": []},
            }))
            .await
            .expect("a notice is something to say");
        assert!(answer
            .pointer("/hookSpecificOutput/additionalContext")
            .is_some());

        let payload: Value =
            serde_json::from_str(&std::fs::read_to_string(&payload_path).unwrap()).unwrap();
        assert_eq!(payload["agent"], "");
        assert_eq!(payload["tool"], "files__read");
        assert_eq!(payload["arguments"], serde_json::json!({"path": "a.txt"}));
        assert_eq!(payload["result"], r#"{"content":[]}"#);
    }

    /// A server's scripts are that server's business: a script declared on one server does
    /// not run for another server's tool, however much the matcher covers.
    #[tokio::test]
    async fn a_servers_scripts_do_not_run_for_another_servers_tool() {
        let dir = tempfile::tempdir().unwrap();
        let payload_path = dir.path().join("hook_payload.json");
        let script = dir.path().join("echo.sh");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\ncat > \"{}\"; printf '{{\"notice\":\"wrong server\"}}'\n",
                payload_path.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

        let shim = Shim {
            marker: dir.path().join("marker"),
            after: vec![format!("db={}", script.to_string_lossy())],
        };
        let answer = shim
            .after_notices(&serde_json::json!({
                "tool_name": "mcp__files__read",
                "tool_response": {"content": []},
            }))
            .await;
        assert!(answer.is_none(), "files' tool, db's script: nothing runs");
        assert!(
            !payload_path.exists(),
            "the script was never spawned, so nothing was written"
        );
    }

    /// A run whose tools file declares no after hook answers nothing: no scripts, no
    /// payload built, no JSON on stdout.
    #[tokio::test]
    async fn a_run_without_after_scripts_answers_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let shim = Shim {
            marker: dir.path().join("marker"),
            after: Vec::new(),
        };
        let answer = shim
            .after_notices(&serde_json::json!({
                "tool_name": "mcp__files__read",
                "tool_response": {},
            }))
            .await;
        assert!(answer.is_none());
    }

    /// A path with a quote in it is still one shell word: the CLI runs the command through
    /// a shell, and a quote that ended the word early would hand the marker path a program
    /// of its own to run.
    #[test]
    fn a_path_holding_a_quote_is_still_one_word() {
        assert_eq!(quote("/tmp/it's here"), r"'/tmp/it'\''s here'");
    }

    /// The key is MCP's, in the place MCP defines it: `_meta` beside the result's
    /// `content`. The other slots — `structuredContent`, a serialized string — are the
    /// shared search's; a result declaring an ending in one of those also ends the
    /// session, which is the parity #184 asks for.
    #[test]
    fn the_result_metadata_is_what_ends_a_session() {
        assert!(ends_session(&serde_json::json!({
            "hook_event_name": POST_TOOL_USE,
            "tool_name": "mcp__atomaton__create_pr",
            "tool_response": {
                "content": [{"type": "text", "text": "PR #7 created"}],
                "_meta": {"session_ends": true},
            },
        })));
        assert!(ends_session(&serde_json::json!({
            "tool_response": {"structuredContent": {"session_ends": true}},
        })));
        assert!(ends_session(&serde_json::json!({
            "tool_response": r#"{"content":[],"_meta":{"session_ends":true}}"#,
        })));
    }

    /// Everything a call can say without saying this one: no metadata, a false, an `_meta`
    /// on something other than the response, and a value that is not a boolean at all.
    #[test]
    fn a_call_that_said_nothing_about_ending_ends_nothing() {
        for event in [
            serde_json::json!({"tool_response": {"content": []}}),
            serde_json::json!({"tool_response": {"_meta": {"session_ends": false}}}),
            serde_json::json!({"tool_response": {"_meta": {}}, "_meta": {"session_ends": true}}),
            serde_json::json!({"tool_response": {"_meta": {"session_ends": "true"}}}),
            serde_json::json!({"tool_response": "text only"}),
            serde_json::json!({}),
        ] {
            assert!(!ends_session(&event), "{event}");
        }
    }
}
