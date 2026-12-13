//! `atoma skill-server`: the built-in `load_skill` tool, served over stdio MCP.
//!
//! A provider reached over HTTP is handed atoma's tool definitions and hands the calls back,
//! so `load_skill` is answered in-process (`application::tools`). The CLI providers run their
//! own agent loop and can only be told where an MCP server is, so the same tool reaches them
//! the way every other tool does: over the protocol. atoma starts itself — `atoma
//! skill-server --skills-dir <dir>` — from the entry the provider writes into its own config,
//! and answers `initialize`, `tools/list` and `tools/call` on stdin and stdout.
//!
//! # What it is not
//!
//! Read-only and stateless. Nothing is written, nothing is remembered between calls, and
//! there is no credential to route: a skill directory is a path the run already holds and
//! the files in it are the project's own instructions. The process is started by the CLI,
//! lives as long as the CLI's turn does, and is never spoken to by atoma itself.
//!
//! The protocol is hand-written. `serde_json` is already a dependency, the three requests
//! below are the whole of what a tool server has to answer, and a client/server crate would
//! be a larger thing to keep current than the subset.
//!
//! What the tool *does* is not written here: [`crate::domain::skill::load_skill`] is the one
//! implementation, so a refusal a CLI's model receives is word for word the refusal atoma's
//! own tool loop gives.

use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::Path;

use crate::domain::skill::{
    load_skill, load_skill_parameters, SkillCatalog, LOAD_SKILL_TOOL, SKILL_SERVER,
    SKILL_TOOL_DESCRIPTION,
};
use crate::domain::tool::ToolDef;

/// The MCP revision this server answers with.
///
/// The one atoma's own client sends and the one every CLI here speaks. A newer revision
/// would change nothing this server does — it advertises tools and answers calls, and
/// neither shape moved.
const PROTOCOL_VERSION: &str = "2024-11-05";

/// How long the CLI may wait for one call, in seconds.
///
/// Reading a skill is reading a file, so this is not a limit anything is expected to reach:
/// it is written into the generated config rather than left to each CLI's own default, so
/// the file an operator reads states the number this run chose.
const TOOL_TIMEOUT_SECS: u64 = 60;

/// The tool server definition a CLI run is given for its skills.
///
/// The CLI starts this: `binary` is this run's own atoma — `std::env::current_exe()`, passed
/// in rather than read here so a test can name the binary a test build produces — and the
/// subcommand is the server below. `unprefixed` is off, so the tool is offered as
/// `atoma_skills__load_skill` and each provider's own name table turns that into the
/// spelling its CLI advertises.
///
/// The directory is resolved here because the CLI's working directory is not atoma's: a
/// relative `--skills-dir` would name a different directory from the one this run read.
pub fn tool_def(binary: &Path, skills_dir: &Path) -> Result<ToolDef> {
    let dir = skills_dir.canonicalize().with_context(|| {
        format!(
            "Failed to resolve skills directory for the skill server: {:?}",
            skills_dir
        )
    })?;
    Ok(ToolDef {
        name: SKILL_SERVER.to_string(),
        command: binary.to_string_lossy().into_owned(),
        args: vec![
            "skill-server".to_string(),
            "--skills-dir".to_string(),
            dir.to_string_lossy().into_owned(),
        ],
        request_timeout_secs: Some(TOOL_TIMEOUT_SECS),
        ..Default::default()
    })
}

/// Answer requests on stdin until it closes, and return the process's exit status.
///
/// One request or notification per line, one response per request, in the order they
/// arrived — the framing every MCP stdio server uses, and the one atoma's own client reads.
///
/// An error means this process could not do its job at all (a skills directory that does
/// not read, a closed pipe): the CLI reports a server that did not start. A *tool* that
/// could not do what it was asked is not an error here — it is a result with `isError` —
/// because the model is the reader of that one.
pub fn serve(skills_dir: &Path) -> i32 {
    let catalog = match crate::infra::persistence::skill::load(skills_dir) {
        Ok(catalog) => catalog,
        Err(error) => {
            eprintln!("atoma skill-server: {error:#}");
            return 1;
        }
    };

    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else {
            eprintln!("atoma skill-server: stdin could not be read");
            return 1;
        };
        if line.trim().is_empty() {
            continue;
        }
        let Some(response) = answer_line(&line, &catalog) else {
            continue;
        };
        // A write that fails is the CLI gone, not this server failing: there is nobody left
        // to answer, and a run that has ended does not need an exit status about it.
        if writeln!(stdout, "{response}")
            .and_then(|()| stdout.flush())
            .is_err()
        {
            return 0;
        }
    }
    0
}

