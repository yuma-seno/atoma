//! Boundary tests for antigravity's eager MCP tool budget allocation, small proxy
//! (`tool_search` / `tool_call`), permission filtering, and overflow warnings.
//!
//! Driven through the existing `infra::acp::start_subprocess_session` boundary with
//! a stand-in POSIX `sh` ACP peer so no production code changes are needed to run
//! these assertions against the current tree.
#![cfg(unix)]

use std::collections::{HashMap, HashSet};
use std::ops::ControlFlow;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use atoma::domain::ports::{
    AcpExposedServer, AcpExposedTool, AcpPromptBlock, AcpSessionHandle, AcpSessionSpec,
    AcpToolHost, AcpTurnObserver, BridgedToolResult,
};
use atoma::infra::acp::{
    start_subprocess_session, AcpLaunchConfig, McpToolLoading, SystemPromptWiring,
    TurnFailureReporting, UsageReporting,
};
use serde_json::{json, Value};
use tokio::sync::watch;
use tracing::instrument::WithSubscriber;

const AGY_BUDGET_BYTES: usize = 60_000;

const FAKE_ACP_SCRIPT: &str = r#"#!/bin/sh
while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed -n 's/.*"id":\("[^"]*"\|[0-9][0-9]*\).*/\1/p')
  reply='"result":{}'
  case "$line" in
    *'"method":"initialize"'*)
      reply='"result":{"protocolVersion":1,"agentCapabilities":{"mcpCapabilities":{"http":true}}}'
      ;;
    *'"method":"session/new"'*)
      if [ -n "${CAPTURE_FILE:-}" ]; then
        printf '%s\n' "$line" > "$CAPTURE_FILE"
      fi
      reply='"result":{"sessionId":"fake-session"}'
      ;;
    *'"method":"session/prompt"'*)
      if [ -n "${PERM_NAMES_FILE:-}" ] && [ -f "$PERM_NAMES_FILE" ]; then
        req_num=100
        while IFS= read -r tool_name <&3 || [ -n "$tool_name" ]; do
          [ -z "$tool_name" ] && continue
          req_num=$((req_num + 1))
          printf '{"jsonrpc":"2.0","id":%d,"method":"session/request_permission","params":{"sessionId":"fake-session","toolCall":{"toolCallId":"call-%d","name":"%s"},"options":[{"optionId":"allow_once","name":"Allow once","kind":"allow_once"},{"optionId":"reject_once","name":"Reject once","kind":"reject_once"}]}}\n' "$req_num" "$req_num" "$tool_name"
          while IFS= read -r perm_reply; do
            case "$perm_reply" in
              *'"id":'"$req_num"','*|*'"id":'"$req_num"'}'*)
                printf '%s\t%s\n' "$tool_name" "$perm_reply" >> "$PERM_RESULTS_FILE"
                break
                ;;
            esac
          done
        done 3< "$PERM_NAMES_FILE"
      fi
      reply='"result":{"stopReason":"end_turn"}'
      ;;
  esac
  [ -n "$id" ] && printf '{"jsonrpc":"2.0","id":%s,%s}\n' "$id" "$reply"
done
"#;

#[derive(Clone, Default)]
struct SharedLog(Arc<Mutex<Vec<u8>>>);

