//! The generated hook handler, run the way Claude Code runs it.
//!
//! `settings.json` names this binary with `claude-hook` and the run's hooks as arguments,
//! and the CLI invokes it once per tool call with the event on stdin. Everything about
//! the contract that a unit test cannot show is here: the subcommand is wired, the exit
//! status is 0 in both directions, stdout carries the JSON and nothing else, and the
//! direction each failure takes is the one atoma's own hooks take.
//!
//! The real CLI is not in CI, so nothing here shows a matcher firing or a
//! `permissionDecision` being honoured. That smoke test is a person's, after merge.

use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const ATOMA: &str = env!("CARGO_BIN_EXE_atoma");

/// An executable script for a hook to spawn.
///
/// Written by a child process, so this one never holds the file open for writing: a
/// process has one descriptor table, and a `fork` on another thread inherits what is open
/// there, after which `exec` of that file fails with `ETXTBSY` until the inheriting child
/// reaches its own exec. These tests spawn and write at the same time.
fn script(dir: &Path, name: &str, body: &str) -> String {
    let path = dir.join(name);
    let mut child = Command::new("/bin/sh")
        .arg("-c")
        .arg("cat > \"$1\" && chmod 755 \"$1\"")
        .arg("sh")
        .arg(&path)
        .stdin(Stdio::piped())
        .spawn()
        .expect("the writer of the script starts");
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(format!("#!/bin/sh\n{body}\n").as_bytes())
        .expect("the script reaches the writer");
    assert!(
        child.wait().expect("the writer finishes").success(),
        "the writer of {} failed",
        path.display()
    );
    path.to_string_lossy().into_owned()
}

/// One hook event, answered by this binary exactly as a generated handler answers it.
///
/// Returns the exit status and stdout. stdout is not parsed here: a caller checks that it
/// *is* the JSON, because a hook that prints anything else alongside it is a hook whose
/// answer the CLI cannot read.
fn answer(args: &[&str], event: &Value) -> (i32, String) {
    let (status, stdout, _stderr) = answer_with_stderr(args, event);
    (status, stdout)
}

