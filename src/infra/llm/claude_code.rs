//! Claude Code (`claude-agent-acp` / `claude`) CLI provider routed exclusively through ACP.

use crate::domain::ports::{
    AcpAgentPort, AcpExposedServer, AcpSessionHandle, AcpSessionSpec, AcpToolHost, DeltaHandler,
    LlmPort, LlmResponse,
};
use crate::domain::session::{Message, ProviderSession};
use crate::infra::acp::{
    self, AcpLaunchConfig, McpToolLoading, StateSyncCallback, SystemPromptWiring,
    TurnFailureReporting, UsageReporting,
};
use crate::infra::cli_env::{self, IsolatedHome};
use crate::infra::credentials::Credentials;
use anyhow::{bail, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub const NAME: &str = "claude-code";
pub const DEFAULT_BINARY: &str = "claude";
pub const BINARY_VAR: &str = "ATOMA_CLAUDE_BIN";
pub const ACP_BINARY_VAR: &str = "ATOMA_CLAUDE_ACP_BIN";
pub const DEFAULT_ACP_BINARY: &str = "claude-agent-acp";
pub const API_KEY_VAR: &str = "ANTHROPIC_API_KEY";
pub const OAUTH_VAR: &str = "CLAUDE_CODE_OAUTH_TOKEN";

/// Disables Claude Code's own auto-mode classifier. Atoma's boundary is the built-in
/// tool ban plus the ACP MCP allow-list (`is_mcp_permission_allowed`) and tool-server ACLs.
const BYPASS_MODE: &str = "bypassPermissions";
const CONFIG_DIR_VAR: &str = "CLAUDE_CONFIG_DIR";
const CREDENTIALS_FILE: &str = ".credentials.json";
const SESSION_ID_KEY: &str = "session_id";
const COVERS_KEY: &str = "covers";
const TOOLS_HASH_KEY: &str = "tools_hash";
const TRANSCRIPT_KEY: &str = "transcript";
const TRANSCRIPT_PATH_KEY: &str = "transcript_path";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredTranscript {
    rel_path: String,
    contents: String,
}

pub fn binary_from(raw: Option<&str>) -> String {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| DEFAULT_BINARY.to_string())
}

fn acp_binary_from(raw: Option<&str>) -> String {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| DEFAULT_ACP_BINARY.to_string())
}

pub fn auth(credentials: &Credentials) -> Option<(&'static str, String)> {
    credentials
        .get(OAUTH_VAR)
        .filter(|v| !v.trim().is_empty())
        .map(|v| (OAUTH_VAR, v))
}

pub fn local_login() -> bool {
    config_dir_from(
        std::env::var(CONFIG_DIR_VAR).ok().as_deref(),
        crate::infra::llm::home_dir().as_deref(),
    )
    .is_some_and(|dir| local_login_in(&dir))
}

fn local_login_in(config_dir: &Path) -> bool {
    config_dir.join(CREDENTIALS_FILE).is_file()
}

fn config_dir_from(raw: Option<&str>, home: Option<&Path>) -> Option<PathBuf> {
    match raw.map(str::trim) {
        Some(val) if !val.is_empty() => Some(PathBuf::from(val)),
        _ => home.map(|h| h.join(".claude")),
    }
}

