//! Antigravity (`agy`) CLI provider routed exclusively through ACP (`agy acp --stdio`).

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
use anyhow::{bail, Result};
use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD as BASE64_ENGINE, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const NAME: &str = "antigravity";
pub const DEFAULT_BINARY: &str = "agy";
pub const BINARY_VAR: &str = "ATOMA_ANTIGRAVITY_BIN";
pub const TOKEN_VAR: &str = "ANTIGRAVITY_OAUTH_TOKEN_FILE";
pub const SESSION_VAR: &str = "ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE";
pub const EFFORT_VAR: &str = "ATOMA_ANTIGRAVITY_EFFORT";

/// Where `agy` works, inside its isolated home.
const WORKSPACE_DIR: &str = "workspace";

const TOKEN_FILE: &str = ".gemini/antigravity-cli/antigravity-oauth-token";
const UNIFIED_TOKEN_FILE: &str = ".gemini/antigravity-cli/antigravity-oauth-token-unified";
const UNIFIED_SESSION_FILE: &str =
    ".gemini/antigravity-cli/antigravity-oauth-token-unified-session";
const SETTINGS_FILE: &str = ".gemini/antigravity-cli/settings.json";
/// The most a compaction's summary request may be. `agy` keeps the first 191,584 bytes of
/// a prompt and replaces the rest with `<truncated N bytes>` (measured on 1.6.4, at
/// 230 KB and 300 KB alike); the margin is for a later `agy` that keeps less.
const SUMMARY_PROMPT_LIMIT_BYTES: usize = 160_000;
/// Prefix of the agent Atoma launches `agy` as. Its `excludeDefaultComponents` drops the
/// built-in tools from the model's tool list, so the model works through Atoma's MCP tools
/// instead of reaching for a built-in that `builtin_deny_settings` then refuses. Each launch
/// adds a random suffix: `agy` prefers a project agent in the work tree's `.agents/agents/`
/// to one in HOME, so a fixed name could be taken over by the repository being worked on.
const AGENT_PREFIX: &str = "atoma-runtime";
const AGENTS_DIR: &str = ".gemini/antigravity-cli/agents";
const CONVERSATIONS_DIR: &str = ".gemini/antigravity-cli/conversations";
const FORCE_FILE_STORAGE_VAR: &str = "AGY_CLI_FORCE_FILE_TOKEN_STORAGE";

const CONVERSATION_KEY: &str = "conversation_id";
const COVERS_KEY: &str = "covers";
const FILES_KEY: &str = "conversation_files";
const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];
/// How `agy` starts the message it streams when its agent fails, for example when a tool's
/// schema does not load. It ends the turn with `end_turn` all the same.
const EXECUTOR_ERROR_PREFIX: &str = "⚠ agent executor error:";
/// How `agy` starts the message it streams when the account's quota is used up, also ending
/// the turn with `end_turn`.
const QUOTA_REACHED_PREFIX: &str = "⚠ Individual quota reached.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Half {
    Token,
    Session,
}

const TOKEN_FILES: [(&str, Half); 3] = [
    (UNIFIED_TOKEN_FILE, Half::Token),
    (TOKEN_FILE, Half::Token),
    (UNIFIED_SESSION_FILE, Half::Session),
];

#[derive(Debug, Clone)]
pub struct Credential {
    pub token: String,
    pub session: String,
}

#[derive(Debug, Clone)]
pub struct LocalLogin {
    pub credential: Credential,
    pub files: Vec<(PathBuf, Half)>,
}

#[derive(Debug, Clone)]
pub enum Login {
    Secret(Credential),
    Local(LocalLogin),
    Own,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ConversationFile {
    path: String,
    contents: String,
}

pub fn binary_from(raw: Option<&str>) -> String {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| DEFAULT_BINARY.to_string())
}

pub fn effort_from(raw: Option<&str>) -> Result<Option<String>> {
    let Some(value) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if !EFFORTS.contains(&value) {
        bail!(
            "{EFFORT_VAR} is '{value}', and the antigravity CLI takes one of: {}. Unset it to use default.",
            EFFORTS.join(", ")
        );
    }
    Ok(Some(value.to_string()))
}