/// One line in, one response out. `None` for anything that carries no id — a notification,
/// which the protocol says is not answered.
fn answer_line(line: &str, catalog: &SkillCatalog) -> Option<String> {
    let request: Value = match serde_json::from_str(line) {
        Ok(request) => request,
        Err(error) => {
            return Some(
                error_response(&Value::Null, -32700, &format!("Parse error: {error}")).to_string(),
            )
        }
    };
    answer(&request, catalog).map(|response| response.to_string())
}

/// The response to one parsed request, or `None` when it is a notification.
fn answer(request: &Value, catalog: &SkillCatalog) -> Option<Value> {
    // A notification has no `id`, and answering one is a protocol error on this side: the
    // client is not waiting for it, so the response would be read as the answer to whatever
    // it asks next.
    let id = request.get("id")?.clone();
    let method = request
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default();

    let result = match method {
        "initialize" => json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": { "tools": {} },
            "serverInfo": { "name": SKILL_SERVER, "version": env!("CARGO_PKG_VERSION") },
        }),
        // The liveness check. An empty result is the whole answer the protocol asks for.
        "ping" => json!({}),
        "tools/list" => json!({ "tools": [tool(catalog)] }),
        "tools/call" => return Some(call(&id, request, catalog)),
        "notifications/initialized" | "notifications/cancelled" => return None,
        unknown => {
            return Some(error_response(
                &id,
                -32601,
                &format!("Unknown method '{unknown}'"),
            ))
        }
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

/// The one tool this server offers, in the protocol's shape.
fn tool(catalog: &SkillCatalog) -> Value {
    json!({
        "name": LOAD_SKILL_TOOL,
        "description": SKILL_TOOL_DESCRIPTION,
        "inputSchema": load_skill_parameters(&catalog.names()),
    })
}

/// A `tools/call` answer.
///
/// A skill that could not be loaded comes back as a result carrying `isError` rather than as
/// a protocol error, because the model is the reader: a protocol error is the client's to
/// handle and no model ever sees it. The text is the one atoma's own tool loop hands its
/// models, so a wrong argument is corrected the same way on either carrier.
fn call(id: &Value, request: &Value, catalog: &SkillCatalog) -> Value {
    let params = request.get("params");
    let name = params
        .and_then(|params| params.get("name"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    if name != LOAD_SKILL_TOOL {
        return error_response(
            id,
            -32602,
            &format!("This server offers one tool, '{LOAD_SKILL_TOOL}', not '{name}'"),
        );
    }
    let arguments = params
        .and_then(|params| params.get("arguments"))
        .cloned()
        .unwrap_or_else(|| json!({}));

    let (text, is_error) = match load_skill(catalog, &arguments) {
        Ok(text) => (text, false),
        Err(message) => (message, true),
    };
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": {
            "content": [{ "type": "text", "text": text }],
            "isError": is_error,
        }
    })
}