pub struct ClaudeCodeClient {
    binary: String,
    acp_binary: String,
    credential: Option<(&'static str, String)>,
    _ceiling: Duration,
}

impl ClaudeCodeClient {
    pub fn new(
        binary: String,
        credential: Option<(&'static str, String)>,
        ceiling: Duration,
    ) -> Self {
        let acp_binary = acp_binary_from(std::env::var(ACP_BINARY_VAR).ok().as_deref());
        Self {
            binary,
            acp_binary,
            credential,
            _ceiling: ceiling,
        }
    }

    fn build_launch_config(
        &self,
        model: &str,
        resume_state: Option<&ProviderSession>,
        tools_hash: String,
    ) -> Result<AcpLaunchConfig> {
        let cwd = cli_env::strip_unc_prefix(&std::env::current_dir()?);
        let home = IsolatedHome::new()?;
        let isolated_config_dir = home.path().join(".claude-config");
        std::fs::create_dir_all(&isolated_config_dir)?;

        let mut env = HashMap::new();
        home.apply_to_env(&mut env);
        env.insert(
            CONFIG_DIR_VAR.to_string(),
            isolated_config_dir.to_string_lossy().into_owned(),
        );
        // Disable Claude Code auto/idle compaction so Atoma's `context_limit` +
        // `before_compaction` hooks govern compaction exclusively.
        env.insert("DISABLE_COMPACT".to_string(), "1".to_string());
        env.insert("DISABLE_AUTO_COMPACT".to_string(), "1".to_string());

        // `claude-agent-acp` only offers `bypassPermissions` when not running as root
        // unless `IS_SANDBOX` is set; without it the mode option is missing and the
        // session stays in the default `auto` mode, whose classifier pre-denies MCP
        // calls before `session/request_permission` reaches Atoma.
        env.insert("IS_SANDBOX".to_string(), "1".to_string());

        if self.binary != DEFAULT_BINARY {
            env.insert("CLAUDE_CODE_EXECUTABLE".to_string(), self.binary.clone());
        }

        let mut allowed_credentials = Vec::new();
        let mut custom_gateway = false;
        if let Some((var, val)) = &self.credential {
            env.insert((*var).to_string(), val.clone());
            allowed_credentials.push(*var);
        } else {
            // Preserve local OAuth file login if present without inheriting personal
            // CLAUDE.md, hooks, plugins, or user MCP servers.
            if let Some(real_cfg) = config_dir_from(
                std::env::var(CONFIG_DIR_VAR).ok().as_deref(),
                crate::infra::llm::home_dir().as_deref(),
            ) {
                let creds_src = real_cfg.join(CREDENTIALS_FILE);
                if creds_src.is_file() {
                    if let Ok(bytes) = std::fs::read(&creds_src) {
                        cli_env::write_private(
                            &isolated_config_dir.join(CREDENTIALS_FILE),
                            &bytes,
                        )?;
                    }
                }
            }
            if std::env::var("ANTHROPIC_BASE_URL")
                .ok()
                .is_some_and(|v| !v.trim().is_empty())
            {
                custom_gateway = true;
                env.insert(API_KEY_VAR.to_string(), String::new());
                if !model.is_empty() {
                    env.insert("ANTHROPIC_MODEL".to_string(), model.to_string());
                }
            }
        }

        let mut resume_session_id = None;
        // A resumed CLI session keeps showing the model the tool definitions it was
        // created with, whatever the bridge serves now, so only a session created
        // with these ones is resumed.
        let resumable = resume_state.filter(|ps| {
            ps.provider == NAME
                && ps.state.get(TOOLS_HASH_KEY).and_then(Value::as_str) == Some(&tools_hash)
        });
        if let Some(ps) = resumable {
            if let (Some(sid), Some(rel_raw), Some(contents)) = (
                ps.state.get(SESSION_ID_KEY).and_then(Value::as_str),
                ps.state.get(TRANSCRIPT_PATH_KEY).and_then(Value::as_str),
                ps.state.get(TRANSCRIPT_KEY).and_then(Value::as_str),
            ) {
                let rel = cli_env::inside_home(rel_raw)?;
                cli_env::write_private(&isolated_config_dir.join(rel), contents.as_bytes())?;
                resume_session_id = Some(sid.to_string());
            }
        }

        let state_sync: StateSyncCallback = Arc::new(move |session_id, home_path, covered| {
            let home = home_path?;
            let cfg_dir = home.join(".claude-config");
            let found = find_transcript_file(&cfg_dir, &cfg_dir, session_id);
            Some(ProviderSession {
                provider: NAME.to_string(),
                state: json!({
                    SESSION_ID_KEY: session_id,
                    COVERS_KEY: covered,
                    TOOLS_HASH_KEY: tools_hash,
                    TRANSCRIPT_PATH_KEY: found.as_ref().map(|t| t.rel_path.clone()),
                    TRANSCRIPT_KEY: found.as_ref().map(|t| t.contents.clone()),
                }),
            })
        });

        let mut meta = Map::new();
        // Eliminates 100% of Claude Code built-in tools cleanly in `claude-agent-acp`.
        meta.insert("disableBuiltInTools".to_string(), json!(true));
        // The working directory is an untrusted checkout, and the adapter's default sources
        // include its `.claude/settings.json`, whose hooks run commands as this user. This
        // stops the CLI only: the adapter still reads that file through its own
        // `SettingsManager`.
        meta.insert(
            "claudeCode".to_string(),
            json!({ "options": { "settingSources": [] } }),
        );

        Ok(AcpLaunchConfig {
            provider_name: NAME,
            binary: self.acp_binary.clone(),
            args: Vec::new(),
            allowed_credential_vars: allowed_credentials,
            extra_env: env,
            cwd,
            system_prompt_wiring: SystemPromptWiring::Override,
            mcp_tool_loading: McpToolLoading::AgentDefault,
            new_session_meta: meta,
            extra_config_options: vec![("mode".to_string(), BYPASS_MODE.to_string())],
            turn_failure_reporting: TurnFailureReporting::RpcError,
            usage_reporting: UsageReporting::PerTurn,
            tolerate_unlisted_model_option: custom_gateway,
            isolated_home: Some(home),
            resume_session_id,
            state_sync: Some(state_sync),
        })
    }
}

/// A digest of what the tool bridge advertises. The order of tools and of schema
/// keys is left out, so a server that lists them differently does not cost a session.
fn hash_tool_definitions(servers: &[AcpExposedServer]) -> String {
    let definitions: BTreeMap<_, _> = servers
        .iter()
        .flat_map(|server| {
            server.tools.iter().map(|tool| {
                (
                    (&server.server_name, &tool.advertised_name),
                    (&tool.description, sort_keys(&tool.input_schema)),
                )
            })
        })
        .collect();
    let bytes = json!(definitions.into_iter().collect::<Vec<_>>()).to_string();
    ring::digest::digest(&ring::digest::SHA256, bytes.as_bytes())
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn sort_keys(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<_, _> = map.iter().map(|(k, v)| (k, sort_keys(v))).collect();
            json!(sorted)
        }
        Value::Array(items) => items.iter().map(sort_keys).collect(),
        other => other.clone(),
    }
}

fn find_transcript_file(root: &Path, dir: &Path, session_id: &str) -> Option<StoredTranscript> {
    let entries = std::fs::read_dir(dir).ok()?;
    let target_name = format!("{session_id}.jsonl");
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if let Some(hit) = find_transcript_file(root, &p, session_id) {
                return Some(hit);
            }
        } else if entry.file_name().to_string_lossy() == target_name {
            if let (Ok(contents), Ok(rel)) = (std::fs::read_to_string(&p), p.strip_prefix(root)) {
                return Some(StoredTranscript {
                    rel_path: rel.to_string_lossy().replace('\\', "/"),
                    contents,
                });
            }
        }
    }
    None
}

