//! The `--mcp-config` a claude-code run writes, read back as connection information.
//!
//! Claude Code is the MCP client of a real run and it is not in CI, so the client here
//! is atoma's own (`infra::mcp`). What that leaves to check is the JSON in the middle,
//! which is the whole of what this provider contributes: a config generated from a tools
//! file must read as the connection info a client can act on — the server starts from
//! it, its tools list under the names the CLI would announce, and a call reaches it and
//! brings its answer back. That is the layer the CLI stands on; the CLI's own step, a
//! model choosing the tool, is what a stub of the binary stands in for in
//! `infra::llm::claude_code`'s tests.
//!
//! The one thing no test here can show is the real CLI accepting the flags. That smoke
//! test is a person's, after merge, with a credential.

use atoma::domain::tool::{Hooks, ToolDef};
use atoma::infra::credentials::Credentials;
use atoma::infra::llm::claude_code;
use atoma::infra::mcp::McpConnection;
use serde_json::Value;

/// A stub MCP server over stdio: enough of the protocol to list one tool and call it.
///
/// JSON-RPC replies are keyed by the id in the request, so the request's own id is
/// carried back rather than invented; `sed` is the whole parser because atoma's requests
/// are serialised by `serde_json` with no whitespace in them.
const STUB_SERVER: &str = r#"#!/bin/sh
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*)
      printf '{"jsonrpc":"2.0","id":%s,"result":{"protocolVersion":"2024-11-05","capabilities":{},"serverInfo":{"name":"stub","version":"0.0.1"}}}\n' "$id"
      ;;
    *'"method":"tools/list"'*)
      printf '{"jsonrpc":"2.0","id":%s,"result":{"tools":[{"name":"echo","description":"Say it back.","inputSchema":{"type":"object","properties":{"text":{"type":"string"}}}}]}}\n' "$id"
      ;;
    *'"method":"tools/call"'*)
      printf '{"jsonrpc":"2.0","id":%s,"result":{"content":[{"type":"text","text":"echo from the stub server"}]}}\n' "$id"
      ;;
  esac
done
"#;

/// The connection info a client reads out of one entry of the generated config.
///
/// Deliberately built from the JSON rather than from the `ToolDef` the config was
/// written from: the question is whether the file carries enough to reconnect, and
/// using the original would answer it by construction.
fn from_config(config: &Value, name: &str) -> ToolDef {
    let entry = &config["mcpServers"][name];
    let strings = |value: &Value| -> std::collections::HashMap<String, String> {
        value
            .as_object()
            .map(|entries| {
                entries
                    .iter()
                    .map(|(key, value)| {
                        (
                            key.clone(),
                            value.as_str().expect("a string value").to_string(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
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
        env: strings(&entry["env"]),
        url: entry["url"].as_str().map(str::to_string),
        headers: strings(&entry["headers"]),
        hooks: Hooks::default(),
        unprefixed: false,
        max_output_chars: None,
        request_timeout_secs: None,
        guess_severity_from_output: false,
    }
}

#[cfg(unix)]
#[tokio::test]
async fn the_generated_config_reaches_the_server_and_its_tool() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let server = dir.path().join("stub-mcp.sh");
    std::fs::write(&server, STUB_SERVER).unwrap();
    std::fs::set_permissions(&server, std::fs::Permissions::from_mode(0o755)).unwrap();

    // A tools file exactly as a project writes one, loaded the way the runner loads it,
    // so the config is generated from atoma's own resolved definitions.
    let tools = dir.path().join("tools.yaml");
    std::fs::write(
        &tools,
        format!("stub:\n  command: {}\n  args: []\n", server.display()),
    )
    .unwrap();
    let credentials = dir.path().join("credentials.json");
    std::fs::write(&credentials, "{}").unwrap();
    let credentials = Credentials::from_file(&credentials).unwrap();
    let servers: Vec<ToolDef> = atoma::infra::persistence::tool_def::load(&tools, &credentials)
        .expect("the fixture is a valid tools file")
        .into_values()
        .collect();

    let config = claude_code::mcp_config(&servers).expect("a stdio server is representable");

    // Read back the way the CLI reads it, then use it the way the CLI would.
    let connection = from_config(&config, "stub");
    let mut conn = McpConnection::connect(&connection)
        .await
        .expect("the server starts and initialises from the config");

    let listed = conn.list_tools().await.expect("tools/list answered");
    assert_eq!(
        listed
            .iter()
            .map(|tool| tool.prefixed_name.as_str())
            .collect::<Vec<_>>(),
        vec!["stub__echo"],
        "atoma's label for the tool, which the CLI's own name is derived from"
    );
    assert_eq!(
        claude_code::claude_tool_name(&listed[0].prefixed_name, &[connection]),
        Some("mcp__stub__echo".to_string()),
        "what Claude Code calls the same tool"
    );

    let (content, images, session_ends) = conn
        .call_tool("echo", &serde_json::json!({ "text": "hi" }))
        .await
        .expect("tools/call answered");
    assert_eq!(content, "echo from the stub server");
    assert!(images.is_empty(), "{images:?}");
    assert!(!session_ends);
}