impl LocalLogin {
    fn read(home: &Path) -> Option<Self> {
        let read = |relative: &str| std::fs::read_to_string(home.join(relative)).ok();
        let token_file = [UNIFIED_TOKEN_FILE, TOKEN_FILE]
            .into_iter()
            .find(|rel| read(rel).is_some_and(|text| !text.trim().is_empty()))?;
        let token = read(token_file)?;
        let session_file = home.join(UNIFIED_SESSION_FILE);
        let session = read(UNIFIED_SESSION_FILE).unwrap_or_default();
        let mut files = vec![(home.join(token_file), Half::Token)];
        if session_file.exists() {
            files.push((session_file, Half::Session));
        }
        Some(Self {
            credential: Credential { token, session },
            files,
        })
    }
}

pub fn auth(credentials: &Credentials) -> Result<Login> {
    let token = credentials.get(TOKEN_VAR).filter(|s| !s.is_empty());
    let session = credentials.get(SESSION_VAR);
    if token.is_some() || session.is_some() {
        let Some(token) = token else {
            bail!("{SESSION_VAR} is set without {TOKEN_VAR}. Set {TOKEN_VAR} as well.");
        };
        return Ok(Login::Secret(Credential {
            token,
            session: session.unwrap_or_default(),
        }));
    }
    Ok(crate::infra::llm::home_dir()
        .and_then(|h| LocalLogin::read(&h))
        .map(Login::Local)
        .unwrap_or(Login::Own))
}

pub fn local_login() -> bool {
    crate::infra::llm::home_dir().is_some_and(|h| LocalLogin::read(&h).is_some())
}

struct TokenState {
    token: String,
    session: String,
    reported: bool,
    force_files: bool,
    local_files: Vec<(PathBuf, Half)>,
}

impl TokenState {
    fn contents(&self, half: Half) -> &str {
        match half {
            Half::Token => &self.token,
            Half::Session => &self.session,
        }
    }

    fn set_contents(&mut self, half: Half, next: String) {
        match half {
            Half::Token => self.token = next,
            Half::Session => self.session = next,
        }
    }
}

pub struct AntigravityClient {
    binary: String,
    effort: Option<String>,
    _ceiling: Duration,
    token: Arc<Mutex<TokenState>>,
}

impl AntigravityClient {
    pub fn new(binary: String, login: Login, effort: Option<String>, ceiling: Duration) -> Self {
        let (token, session, force_files, local_files) = match login {
            Login::Secret(cred) => (cred.token, cred.session, true, Vec::new()),
            Login::Local(local) => (
                local.credential.token,
                local.credential.session,
                true,
                local.files,
            ),
            Login::Own => (String::new(), String::new(), false, Vec::new()),
        };
        Self {
            binary,
            effort,
            _ceiling: ceiling,
            token: Arc::new(Mutex::new(TokenState {
                token,
                session,
                reported: false,
                force_files,
                local_files,
            })),
        }
    }

    /// Block every native built-in tool inside isolated `HOME/.gemini/antigravity-cli/settings.json`
    /// so all tool execution flows exclusively through Atoma's ACP MCP endpoints.
    fn builtin_deny_settings() -> Value {
        json!({
            "permissions": {
                "deny": [
                    "read_file(*)",
                    "write_file(*)",
                    "edit_file(*)",
                    "view_file(*)",
                    "view_file_outline(*)",
                    "view_code_item(*)",
                    "list_dir(*)",
                    "find_by_name(*)",
                    "grep_search(*)",
                    "replace_file_content(*)",
                    "multi_replace_file_content(*)",
                    "write_to_file(*)",
                    "run_command(*)",
                    "command(*)",
                    "command_status(*)",
                    "send_command_input(*)",
                    "read_terminal(*)",
                    "browser_subagent(*)",
                    "search_web(*)",
                    "read_url_content(*)"
                ]
            }
        })
    }