#[async_trait]
impl AcpAgentPort for ClaudeCodeClient {
    fn provider_name(&self) -> &'static str {
        NAME
    }

    async fn start_session(
        &self,
        spec: AcpSessionSpec,
        host: Arc<dyn AcpToolHost>,
    ) -> Result<Box<dyn AcpSessionHandle>> {
        let cfg = self.build_launch_config(
            &spec.model,
            spec.resume_state.as_ref(),
            hash_tool_definitions(&host.servers()),
        )?;
        acp::start_subprocess_session(cfg, spec, host).await
    }

    async fn summarize_compaction(&self, model: &str, messages: &[Message]) -> Result<LlmResponse> {
        // A summary offers no tools and its session is not saved.
        let mut cfg = self.build_launch_config(model, None, String::new())?;
        cfg.system_prompt_wiring = SystemPromptWiring::None;
        acp::summarize_outside_session(cfg, model, messages, None).await
    }
}

#[async_trait]
impl LlmPort for ClaudeCodeClient {
    async fn chat_completion(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[Value]>,
        _extra_body: &HashMap<String, Value>,
    ) -> Result<LlmResponse> {
        bail!("claude-code runs through ACP; call AcpAgentPort::start_session via runner")
    }

    async fn chat_completion_streaming(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[Value]>,
        _extra_body: &HashMap<String, Value>,
        _on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        bail!("claude-code runs through ACP; call AcpAgentPort::start_session via runner")
    }

