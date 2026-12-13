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
//! the MCP call result", <https://developers.openai.com/codex/hooks>), so MCP's `_meta`
//! arrives as the sibling of `content` that MCP defines it as. The handler ([`Shim`]) reads
//! `_meta.session_ends`, writes a marker file, and says nothing. Saying nothing is the
//! point: `PostToolUse` can answer `continue: false` or `decision: "block"` and end the
//! CLI's turn, and the ending is not the CLI's to make -- the run ends in atoma, which
//! reads the marker once the child exits (`infra::llm::codex`) and returns the completion
//! as `SessionEnded` with the trailing message dropped.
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
use std::path::{Path, PathBuf};
use tokio::io::AsyncReadExt;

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

/// The `[hooks]` section for the CLI's `config.toml`, as TOML.
///
/// A section of its own rather than part of the servers' body because the two are decided
/// at different times: the servers are the run's, rendered once, and this names the marker
/// of one completion, which is known only in the home that completion gave the CLI.
pub fn table(marker: &Path) -> Result<String> {
    let shim = std::env::current_exe().context(
        "the codex provider writes a hook whose handler has to name this executable, and its \
         own path could not be read",
    )?;
    Ok(table_with(&shim, marker))
}

/// The same, with `shim` as the program the handler runs.
///
/// Split from [`table`] so the generated command line is a value a test can pin rather than
/// whatever path the test binary happens to have.
fn table_with(shim: &Path, marker: &Path) -> String {
    let mut handler = toml::map::Map::new();
    handler.insert("type".to_string(), toml::Value::String("command".into()));
    handler.insert(
        "command".to_string(),
        toml::Value::String(command(shim, marker)),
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

/// The handler command: this binary, the subcommand, and the marker to write.
///
/// The CLI runs a command hook through a shell — its own examples use `$(git rev-parse …)`
/// — so both paths are one shell word each.
fn command(shim: &Path, marker: &Path) -> String {
    format!(
        "{} {SHIM_COMMAND} --marker {}",
        quote(&shim.to_string_lossy()),
        quote(&marker.to_string_lossy())
    )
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
}

impl Shim {
    /// Answer one event from stdin, and return the exit status.
    ///
    /// Always 0, whatever happened. A `PostToolUse` hook that fails is one the CLI marks
    /// failed and reports on, and nothing here is worth putting that in a run's turn: a
    /// marker that could not be written costs the detection, and it says so on stderr
    /// rather than by failing.
    pub async fn run(&self) -> i32 {
        let mut raw = Vec::new();
        match tokio::io::stdin().read_to_end(&mut raw).await {
            Ok(_) => {
                let event = serde_json::from_slice(&raw).unwrap_or(Value::Null);
                if ends_session(&event) {
                    self.mark();
                }
            }
            Err(error) => {
                tracing::warn!(%error, "codex: could not read a hook event from stdin");
            }
        }
        0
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
/// `_meta.session_ends` is the key atoma reads off a result it made itself (`infra::mcp`,
/// where a tool server's answer is parsed), and what a `PostToolUse` handler is given as
/// `tool_response` is that same MCP call result. Anything else — no `_meta`, a `false`,
/// another key — is a call that said nothing about ending.
fn ends_session(event: &Value) -> bool {
    event
        .get("tool_response")
        .and_then(|response| response.get("_meta"))
        .and_then(|meta| meta.get("session_ends"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The handler is pinned down to the command line it writes: the flag table the CLI's
    /// documentation gives, the marker this completion reads back, and the executable the
    /// CLI is to run.
    #[test]
    fn the_hook_section_names_the_handler_and_the_marker() {
        let rendered = table_with(
            Path::new("/usr/local/bin/atoma"),
            Path::new("/tmp/run/codex/home/session-ended"),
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

    /// A path with a quote in it is still one shell word: the CLI runs the command through
    /// a shell, and a quote that ended the word early would hand the marker path a program
    /// of its own to run.
    #[test]
    fn a_path_holding_a_quote_is_still_one_word() {
        assert_eq!(quote("/tmp/it's here"), r"'/tmp/it'\''s here'");
    }

    /// The key is MCP's, in the place MCP defines it: `_meta` beside the result's `content`.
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
