//! The generated codex hook handler, run the way the codex CLI runs it.
//!
//! The provider writes one `PostToolUse` handler into its `config.toml`, and the CLI
//! invokes it once per tool call with the event on stdin. What this file shows is the half
//! that can be shown without the CLI: the subcommand is wired, it exits 0 whether or not a
//! tool ended the session, stdout carries nothing, and the marker the provider reads after
//! its child exits is written for exactly one shape of result.
//!
//! The other half is a person's, after a merge: the real CLI is not in CI, so nothing here
//! shows its matcher firing, its trust review being bypassed, or whether a hook running
//! inside `--sandbox read-only` may write the marker at all.

use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const ATOMA: &str = env!("CARGO_BIN_EXE_atoma");

/// One `PostToolUse` event for a tool of `server`, as the CLI sends one.
///
/// `tool_response` is what the CLI documents for this event: "MCP tools send the MCP call
/// result", which is where MCP's `_meta` sits beside `content`.
fn event(server: &str, tool: &str, response: Value) -> Value {
    json!({
        "session_id": "abc123",
        "turn_id": "turn_1",
        "cwd": "/work",
        "hook_event_name": "PostToolUse",
        "tool_name": format!("mcp__{server}__{tool}"),
        "tool_use_id": "call_01ABC123",
        "tool_input": {},
        "tool_response": response,
    })
}

/// One event, answered by this binary exactly as a generated handler answers it.
fn answer(marker: &Path, event: &Value) -> (i32, String, String) {
    let mut child = Command::new(ATOMA)
        .arg("codex-hook")
        .arg("--marker")
        .arg(marker)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("this test's own binary starts");
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(event.to_string().as_bytes())
        .expect("the event reaches the hook");
    let output = child.wait_with_output().expect("the hook finishes");
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// What a tool that ended the session returns: the text the model is shown, and MCP's
/// `_meta` beside it saying the run is over.
fn ended(output: &str) -> Value {
    json!({
        "content": [{"type": "text", "text": output}],
        "_meta": {"session_ends": true},
    })
}

/// A tool result that says the session ends leaves the marker, says nothing on stdout, and
/// exits 0 — the provider is what ends the run, not the hook.
#[test]
fn a_tool_that_ended_the_session_leaves_the_marker() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("session-ended");

    let (status, stdout, stderr) = answer(
        &marker,
        &event("atomaton", "create_pr", ended("PR #7 created")),
    );

    assert_eq!(status, 0, "{stderr}");
    assert!(
        stdout.trim().is_empty(),
        "a hook that answers changes what the CLI does next: {stdout:?}"
    );
    assert!(
        marker.exists(),
        "the marker is the only way the provider hears this: {stderr}"
    );
}

/// A result with no `_meta`, and one whose `session_ends` is false, leave no marker.
///
/// The second half is the one that matters for `create_pr`: the same tool, the same call,
/// and a result that says the run continues because the validation it was asked to start
/// could not be started. A hook keyed on the tool's name would end that run.
#[test]
fn a_tool_that_said_nothing_about_ending_leaves_no_marker() {
    let dir = tempfile::tempdir().unwrap();

    for response in [
        json!({"content": [{"type": "text", "text": "PR #7 created"}]}),
        json!({
            "content": [{"type": "text", "text": "CI could NOT be started"}],
            "_meta": {"session_ends": false},
        }),
        json!({
            "content": [{"type": "text", "text": "PR #7 created"}],
            "_meta": {},
        }),
    ] {
        let marker = dir.path().join("session-ended");
        let _ = std::fs::remove_file(&marker);

        let (status, stdout, stderr) = answer(&marker, &event("atomaton", "create_pr", response));

        assert_eq!(status, 0, "{stderr}");
        assert!(stdout.trim().is_empty(), "{stdout:?}");
        assert!(!marker.exists(), "nothing here said the session ends");
    }
}

/// An event that cannot be read is a call nothing is known about, and it ends nothing and
/// fails nothing.
#[test]
fn an_unreadable_event_ends_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("session-ended");

    let mut child = Command::new(ATOMA)
        .arg("codex-hook")
        .arg("--marker")
        .arg(&marker)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("this test's own binary starts");
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(b"not json at all")
        .expect("the bytes reach the hook");
    let output = child.wait_with_output().expect("the hook finishes");

    assert_eq!(output.status.code(), Some(0));
    assert!(!marker.exists());
}
