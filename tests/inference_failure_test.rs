//! What a session records when inference fails, through the real providers: an HTTP
//! server for the API ones and a stand-in subprocess for an ACP one.
//!
//! Its own test binary, and one test per address variable, because the providers read
//! their address from the process environment.

use std::collections::HashMap;
use std::path::Path;

use atoma::application::runner::{run, RunDeps, RunFacts, RunSettings};
use atoma::infra;
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Run `prompt` once on `provider` and return the session's last run record.
async fn last_run(provider: &str, prompt: &str, max_iterations: u32) -> Value {
    let dir = tempfile::tempdir().unwrap();
    let file = |name: &str, text: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        path
    };
    let agent = file(
        "agent.md",
        "---\nname: t\ndescription: t\nmodel: ''\n---\nbody\n",
    );
    let prompt = file("prompt.md", prompt);
    let session = dir.path().join("session.json");
    let credentials = file(
        "credentials.json",
        r#"{"ATOMA_OPENAI_API_KEY":"k","OPENAI_API_KEY":"k","ANTHROPIC_API_KEY":"k","ANTIGRAVITY_OAUTH_TOKEN_FILE":"t"}"#,
    );
    let credentials = infra::credentials::Credentials::from_file(&credentials).unwrap();
    let llm = infra::llm::build_llm_client(Some(provider), &credentials, &HashMap::new())
        .await
        .unwrap();
    let _ = run(
        RunSettings {
            agent_def_path: agent,
            in_session: None,
            prompt_file: Some(prompt),
            out_session: Some(session.clone()),
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(max_iterations),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: llm.as_ref(),
            agent_def: &infra::persistence::agent_def::FileAgentDefAdapter,
            session: &infra::persistence::session::FileSessionAdapter,
            tool_def: &infra::persistence::tool_def::FileToolDefAdapter::default(),
            skill: &infra::persistence::skill::FileSkillAdapter,
            template: &infra::template::FileTemplateAdapter,
            mcp_factory: &infra::mcp::McpRegistryFactory::new(false),
        },
        &mut RunFacts::default(),
    )
    .await;
    saved_last_run(&session)
}

fn saved_last_run(session: &Path) -> Value {
    let text = std::fs::read_to_string(session).expect("the run saved its session");
    let session: Value = serde_json::from_str(&text).unwrap();
    session["atoma_runs"]
        .as_array()
        .and_then(|runs| runs.last())
        .expect("a run record")
        .clone()
}

/// Answer every request with `response`, or hang up when it is empty.
async fn serve(response: String) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            let mut buffer = [0u8; 4096];
            // The whole request, so that closing does not reset a client still sending.
            loop {
                let read = socket.read(&mut buffer).await.unwrap_or(0);
                request.extend_from_slice(&buffer[..read]);
                let text = String::from_utf8_lossy(&request);
                let complete = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                    head.lines()
                        .filter_map(|line| line.split_once(':'))
                        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                        .and_then(|(_, value)| value.trim().parse::<usize>().ok())
                        .is_some_and(|length| body.len() >= length)
                });
                if read == 0 || complete {
                    break;
                }
            }
            let _ = socket.write_all(response.as_bytes()).await;
        }
    });
    url
}