    async fn chat_completion_outside_session(
        &self,
        model: &str,
        messages: &[Message],
        _tools: Option<&[Value]>,
        _extra_body: &HashMap<String, Value>,
        _on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        self.summarize_compaction(model, messages).await
    }

    fn as_acp_agent(&self) -> Option<&dyn AcpAgentPort> {
        Some(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_login_checks_credentials_file_inside_config_dir() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = dir.path().join("config");
        assert!(!local_login_in(&cfg));
        std::fs::create_dir_all(&cfg).unwrap();
        std::fs::write(cfg.join(CREDENTIALS_FILE), "{}").unwrap();
        assert!(local_login_in(&cfg));
    }

    #[test]
    fn launch_config_disables_provider_auto_classifier() {
        let client = ClaudeCodeClient::new(
            DEFAULT_BINARY.to_string(),
            Some((OAUTH_VAR, "tok".to_string())),
            Duration::from_secs(1),
        );
        let cfg = client.build_launch_config("", None, String::new()).unwrap();
        assert_eq!(
            cfg.extra_config_options,
            vec![("mode".to_string(), "bypassPermissions".to_string())]
        );
        assert_eq!(
            cfg.extra_env.get("IS_SANDBOX").map(String::as_str),
            Some("1")
        );
    }

    #[cfg(unix)]
    mod resuming {
        use super::*;
        use crate::domain::ports::{AcpExposedServer, AcpExposedTool, BridgedToolResult};
        use std::sync::Mutex;

        struct Tools(Mutex<Vec<AcpExposedServer>>);

        #[async_trait]
        impl AcpToolHost for Tools {
            fn servers(&self) -> Vec<AcpExposedServer> {
                self.0.lock().unwrap().clone()
            }
            async fn call_tool(&self, _name: &str, _args: &Value) -> BridgedToolResult {
                unreachable!("no prompt is sent")
            }
            fn on_response_flushed(&self, _remaining: usize) {}
        }

        fn definitions(required: &[&str]) -> Vec<AcpExposedServer> {
            vec![AcpExposedServer {
                server_name: Some("github".to_string()),
                tools: vec![AcpExposedTool {
                    advertised_name: "create_root_issue".to_string(),
                    canonical_name: "github__create_root_issue".to_string(),
                    description: "File an issue.".to_string(),
                    input_schema: json!({"type": "object", "required": required}),
                }],
            }]
        }

        fn tools(required: &[&str]) -> Arc<Tools> {
            Arc::new(Tools(Mutex::new(definitions(required))))
        }

        /// Open a session, then save it. Returns whether it was resumed and the record.
        async fn run(
            host: Arc<Tools>,
            saved: Option<ProviderSession>,
            during: impl FnOnce(),
        ) -> (bool, ProviderSession) {
            let mut client = ClaudeCodeClient::new(
                DEFAULT_BINARY.to_string(),
                Some((OAUTH_VAR, "tok".to_string())),
                Duration::from_secs(1),
            );
            client.acp_binary = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/fake_claude_agent_acp.sh"
            )
            .to_string();
            let spec = AcpSessionSpec {
                model: String::new(),
                system_prompt: String::new(),
                resume_state: saved,
            };
            let handle = client.start_session(spec, host).await.unwrap();
            let resumed = handle.did_resume();
            during();
            (resumed, handle.shutdown(1).await.unwrap())
        }

        #[tokio::test]
        async fn unchanged_tool_definitions_resume_the_session() {
            let (_, saved) = run(tools(&["title"]), None, || {}).await;
            let (resumed, saved) = run(tools(&["title"]), Some(saved), || {}).await;
            assert!(resumed);
            let (resumed, _) = run(tools(&["title"]), Some(saved), || {}).await;
            assert!(resumed);
        }

        #[tokio::test]
        async fn changed_tool_definitions_start_a_new_session() {
            let (_, saved) = run(tools(&["title"]), None, || {}).await;
            let (resumed, saved) = run(tools(&["title", "defect"]), Some(saved), || {}).await;
            assert!(!resumed);
            let (resumed, _) = run(tools(&["title", "defect"]), Some(saved), || {}).await;
            assert!(resumed);
        }

        #[tokio::test]
        async fn the_order_of_tools_and_schema_keys_is_not_a_change() {
            let listed = |names: [&str; 2], schema: &str| {
                let mut servers = definitions(&[]);
                let mut tool = servers[0].tools[0].clone();
                tool.input_schema = serde_json::from_str(schema).unwrap();
                servers[0].tools = names
                    .map(|name| AcpExposedTool {
                        advertised_name: name.to_string(),
                        ..tool.clone()
                    })
                    .to_vec();
                Arc::new(Tools(Mutex::new(servers)))
            };
            let one = listed(["create_root_issue", "get_issue"], r#"{"a":1,"b":2}"#);
            let two = listed(["get_issue", "create_root_issue"], r#"{"b":2,"a":1}"#);
            let (_, saved) = run(one, None, || {}).await;
            let (resumed, _) = run(two, Some(saved), || {}).await;
            assert!(resumed);
        }

        /// A record saved before definitions were tracked says nothing about what
        /// the model was shown.
        #[tokio::test]
        async fn a_record_that_does_not_say_its_tool_definitions_is_not_resumed() {
            let saved = ProviderSession {
                provider: NAME.to_string(),
                state: json!({
                    SESSION_ID_KEY: "fake-session",
                    COVERS_KEY: 1,
                    TRANSCRIPT_PATH_KEY: "projects/p/fake-session.jsonl",
                    TRANSCRIPT_KEY: "{}\n",
                }),
            };
            let (resumed, _) = run(tools(&["title"]), Some(saved), || {}).await;
            assert!(!resumed);
        }

        /// The record names what the session was opened with, not what the tools
        /// had become by the time it was saved.
        #[tokio::test]
        async fn definitions_changed_during_a_run_take_effect_in_the_next_one() {
            let host = tools(&["title"]);
            let (_, saved) = run(host.clone(), None, || {
                *host.0.lock().unwrap() = definitions(&["title", "defect"]);
            })
            .await;
            let (resumed, _) = run(tools(&["title", "defect"]), Some(saved), || {}).await;
            assert!(!resumed);
        }
    }

    #[test]
    fn launch_config_loads_no_filesystem_settings() {
        let client = ClaudeCodeClient::new(
            DEFAULT_BINARY.to_string(),
            Some((OAUTH_VAR, "tok".to_string())),
            Duration::from_secs(1),
        );
        let cfg = client.build_launch_config("", None, String::new()).unwrap();
        assert_eq!(
            cfg.new_session_meta["claudeCode"]["options"]["settingSources"],
            json!([])
        );
    }

    #[test]
    fn binary_defaults_and_honors_override() {
        assert_eq!(binary_from(None), DEFAULT_BINARY);
        assert_eq!(binary_from(Some("  ")), DEFAULT_BINARY);
        assert_eq!(
            binary_from(Some("/usr/local/bin/claude")),
            "/usr/local/bin/claude"
        );
    }
}