    fn build_launch_config(
        &self,
        resume_state: Option<&ProviderSession>,
    ) -> Result<AcpLaunchConfig> {
        let home = IsolatedHome::new()?;
        // `agy` runs the hooks and MCP servers of the directory it works in and reads its
        // `AGENTS.md` and `GEMINI.md`, and the run's own is an untrusted checkout. No launch
        // flag stops them, so `agy` works in an empty directory instead: both as its process and as its session, since either
        // one left in the checkout loads them. Atoma's tools run in this process, not there.
        let cwd = home.path().join(WORKSPACE_DIR);
        std::fs::create_dir(&cwd)?;

        cli_env::write_private(
            &home.path().join(SETTINGS_FILE),
            serde_json::to_string_pretty(&Self::builtin_deny_settings())?.as_bytes(),
        )?;
        let agent_name = random_agent_name()?;
        cli_env::write_private(
            &home
                .path()
                .join(AGENTS_DIR)
                .join(format!("{agent_name}.md")),
            agent_definition(&agent_name).as_bytes(),
        )?;

        let mut env = HashMap::new();
        home.apply_to_env(&mut env);

        {
            let st = self.token.lock().unwrap();
            if st.force_files {
                env.insert(FORCE_FILE_STORAGE_VAR.to_string(), "1".to_string());
                for (rel, half) in TOKEN_FILES {
                    let content = st.contents(half);
                    if !content.is_empty() {
                        cli_env::write_private(&home.path().join(rel), content.as_bytes())?;
                    }
                }
            }
        }

        let mut resume_session_id = None;
        if let Some(ps) = resume_state.filter(|ps| ps.provider == NAME) {
            if let Some(files) = ps
                .state
                .get(FILES_KEY)
                .and_then(|v| serde_json::from_value::<Vec<ConversationFile>>(v.clone()).ok())
            {
                for f in files {
                    let rel = cli_env::inside_home(&f.path)?;
                    if rel.starts_with(CONVERSATIONS_DIR) {
                        let bytes = BASE64_ENGINE.decode(&f.contents)?;
                        cli_env::write_private(&home.path().join(rel), &bytes)?;
                    }
                }
                resume_session_id = ps
                    .state
                    .get(CONVERSATION_KEY)
                    .and_then(Value::as_str)
                    .map(str::to_string);
            }
        }

        let token_arc = self.token.clone();
        let state_sync: StateSyncCallback = Arc::new(move |session_id, home_path, covered| {
            let home = home_path?;
            sync_rotated_tokens(home, &token_arc);
            let files = collect_conversation_files(home, session_id).ok()?;
            Some(ProviderSession {
                provider: NAME.to_string(),
                state: json!({
                    CONVERSATION_KEY: session_id,
                    COVERS_KEY: covered,
                    FILES_KEY: files,
                }),
            })
        });

        let extra_config_options = self
            .effort
            .as_ref()
            .map(|e| vec![("thought_level".to_string(), e.clone())])
            .unwrap_or_default();

        Ok(AcpLaunchConfig {
            provider_name: NAME,
            binary: self.binary.clone(),
            args: vec![
                "acp".to_string(),
                "--stdio".to_string(),
                "--process-per-session".to_string(),
                "--include-default-customizations=false".to_string(),
                "--agent".to_string(),
                agent_name,
            ],
            allowed_credential_vars: vec![],
            extra_env: env,
            cwd: cli_env::strip_unc_prefix(&cwd),
            system_prompt_wiring: SystemPromptWiring::MetaAntigravityAppend,
            mcp_tool_loading: McpToolLoading::MetaAntigravityEager,
            new_session_meta: Map::new(),
            extra_config_options,
            usage_reporting: UsageReporting::PerTurn,
            turn_failure_reporting: TurnFailureReporting::MessageText {
                prefixes: &[EXECUTOR_ERROR_PREFIX, QUOTA_REACHED_PREFIX],
                quota_prefix: QUOTA_REACHED_PREFIX,
                is_toolless_failure: is_lone_warning_line,
            },
            tolerate_unlisted_model_option: false,
            isolated_home: Some(home),
            resume_session_id,
            state_sync: Some(state_sync),
        })
    }
}

