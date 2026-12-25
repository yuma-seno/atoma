//! Codex (`codex-acp` / `codex`) CLI provider routed exclusively through ACP.

use crate::domain::ports::{
    AcpAgentPort, AcpSessionHandle, AcpSessionSpec, AcpToolHost, DeltaHandler, LlmPort, LlmResponse,
};
use crate::domain::session::{Message, ProviderSession};
use crate::infra::acp::{
    self, AcpLaunchConfig, McpToolLoading, StateSyncCallback, SystemPromptWiring, UsageReporting,
};
use crate::infra::cli_env::{self, IsolatedHome};
use crate::infra::credentials::Credentials;
use anyhow::{bail, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub const NAME: &str = "codex";
pub const DEFAULT_BINARY: &str = "codex";
pub const BINARY_VAR: &str = "ATOMA_CODEX_BIN";
pub const ACP_BINARY_VAR: &str = "ATOMA_CODEX_ACP_BIN";
pub const DEFAULT_ACP_BINARY: &str = "codex-acp";
pub const API_KEY_VAR: &str = "CODEX_API_KEY";

const SESSIONS_DIR: &str = "sessions";
const AUTH_FILE: &str = "auth.json";
const THREAD_KEY: &str = "thread_id";
const COVERS_KEY: &str = "covers";
const FILES_KEY: &str = "thread_files";

#[derive(Debug, Clone)]
pub enum Auth {
    ApiKey(String),
    Local { source: PathBuf },
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ThreadFile {
    path: String,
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

pub fn auth(credentials: &Credentials) -> Result<Auth> {
    if let Some(key) = credentials
        .get(API_KEY_VAR)
        .filter(|s| !s.trim().is_empty())
    {
        return Ok(Auth::ApiKey(key));
    }
    if let Some(source) = codex_home_dir()
        .map(|d| d.join(AUTH_FILE))
        .filter(|p| p.is_file())
    {
        return Ok(Auth::Local { source });
    }
    Ok(Auth::None)
}

pub fn local_login() -> bool {
    codex_home_dir().is_some_and(|d| d.join(AUTH_FILE).is_file())
}

fn codex_home_dir() -> Option<PathBuf> {
    if let Ok(explicit) = std::env::var("CODEX_HOME") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    crate::infra::llm::home_dir().map(|h| h.join(".codex"))
}

pub struct CodexClient {
    binary: String,
    acp_binary: String,
    credential: Auth,
    _ceiling: Duration,
}

impl CodexClient {
    pub fn new(binary: String, credential: Auth, ceiling: Duration) -> Self {
        let acp_binary = acp_binary_from(std::env::var(ACP_BINARY_VAR).ok().as_deref());
        Self {
            binary,
            acp_binary,
            credential,
            _ceiling: ceiling,
        }
    }

    /// Codex session config suppressing all built-in tools and auto-compaction so
    /// Atoma retains 100% control via its MCP bridge and `context_limit`.
    fn codex_config_json() -> Value {
        json!({
            "sandbox_mode": "read-only",
            "web_search": "disabled",
            "model_auto_compact_token_limit": 999_999_999u64,
            "features": {
                "shell_tool": false,
                "unified_exec": false,
                "apps": false,
                "computer_use": false,
                "browser_use": false,
                "browser_use_external": false,
                "browser_use_full_cdp_access": false,
                "view_image": false,
                "sleep_tool": false,
                "daemon_auto_start": false
            }
        })
    }

    fn build_launch_config(
        &self,
        resume_state: Option<&ProviderSession>,
    ) -> Result<AcpLaunchConfig> {
        let cwd = cli_env::strip_unc_prefix(&std::env::current_dir()?);
        let home = IsolatedHome::new()?;

        let mut env = HashMap::new();
        home.apply_to_env(&mut env);
        env.insert(
            "CODEX_HOME".to_string(),
            home.path().to_string_lossy().into_owned(),
        );
        env.insert("INITIAL_AGENT_MODE".to_string(), "read-only".to_string());
        env.insert("NO_BROWSER".to_string(), "1".to_string());
        env.insert(
            "CODEX_CONFIG".to_string(),
            Self::codex_config_json().to_string(),
        );

        if self.binary != DEFAULT_BINARY {
            env.insert("CODEX_PATH".to_string(), self.binary.clone());
        }

        let mut allowed_credentials = Vec::new();
        let mut local_auth_sync: Option<(PathBuf, Vec<u8>)> = None;
        match &self.credential {
            Auth::ApiKey(key) => {
                env.insert(API_KEY_VAR.to_string(), key.clone());
                allowed_credentials.push(API_KEY_VAR);
            }
            Auth::Local { source } => {
                if let Ok(before) = std::fs::read(source) {
                    cli_env::write_private(&home.path().join(AUTH_FILE), &before)?;
                    local_auth_sync = Some((source.clone(), before));
                }
            }
            Auth::None => {}
        }

        let mut resume_session_id = None;
        if let Some(ps) = resume_state.filter(|ps| ps.provider == NAME) {
            if let Some(files) = ps
                .state
                .get(FILES_KEY)
                .and_then(|v| serde_json::from_value::<Vec<ThreadFile>>(v.clone()).ok())
            {
                for f in files {
                    let rel = cli_env::inside_home(&f.path)?;
                    if rel.starts_with(SESSIONS_DIR) {
                        cli_env::write_private(&home.path().join(rel), f.contents.as_bytes())?;
                    }
                }
                resume_session_id = ps
                    .state
                    .get(THREAD_KEY)
                    .and_then(Value::as_str)
                    .map(str::to_string);
            }
        }

        let state_sync: StateSyncCallback = Arc::new(move |session_id, home_path, covered| {
            let home = home_path?;
            if let Some((source, before)) = &local_auth_sync {
                if let Ok(now) = std::fs::read(home.join(AUTH_FILE)) {
                    if now != *before && !now.is_empty() {
                        let _ = cli_env::write_private(source, &now);
                    }
                }
            }
            let files = collect_thread_files(home, session_id);
            Some(ProviderSession {
                provider: NAME.to_string(),
                state: json!({
                    THREAD_KEY: session_id,
                    COVERS_KEY: covered,
                    FILES_KEY: files,
                }),
            })
        });

        Ok(AcpLaunchConfig {
            provider_name: NAME,
            binary: self.acp_binary.clone(),
            args: Vec::new(),
            allowed_credential_vars: allowed_credentials,
            extra_env: env,
            cwd,
            system_prompt_wiring: SystemPromptWiring::Append,
            mcp_tool_loading: McpToolLoading::AgentDefault,
            new_session_meta: Map::new(),
            extra_config_options: vec![("mode".to_string(), "read-only".to_string())],
            usage_reporting: UsageReporting::PerTurn,
            tolerate_unlisted_model_option: false,
            isolated_home: Some(home),
            resume_session_id,
            state_sync: Some(state_sync),
        })
    }
}

fn collect_thread_files(home: &Path, thread_id: &str) -> Vec<ThreadFile> {
    let root = home.join(SESSIONS_DIR);
    let mut found = Vec::new();
    walk_sessions(&root, &root, thread_id, &mut found);
    found
}

fn walk_sessions(root: &Path, dir: &Path, thread_id: &str, found: &mut Vec<ThreadFile>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_sessions(root, &path, thread_id, found);
        } else if entry.file_name().to_string_lossy().contains(thread_id) {
            if let (Ok(contents), Ok(rel)) =
                (std::fs::read_to_string(&path), path.strip_prefix(root))
            {
                found.push(ThreadFile {
                    path: Path::new(SESSIONS_DIR)
                        .join(rel)
                        .to_string_lossy()
                        .replace('\\', "/"),
                    contents,
                });
            }
        }
    }
}

#[async_trait]
impl AcpAgentPort for CodexClient {
    fn provider_name(&self) -> &'static str {
        NAME
    }

    async fn start_session(
        &self,
        spec: AcpSessionSpec,
        host: Arc<dyn AcpToolHost>,
    ) -> Result<Box<dyn AcpSessionHandle>> {
        let cfg = self.build_launch_config(spec.resume_state.as_ref())?;
        acp::start_subprocess_session(cfg, spec, host).await
    }

    async fn summarize_compaction(&self, model: &str, messages: &[Message]) -> Result<LlmResponse> {
        let mut cfg = self.build_launch_config(None)?;
        cfg.system_prompt_wiring = SystemPromptWiring::None;
        acp::summarize_outside_session(cfg, model, messages).await
    }
}

#[async_trait]
impl LlmPort for CodexClient {
    async fn chat_completion(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[Value]>,
        _extra_body: &HashMap<String, Value>,
    ) -> Result<LlmResponse> {
        bail!("codex runs through ACP; call AcpAgentPort::start_session via runner")
    }

    async fn chat_completion_streaming(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[Value]>,
        _extra_body: &HashMap<String, Value>,
        _on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        bail!("codex runs through ACP; call AcpAgentPort::start_session via runner")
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
    fn binary_defaults_and_honors_override() {
        assert_eq!(binary_from(None), DEFAULT_BINARY);
        assert_eq!(binary_from(Some("  ")), DEFAULT_BINARY);
        assert_eq!(binary_from(Some("/opt/codex")), "/opt/codex");
    }

    #[test]
    fn codex_config_disables_builtin_execution_and_autocompact() {
        let cfg = CodexClient::codex_config_json();
        assert_eq!(cfg["sandbox_mode"], "read-only");
        assert_eq!(cfg["web_search"], "disabled");
        assert_eq!(cfg["features"]["shell_tool"], false);
        assert_eq!(cfg["features"]["unified_exec"], false);
    }
}
