//! Codex (`codex-acp` / `codex`) CLI provider routed exclusively through ACP.

use crate::domain::ports::{
    AcpAgentPort, AcpSessionHandle, AcpSessionSpec, AcpToolHost, DeltaHandler, LlmPort, LlmResponse,
};
use crate::domain::session::{Message, ProviderSession};
use crate::infra::acp::{
    self, AcpLaunchConfig, McpToolLoading, StateSyncCallback, SystemPromptWiring,
    TurnFailureReporting, UsageReporting,
};
use crate::infra::cli_env::{self, IsolatedHome};
use crate::infra::credentials::Credentials;
use anyhow::{anyhow, bail, Context, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const NAME: &str = "codex";
pub const DEFAULT_BINARY: &str = "codex";
pub const BINARY_VAR: &str = "ATOMA_CODEX_BIN";
pub const ACP_BINARY_VAR: &str = "ATOMA_CODEX_ACP_BIN";
pub const DEFAULT_ACP_BINARY: &str = "codex-acp";
pub const API_KEY_VAR: &str = "CODEX_API_KEY";
pub const AUTH_JSON_VAR: &str = "CODEX_AUTH_JSON";

const SESSIONS_DIR: &str = "sessions";
const AUTH_FILE: &str = "auth.json";
const THREAD_KEY: &str = "thread_id";
const COVERS_KEY: &str = "covers";
const FILES_KEY: &str = "thread_files";
const MODEL_CATALOG_FILE: &str = "atoma-model-catalog.json";
const MODEL_CATALOG_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub enum Auth {
    ApiKey(String),
    SecretJson(String),
    Local { source: PathBuf },
    None,
}

impl std::fmt::Debug for Auth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ApiKey(_) => f.write_str("Auth::ApiKey(<redacted>)"),
            Self::SecretJson(_) => f.write_str("Auth::SecretJson(<redacted>)"),
            Self::Local { source } => f
                .debug_struct("Auth::Local")
                .field("source", source)
                .finish(),
            Self::None => f.write_str("Auth::None"),
        }
    }
}

struct SecretAuthState {
    contents: Vec<u8>,
    reported: bool,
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
    let api_key = credentials
        .get(API_KEY_VAR)
        .filter(|s| !s.trim().is_empty());
    let auth_json = credentials
        .get(AUTH_JSON_VAR)
        .filter(|s| !s.trim().is_empty());
    match (api_key, auth_json) {
        (Some(_), Some(_)) => bail!(
            "Both {API_KEY_VAR} and {AUTH_JSON_VAR} are set; remove one so Codex billing mode \
             (API key vs ChatGPT subscription) is unambiguous."
        ),
        (Some(key), None) => return Ok(Auth::ApiKey(key)),
        (None, Some(raw)) => {
            let parsed = serde_json::from_str::<Value>(&raw).ok();
            if !matches!(parsed, Some(Value::Object(_))) {
                bail!(
                    "{AUTH_JSON_VAR} is not valid JSON; set it to the contents of ~/.codex/{AUTH_FILE}, not its path."
                );
            }
            return Ok(Auth::SecretJson(raw));
        }
        (None, None) => {}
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
    secret_auth: Option<Arc<Mutex<SecretAuthState>>>,
    _ceiling: Duration,
}

impl CodexClient {
    pub fn new(binary: String, credential: Auth, ceiling: Duration) -> Self {
        let acp_binary = acp_binary_from(std::env::var(ACP_BINARY_VAR).ok().as_deref());
        let secret_auth = match &credential {
            Auth::SecretJson(raw) => Some(Arc::new(Mutex::new(SecretAuthState {
                contents: raw.as_bytes().to_vec(),
                reported: false,
            }))),
            _ => None,
        };
        Self {
            binary,
            acp_binary,
            credential,
            secret_auth,
            _ceiling: ceiling,
        }
    }