/// `agy` tells the model that it works in the empty directory it was started in, which
/// Atoma's tools do not share and which is deleted with whatever was written there. Added
/// here rather than to the template, which a run may replace.
fn with_working_directory(system_prompt: &str, directory: &Path) -> String {
    format!(
        "{system_prompt}\n\n# Working directory\nThe working directory is `{}`. The workspace \
         and command working directory that Antigravity reports are an empty temporary \
         directory: do not use them.",
        cli_env::strip_unc_prefix(directory).display()
    )
}

fn with_deferred_tools_note(system_prompt: String) -> String {
    format!(
        "{system_prompt}\n\n# Deferred tools\nIf `tool_search` and `tool_call` are available, \
         large MCP tools that exceeded Antigravity's eager customization budget are exposed \
         through them. Call `tool_search` with an empty query to list deferred tools or with a \
         keyword to read a tool's `inputSchema`, then invoke it with `tool_call`."
    )
}

/// Whether `answer` has the shape of an `agy` failure message: one line, a warning mark, then
/// English. Asking for the English letter lets a one-line warning in Japanese stand as an answer.
fn is_lone_warning_line(answer: &str) -> bool {
    let line = answer.trim();
    !line.contains('\n')
        && line
            .strip_prefix("⚠ ")
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_alphabetic()))
}

fn random_agent_name() -> Result<String> {
    let mut suffix = [0u8; 8];
    getrandom::fill(&mut suffix).map_err(|e| anyhow::anyhow!("CSPRNG failed: {e}"))?;
    let mut name = format!("{AGENT_PREFIX}-");
    for b in suffix {
        use std::fmt::Write;
        let _ = write!(&mut name, "{b:02x}");
    }
    Ok(name)
}

fn agent_definition(name: &str) -> String {
    format!("---\nname: {name}\ndescription: Run by Atoma.\nexcludeDefaultComponents: true\n---\n")
}

fn sync_rotated_tokens(home: &Path, token_arc: &Arc<Mutex<TokenState>>) {
    let mut st = token_arc.lock().unwrap();
    if !st.force_files {
        return;
    }
    let mut rotated_any = false;
    for (rel, half) in TOKEN_FILES {
        if let Ok(now) = std::fs::read_to_string(home.join(rel)) {
            if !now.trim().is_empty() && now != st.contents(half) {
                st.set_contents(half, now);
                rotated_any = true;
                break;
            }
        }
    }
    if rotated_any {
        if st.local_files.is_empty() {
            if !st.reported {
                st.reported = true;
                tracing::warn!(
                    "antigravity: OAuth token was rotated during run; {TOKEN_VAR} secret is now stale."
                );
            }
        } else {
            let pairs = st.local_files.clone();
            for (dest, half) in pairs {
                let data = st.contents(half).as_bytes();
                let _ = cli_env::write_private(&dest, data);
            }
        }
    }
}

fn collect_conversation_files(home: &Path, session_id: &str) -> Result<Vec<ConversationFile>> {
    let root = home.join(CONVERSATIONS_DIR);
    if !root.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    walk_conversation_dir(&root, &root, session_id, &mut out)?;
    Ok(out)
}

fn walk_conversation_dir(
    root: &Path,
    dir: &Path,
    session_id: &str,
    out: &mut Vec<ConversationFile>,
) -> Result<()> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            walk_conversation_dir(root, &p, session_id, out)?;
        } else if p.to_string_lossy().contains(session_id) {
            if let Ok(bytes) = std::fs::read(&p) {
                if let Ok(rel) = p.strip_prefix(root) {
                    out.push(ConversationFile {
                        path: Path::new(CONVERSATIONS_DIR)
                            .join(rel)
                            .to_string_lossy()
                            .replace('\\', "/"),
                        contents: BASE64_ENGINE.encode(bytes),
                    });
                }
            }
        }
    }
    Ok(())
}

