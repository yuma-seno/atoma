//! `atoma skill-server`: the built-in `load_skill`, served to a CLI over stdio MCP.
//!
//! The provider tests check the config entry that starts this server and the name the CLI is
//! then told to call. What none of them can check is the process: a CLI starts it, speaks the
//! protocol at it, and gets a skill back. That is what this file does, through atoma's own MCP
//! client — the same one `tests/claude_code_tools_test.rs` uses to stand in for a CLI's.
//!
//! The binary under test is the real one (`CARGO_BIN_EXE_atoma`), started from the definition
//! `infra::skill_server::tool_def` produces, read back out of the JSON a provider would write
//! rather than from the definition itself: the question is whether the file a CLI is given
//! carries enough to start the server, and using the original would answer it by construction.
//!
//! Not testable here: the CLIs themselves. Whether `claude-code`, `codex` and `agy` accept
//! these entries and advertise the tool under the names their providers derive is a smoke test
//! with a credential, after merge.

use atoma::domain::tool::{Hooks, ToolDef};
use atoma::infra::mcp::McpConnection;
use atoma::infra::skill_server;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// A skills directory with one skill in it, as a project's own would be.
fn skills_dir(root: &Path) -> PathBuf {
    let dir = root.join("skills");
    std::fs::create_dir_all(dir.join("tdd")).unwrap();
    std::fs::write(
        dir.join("tdd/SKILL.md"),
        "---\nname: tdd\ndescription: Test first.\n---\n\nUse red-green-refactor.\n",
    )
    .unwrap();
    dir
}

/// The connection info a client reads out of one entry of a provider's generated config.
fn from_config(config: &Value, name: &str) -> ToolDef {
    let entry = &config["mcpServers"][name];
    ToolDef {
        name: name.to_string(),
        command: entry["command"].as_str().unwrap_or_default().to_string(),
        args: entry["args"]
            .as_array()
            .map(|args| {
                args.iter()
                    .map(|arg| arg.as_str().expect("a string argument").to_string())
                    .collect()
            })
            .unwrap_or_default(),
        headers: std::collections::HashMap::new(),
        env: std::collections::HashMap::new(),
        url: None,
        hooks: Hooks::default(),
        unprefixed: false,
        max_output_chars: None,
        request_timeout_secs: None,
        guess_severity_from_output: false,
    }
}

/// A CLI starts the server from the entry atoma wrote, lists it, and calls it.
#[cfg(unix)]
#[tokio::test]
async fn the_server_atoma_writes_answers_a_clis_list_and_call() {
    let dir = tempfile::tempdir().unwrap();
    let definition = skill_server::tool_def(
        Path::new(env!("CARGO_BIN_EXE_atoma")),
        &skills_dir(dir.path()),
    )
    .expect("a definition");

    // What a provider's config carries for it: the command and its arguments.
    let config = serde_json::json!({
        "mcpServers": {
            (definition.name.clone()): {
                "command": definition.command,
                "args": definition.args,
            }
        }
    });

    let mut conn = McpConnection::connect(&from_config(&config, &definition.name))
        .await
        .expect("the server starts and initialises from the config");

    let listed = conn.list_tools().await.expect("tools/list answered");
    assert_eq!(
        listed
            .iter()
            .map(|tool| tool.prefixed_name.as_str())
            .collect::<Vec<_>>(),
        vec!["atoma_skills__load_skill"],
        "atoma's label, which each provider's own name table turns into its CLI's spelling"
    );

    let (content, images, session_ends) = conn
        .call_tool("load_skill", &serde_json::json!({ "skill_name": "tdd" }))
        .await
        .expect("tools/call answered");
    assert!(content.starts_with("# Skill: tdd"), "{content}");
    assert!(content.contains("Use red-green-refactor."), "{content}");
    assert!(images.is_empty(), "{images:?}");
    assert!(!session_ends);
}

/// A call that cannot be honoured is answered with the correction, in the text the CLI hands
/// its model.
///
/// This is the failure the whole tool exists to survive: a run that chose the right skill and
/// named the argument wrong. The answer has to be a sentence the model can act on rather than
/// a protocol failure the CLI swallows, which is why the server reports `isError` with the text
/// atoma's own tool loop would have given — arriving here as the client's `Err`, whose message
/// carries it.
#[cfg(unix)]
#[tokio::test]
async fn a_wrong_argument_comes_back_as_the_correction_its_model_can_read() {
    let dir = tempfile::tempdir().unwrap();
    let definition = skill_server::tool_def(
        Path::new(env!("CARGO_BIN_EXE_atoma")),
        &skills_dir(dir.path()),
    )
    .expect("a definition");

    let mut conn = McpConnection::connect(&definition)
        .await
        .expect("the server starts");

    let error = conn
        .call_tool("load_skill", &serde_json::json!({ "name": "tdd" }))
        .await
        .expect_err("a call that cannot be honoured is an error to the client");
    let message = format!("{error:#}");
    assert!(message.contains("skill_name"), "{message}");
    assert!(message.contains(r#""skill_name": "tdd""#), "{message}");
}

/// A directory that does not read is a server that does not start, and the client says so
/// rather than running with a tool that answers nothing.
#[cfg(unix)]
#[tokio::test]
async fn a_skills_directory_that_is_not_there_is_a_server_that_will_not_start() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("nope");
    assert!(
        skill_server::tool_def(Path::new(env!("CARGO_BIN_EXE_atoma")), &missing).is_err(),
        "a run cannot be pointed at a directory it does not have"
    );
}