/// The same, keeping stderr so a failure can say what the hook itself complained about.
fn answer_with_stderr(args: &[&str], event: &Value) -> (i32, String, String) {
    let mut child = Command::new(ATOMA)
        .arg("claude-hook")
        .args(args)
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

/// A `PreToolUse` event for a tool of `server`, as Claude Code sends one.
fn before_event(server: &str, tool: &str) -> Value {
    json!({
        "session_id": "abc123",
        "prompt_id": "550e8400-e29b-41d4-a716-446655440000",
        "transcript_path": "/tmp/transcript.jsonl",
        "cwd": "/work",
        "permission_mode": "bypassPermissions",
        "hook_event_name": "PreToolUse",
        "tool_name": format!("mcp__{server}__{tool}"),
        "tool_input": {"path": "/etc/hosts"},
        "tool_use_id": "toolu_01ABC123",
    })
}

/// The decision a `PreToolUse` answer carries.
fn decision(stdout: &str) -> (String, String) {
    let answer: Value = serde_json::from_str(stdout)
        .unwrap_or_else(|error| panic!("stdout is the JSON answer alone ({error}): {stdout:?}"));
    let output = &answer["hookSpecificOutput"];
    assert_eq!(output["hookEventName"], "PreToolUse", "{answer}");
    (
        output["permissionDecision"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        output["permissionDecisionReason"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    )
}

/// A denied tool is refused with the pattern that denied it, and the exit status is 0:
/// the refusal is the JSON, because a non-zero exit is the CLI's own vocabulary for
/// "this hook failed", after which the call proceeds.
#[test]
fn a_denied_tool_is_refused_in_the_json_and_not_by_an_exit_code() {
    let (status, stdout, stderr) = answer_with_stderr(
        &["--phase", "before", "--server", "files", "--deny", "write*"],
        &before_event("files", "write_file"),
    );
    assert_eq!(
        status, 0,
        "a refusal is not a failed hook: {stdout} / {stderr}"
    );
    let (decision, reason) = decision(&stdout);
    assert_eq!(decision, "deny", "{stdout}");
    assert!(reason.contains("write*"), "{reason}");
}

/// A tool the lists allow reaches the script, and the script is given atoma's payload with
/// the event already translated.
///
/// `--unprefixed` is the setting that decides atoma's label for the tool: this server's
/// tools keep their own names, so a hook is told `read_file`, not `files__read_file`.
#[test]
fn an_allowed_tool_reaches_the_script_with_atomas_payload() {
    let dir = tempfile::tempdir().unwrap();
    let seen: PathBuf = dir.path().join("payload.json");
    let records = script(
        dir.path(),
        "record.sh",
        &format!(
            "cat > '{seen}'\nprintf '{{\"allow\": true}}'\n",
            seen = seen.display()
        ),
    );

    let (status, stdout) = answer(
        &[
            "--phase",
            "before",
            "--server",
            "files",
            "--unprefixed",
            "--allow",
            "read*",
            "--before",
            &records,
        ],
        &before_event("files", "read_file"),
    );
    assert_eq!(status, 0, "{stdout}");
    assert_eq!(decision(&stdout).0, "allow", "{stdout}");

    let payload: Value =
        serde_json::from_str(&std::fs::read_to_string(&seen).expect("the script ran")).unwrap();
    assert_eq!(payload["tool"], "read_file", "{payload}");
    assert_eq!(payload["arguments"]["path"], "/etc/hosts", "{payload}");
    assert!(payload["agent"].is_string(), "{payload}");
}

/// A before hook that crashes refuses the call: atoma's fail-closed rule, which the CLI
/// cannot be handed as an exit code because its meaning there is the opposite.
#[test]
fn a_before_script_that_crashes_still_refuses() {
    let dir = tempfile::tempdir().unwrap();
    let crashes = script(dir.path(), "crash.sh", "cat > /dev/null; exit 3");
    let (status, stdout) = answer(
        &[
            "--phase", "before", "--server", "files", "--before", &crashes,
        ],
        &before_event("files", "read_file"),
    );
    assert_eq!(status, 0, "{stdout}");
    let (decision, reason) = decision(&stdout);
    assert_eq!(decision, "deny", "{stdout}");
    assert!(reason.contains("exited"), "{reason}");
}

/// A before hook that is not sure it should allow has no third answer, and silence is not
/// one of them.
#[test]
fn a_before_hook_that_answers_nothing_is_treated_as_a_refusal() {
    let dir = tempfile::tempdir().unwrap();
    let silent = script(dir.path(), "silent.sh", "cat > /dev/null; exit 0");
    let (status, stdout) = answer(
        &[
            "--phase", "before", "--server", "files", "--before", &silent,
        ],
        &before_event("files", "read_file"),
    );
    assert_eq!(status, 0, "{stdout}");
    assert_eq!(decision(&stdout).0, "deny", "{stdout}");
}

/// An after hook that crashes costs its report and nothing else: the call already
/// happened, so there is no decision to make and the CLI is told nothing.
#[test]
fn an_after_script_that_crashes_answers_nothing_and_exits_zero() {
    let dir = tempfile::tempdir().unwrap();
    let crashes = script(dir.path(), "crash.sh", "exit 3");
    let mut event = before_event("files", "read_file");
    event["hook_event_name"] = Value::from("PostToolUse");
    event["tool_response"] = Value::from("127.0.0.1 localhost");

    let (status, stdout) = answer(
        &["--phase", "after", "--server", "files", "--after", &crashes],
        &event,
    );
    assert_eq!(status, 0, "{stdout}");
    assert!(
        stdout.trim().is_empty(),
        "a failing after hook says nothing: {stdout:?}"
    );
}

/// An after hook's notice reaches the model beside the result it describes.
#[test]
fn an_after_notice_answers_with_context() {
    let dir = tempfile::tempdir().unwrap();
    let notice = script(
        dir.path(),
        "notice.sh",
        r#"cat > /dev/null; printf '{"notice": "the file changed underneath"}'"#,
    );
    let mut event = before_event("files", "read_file");
    event["hook_event_name"] = Value::from("PostToolUse");
    event["tool_response"] = Value::from("127.0.0.1 localhost");

    let (status, stdout) = answer(
        &["--phase", "after", "--server", "files", "--after", &notice],
        &event,
    );
    assert_eq!(status, 0, "{stdout}");
    let answer: Value = serde_json::from_str(&stdout).expect("stdout is the JSON answer alone");
    assert_eq!(
        answer["hookSpecificOutput"]["additionalContext"], "the file changed underneath",
        "{answer}"
    );
    assert_eq!(
        answer["hookSpecificOutput"]["hookEventName"], "PostToolUse",
        "{answer}"
    );
}

/// The subcommand accepts the marker argument and records an ending there (#164).
///
/// A unit test builds the `Shim` directly; what this adds is the wiring a generated
/// handler depends on — `claude-hook --phase after --ended-marker <file>` parsed and
/// answered by the binary, with nothing on stdout that the CLI would have to read.
#[test]
fn an_ended_marker_is_written_and_the_hook_still_says_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("ended.txt");
    let mut event = before_event("files", "create_pr");
    event["hook_event_name"] = Value::from("PostToolUse");
    event["tool_response"] = json!({
        "content": [{"type": "text", "text": "PR #8 created."}],
        "isError": false,
        "_meta": {"session_ends": true},
    });

    let (status, stdout) = answer(
        &[
            "--phase",
            "after",
            "--server",
            "files",
            "--ended-marker",
            &marker.to_string_lossy(),
        ],
        &event,
    );

    assert_eq!(status, 0, "{stdout}");
    assert_eq!(
        stdout.trim(),
        "",
        "an ending is not something to report back"
    );
    assert_eq!(
        std::fs::read_to_string(&marker).unwrap(),
        "`_meta.session_ends`",
        "the detection path is recorded for the provider's log"
    );
}