    /// Codex session config suppressing all built-in tools and auto-compaction so
    /// Atoma retains 100% control via its MCP bridge and `context_limit`.
    ///
    /// The feature switches alone are not enough: a model's catalog entry outranks them
    /// (`tool_mode` nests every tool, MCP included, inside a JavaScript `exec` tool, and
    /// `apply_patch`, the clock and the sub-agent tools follow the entry too), so the
    /// session also points Codex at `catalog`, written by [`direct_tool_catalog`].
    ///
    /// `cwd` is recorded untrusted. Codex loads a trusted project's
    /// `.codex/config.toml` as a config layer, and `codex-acp` trusts the session's
    /// directory unless the host has recorded a trust level for it. That layer can
    /// declare MCP servers: one under a new name starts a command outside Atoma's
    /// bridge, and one named like Atoma's replaces it.
    fn codex_config_json(catalog: &Path, cwd: &Path) -> Value {
        json!({
            "projects": { cwd.to_string_lossy(): { "trust_level": "untrusted" } },
            "sandbox_mode": "read-only",
            "web_search": "disabled",
            "model_auto_compact_token_limit": 999_999_999u64,
            "model_catalog_json": catalog.to_string_lossy(),
            "tools": {
                "experimental_request_user_input": { "enabled": false }
            },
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
                "daemon_auto_start": false,
                "code_mode_host": false,
                "multi_agent": false,
                "goals": false,
                "image_generation": false,
                "hooks": false,
                "plugins": false,
                "in_app_browser": false,
                "tool_suggest": false,
                "model_catalog_lookup": false,
                "defer_async_user_messaging": false
            }
        })
    }

    /// The key alone signs nothing in: `codex-acp` reads it only once the `api-key`
    /// method is chosen, and without that `session/new` fails with "Authentication
    /// required". `DEFAULT_AUTH_REQUEST` is how a client that sends no `authenticate`
    /// chooses one.
    fn api_key_env(key: &str) -> [(String, String); 2] {
        [
            (API_KEY_VAR.to_string(), key.to_string()),
            (
                "DEFAULT_AUTH_REQUEST".to_string(),
                json!({ "methodId": "api-key" }).to_string(),
            ),
        ]
    }