fn reply(status: &str, content_type: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\ncontent-type: {content_type}\r\nretry-after: 0\r\n\
         content-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn error_reply(status: &str, kind: &str) -> String {
    let body = json!({"error": {"message": "no", "type": kind}}).to_string();
    reply(status, "application/json", &body)
}

/// A stream that starts under HTTP 200 and carries `events`.
fn stream_reply(events: &[Value]) -> String {
    let body: String = events
        .iter()
        .map(|event| format!("data: {event}\n\n"))
        .collect();
    reply("200 OK", "text/event-stream", &body)
}

#[tokio::test]
async fn an_anthropic_error_event_after_partial_text_is_a_failure() {
    let response = stream_reply(&[
        json!({"type": "content_block_delta", "index": 0,
               "delta": {"type": "text_delta", "text": "half an ans"}}),
        json!({"type": "error",
               "error": {"type": "overloaded_error", "message": "Overloaded"}}),
    ]);
    std::env::set_var("ANTHROPIC_BASE_URL", serve(response).await);
    let record = last_run("anthropic", "hello", 5).await;
    assert_eq!(record["ended_because"], "failed");
    assert_eq!(
        record["inference_failure"],
        json!({"kind": "transient", "type": "overloaded_error"})
    );
}

#[tokio::test]
async fn an_api_failure_is_recorded_with_its_kind() {
    let cases = [
        (
            error_reply("529 Overloaded", "overloaded_error"),
            json!({"kind": "transient", "code": 529, "type": "overloaded_error"}),
        ),
        (
            error_reply("429 Too Many Requests", "insufficient_quota"),
            json!({"kind": "quota", "code": 429, "type": "insufficient_quota"}),
        ),
        (
            error_reply("401 Unauthorized", "authentication_error"),
            json!({"kind": "auth", "code": 401, "type": "authentication_error"}),
        ),
        (
            error_reply("400 Bad Request", "invalid_request_error"),
            json!({"kind": "request", "code": 400, "type": "invalid_request_error"}),
        ),
        (
            error_reply("500 Internal Server Error", "api_error"),
            json!({"kind": "provider", "code": 500, "type": "api_error"}),
        ),
        // Reported under HTTP 200, on the stream.
        (
            reply(
                "200 OK",
                "text/event-stream",
                "data: {\"error\":{\"message\":\"no\",\"code\":502}}\n\n",
            ),
            json!({"kind": "transient", "code": 502}),
        ),
        // A dropped connection has no code.
        (String::new(), json!({"kind": "provider"})),
    ];
    for (response, expected) in cases {
        std::env::set_var("OPENAI_BASE_URL", serve(response).await);
        let record = last_run("openai", "hello", 5).await;
        assert_eq!(record["ended_because"], "failed", "{expected}");
        assert_eq!(record["inference_failure"], expected);
    }

    // The Responses API names the reason in the event itself.
    let partial = json!({"type": "response.output_text.delta", "delta": "half an ans"});
    let error = |code: &str| {
        stream_reply(&[
            partial.clone(),
            json!({"type": "error", "code": code, "message": "no"}),
        ])
    };
    for (code, kind) in [
        ("rate_limit_exceeded", "transient"),
        ("insufficient_quota", "quota"),
        ("server_error", "provider"),
    ] {
        std::env::set_var("OPENAI_BASE_URL", serve(error(code)).await);
        let record = last_run("openai-responses", "hello", 5).await;
        assert_eq!(record["ended_because"], "failed", "{code}");
        assert_eq!(
            record["inference_failure"],
            json!({"kind": kind, "type": code})
        );
    }
    // A prompt that does not fit is a soft stop here as it is everywhere else.
    std::env::set_var(
        "OPENAI_BASE_URL",
        serve(error("context_length_exceeded")).await,
    );
    let record = last_run("openai-responses", "hello", 5).await;
    assert_eq!(record["ended_because"], "context_limit");
    assert_eq!(record.get("inference_failure"), None);

    let answer = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"hi\"},\
                  \"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
    std::env::set_var(
        "OPENAI_BASE_URL",
        serve(reply("200 OK", "text/event-stream", answer)).await,
    );
    for (max_iterations, ending) in [(5, "completed"), (0, "iterations")] {
        let record = last_run("openai", "hello", max_iterations).await;
        assert_eq!(record["ended_because"], ending);
        assert_eq!(record.get("inference_failure"), None);
    }
}

#[tokio::test]
async fn an_acp_failure_is_recorded_with_its_kind() {
    std::env::set_var(
        "ATOMA_ANTIGRAVITY_BIN",
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/fake_agy_acp.sh"
        ),
    );
    let cases = [
        ("fail: quota", json!({"kind": "quota"})),
        (
            "fail: overloaded",
            json!({"kind": "transient", "type": "overloaded"}),
        ),
        ("fail: signed out", json!({"kind": "auth"})),
        ("fail: unnamed", json!({"kind": "provider"})),
    ];
    for (prompt, expected) in cases {
        let record = last_run("antigravity", prompt, 5).await;
        assert_eq!(record["ended_because"], "failed", "{prompt}");
        assert_eq!(record["inference_failure"], expected, "{prompt}");
    }
}