#[async_trait]
impl AcpAgentPort for AntigravityClient {
    fn provider_name(&self) -> &'static str {
        NAME
    }

    async fn start_session(
        &self,
        spec: AcpSessionSpec,
        host: Arc<dyn AcpToolHost>,
    ) -> Result<Box<dyn AcpSessionHandle>> {
        let cfg = self.build_launch_config(spec.resume_state.as_ref())?;
        let spec = AcpSessionSpec {
            system_prompt: with_deferred_tools_note(with_working_directory(
                &spec.system_prompt,
                &std::env::current_dir()?,
            )),
            ..spec
        };
        acp::start_subprocess_session(cfg, spec, host).await
    }

    async fn summarize_compaction(&self, model: &str, messages: &[Message]) -> Result<LlmResponse> {
        let mut cfg = self.build_launch_config(None)?;
        cfg.system_prompt_wiring = SystemPromptWiring::None;
        acp::summarize_outside_session(cfg, model, messages, Some(SUMMARY_PROMPT_LIMIT_BYTES)).await
    }
}

#[async_trait]
impl LlmPort for AntigravityClient {
    async fn chat_completion(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[Value]>,
        _extra_body: &HashMap<String, Value>,
    ) -> Result<LlmResponse> {
        bail!("antigravity runs through ACP; call AcpAgentPort::start_session via runner")
    }