    /// Codex's bundled model catalog, read from the same `codex` the session runs on:
    /// the one named by `ATOMA_CODEX_BIN`, else the one the adapter ships with (asked
    /// through the adapter's `cli`, which would hand a named path to a shell unquoted).
    /// `--bundled` keeps it offline: no login is read.
    async fn bundled_model_catalog(
        &self,
        env: &HashMap<String, String>,
        cwd: &Path,
    ) -> Result<Vec<u8>> {
        let (program, mut args) = if self.binary != DEFAULT_BINARY {
            (&self.binary, Vec::new())
        } else {
            (&self.acp_binary, vec!["cli".to_string()])
        };
        args.extend(["debug", "models", "--bundled"].map(str::to_string));
        let mut cmd = cli_env::clean_child_command(program, &args, &[], env, cwd)?;
        cmd.stdin(std::process::Stdio::null());
        let command = format!("{program} {}", args.join(" "));
        let output = tokio::time::timeout(MODEL_CATALOG_TIMEOUT, cmd.output())
            .await
            .map_err(|_| anyhow!("`{command}` did not finish"))?
            .map_err(|e| anyhow!("could not run `{command}`: {e}"))?;
        if !output.status.success() {
            bail!(
                "`{command}` failed ({}): {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Ok(output.stdout)
    }

    async fn build_launch_config(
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
        if self.binary != DEFAULT_BINARY {
            env.insert("CODEX_PATH".to_string(), self.binary.clone());
        }

        let catalog = direct_tool_catalog(&self.bundled_model_catalog(&env, &cwd).await?)
            .context("Codex's model catalog could not be rewritten to show tools directly")?;
        let catalog_path = home.path().join(MODEL_CATALOG_FILE);
        cli_env::write_private(&catalog_path, &catalog)?;
        env.insert(
            "CODEX_CONFIG".to_string(),
            Self::codex_config_json(&catalog_path, &cwd).to_string(),
        );

        let mut allowed_credentials = Vec::new();
        let mut local_auth_sync: Option<(PathBuf, Vec<u8>)> = None;
        match &self.credential {
            Auth::ApiKey(key) => {
                env.extend(Self::api_key_env(key));
                allowed_credentials.push(API_KEY_VAR);
            }
            Auth::SecretJson(_) => {
                if let Some(arc) = &self.secret_auth {
                    let bytes = arc.lock().unwrap().contents.clone();
                    cli_env::write_private(&home.path().join(AUTH_FILE), &bytes)?;
                }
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

        let secret_auth_arc = self.secret_auth.clone();
        let state_sync: StateSyncCallback = Arc::new(move |session_id, home_path, covered| {
            let home = home_path?;
            if let Some(arc) = &secret_auth_arc {
                sync_rotated_secret_auth(home, arc);
            }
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
            turn_failure_reporting: TurnFailureReporting::RpcError,
            usage_reporting: UsageReporting::PerTurn,
            tolerate_unlisted_model_option: false,
            isolated_home: Some(home),
            resume_session_id,
            state_sync: Some(state_sync),
        })
    }
}

fn sync_rotated_secret_auth(home: &Path, auth_arc: &Arc<Mutex<SecretAuthState>>) {
    let Ok(now) = std::fs::read(home.join(AUTH_FILE)) else {
        return;
    };
    if now.is_empty() {
        return;
    }
    let mut st = auth_arc.lock().unwrap();
    if now != st.contents {
        st.contents = now;
        if !st.reported {
            st.reported = true;
            tracing::warn!(
                "codex: {AUTH_FILE} was rotated during run; {AUTH_JSON_VAR} secret may now be stale."
            );
        }
    }
}

fn collect_thread_files(home: &Path, thread_id: &str) -> Vec<ThreadFile> {
    let root = home.join(SESSIONS_DIR);
    let mut found = Vec::new();
    walk_sessions(&root, &root, thread_id, &mut found);
    found
}

/// Rewrite every model of a Codex catalog so the model is offered Atoma's tools as
/// they are: no `tool_mode` nesting them inside `exec`, no `apply_patch`, no clock
/// or other catalog-granted tool, no sub-agents, and no tool search deferring MCP
/// tools behind a lookup. A model missing from the catalog gets Codex's fallback
/// entry, which grants none of these; the session's feature switches cover the rest.
fn direct_tool_catalog(raw: &[u8]) -> Result<Vec<u8>> {
    let mut catalog: Value = serde_json::from_slice(raw).context("not JSON")?;
    let models = catalog
        .get_mut("models")
        .and_then(Value::as_array_mut)
        .filter(|models| !models.is_empty())
        .context("no `models` list")?;
    for model in models {
        let model = model
            .as_object_mut()
            .context("a `models` entry is not an object")?;
        model.insert("tool_mode".to_string(), json!("direct"));
        model.insert("apply_patch_tool_type".to_string(), Value::Null);
        model.insert("experimental_supported_tools".to_string(), json!([]));
        model.insert("multi_agent_version".to_string(), json!("disabled"));
        model.insert("supports_search_tool".to_string(), json!(false));
    }
    Ok(serde_json::to_vec(&catalog)?)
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
        let cfg = self.build_launch_config(spec.resume_state.as_ref()).await?;
        acp::start_subprocess_session(cfg, spec, host).await
    }

    async fn summarize_compaction(&self, model: &str, messages: &[Message]) -> Result<LlmResponse> {
        let mut cfg = self.build_launch_config(None).await?;
        cfg.system_prompt_wiring = SystemPromptWiring::None;
        acp::summarize_outside_session(cfg, model, messages, None).await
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
    fn an_api_key_is_handed_over_with_the_method_that_reads_it() {
        let env = HashMap::from(CodexClient::api_key_env("k"));
        assert_eq!(env[API_KEY_VAR], "k");
        let request: Value = serde_json::from_str(&env["DEFAULT_AUTH_REQUEST"]).unwrap();
        assert_eq!(request["methodId"], "api-key");
    }

    #[test]
    fn codex_config_disables_builtin_execution_and_autocompact() {
        let catalog = Path::new("home").join(MODEL_CATALOG_FILE);
        let cfg = CodexClient::codex_config_json(&catalog, Path::new("/work/repo"));
        assert_eq!(cfg["sandbox_mode"], "read-only");
        assert_eq!(cfg["web_search"], "disabled");
        assert_eq!(
            cfg["model_catalog_json"],
            catalog.to_string_lossy().as_ref()
        );
        assert_eq!(
            cfg["tools"]["experimental_request_user_input"]["enabled"],
            false
        );
        let features = cfg["features"].as_object().unwrap();
        assert!(features.values().all(|on| on == false), "{features:?}");
        for feature in [
            "shell_tool",
            "unified_exec",
            "code_mode_host",
            "multi_agent",
            "goals",
            "image_generation",
            "model_catalog_lookup",
        ] {
            assert!(features.contains_key(feature), "{feature}");
        }
    }

    /// Shaped like `codex debug models --bundled`: the entry that, unrewritten, nests
    /// every tool inside `exec` and grants `apply_patch`, the clock and sub-agents.
    #[test]
    fn direct_tool_catalog_strips_what_the_catalog_grants() {
        let raw = json!({
            "models": [
                {
                    "slug": "gpt-6-luna",
                    "context_window": 272000,
                    "apply_patch_tool_type": "freeform",
                    "experimental_supported_tools": ["send_user_message_async", "clock"],
                    "supports_search_tool": true,
                    "tool_mode": "code_mode_only",
                    "multi_agent_version": "v2"
                },
                { "slug": "gpt-5.5", "tool_mode": null }
            ]
        });
        let out: Value =
            serde_json::from_slice(&direct_tool_catalog(raw.to_string().as_bytes()).unwrap())
                .unwrap();
        let models = out["models"].as_array().unwrap();
        assert_eq!(models.len(), 2);
        for model in models {
            assert_eq!(model["tool_mode"], "direct");
            assert_eq!(model["apply_patch_tool_type"], Value::Null);
            assert_eq!(model["experimental_supported_tools"], json!([]));
            assert_eq!(model["multi_agent_version"], "disabled");
            assert_eq!(model["supports_search_tool"], false);
        }
        assert_eq!(models[0]["slug"], "gpt-6-luna");
        assert_eq!(models[0]["context_window"], 272000);
    }

    #[test]
    fn direct_tool_catalog_rejects_what_is_not_a_catalog() {
        for raw in [
            "not json",
            "{}",
            r#"{"models": []}"#,
            r#"{"models": "x"}"#,
            r#"{"models": [1]}"#,
        ] {
            assert!(direct_tool_catalog(raw.as_bytes()).is_err(), "{raw}");
        }
    }

    #[test]
    fn codex_config_records_the_working_directory_untrusted() {
        let catalog = Path::new("home").join(MODEL_CATALOG_FILE);
        let cfg = CodexClient::codex_config_json(&catalog, Path::new("/work/repo"));
        assert_eq!(cfg["projects"]["/work/repo"]["trust_level"], "untrusted");
        assert_eq!(cfg["projects"].as_object().map(|o| o.len()), Some(1));
    }

    #[test]
    fn auth_rejects_ambiguous_credentials_and_validates_json_object() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("creds.json");

        // Both set: rejected as ambiguous so subscription vs API billing is never silent.
        std::fs::write(
            &path,
            r#"{"CODEX_API_KEY": "sk-test", "CODEX_AUTH_JSON": "{\"auth_mode\":\"chatgpt\"}"}"#,
        )
        .unwrap();
        let creds = Credentials::from_file(&path).unwrap();
        let err = auth(&creds).unwrap_err().to_string();
        assert!(err.contains(API_KEY_VAR), "{err}");
        assert!(err.contains(AUTH_JSON_VAR), "{err}");

        // Only CODEX_API_KEY set: returns ApiKey.
        std::fs::write(&path, r#"{"CODEX_API_KEY": "sk-test"}"#).unwrap();
        let creds = Credentials::from_file(&path).unwrap();
        assert!(matches!(auth(&creds).unwrap(), Auth::ApiKey(k) if k == "sk-test"));

        // Only CODEX_AUTH_JSON set: returns SecretJson.
        std::fs::write(
            &path,
            r#"{"CODEX_AUTH_JSON": "{\"auth_mode\":\"chatgpt\",\"tokens\":{}}"}"#,
        )
        .unwrap();
        let creds = Credentials::from_file(&path).unwrap();
        assert!(matches!(auth(&creds).unwrap(), Auth::SecretJson(_)));

        // Non-JSON (e.g., someone pasted a file path) is rejected without echoing the secret.
        std::fs::write(
            &path,
            r#"{"CODEX_AUTH_JSON": "/home/secret-user/.codex/auth.json"}"#,
        )
        .unwrap();
        let creds = Credentials::from_file(&path).unwrap();
        let err = auth(&creds).unwrap_err().to_string();
        assert!(err.contains(AUTH_JSON_VAR), "{err}");
        assert!(
            !err.contains("secret-user"),
            "must not echo secret value: {err}"
        );

        // Valid JSON but not an object (e.g., array or string) is also rejected.
        std::fs::write(&path, r#"{"CODEX_AUTH_JSON": "[1, 2, 3]"}"#).unwrap();
        let creds = Credentials::from_file(&path).unwrap();
        assert!(auth(&creds).is_err());
    }

    #[test]
    fn sync_rotated_secret_auth_updates_memory_and_flags_once() {
        let dir = tempfile::tempdir().unwrap();
        let initial = br#"{"tokens":{"access_token":"v1"}}"#.to_vec();
        let state = Arc::new(Mutex::new(SecretAuthState {
            contents: initial.clone(),
            reported: false,
        }));

        // Unchanged file does not flag rotation.
        std::fs::write(dir.path().join(AUTH_FILE), &initial).unwrap();
        sync_rotated_secret_auth(dir.path(), &state);
        assert!(!state.lock().unwrap().reported);

        // Rotated file updates in-memory contents and sets reported.
        let rotated = br#"{"tokens":{"access_token":"v2"}}"#.to_vec();
        std::fs::write(dir.path().join(AUTH_FILE), &rotated).unwrap();
        sync_rotated_secret_auth(dir.path(), &state);
        {
            let st = state.lock().unwrap();
            assert_eq!(st.contents, rotated);
            assert!(st.reported);
        }
    }
}