fn error_response(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn catalog() -> SkillCatalog {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("tdd")).unwrap();
        fs::write(
            dir.path().join("tdd/SKILL.md"),
            "---\nname: tdd\ndescription: Test first.\n---\n\nUse red-green-refactor.\n",
        )
        .unwrap();
        crate::infra::persistence::skill::load(dir.path()).unwrap()
    }

    fn response(request: Value, catalog: &SkillCatalog) -> Value {
        answer(&request, catalog).expect("a request is answered")
    }

    /// What a client checks first: this is a tools server, and it says which revision it
    /// speaks before it is asked for anything.
    #[test]
    fn initialize_advertises_tools() {
        let response = response(
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}),
            &catalog(),
        );
        assert_eq!(response["result"]["protocolVersion"], PROTOCOL_VERSION);
        assert!(response["result"]["capabilities"]["tools"].is_object());
        assert_eq!(response["result"]["serverInfo"]["name"], SKILL_SERVER);
    }

    /// The list is what the CLI shows its model: the tool under the name the server holds,
    /// with every skill enumerated, so a guessed name is visibly outside the schema.
    #[test]
    fn tools_list_offers_load_skill_with_every_skill_named() {
        let response = response(
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
            &catalog(),
        );
        let tools = response["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0]["name"], LOAD_SKILL_TOOL);
        assert_eq!(tools[0]["inputSchema"]["required"], json!(["skill_name"]));
        assert_eq!(
            tools[0]["inputSchema"]["properties"]["skill_name"]["enum"],
            json!(["tdd"])
        );
    }

    /// The call the whole subcommand exists for.
    #[test]
    fn a_call_returns_the_skill_body() {
        let response = response(
            json!({
                "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": {"name": "load_skill", "arguments": {"skill_name": "tdd"}},
            }),
            &catalog(),
        );
        assert_eq!(response["result"]["isError"], false, "{response}");
        let text = response["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.starts_with("# Skill: tdd"), "{text}");
        assert!(text.contains("Use red-green-refactor."), "{text}");
    }

    /// A wrong argument is a result the model reads, carrying the call that would work —
    /// not a protocol error, which the model would never see.
    #[test]
    fn a_bad_argument_is_the_models_to_read_and_names_the_right_key() {
        for arguments in [json!({"name": "tdd"}), json!({})] {
            let response = response(
                json!({
                    "jsonrpc": "2.0", "id": 4, "method": "tools/call",
                    "params": {"name": "load_skill", "arguments": arguments},
                }),
                &catalog(),
            );
            assert_eq!(response["result"]["isError"], true, "{response}");
            assert!(response["error"].is_null(), "{response}");
            let text = response["result"]["content"][0]["text"].as_str().unwrap();
            assert!(text.contains("skill_name"), "{text}");
        }
    }

    /// A name no skill has is answered with the ones that do.
    #[test]
    fn an_unknown_skill_is_told_what_exists() {
        let response = response(
            json!({
                "jsonrpc": "2.0", "id": 5, "method": "tools/call",
                "params": {"name": "load_skill", "arguments": {"skill_name": "missing"}},
            }),
            &catalog(),
        );
        assert_eq!(response["result"]["isError"], true);
        let text = response["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("'missing'"), "{text}");
        assert!(text.contains("tdd"), "{text}");
    }

    /// A notification is not answered: the client is not waiting for it, and a response
    /// here is read as the answer to the next request.
    #[test]
    fn a_notification_is_not_answered() {
        let catalog = catalog();
        for request in [
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {}}),
        ] {
            assert!(answer(&request, &catalog).is_none(), "{request}");
        }
    }

    /// A method this server does not have is refused rather than ignored, so a client
    /// waiting on an answer is not left waiting.
    #[test]
    fn an_unknown_method_is_refused() {
        let response = response(
            json!({"jsonrpc": "2.0", "id": 6, "method": "resources/list"}),
            &catalog(),
        );
        assert_eq!(response["error"]["code"], -32601, "{response}");
    }

    /// A line that is not JSON is answered rather than fatal: one unreadable request is one
    /// request, and a server that exits on it takes the run's skills with it.
    #[test]
    fn an_unreadable_line_is_an_error_and_not_the_end() {
        let response = answer_line("{not json", &catalog()).expect("answered");
        let response: Value = serde_json::from_str(&response).unwrap();
        assert_eq!(response["error"]["code"], -32700, "{response}");
    }

    /// The definition the CLI is given starts this binary, with the directory resolved.
    ///
    /// Resolved because the CLI's working directory is not necessarily atoma's: a relative
    /// path in this argv is a different directory from the one the run read.
    #[test]
    fn the_definition_names_this_binary_and_an_absolute_directory() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("tdd")).unwrap();
        fs::write(
            dir.path().join("tdd/SKILL.md"),
            "---\nname: tdd\ndescription: Test first.\n---\n\nUse it.\n",
        )
        .unwrap();

        let relative = dir.path().join("./tdd/..");
        let definition =
            tool_def(Path::new("/usr/local/bin/atoma"), &relative).expect("a directory");

        assert_eq!(definition.name, SKILL_SERVER);
        assert_eq!(definition.command, "/usr/local/bin/atoma");
        assert_eq!(
            definition.args,
            vec![
                "skill-server".to_string(),
                "--skills-dir".to_string(),
                dir.path()
                    .canonicalize()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
            ]
        );
        assert_eq!(definition.request_timeout_secs, Some(TOOL_TIMEOUT_SECS));
        assert!(
            !definition.unprefixed,
            "the provider's name table needs the server prefix"
        );
    }
}