impl SharedLog {
    fn contents(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

struct SharedLogWriter(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for SharedLogWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for SharedLog {
    type Writer = SharedLogWriter;

    fn make_writer(&'a self) -> Self::Writer {
        SharedLogWriter(self.0.clone())
    }
}

struct StubHost {
    servers: Vec<AcpExposedServer>,
    flushed_calls: Mutex<Vec<usize>>,
    last_canonical: Mutex<Option<String>>,
    last_args: Mutex<Option<Value>>,
    call_count: AtomicUsize,
    images: Mutex<Vec<Value>>,
}

impl StubHost {
    fn new(servers: Vec<AcpExposedServer>) -> Self {
        Self {
            servers,
            flushed_calls: Mutex::new(Vec::new()),
            last_canonical: Mutex::new(None),
            last_args: Mutex::new(None),
            call_count: AtomicUsize::new(0),
            images: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl AcpToolHost for StubHost {
    fn servers(&self) -> Vec<AcpExposedServer> {
        self.servers.clone()
    }

    async fn call_tool(&self, canonical_name: &str, arguments: &Value) -> BridgedToolResult {
        self.call_count.fetch_add(1, Ordering::SeqCst);
        *self.last_canonical.lock().unwrap() = Some(canonical_name.to_string());
        *self.last_args.lock().unwrap() = Some(arguments.clone());
        BridgedToolResult {
            content: format!("called:{canonical_name}:{arguments}"),
            images: self.images.lock().unwrap().clone(),
            is_error: false,
        }
    }

    fn on_response_flushed(&self, in_flight_remaining: usize) {
        self.flushed_calls.lock().unwrap().push(in_flight_remaining);
    }
}

struct NoopObserver;

impl AcpTurnObserver for NoopObserver {
    fn on_text_delta(&mut self, _delta: &str) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    fn on_context_usage(&mut self, _used_prompt_tokens: u64) {}

    fn on_model_round_started(&mut self) {}
}

#[derive(Clone)]
struct EndpointInfo {
    name: String,
    url: String,
    auth: String,
}

struct OpenedSession {
    _dir: tempfile::TempDir,
    handle: Box<dyn AcpSessionHandle>,
    endpoints: Vec<EndpointInfo>,
    eager_servers: Option<Vec<String>>,
    perm_names_path: std::path::PathBuf,
    perm_results_path: std::path::PathBuf,
}

impl OpenedSession {
    fn names(&self) -> HashSet<String> {
        self.endpoints.iter().map(|e| e.name.clone()).collect()
    }

    async fn list_tools(&self, ep: &EndpointInfo) -> Vec<Value> {
        let client = reqwest::Client::new();
        let resp = rpc_post(&client, ep, "tools/list", json!({})).await;
        resp["result"]["tools"].as_array().unwrap().clone()
    }

    async fn find_proxy(&self) -> Option<(EndpointInfo, Vec<Value>)> {
        for ep in &self.endpoints {
            let tools = self.list_tools(ep).await;
            if tools.iter().any(|t| t["name"] == "tool_search") {
                return Some((ep.clone(), tools));
            }
        }
        None
    }

    async fn shutdown(self) {
        let _ = self.handle.shutdown(0).await;
    }
}

fn exposed_tool(advertised: &str, canonical: &str, description: &str) -> AcpExposedTool {
    AcpExposedTool {
        advertised_name: advertised.into(),
        canonical_name: canonical.into(),
        description: description.into(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target_field": { "type": "string" }
            }
        }),
    }
}

fn write_fake_acp(dir: &Path) -> std::path::PathBuf {
    let script = dir.join("fake_acp.sh");
    std::fs::write(&script, FAKE_ACP_SCRIPT).unwrap();
    let perms = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(&script, perms).unwrap();
    script
}

fn parse_endpoints(session_new: &Value) -> Vec<EndpointInfo> {
    let servers = session_new["params"]["mcpServers"].as_array().unwrap();
    servers
        .iter()
        .map(|srv| {
            let auth = srv["headers"]
                .as_array()
                .unwrap()
                .iter()
                .find(|h| h["name"] == "Authorization")
                .and_then(|h| h["value"].as_str())
                .unwrap()
                .to_string();
            EndpointInfo {
                name: srv["name"].as_str().unwrap().to_string(),
                url: srv["url"].as_str().unwrap().to_string(),
                auth,
            }
        })
        .collect()
}

fn parse_eager_servers(session_new: &Value) -> Option<Vec<String>> {
    session_new["params"]["_meta"]["antigravity"]["eagerMcpServers"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
}

async fn rpc_post(
    client: &reqwest::Client,
    ep: &EndpointInfo,
    method: &str,
    params: Value,
) -> Value {
    client
        .post(&ep.url)
        .header("Authorization", &ep.auth)
        .json(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": params,
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap()
}

async fn open_session_with_logs(
    loading: McpToolLoading,
    host: Arc<StubHost>,
) -> (OpenedSession, String) {
    let log = SharedLog::default();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .with_ansi(false)
        .with_writer(log.clone())
        .finish();
    let dispatch = tracing::Dispatch::new(subscriber);
    let session = open_session(loading, host).with_subscriber(dispatch).await;
    (session, log.contents())
}

async fn open_session(loading: McpToolLoading, host: Arc<StubHost>) -> OpenedSession {
    let dir = tempfile::tempdir().unwrap();
    let script = write_fake_acp(dir.path());
    let capture_path = dir.path().join("session_new.json");
    let perm_names_path = dir.path().join("perm_names.txt");
    let perm_results_path = dir.path().join("perm_results.tsv");

    let mut extra_env = HashMap::new();
    extra_env.insert(
        "CAPTURE_FILE".to_string(),
        capture_path.to_string_lossy().into_owned(),
    );
    extra_env.insert(
        "PERM_NAMES_FILE".to_string(),
        perm_names_path.to_string_lossy().into_owned(),
    );
    extra_env.insert(
        "PERM_RESULTS_FILE".to_string(),
        perm_results_path.to_string_lossy().into_owned(),
    );

    let wiring = match loading {
        McpToolLoading::AgentDefault => SystemPromptWiring::Append,
        McpToolLoading::MetaAntigravityEager => SystemPromptWiring::MetaAntigravityAppend,
    };
    let config = AcpLaunchConfig {
        provider_name: "fake",
        binary: script.to_string_lossy().into_owned(),
        args: Vec::new(),
        allowed_credential_vars: Vec::new(),
        extra_env,
        cwd: dir.path().to_path_buf(),
        system_prompt_wiring: wiring,
        mcp_tool_loading: loading,
        new_session_meta: Default::default(),
        extra_config_options: Vec::new(),
        usage_reporting: UsageReporting::PerTurn,
        turn_failure_reporting: TurnFailureReporting::RpcError,
        tolerate_unlisted_model_option: true,
        isolated_home: None,
        resume_session_id: None,
        state_sync: None,
    };
    let spec = AcpSessionSpec {
        model: String::new(),
        system_prompt: "sys".into(),
        resume_state: None,
    };
    let handle = start_subprocess_session(config, spec, host).await.unwrap();
    let raw = std::fs::read_to_string(&capture_path).unwrap();
    let session_new: Value = serde_json::from_str(&raw).unwrap();
    let endpoints = parse_endpoints(&session_new);
    let eager_servers = parse_eager_servers(&session_new);

    OpenedSession {
        _dir: dir,
        handle,
        endpoints,
        eager_servers,
        perm_names_path,
        perm_results_path,
    }
}

fn has_budget_warning(logs: &str) -> bool {
    logs.lines().any(|line| {
        let lower = line.to_ascii_lowercase();
        line.contains("WARN")
            && (line.contains("mcp_bridge")
                || lower.contains("budget")
                || lower.contains("defer")
                || lower.contains("proxy")
                || lower.contains("huge_"))
    })
}

fn total_tool_bytes(servers: &[AcpExposedServer]) -> usize {
    servers
        .iter()
        .flat_map(|s| s.tools.iter())
        .map(|t| {
            let tool = json!({
                "name": t.advertised_name,
                "description": t.description,
                "inputSchema": t.input_schema,
            });
            serde_json::to_vec(&tool).unwrap().len()
        })
        .sum()
}

#[tokio::test]
async fn agent_default_adds_no_proxy_even_over_budget() {
    let big_a = "a".repeat(25_000);
    let big_b = "b".repeat(25_000);
    let big_c = "c".repeat(25_000);
    let host = Arc::new(StubHost::new(vec![
        AcpExposedServer {
            server_name: Some("alpha".into()),
            tools: vec![exposed_tool("one", "alpha__one", &big_a)],
        },
        AcpExposedServer {
            server_name: Some("beta".into()),
            tools: vec![exposed_tool("two", "beta__two", &big_b)],
        },
        AcpExposedServer {
            server_name: Some("gamma".into()),
            tools: vec![exposed_tool("three", "gamma__three", &big_c)],
        },
    ]));

    let session = open_session(McpToolLoading::AgentDefault, host).await;
    assert!(session.find_proxy().await.is_none());
    assert!(session.eager_servers.is_none());
    assert_eq!(
        session.names(),
        HashSet::from(["alpha".to_string(), "beta".to_string(), "gamma".to_string(),])
    );
    session.shutdown().await;
}

#[tokio::test]
async fn meta_antigravity_eager_within_budget_leaves_endpoints_unchanged_and_does_not_warn() {
    let host = Arc::new(StubHost::new(vec![
        AcpExposedServer {
            server_name: None,
            tools: vec![exposed_tool("load_skill", "load_skill", "Load skill")],
        },
        AcpExposedServer {
            server_name: Some("fs".into()),
            tools: vec![exposed_tool("read_file", "fs__read_file", "Read a file")],
        },
    ]));

    let loading = McpToolLoading::MetaAntigravityEager;
    let (session, logs) = open_session_with_logs(loading, host).await;
    assert!(session.find_proxy().await.is_none());
    assert_eq!(
        session.names(),
        HashSet::from(["builtin".to_string(), "fs".to_string()])
    );
    let eager: HashSet<String> = session
        .eager_servers
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .cloned()
        .collect();
    assert_eq!(
        eager,
        HashSet::from(["builtin".to_string(), "fs".to_string()])
    );
    assert!(
        !has_budget_warning(&logs),
        "within-budget session must not emit a WARN log: {logs}"
    );
    session.shutdown().await;
}

#[tokio::test]
async fn meta_antigravity_eager_over_budget_defers_largest_omits_empty_and_warns() {
    let big_a = "a".repeat(62_000);
    let big_b = "b".repeat(64_000);
    let host = Arc::new(StubHost::new(vec![
        AcpExposedServer {
            server_name: Some("small_srv".into()),
            tools: vec![
                exposed_tool("small_a", "small_srv__small_a", "Small A"),
                exposed_tool("small_b", "small_srv__small_b", "Small B"),
            ],
        },
        AcpExposedServer {
            server_name: Some("mixed_srv".into()),
            tools: vec![
                exposed_tool("small_c", "mixed_srv__small_c", "Small C"),
                exposed_tool("huge_a", "mixed_srv__huge_a", &big_a),
            ],
        },
        AcpExposedServer {
            server_name: Some("huge_srv".into()),
            tools: vec![exposed_tool("huge_b", "huge_srv__huge_b", &big_b)],
        },
    ]));
    let original_bytes = total_tool_bytes(&host.servers);

    let loading = McpToolLoading::MetaAntigravityEager;
    let (session, logs) = open_session_with_logs(loading, host).await;
    let names = session.names();
    assert!(names.contains("small_srv"), "{names:?}");
    assert!(names.contains("mixed_srv"), "{names:?}");
    assert!(
        !names.contains("huge_srv"),
        "server with zero eager tools must be omitted: {names:?}"
    );

    let (proxy, proxy_tools) = session
        .find_proxy()
        .await
        .expect("over-budget session must expose a proxy endpoint");
    assert!(!proxy.name.contains("atoma"), "{}", proxy.name);
    assert_eq!(
        session.eager_servers.as_ref().map(Vec::len),
        Some(names.len())
    );

    let mixed_ep = session
        .endpoints
        .iter()
        .find(|e| e.name == "mixed_srv")
        .unwrap();
    let mixed_tools = session.list_tools(mixed_ep).await;
    let mixed_names: Vec<&str> = mixed_tools
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert_eq!(mixed_names, vec!["small_c"]);

    let mut exposed_bytes = 0usize;
    for ep in &session.endpoints {
        for tool in session.list_tools(ep).await {
            exposed_bytes += serde_json::to_vec(&tool).unwrap().len();
        }
    }
    assert!(exposed_bytes < original_bytes);
    assert!(
        exposed_bytes <= AGY_BUDGET_BYTES,
        "exposed tool bytes {exposed_bytes} exceeded {AGY_BUDGET_BYTES}"
    );

    let search_tool = proxy_tools
        .iter()
        .find(|t| t["name"] == "tool_search")
        .unwrap();
    let search_desc = search_tool["description"].as_str().unwrap();
    assert!(search_desc.contains("mixed_srv__huge_a"), "{search_desc}");
    assert!(search_desc.contains("huge_srv__huge_b"), "{search_desc}");

    let call_tool = proxy_tools
        .iter()
        .find(|t| t["name"] == "tool_call")
        .unwrap();
    for tool_def in [search_tool, call_tool] {
        let props = tool_def["inputSchema"]["properties"].as_object().unwrap();
        for (prop_name, prop_schema) in props {
            let untyped = prop_schema.get("type") == Some(&json!("object"))
                && prop_schema.get("properties").is_none();
            assert!(
                !untyped,
                "proxy tool '{}' property '{prop_name}' is untyped object",
                tool_def["name"]
            );
        }
    }
    assert_eq!(
        call_tool["inputSchema"]["properties"]["name"]["type"],
        "string"
    );
    assert_eq!(
        call_tool["inputSchema"]["properties"]["arguments_json"]["type"],
        "string"
    );
    assert!(
        has_budget_warning(&logs),
        "over-budget session must emit a WARN log: {logs}"
    );

    session.shutdown().await;
}

#[tokio::test]
async fn proxy_display_name_avoids_collisions_with_existing_deferred_server() {
    let big = "x".repeat(65_000);
    let host = Arc::new(StubHost::new(vec![
        AcpExposedServer {
            server_name: None,
            tools: vec![exposed_tool("load_skill", "load_skill", "Load skill")],
        },
        AcpExposedServer {
            server_name: Some("builtin".into()),
            tools: vec![exposed_tool("ping", "builtin__ping", "Ping")],
        },
        AcpExposedServer {
            server_name: Some("deferred".into()),
            tools: vec![exposed_tool("big", "deferred__big", &big)],
        },
    ]));

    let session = open_session(McpToolLoading::MetaAntigravityEager, host).await;
    let (proxy, _) = session
        .find_proxy()
        .await
        .expect("over-budget session must expose a proxy endpoint");
    assert_ne!(proxy.name, "deferred");
    assert_ne!(proxy.name, "builtin");
    assert!(!proxy.name.contains("atoma"), "{}", proxy.name);
    assert_eq!(session.names().len(), session.endpoints.len());

    session.shutdown().await;
}

#[tokio::test]
async fn tool_search_lists_all_when_empty_and_filters_without_calling_host() {
    let deploy_desc = format!("Deploy a release artifact {}", "a".repeat(62_000));
    let audit_desc = format!("Inspect audit logs {}", "b".repeat(62_000));
    let host = Arc::new(StubHost::new(vec![
        AcpExposedServer {
            server_name: Some("eager".into()),
            tools: vec![exposed_tool("tiny", "eager__tiny", "Tiny eager tool")],
        },
        AcpExposedServer {
            server_name: Some("alpha".into()),
            tools: vec![exposed_tool(
                "deploy_release",
                "alpha__deploy_release",
                &deploy_desc,
            )],
        },
        AcpExposedServer {
            server_name: Some("beta".into()),
            tools: vec![exposed_tool("audit_logs", "beta__audit_logs", &audit_desc)],
        },
    ]));

    let session = open_session(McpToolLoading::MetaAntigravityEager, host.clone()).await;
    let (proxy, _) = session
        .find_proxy()
        .await
        .expect("over-budget session must expose a proxy endpoint");
    let client = reqwest::Client::new();

    let all = rpc_post(
        &client,
        &proxy,
        "tools/call",
        json!({ "name": "tool_search", "arguments": { "query": "" } }),
    )
    .await;
    assert_eq!(all["result"]["isError"], false);
    let all_text = all["result"]["content"][0]["text"].as_str().unwrap();
    assert!(all_text.contains("alpha__deploy_release"), "{all_text}");
    assert!(all_text.contains("beta__audit_logs"), "{all_text}");
    assert!(!all_text.contains("eager__tiny"), "{all_text}");

    let filtered = rpc_post(
        &client,
        &proxy,
        "tools/call",
        json!({ "name": "tool_search", "arguments": { "query": "deploy" } }),
    )
    .await;
    assert_eq!(filtered["result"]["isError"], false);
    let filtered_text = filtered["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        filtered_text.contains("alpha__deploy_release"),
        "{filtered_text}"
    );
    assert!(filtered_text.contains("inputSchema"), "{filtered_text}");
    assert!(filtered_text.contains("target_field"), "{filtered_text}");
    assert!(
        !filtered_text.contains("beta__audit_logs"),
        "{filtered_text}"
    );

    let missing = rpc_post(
        &client,
        &proxy,
        "tools/call",
        json!({ "name": "tool_search", "arguments": { "query": "nonexistent" } }),
    )
    .await;
    assert_eq!(missing["result"]["isError"], false);

    assert_eq!(host.call_count.load(Ordering::SeqCst), 0);
    assert!(host.flushed_calls.lock().unwrap().is_empty());

    session.shutdown().await;
}

#[tokio::test]
async fn tool_call_delegates_nested_args_images_and_flushes_hook() {
    let big = "x".repeat(65_000);
    let host = Arc::new(StubHost::new(vec![AcpExposedServer {
        server_name: Some("defer".into()),
        tools: vec![exposed_tool("big", "defer__big", &big)],
    }]));
    host.images
        .lock()
        .unwrap()
        .push(json!({"data": "aGVsbG8=", "mimeType": "image/png"}));

    let session = open_session(McpToolLoading::MetaAntigravityEager, host.clone()).await;
    let (proxy, _) = session
        .find_proxy()
        .await
        .expect("over-budget session must expose a proxy endpoint");
    let client = reqwest::Client::new();

    let nested = json!({
        "target_field": "ok",
        "nested": { "items": [1, { "flag": true }] }
    });
    let resp = rpc_post(
        &client,
        &proxy,
        "tools/call",
        json!({
            "name": "tool_call",
            "arguments": {
                "name": "defer__big",
                "arguments_json": nested.to_string(),
            }
        }),
    )
    .await;
    assert_eq!(resp["result"]["isError"], false);
    let content = resp["result"]["content"].as_array().unwrap();
    assert_eq!(content.len(), 2);
    assert_eq!(content[1]["type"], "image");
    assert_eq!(content[1]["data"], "aGVsbG8=");
    assert_eq!(content[1]["mimeType"], "image/png");
    assert_eq!(
        host.last_canonical.lock().unwrap().as_deref(),
        Some("defer__big")
    );
    assert_eq!(host.last_args.lock().unwrap().as_ref(), Some(&nested));
    assert_eq!(*host.flushed_calls.lock().unwrap(), vec![0]);

    session.shutdown().await;
}

#[tokio::test]
async fn tool_call_rejects_invalid_json_non_object_and_non_deferred_targets() {
    let big = "x".repeat(65_000);
    let host = Arc::new(StubHost::new(vec![
        AcpExposedServer {
            server_name: Some("eager".into()),
            tools: vec![exposed_tool("small", "eager__small", "Small")],
        },
        AcpExposedServer {
            server_name: Some("defer".into()),
            tools: vec![exposed_tool("big", "defer__big", &big)],
        },
    ]));

    let session = open_session(McpToolLoading::MetaAntigravityEager, host.clone()).await;
    let (proxy, _) = session
        .find_proxy()
        .await
        .expect("over-budget session must expose a proxy endpoint");
    let client = reqwest::Client::new();

    for bad_args in ["{broken", "[1, 2, 3]"] {
        let resp = rpc_post(
            &client,
            &proxy,
            "tools/call",
            json!({
                "name": "tool_call",
                "arguments": {
                    "name": "defer__big",
                    "arguments_json": bad_args,
                }
            }),
        )
        .await;
        assert_eq!(resp["result"]["isError"], true, "{bad_args}");
        let text = resp["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("inputSchema"), "{text}");
        assert!(text.contains("target_field"), "{text}");
    }

    let forbidden = ["tool_search", "tool_call", "eager__small", "missing__tool"];
    for target in forbidden {
        let resp = rpc_post(
            &client,
            &proxy,
            "tools/call",
            json!({
                "name": "tool_call",
                "arguments": {
                    "name": target,
                    "arguments_json": "{}",
                }
            }),
        )
        .await;
        assert_eq!(resp["result"]["isError"], true, "{target}");
    }

    assert_eq!(host.call_count.load(Ordering::SeqCst), 0);
    session.shutdown().await;
}

#[tokio::test]
async fn tiny_effective_budget_defers_all_tools_and_still_exposes_proxy() {
    let big = "x".repeat(65_000);
    let host = Arc::new(StubHost::new(vec![
        AcpExposedServer {
            server_name: Some("alpha".into()),
            tools: vec![exposed_tool("one", "alpha__one", &big)],
        },
        AcpExposedServer {
            server_name: Some("beta".into()),
            tools: vec![exposed_tool("two", "beta__two", &big)],
        },
    ]));

    let session = open_session(McpToolLoading::MetaAntigravityEager, host).await;
    assert_eq!(session.endpoints.len(), 1);
    let (proxy, _) = session
        .find_proxy()
        .await
        .expect("proxy endpoint must remain");
    let client = reqwest::Client::new();

    let all = rpc_post(
        &client,
        &proxy,
        "tools/call",
        json!({ "name": "tool_search", "arguments": { "query": "" } }),
    )
    .await;
    assert_eq!(all["result"]["isError"], false);
    let text = all["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("alpha__one"), "{text}");
    assert!(text.contains("beta__two"), "{text}");

    session.shutdown().await;
}

#[tokio::test]
async fn tool_search_summarizes_long_catalog_description_and_finds_tools() {
    let tools: Vec<AcpExposedTool> = (0..80)
        .map(|i| {
            let name = format!("tool_{i:02}");
            let canonical = format!("srv__{name}");
            let pad = if matches!(i, 0 | 5 | 79) {
                2_500
            } else {
                2_000
            };
            let desc = format!("Deferred tool {i:02} {}", "d".repeat(pad));
            exposed_tool(&name, &canonical, &desc)
        })
        .collect();
    let host = Arc::new(StubHost::new(vec![AcpExposedServer {
        server_name: Some("srv".into()),
        tools,
    }]));

    let session = open_session(McpToolLoading::MetaAntigravityEager, host).await;
    let (proxy, proxy_tools) = session
        .find_proxy()
        .await
        .expect("over-budget session must expose a proxy endpoint");
    let search_def = proxy_tools
        .iter()
        .find(|t| t["name"] == "tool_search")
        .unwrap();
    let desc = search_def["description"].as_str().unwrap();
    assert!(
        desc.len() < 4_000,
        "tool_search description must stay bounded, got {} bytes",
        desc.len()
    );

    let client = reqwest::Client::new();
    let all = rpc_post(
        &client,
        &proxy,
        "tools/call",
        json!({ "name": "tool_search", "arguments": { "query": "" } }),
    )
    .await;
    assert_eq!(all["result"]["isError"], false);
    let all_text = all["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        all_text.len() <= 40_000,
        "tool_search empty query response too large: {} bytes",
        all_text.len()
    );
    assert!(all_text.contains("srv__tool_00"), "{all_text}");
    assert!(all_text.contains("srv__tool_79"), "{all_text}");

    let found = rpc_post(
        &client,
        &proxy,
        "tools/call",
        json!({ "name": "tool_search", "arguments": { "query": "tool_05" } }),
    )
    .await;
    assert_eq!(found["result"]["isError"], false);
    let found_text = found["result"]["content"][0]["text"].as_str().unwrap();
    assert!(found_text.contains("srv__tool_05"), "{found_text}");
    assert!(found_text.contains("inputSchema"), "{found_text}");

    session.shutdown().await;
}

#[tokio::test]
async fn permission_allows_only_proxy_exact_names_and_rejects_call_mcp_tool_and_deferred_tools() {
    let big = "x".repeat(65_000);
    let host = Arc::new(StubHost::new(vec![
        AcpExposedServer {
            server_name: Some("eager".into()),
            tools: vec![exposed_tool("small", "eager__small", "Small")],
        },
        AcpExposedServer {
            server_name: Some("defer".into()),
            tools: vec![exposed_tool("big", "defer__big", &big)],
        },
    ]));

    let mut session = open_session(McpToolLoading::MetaAntigravityEager, host).await;
    let (proxy, _) = session
        .find_proxy()
        .await
        .expect("over-budget session must expose a proxy endpoint");
    let proxy_name = proxy.name;

    let cases = [
        (format!("mcp_{proxy_name}_tool_search"), "allow_once"),
        (format!("mcp_{proxy_name}_tool_call"), "allow_once"),
        ("call_mcp_tool".to_string(), "reject_once"),
        ("mcp_defer_big".to_string(), "reject_once"),
        (format!("mcp_{proxy_name}_other"), "reject_once"),
        (format!("mcp_{proxy_name}x_tool_call"), "reject_once"),
        ("mcp_eager_tool_call".to_string(), "reject_once"),
    ];
    let names_body: String = cases.iter().map(|(n, _)| format!("{n}\n")).collect();
    std::fs::write(&session.perm_names_path, names_body).unwrap();

    let (_cancel_tx, cancel_rx) = watch::channel(false);
    let mut observer = NoopObserver;
    session
        .handle
        .run_prompt(
            vec![AcpPromptBlock::Text("probe".into())],
            &mut observer,
            cancel_rx,
        )
        .await
        .unwrap();

    let raw_results = std::fs::read_to_string(&session.perm_results_path).unwrap();
    let decisions: HashMap<String, String> = raw_results
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(name, json_line)| {
            let parsed: Value = serde_json::from_str(json_line).unwrap();
            let raw_id = parsed["result"]["outcome"]["optionId"]
                .as_str()
                .unwrap_or("");
            (name.to_string(), raw_id.to_string())
        })
        .collect();

    for (name, expected) in cases {
        let actual = decisions.get(&name).map(String::as_str);
        assert_eq!(actual, Some(expected), "permission outcome for {name}");
    }

    session.shutdown().await;
}