    async fn chat_completion_streaming(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[Value]>,
        _extra_body: &HashMap<String, Value>,
        _on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        bail!("antigravity runs through ACP; call AcpAgentPort::start_session via runner")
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
    use crate::domain::ports::AcpTurnOutcome;
    use crate::infra::acp::tests::{run_prompt_answered, text_chunk, StubObserver};
    use agent_client_protocol::v1::schema::{SessionUpdate, ToolCall, ToolCallStatus};

    #[test]
    fn effort_rejects_unknown_levels() {
        assert_eq!(effort_from(None).unwrap(), None);
        assert_eq!(effort_from(Some("  ")).unwrap(), None);
        assert_eq!(effort_from(Some("high")).unwrap(), Some("high".into()));
        assert!(effort_from(Some("ultra")).is_err());
    }

    #[test]
    fn settings_denies_all_builtin_file_and_shell_tools() {
        let settings = AntigravityClient::builtin_deny_settings();
        let deny = settings["permissions"]["deny"].as_array().unwrap();
        let strings: Vec<&str> = deny.iter().filter_map(Value::as_str).collect();
        for tool in [
            "read_file(*)",
            "write_file(*)",
            "run_command(*)",
            "grep_search(*)",
        ] {
            assert!(strings.contains(&tool), "missing deny rule {tool}");
        }
    }

    #[test]
    fn the_model_is_told_the_directory_the_tools_work_in() {
        let prompt = with_working_directory("template", Path::new("/checkout"));
        assert!(prompt.starts_with("template\n\n"));
        assert!(prompt.contains("The working directory is `/checkout`."));
    }

    #[test]
    fn launch_works_in_an_empty_directory_of_its_own() {
        let client = AntigravityClient::new(
            DEFAULT_BINARY.to_string(),
            Login::Own,
            None,
            Duration::from_secs(60),
        );
        let config = client.build_launch_config(None).unwrap();

        let home = config.isolated_home.as_ref().unwrap().path();
        assert!(config.cwd.starts_with(home));
        assert_eq!(std::fs::read_dir(&config.cwd).unwrap().count(), 0);
    }

    #[test]
    fn launch_runs_as_an_agent_without_builtin_tools_and_loads_mcp_eagerly() {
        let client = AntigravityClient::new(
            DEFAULT_BINARY.to_string(),
            Login::Own,
            None,
            Duration::from_secs(60),
        );
        let config = client.build_launch_config(None).unwrap();

        let at = config
            .args
            .iter()
            .position(|a| a == "--agent")
            .expect("--agent arg");
        let name = &config.args[at + 1];
        assert!(name.len() > AGENT_PREFIX.len() + 1);
        assert!(name.starts_with(&format!("{AGENT_PREFIX}-")));
        assert_eq!(
            config.mcp_tool_loading,
            McpToolLoading::MetaAntigravityEager
        );

        let home = config.isolated_home.as_ref().unwrap().path();
        let agent =
            std::fs::read_to_string(home.join(AGENTS_DIR).join(format!("{name}.md"))).unwrap();
        assert!(agent.contains(&format!("name: {name}\n")));
        assert!(agent.contains("excludeDefaultComponents: true\n"));

        // A name the work tree cannot predict, so its `.agents/agents/` cannot shadow it.
        let again = client.build_launch_config(None).unwrap();
        assert_ne!(&again.args[at + 1], name);
    }

    /// Runs one turn in which the agent streams `text`, read the way this provider is launched.
    async fn turn_streaming(text: &str) -> (anyhow::Result<AcpTurnOutcome>, StubObserver) {
        turn_sending(vec![text_chunk(text)]).await
    }

    async fn turn_sending(
        updates: Vec<SessionUpdate>,
    ) -> (anyhow::Result<AcpTurnOutcome>, StubObserver) {
        let client = AntigravityClient::new(
            DEFAULT_BINARY.to_string(),
            Login::Own,
            None,
            Duration::from_secs(60),
        );
        let config = client.build_launch_config(None).unwrap();
        run_prompt_answered(updates, None, config.turn_failure_reporting).await
    }

    fn assert_completed(outcome: anyhow::Result<AcpTurnOutcome>, answer: &str) {
        match outcome.expect(answer) {
            AcpTurnOutcome::Completed { text, .. } => assert_eq!(text, answer),
            other => panic!("unexpected outcome: {other:?}"),
        }
    }

    /// `agy` has more failure messages than the ones known by their opening words.
    #[tokio::test]
    async fn a_lone_warning_line_without_a_tool_call_fails_the_turn() {
        let streamed = "\n⚠ failed to construct executor: plan model not specified\n";

        let (outcome, _) = turn_streaming(streamed).await;

        let error = outcome.expect_err(streamed);
        assert!(error.to_string().contains(streamed.trim()), "{error}");
    }

    #[tokio::test]
    async fn an_answer_going_on_after_a_warning_line_completes() {
        let answer = "⚠ Breaking change ahead.\nRename the key before upgrading.";

        let (outcome, _) = turn_streaming(answer).await;

        assert_completed(outcome, answer);
    }

    #[tokio::test]
    async fn an_answer_whose_warning_line_arrives_alone_completes() {
        let chunks = [
            "⚠ Breaking change ahead.\n",
            "Rename the key before upgrading.",
        ];

        let (outcome, _) = turn_sending(chunks.map(text_chunk).to_vec()).await;

        assert_completed(outcome, &chunks.concat());
    }

    #[tokio::test]
    async fn a_lone_warning_line_after_a_tool_call_completes() {
        let answer = "⚠ One test is still failing.";
        let tool_call = SessionUpdate::ToolCall(
            ToolCall::new("tc-1", "Run tests").status(ToolCallStatus::Completed),
        );

        let (outcome, _) = turn_sending(vec![tool_call, text_chunk(answer)]).await;

        assert_completed(outcome, answer);
    }

    #[tokio::test]
    async fn a_failure_agy_streams_as_text_fails_the_turn() {
        for streamed in [
            "\n⚠ agent executor error: building toolbox: tool \"mcp_x_y\" advertises \
             an invalid parameter schema\n",
            "\n⚠ Individual quota reached. Please upgrade your subscription to increase your \
             limits. Resets in 1h5m10s.\n",
        ] {
            let (outcome, observer) = turn_streaming(streamed).await;

            let error = outcome.expect_err(streamed);
            assert!(error.to_string().contains(streamed.trim()), "{error}");
            assert!(observer.deltas.is_empty(), "{:?}", observer.deltas);
        }
    }

    #[tokio::test]
    async fn an_answer_starting_with_a_warning_mark_completes() {
        let answer = "⚠ 注意: 変更前に確認してください。";

        let (outcome, _) = turn_streaming(answer).await;

        assert_completed(outcome, answer);
    }
}
