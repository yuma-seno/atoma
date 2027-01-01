//! Shared ACP v1 client engine for external CLI agents (`antigravity`,
//! `codex`, `claude-code`).
//!
//! Spawns the configured CLI via `cli_env::clean_child_command` (or connects over
//! an in-memory duplex transport in unit tests), attaches
//! `infra::mcp_bridge::McpHttpBridge` for `AcpToolHost`, filters
//! `session/request_permission` fail-closed so only Atoma-registered MCP servers
//! are ever permitted, tracks context fill & token usage, and enforces cancellation
//! via `session/cancel`.

use crate::domain::inference_failure::{FailureKind, InferenceFailure, ProviderError};
use crate::domain::ports::{
    separate_model_round, AcpExposedServer, AcpPromptBlock, AcpSessionHandle, AcpSessionSpec,
    AcpToolHost, AcpTurnObserver, AcpTurnOutcome, BridgedToolResult, FinishReason, LlmChoice,
    LlmResponse, LlmUsage, PromptTooLong,
};
use crate::domain::session::{Message, ProviderSession};
use crate::infra::cli_env::{self, IsolatedHome};
use crate::infra::mcp_bridge::{BridgeEndpoint, McpHttpBridge};
use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::util::MatchDispatch;
use agent_client_protocol::v1::schema::{
    CancelNotification, ClientCapabilities, ContentBlock, ContentChunk, HttpHeader, ImageContent,
    InitializeRequest, InitializeResponse, LoadSessionRequest, McpServer, McpServerHttp, Meta,
    NewSessionRequest, NewSessionResponse, PermissionOptionKind, PromptResponse,
    RequestPermissionOutcome, RequestPermissionRequest, RequestPermissionResponse,
    ResumeSessionRequest, SelectedPermissionOutcome, SessionConfigId, SessionConfigOption,
    SessionConfigOptionValue, SessionConfigValueId, SessionNotification, SessionUpdate,
    SetSessionConfigOptionRequest, StopReason, SystemPrompt, SystemPromptMode, TextContent,
    ToolCallStatus, Usage as AcpUsage,
};
use agent_client_protocol::v1::{ActiveSession, ConnectionTo, SessionMessage, SessionSetup};
use agent_client_protocol::{Agent, ByteStreams, Client, ConnectTo};
use anyhow::{Context, Result};
use async_trait::async_trait;
use futures_util::FutureExt;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context as TaskContext, Poll};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::process::Child;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;

/// How a CLI provider carries Atoma's rendered system prompt during `session/new`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemPromptWiring {
    /// Standard ACP `NewSessionRequest.system_prompt` (`mode: "append"`).
    Append,
    /// Standard ACP `NewSessionRequest.system_prompt` (`mode: "override"`).
    Override,
    /// Antigravity-specific `_meta.antigravity.systemPrompt.append`.
    MetaAntigravityAppend,
    /// Omit system prompt (used by tool-less compaction summary sessions).
    None,
}

/// How a CLI provider is told to put Atoma's MCP tools in front of the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpToolLoading {
    /// The agent lists every client MCP tool on its own.
    AgentDefault,
    /// Antigravity loads client MCP tools lazily behind `call_mcp_tool` unless the
    /// servers are named in `_meta.antigravity.eagerMcpServers`; a lazy tool is not
    /// in the model's tool list, so the model reaches for its built-in tools instead.
    MetaAntigravityEager,
}

/// How a CLI provider tells Atoma that a turn failed inside the agent.
#[derive(Debug, Clone, Copy)]
pub enum TurnFailureReporting {
    /// The agent answers `session/prompt` with a JSON-RPC error.
    RpcError,
    /// The agent streams the failure as agent message text, then ends the turn as usual.
    /// Read as an answer, the failure would end the run as completed.
    MessageText {
        /// A chunk that starts with one of these is a failure wherever it comes in the turn.
        prefixes: &'static [&'static str],
        /// The one of `prefixes` that says the account's allowance is used up.
        quota_prefix: &'static str,
        /// Judges the whole text of a turn that called no tool, for failures whose opening
        /// words are not known. Not per chunk: an answer's first line can arrive alone.
        is_toolless_failure: fn(&str) -> bool,
    },
}

/// Whether a provider's `PromptResponse.usage` reports per-turn deltas or a
/// running cumulative total across turns within the same session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum UsageReporting {
    PerTurn,
    Cumulative,
}

/// Callback invoked at shutdown / export to capture updated native state
/// (e.g. rotated OAuth tokens or thread files) before `IsolatedHome` is dropped.
pub type StateSyncCallback =
    Arc<dyn Fn(&str, Option<&Path>, usize) -> Option<ProviderSession> + Send + Sync>;

/// Plain data + callback configuration supplied by each separate CLI provider.
pub struct AcpLaunchConfig {
    pub provider_name: &'static str,
    pub binary: String,
    pub args: Vec<String>,
    pub allowed_credential_vars: Vec<&'static str>,
    pub extra_env: HashMap<String, String>,
    pub cwd: PathBuf,
    pub system_prompt_wiring: SystemPromptWiring,
    pub mcp_tool_loading: McpToolLoading,
    /// Extra `_meta` entries merged into `NewSessionRequest._meta`.
    pub new_session_meta: Meta,
    /// Additional session config options (e.g. `thought_level`, `mode`) applied if
    /// advertised in the agent's `configOptions`.
    pub extra_config_options: Vec<(String, String)>,
    pub usage_reporting: UsageReporting,
    pub turn_failure_reporting: TurnFailureReporting,
    /// Whether a provider's env/`_meta` already handles custom gateway model IDs
    /// so an unrecognized `"model"` config option error is logged rather than fatal.
    pub tolerate_unlisted_model_option: bool,
    pub isolated_home: Option<IsolatedHome>,
    pub resume_session_id: Option<String>,
    pub state_sync: Option<StateSyncCallback>,
}

/// Spawn the configured CLI subprocess, bring up `McpHttpBridge` for `host`, and
/// establish an initialized ACP session.
pub async fn start_subprocess_session(
    config: AcpLaunchConfig,
    spec: AcpSessionSpec,
    host: Arc<dyn AcpToolHost>,
) -> Result<Box<dyn AcpSessionHandle>> {
    let bridge = McpHttpBridge::start(host).await?;

    let mut cmd = cli_env::clean_child_command(
        &config.binary,
        &config.args,
        &config.allowed_credential_vars,
        &config.extra_env,
        &config.cwd,
    )?;

    let mut child = cmd.spawn().with_context(|| {
        format!(
            "Failed to spawn {} ACP binary '{}'",
            config.provider_name, config.binary
        )
    })?;

    let stdin = child
        .stdin
        .take()
        .context("ACP child missing piped stdin")?;
    let stdout = child
        .stdout
        .take()
        .context("ACP child missing piped stdout")?;
    let stderr = child
        .stderr
        .take()
        .context("ACP child missing piped stderr")?;
    let stderr_task = cli_env::spawn_stderr_drainer(stderr, config.provider_name);

    let transport = ByteStreams::new(TokioWriteCompat(stdin), TokioReadCompat(stdout));

    connect_over_transport(
        config,
        spec,
        bridge,
        Some(ChildProcess { child, stderr_task }),
        transport,
    )
    .await
}

struct NoopHost;

#[async_trait]
impl AcpToolHost for NoopHost {
    fn servers(&self) -> Vec<AcpExposedServer> {
        Vec::new()
    }
    async fn call_tool(&self, _name: &str, _args: &Value) -> BridgedToolResult {
        BridgedToolResult {
            content: "No tools are available in summarization mode.".to_string(),
            images: Vec::new(),
            is_error: true,
        }
    }
    fn on_response_flushed(&self, _remaining: usize) {}
}

struct SummaryObserver;

impl AcpTurnObserver for SummaryObserver {
    fn on_text_delta(&mut self, _delta: &str) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }
    fn on_context_usage(&mut self, _used: u64) {}
    fn on_model_round_started(&mut self) {}
}

/// One message's content as summary-request text. Array content is written part by
/// part: a base64 image rendered as JSON would count as text tokens, one per base64
/// character, and overflow the summarizer's window (the conversation itself sends it
/// as an image block). Images become `[N image(s)]`, as in the ordinary turn's
/// transcript (`format_prompt_from_slice`). Only this ACP path strips images: doing it
/// in `compact_session` would break the HTTP prefix cache (#436).
fn summary_text(content: &Value) -> String {
    let Value::Array(parts) = content else {
        return match content {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
    };
    let mut lines = Vec::new();
    let mut images = 0usize;
    for part in parts {
        match part.get("type").and_then(Value::as_str) {
            Some("text") => lines.push(
                part.get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            ),
            Some("image_url") | Some("image") => images += 1,
            _ => lines.push(part.to_string()),
        }
    }
    if images > 0 {
        lines.push(format!("[{images} image(s)]"));
    }
    lines.join("\n")
}

/// What a summary request opens with after the request itself. The summarizing
/// session has none of the agent's tools, and a model that takes the transcript for
/// its own turn answers as the agent would: with a report that it could not work.
const SUMMARY_FRAMING: &str = "Answer with that summary and nothing else: do not continue \
     the work, and call no tool. The conversation to summarize follows.";

/// How much of a tool result an older message keeps when the request has to shrink.
const SHORTENED_TOOL_RESULT_BYTES: usize = 400;

/// One message's part of the summary request: its thinking or its content.
struct SummaryBlock {
    /// The index of the message it came from, among the rendered messages.
    message: usize,
    text: String,
    /// A tool result, which an older message gives up first.
    tool_result: bool,
}

/// The whole summary request as one text block, within `limit` bytes when one is
/// given.
///
/// `messages` is a summary request as the runner builds it: the system prompt, the
/// replaced messages, and the request itself last. The request comes FIRST here: an
/// executor that cuts a long prompt keeps its beginning, and a request at the end is
/// the first thing such a cut drops. The system prompt is left out: the session keeps
/// it, so the summary is told not to restate it, and in one text block it would read
/// as the summarizer's own role.
///
/// A message's thinking comes before its content, in the order the executor sent
/// them: it is where a model that thinks silently keeps its notes on what it has done
/// and what is next, which is what the summary is asked to keep (`Message::thought`).
///
/// When the text is over `limit`, the older tool results are shortened first, oldest
/// first: what a turn read is the bulk of a transcript, and the turns' own text and
/// thinking say what was read and found. If that is not enough, the oldest messages
/// go, except the first, which is the task or the previous summary. The newest
/// messages and their thinking are the last to go: they say how far the work got.
fn summary_prompt_text(messages: &[Message], limit: Option<usize>) -> String {
    let (request, transcript) = match messages.split_last() {
        Some((last, rest)) if last.role == "user" => (Some(last), rest),
        _ => (None, messages),
    };
    let mut head = String::new();
    if let Some(body) = request
        .and_then(|m| m.content.as_ref())
        .map(summary_text)
        .filter(|b| !b.trim().is_empty())
    {
        head.push_str(&format!("{body}\n\n{SUMMARY_FRAMING}\n\n"));
    }

    let mut blocks = Vec::new();
    for (index, msg) in transcript.iter().filter(|m| m.role != "system").enumerate() {
        if let Some(thought) = msg.thought.as_deref().filter(|t| !t.trim().is_empty()) {
            blocks.push(SummaryBlock {
                message: index,
                text: format!("[{} thinking]\n{}\n\n", msg.role, thought),
                tool_result: false,
            });
        }
        if let Some(content) = &msg.content {
            let body = summary_text(content);
            if !body.trim().is_empty() {
                blocks.push(SummaryBlock {
                    message: index,
                    text: format!("[{}]\n{}\n\n", msg.role, body),
                    tool_result: msg.role == "tool",
                });
            }
        }
    }

    if let Some(limit) = limit {
        fit_summary_blocks(&mut blocks, limit.saturating_sub(head.len()));
    }
    let mut prompt_text = head;
    for block in blocks {
        prompt_text.push_str(&block.text);
    }
    if let Some(limit) = limit {
        // Only a first or newest message larger than the whole budget gets here.
        let end = head_within(&prompt_text, limit).len();
        prompt_text.truncate(end);
    }
    prompt_text
}

/// Room kept for the line that says how many messages were left out.
const LEFT_OUT_NOTE_ROOM: usize = 64;

/// Shrink `blocks` toward `budget` bytes: older tool results first, then the oldest
/// messages after the first (see [`summary_prompt_text`]).
fn fit_summary_blocks(blocks: &mut Vec<SummaryBlock>, budget: usize) {
    let mut size: usize = blocks.iter().map(|b| b.text.len()).sum();
    let newest = blocks.last().map_or(0, |b| b.message);
    for block in blocks.iter_mut() {
        if size <= budget {
            return;
        }
        if !block.tool_result || block.message == newest {
            continue;
        }
        let kept = head_within(&block.text, SHORTENED_TOOL_RESULT_BYTES);
        let left_out = block.text.len() - kept.len();
        let shortened = format!("{kept}\n[{left_out} more bytes of this tool result left out]\n\n");
        if shortened.len() < block.text.len() {
            size = size - block.text.len() + shortened.len();
            block.text = shortened;
        }
    }
    if size <= budget {
        return;
    }

    let first = blocks.first().map(|b| b.message);
    let budget = budget.saturating_sub(LEFT_OUT_NOTE_ROOM);
    let mut dropped = 0usize;
    while size > budget {
        let Some(at) = blocks.iter().position(|b| Some(b.message) != first) else {
            break;
        };
        let message = blocks[at].message;
        if message == newest {
            break;
        }
        size -= blocks
            .iter()
            .filter(|b| b.message == message)
            .map(|b| b.text.len())
            .sum::<usize>();
        blocks.retain(|b| b.message != message);
        dropped += 1;
    }
    if dropped > 0 {
        let at = blocks
            .iter()
            .position(|b| Some(b.message) != first)
            .unwrap_or(blocks.len());
        blocks.insert(
            at,
            SummaryBlock {
                message: usize::MAX,
                text: format!("[{dropped} older messages left out here]\n\n"),
                tool_result: false,
            },
        );
    }
}

/// The longest start of `text` within `bytes`, on a character boundary.
fn head_within(text: &str, bytes: usize) -> &str {
    if text.len() <= bytes {
        return text;
    }
    let mut end = bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Execute a stateless, tool-less ACP turn (used for `compact_session` summaries).
pub async fn summarize_outside_session(
    config: AcpLaunchConfig,
    model: &str,
    messages: &[Message],
    prompt_limit: Option<usize>,
) -> Result<LlmResponse> {
    let handle = start_subprocess_session(
        config,
        AcpSessionSpec {
            model: model.to_string(),
            system_prompt: String::new(),
            resume_state: None,
        },
        Arc::new(NoopHost),
    )
    .await?;
    summarize_on(handle, messages, prompt_limit).await
}

/// The summary turn on an already-open session. Split from the spawn so a test can
/// drive it over an in-process agent and inspect what goes over the wire.
async fn summarize_on(
    mut handle: Box<dyn AcpSessionHandle>,
    messages: &[Message],
    prompt_limit: Option<usize>,
) -> Result<LlmResponse> {
    let prompt_text = summary_prompt_text(messages, prompt_limit);

    let (_tx, rx) = watch::channel(false);
    let mut obs = SummaryObserver;
    let outcome = handle
        .run_prompt(vec![AcpPromptBlock::Text(prompt_text)], &mut obs, rx)
        .await;
    let _ = handle.shutdown(0).await;

    match outcome? {
        AcpTurnOutcome::Completed { text, usage, .. }
        | AcpTurnOutcome::Interrupted { text, usage } => Ok(LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message: Message::assistant(Some(&text), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage,
            request_id: None,
        }),
    }
}

/// Transport-generic launcher so unit tests can inject `tokio::io::duplex` streams
/// backed by an in-process mock ACP agent.
pub async fn connect_over_transport<T>(
    config: AcpLaunchConfig,
    spec: AcpSessionSpec,
    bridge: McpHttpBridge,
    process: Option<ChildProcess>,
    transport: T,
) -> Result<Box<dyn AcpSessionHandle>>
where
    T: ConnectTo<Client> + Send + 'static,
{
    let server_names: Vec<String> = bridge
        .endpoints()
        .iter()
        .map(|ep| ep.display_name.clone())
        .collect();
    let allowed_servers: HashSet<String> = server_names.iter().cloned().collect();
    let flat_tool_names = flat_mcp_tool_names(config.mcp_tool_loading, bridge.endpoints());
    let mcp_servers = build_mcp_servers(bridge.endpoints(), bridge.bearer_token());
    let cwd = cli_env::strip_unc_prefix(&config.cwd);

    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<ActorCommand>();
    let (ready_tx, ready_rx) = oneshot::channel::<Result<(String, bool)>>();

    let provider_name = config.provider_name;
    let system_prompt_wiring = config.system_prompt_wiring;
    let new_session_meta = with_mcp_tool_loading(
        config.mcp_tool_loading,
        &server_names,
        config.new_session_meta.clone(),
    );
    let extra_config_options = config.extra_config_options.clone();
    let usage_reporting = config.usage_reporting;
    let turn_failure_reporting = config.turn_failure_reporting;
    let tolerate_unlisted_model = config.tolerate_unlisted_model_option;
    let resume_session_id = config.resume_session_id.clone();

    let driver_task = tokio::spawn(async move {
        let ready_cell = Arc::new(std::sync::Mutex::new(Some(ready_tx)));
        let ready_in_conn = ready_cell.clone();
        let allowed_for_perm = allowed_servers.clone();
        let tool_call_servers: Arc<std::sync::Mutex<HashMap<String, String>>> =
            Arc::new(std::sync::Mutex::new(HashMap::new()));
        let tool_call_servers_for_perm = tool_call_servers.clone();

        let run_result = Client
            .v1()
            .name(format!("atoma-{provider_name}"))
            .on_receive_request(
                async move |req: RequestPermissionRequest, responder, _cx| {
                    let correlated_server = tool_call_servers_for_perm
                        .lock()
                        .ok()
                        .and_then(|map| map.get(&*req.tool_call.tool_call_id.0).cloned());
                    let allowed = is_mcp_permission_allowed(
                        &req,
                        &allowed_for_perm,
                        &flat_tool_names,
                        correlated_server.as_deref(),
                    );
                    if !allowed {
                        tracing::warn!(
                            provider = provider_name,
                            tool_call_id = %req.tool_call.tool_call_id.0,
                            title = ?req.tool_call.fields.title,
                            name = ?req.tool_call.fields.name,
                            raw_input = ?req.tool_call.fields.raw_input,
                            "Rejected non-Atoma ACP permission request"
                        );
                    }
                    let outcome = choose_permission_outcome(&req, allowed);
                    responder.respond(RequestPermissionResponse::new(outcome))
                },
                agent_client_protocol::on_receive_request!(),
            )
            .connect_with(transport, async move |cx: ConnectionTo<Agent>| {
                let setup = initialize_and_open_session(
                    &cx,
                    &cwd,
                    mcp_servers,
                    &spec,
                    system_prompt_wiring,
                    new_session_meta,
                    &extra_config_options,
                    resume_session_id.as_deref(),
                    tolerate_unlisted_model,
                )
                .await;

                match setup {
                    Err(err) => {
                        if let Some(tx) = ready_in_conn.lock().ok().and_then(|mut g| g.take()) {
                            let _ = tx.send(Err(err));
                        }
                        Ok(())
                    }
                    Ok((mut active_session, resumed)) => {
                        let session_id = active_session.session_id().0.to_string();
                        if let Some(tx) = ready_in_conn.lock().ok().and_then(|mut g| g.take()) {
                            let _ = tx.send(Ok((session_id.clone(), resumed)));
                        }

                        let mut cum_baseline = CumUsageBaseline::default();
                        while let Some(cmd) = cmd_rx.recv().await {
                            match cmd {
                                ActorCommand::Prompt {
                                    blocks,
                                    event_tx,
                                    cancel_rx,
                                    reply_tx,
                                } => {
                                    let mut turn_ctx = TurnContext {
                                        usage_reporting,
                                        turn_failure_reporting,
                                        cum_baseline: &mut cum_baseline,
                                        tool_call_servers: &tool_call_servers,
                                    };
                                    let res = execute_prompt_turn(
                                        &cx,
                                        &mut active_session,
                                        blocks,
                                        event_tx,
                                        cancel_rx,
                                        &mut turn_ctx,
                                    )
                                    .await;
                                    let _ = reply_tx.send(res);
                                }
                                ActorCommand::Shutdown(done_tx) => {
                                    drop(active_session);
                                    let _ = done_tx.send(());
                                    break;
                                }
                            }
                        }
                        Ok(())
                    }
                }
            })
            .await;

        if let Err(err) = run_result {
            if let Some(tx) = ready_cell.lock().ok().and_then(|mut g| g.take()) {
                let _ = tx.send(Err(anyhow::anyhow!("ACP connection failed: {err}")));
            } else {
                tracing::debug!(
                    provider = provider_name,
                    "ACP connection terminated: {}",
                    err
                );
            }
        }
    });

    let (session_id, resumed) = match ready_rx.await {
        Ok(Ok(pair)) => pair,
        Ok(Err(err)) => {
            driver_task.abort();
            let _ = driver_task.await;
            bridge.shutdown().await;
            if let Some(proc_handle) = process {
                let tail = proc_handle.terminate_and_drain().await;
                if !tail.is_empty() {
                    return Err(err.context(format!("ACP stderr:\n{tail}")));
                }
            }
            return Err(err);
        }
        Err(_) => {
            driver_task.abort();
            let _ = driver_task.await;
            bridge.shutdown().await;
            let tail = if let Some(proc_handle) = process {
                proc_handle.terminate_and_drain().await
            } else {
                String::new()
            };
            anyhow::bail!(
                "{} ACP initialization terminated unexpectedly{}",
                config.provider_name,
                if tail.is_empty() {
                    String::new()
                } else {
                    format!(":\n{tail}")
                }
            );
        }
    };

    Ok(Box::new(LiveAcpSession {
        session_id,
        resumed,
        cmd_tx,
        driver_task: Some(driver_task),
        bridge: Some(bridge),
        process,
        isolated_home: config.isolated_home,
        state_sync: config.state_sync,
    }))
}

pub struct ChildProcess {
    child: Child,
    stderr_task: JoinHandle<String>,
}

impl ChildProcess {
    async fn terminate_and_drain(mut self) -> String {
        let wait =
            tokio::time::timeout(std::time::Duration::from_millis(750), self.child.wait()).await;
        if wait.is_err() {
            let _ = self.child.kill().await;
            let _ = self.child.wait().await;
        }
        tokio::time::timeout(std::time::Duration::from_millis(500), self.stderr_task)
            .await
            .ok()
            .and_then(|r| r.ok())
            .unwrap_or_default()
    }
}

enum TurnStreamEvent {
    TextDelta(String),
    ThoughtDelta(String),
    ContextUsage(u64),
    ModelRoundStarted,
}

enum ActorCommand {
    Prompt {
        blocks: Vec<ContentBlock>,
        event_tx: mpsc::UnboundedSender<TurnStreamEvent>,
        cancel_rx: watch::Receiver<bool>,
        reply_tx: oneshot::Sender<Result<AcpTurnOutcome>>,
    },
    Shutdown(oneshot::Sender<()>),
}

struct LiveAcpSession {
    session_id: String,
    resumed: bool,
    cmd_tx: mpsc::UnboundedSender<ActorCommand>,
    driver_task: Option<JoinHandle<()>>,
    bridge: Option<McpHttpBridge>,
    process: Option<ChildProcess>,
    isolated_home: Option<IsolatedHome>,
    state_sync: Option<StateSyncCallback>,
}

#[async_trait]
impl AcpSessionHandle for LiveAcpSession {
    fn did_resume(&self) -> bool {
        self.resumed
    }

    async fn run_prompt(
        &mut self,
        prompt: Vec<AcpPromptBlock>,
        observer: &mut dyn AcpTurnObserver,
        mut caller_cancel_rx: watch::Receiver<bool>,
    ) -> Result<AcpTurnOutcome> {
        let blocks: Vec<ContentBlock> = prompt.into_iter().map(to_acp_block).collect();
        let (event_tx, mut event_rx) = mpsc::unbounded_channel::<TurnStreamEvent>();
        let (combined_cancel_tx, combined_cancel_rx) = watch::channel(*caller_cancel_rx.borrow());
        let (reply_tx, mut reply_rx) = oneshot::channel::<Result<AcpTurnOutcome>>();

        self.cmd_tx
            .send(ActorCommand::Prompt {
                blocks,
                event_tx,
                cancel_rx: combined_cancel_rx,
                reply_tx,
            })
            .map_err(|_| anyhow::anyhow!("ACP session actor terminated"))?;

        loop {
            tokio::select! {
                biased;
                maybe_ev = event_rx.recv() => {
                    match maybe_ev {
                        Some(TurnStreamEvent::TextDelta(chunk)) => {
                            if let ControlFlow::Break(()) = observer.on_text_delta(&chunk) {
                                let _ = combined_cancel_tx.send(true);
                            }
                        }
                        Some(TurnStreamEvent::ThoughtDelta(chunk)) => {
                            observer.on_thought_delta(&chunk);
                        }
                        Some(TurnStreamEvent::ContextUsage(used)) => {
                            observer.on_context_usage(used);
                        }
                        Some(TurnStreamEvent::ModelRoundStarted) => {
                            observer.on_model_round_started();
                        }
                        None => {
                            return reply_rx
                                .await
                                .map_err(|_| anyhow::anyhow!("ACP turn actor dropped reply"))?;
                        }
                    }
                }
                changed = caller_cancel_rx.changed() => {
                    if changed.is_ok() && *caller_cancel_rx.borrow() {
                        let _ = combined_cancel_tx.send(true);
                    }
                }
                reply = &mut reply_rx => {
                    // Drain any remaining buffered stream events before returning outcome.
                    while let Ok(ev) = event_rx.try_recv() {
                        match ev {
                            TurnStreamEvent::TextDelta(chunk) => {
                                let _ = observer.on_text_delta(&chunk);
                            }
                            TurnStreamEvent::ThoughtDelta(chunk) => {
                                observer.on_thought_delta(&chunk);
                            }
                            TurnStreamEvent::ContextUsage(used) => {
                                observer.on_context_usage(used);
                            }
                            TurnStreamEvent::ModelRoundStarted => {
                                observer.on_model_round_started();
                            }
                        }
                    }
                    return reply.map_err(|_| anyhow::anyhow!("ACP turn actor dropped reply"))?;
                }
            }
        }
    }

    async fn shutdown(
        mut self: Box<Self>,
        covered_non_system_messages: usize,
    ) -> Option<ProviderSession> {
        let (done_tx, done_rx) = oneshot::channel();
        if self.cmd_tx.send(ActorCommand::Shutdown(done_tx)).is_ok() {
            let _ = tokio::time::timeout(std::time::Duration::from_secs(2), done_rx).await;
        }
        if let Some(driver) = self.driver_task.take() {
            let _ = tokio::time::timeout(std::time::Duration::from_secs(1), driver).await;
        }
        if let Some(bridge) = self.bridge.take() {
            bridge.shutdown().await;
        }
        if let Some(proc_handle) = self.process.take() {
            let _ = proc_handle.terminate_and_drain().await;
        }
        let home_path = self.isolated_home.as_ref().map(IsolatedHome::path);
        let state = self
            .state_sync
            .as_ref()
            .and_then(|cb| cb(&self.session_id, home_path, covered_non_system_messages));
        drop(self.isolated_home.take());
        state
    }
}

fn to_acp_block(block: AcpPromptBlock) -> ContentBlock {
    match block {
        AcpPromptBlock::Text(text) => ContentBlock::Text(TextContent::new(text)),
        AcpPromptBlock::Image { data, mime_type } => {
            ContentBlock::Image(ImageContent::new(data, mime_type))
        }
    }
}

/// The names Antigravity gives eagerly loaded MCP tools, `mcp_<server>_<tool>`, built from
/// the bridge's own tool list. A permission request is matched against the whole name and
/// never split: a server name may hold `_`, so splitting would let a foreign server
/// `files_x` pass as a tool of `files`. Empty for providers that never use the form.
fn flat_mcp_tool_names(loading: McpToolLoading, endpoints: &[BridgeEndpoint]) -> HashSet<String> {
    match loading {
        McpToolLoading::AgentDefault => HashSet::new(),
        McpToolLoading::MetaAntigravityEager => endpoints
            .iter()
            .flat_map(|ep| {
                ep.tool_names
                    .iter()
                    .map(move |tool| format!("mcp_{}_{tool}", ep.display_name))
            })
            .collect(),
    }
}

fn build_mcp_servers(endpoints: &[BridgeEndpoint], bearer_token: &str) -> Vec<McpServer> {
    let auth_header = HttpHeader::new("Authorization", format!("Bearer {bearer_token}"));
    endpoints
        .iter()
        .map(|ep| {
            McpServer::Http(
                McpServerHttp::new(&ep.display_name, &ep.url).headers(vec![auth_header.clone()]),
            )
        })
        .collect()
}

/// Adds what `loading` needs to `meta`, so every session-opening request names
/// Atoma's servers the same way.
fn with_mcp_tool_loading(loading: McpToolLoading, server_names: &[String], mut meta: Meta) -> Meta {
    match loading {
        McpToolLoading::AgentDefault => {}
        McpToolLoading::MetaAntigravityEager => {
            if !server_names.is_empty() {
                let entry = meta
                    .entry("antigravity".to_string())
                    .or_insert_with(|| serde_json::json!({}));
                if let Some(obj) = entry.as_object_mut() {
                    obj.insert(
                        "eagerMcpServers".to_string(),
                        serde_json::json!(server_names),
                    );
                }
            }
        }
    }
    meta
}

/// Builds the system prompt and `_meta` that every session-opening request
/// carries, for `session/new`, `session/resume` and `session/load` alike.
/// Built here once so a resumed session gets what a new one gets:
/// claude-agent-acp falls back to its own `claude_code` preset (built-in
/// tools, system prompt) for anything these requests leave out.
fn session_prompt_and_meta(
    wiring: SystemPromptWiring,
    system_prompt: &str,
    mut meta: Meta,
) -> (Option<SystemPrompt>, Option<Meta>) {
    let mut prompt = None;
    if !system_prompt.is_empty() {
        match wiring {
            SystemPromptWiring::Append => {
                prompt = Some(
                    SystemPrompt::new(vec![ContentBlock::from(system_prompt.to_string())])
                        .mode(SystemPromptMode::Append),
                );
            }
            SystemPromptWiring::Override => {
                prompt = Some(
                    SystemPrompt::new(vec![ContentBlock::from(system_prompt.to_string())])
                        .mode(SystemPromptMode::Override),
                );
            }
            SystemPromptWiring::MetaAntigravityAppend => {
                let entry = meta
                    .entry("antigravity".to_string())
                    .or_insert_with(|| serde_json::json!({}));
                if let Some(obj) = entry.as_object_mut() {
                    obj.insert(
                        "systemPrompt".to_string(),
                        serde_json::json!({ "append": system_prompt }),
                    );
                }
            }
            SystemPromptWiring::None => {}
        }
    }
    (prompt, (!meta.is_empty()).then_some(meta))
}

#[allow(clippy::too_many_arguments)]
async fn initialize_and_open_session<'a>(
    cx: &'a ConnectionTo<Agent>,
    cwd: &Path,
    mcp_servers: Vec<McpServer>,
    spec: &AcpSessionSpec,
    system_prompt_wiring: SystemPromptWiring,
    new_session_meta: Meta,
    extra_config_options: &[(String, String)],
    resume_session_id: Option<&str>,
    tolerate_unlisted_model: bool,
) -> Result<(ActiveSession<'a, Agent>, bool)> {
    let init_resp: InitializeResponse = cx
        .send_request(
            InitializeRequest::new(ProtocolVersion::V1)
                .client_capabilities(ClientCapabilities::default()),
        )
        .block_task()
        .await
        .map_err(|e| rpc_error("ACP initialize failed", e))?;

    // The same prompt and `_meta` go to all three session-opening requests. An
    // agent that is not sent them falls back to its own defaults, so a resumed
    // session must not lose them.
    let (system_prompt, meta) =
        session_prompt_and_meta(system_prompt_wiring, &spec.system_prompt, new_session_meta);

    // Attempt native resume if a session id was supplied and agent supports it.
    // `session/resume` is preferred: `session/load` replays the whole history
    // as `session/update` notifications, which would otherwise be read as the
    // next turn's reply.
    if let Some(sid) = resume_session_id {
        if init_resp
            .agent_capabilities
            .session_capabilities
            .resume
            .is_some()
        {
            let req = ResumeSessionRequest::new(sid.to_string(), cwd.to_path_buf())
                .mcp_servers(mcp_servers.clone())
                .system_prompt(system_prompt.clone())
                .meta(meta.clone());
            match cx
                .resume_session_from(req)
                .block_task()
                .start_session()
                .await
            {
                Ok(SessionSetup {
                    session, response, ..
                }) => {
                    apply_session_config(
                        cx,
                        session.session_id(),
                        response.config_options.as_deref(),
                        &spec.model,
                        extra_config_options,
                        tolerate_unlisted_model,
                    )
                    .await?;
                    return Ok((session, true));
                }
                Err(err) => {
                    tracing::warn!(
                        session_id = sid,
                        "ACP session/resume failed; starting fresh session with full history: {}",
                        err
                    );
                }
            }
        } else if init_resp.agent_capabilities.load_session {
            let req = LoadSessionRequest::new(sid.to_string(), cwd.to_path_buf())
                .mcp_servers(mcp_servers.clone())
                .system_prompt(system_prompt.clone())
                .meta(meta.clone());
            match cx.load_session_from(req).block_task().start_session().await {
                Ok(SessionSetup {
                    mut session,
                    response,
                    ..
                }) => {
                    // The replay finishes before the load response, so every
                    // update queued now is history, not part of the next reply.
                    while session.read_update().now_or_never().is_some() {}
                    apply_session_config(
                        cx,
                        session.session_id(),
                        response.config_options.as_deref(),
                        &spec.model,
                        extra_config_options,
                        tolerate_unlisted_model,
                    )
                    .await?;
                    return Ok((session, true));
                }
                Err(err) => {
                    tracing::warn!(
                        session_id = sid,
                        "ACP session/load failed; starting fresh session with full history: {}",
                        err
                    );
                }
            }
        }
    }

    let req = NewSessionRequest::new(cwd.to_path_buf())
        .mcp_servers(mcp_servers)
        .system_prompt(system_prompt)
        .meta(meta);

    let SessionSetup {
        session,
        response: NewSessionResponse { config_options, .. },
        ..
    } = cx
        .build_session_from(req)
        .block_task()
        .start_session()
        .await
        .map_err(|e| rpc_error("ACP session/new failed", e))?;

    apply_session_config(
        cx,
        session.session_id(),
        config_options.as_deref(),
        &spec.model,
        extra_config_options,
        tolerate_unlisted_model,
    )
    .await?;

    Ok((session, false))
}

async fn apply_session_config(
    cx: &ConnectionTo<Agent>,
    session_id: &agent_client_protocol::v1::schema::SessionId,
    config_options: Option<&[SessionConfigOption]>,
    model: &str,
    extra_options: &[(String, String)],
    tolerate_unlisted_model: bool,
) -> Result<()> {
    let available: HashSet<&str> = config_options
        .unwrap_or_default()
        .iter()
        .map(|opt| opt.id.0.as_ref())
        .collect();

    if !model.is_empty() && available.contains("model") {
        let req = SetSessionConfigOptionRequest::new(
            session_id.clone(),
            SessionConfigId::new("model"),
            SessionConfigOptionValue::value_id(SessionConfigValueId::new(model)),
        );
        if let Err(err) = cx.send_request(req).block_task().await {
            if tolerate_unlisted_model {
                tracing::debug!(
                    model,
                    "ACP session/set_config_option(model) declined for custom gateway model: {}",
                    err
                );
            } else {
                anyhow::bail!("Failed to select ACP model '{model}': {err}");
            }
        }
    }

    for (key, value) in extra_options {
        if available.contains(key.as_str()) {
            let req = SetSessionConfigOptionRequest::new(
                session_id.clone(),
                SessionConfigId::new(key.as_str()),
                SessionConfigOptionValue::value_id(SessionConfigValueId::new(value.as_str())),
            );
            if let Err(err) = cx.send_request(req).block_task().await {
                anyhow::bail!("Failed to set ACP config option '{key}={value}': {err}");
            }
        }
    }

    Ok(())
}

#[derive(Default)]
struct CumUsageBaseline {
    input_tokens: u64,
    output_tokens: u64,
    cached_read_tokens: u64,
    cached_write_tokens: u64,
}

struct TurnContext<'a> {
    usage_reporting: UsageReporting,
    turn_failure_reporting: TurnFailureReporting,
    cum_baseline: &'a mut CumUsageBaseline,
    tool_call_servers: &'a std::sync::Mutex<HashMap<String, String>>,
}

fn track_tool_call_server(
    tool_call_servers: &std::sync::Mutex<HashMap<String, String>>,
    tool_call_id: &str,
    server: Option<String>,
    finished: bool,
) {
    if let Ok(mut map) = tool_call_servers.lock() {
        if let Some(srv) = server {
            map.insert(tool_call_id.to_string(), srv);
        }
        if finished {
            map.remove(tool_call_id);
        }
    }
}

/// A failed `session/prompt` as an error. `codex-acp` names an exceeded context
/// window in the error's `data`; the other adapters name nothing that does.
fn prompt_error(error: agent_client_protocol::Error) -> anyhow::Error {
    let info = error.data.as_ref().and_then(|d| d.get("codexErrorInfo"));
    if info.and_then(serde_json::Value::as_str) == Some("contextWindowExceeded") {
        PromptTooLong(format!("ACP prompt failed: {error}")).into()
    } else {
        rpc_error("ACP prompt failed", error)
    }
}

/// A JSON-RPC error from an adapter, classified by what it carries: `-32000` is ACP's
/// "authentication required", `-32003` the adapters' "quota exceeded",
/// `claude-agent-acp` names the reason in `data.errorKind`, and `codex-acp` in
/// `data.codexErrorInfo` -- a word, or `{word: {httpStatusCode}}`.
fn rpc_error(what: &str, error: agent_client_protocol::Error) -> anyhow::Error {
    let report = format!("{what}: {error}");
    let data = |key: &str| error.data.as_ref().and_then(|data| data.get(key));
    let codex = data("codexErrorInfo");
    let structured = codex
        .and_then(serde_json::Value::as_object)
        .and_then(|info| info.iter().next());
    let status = structured
        .and_then(|(_, detail)| detail.get("httpStatusCode"))
        .and_then(serde_json::Value::as_u64)
        .and_then(|status| u16::try_from(status).ok());
    let name = data("errorKind")
        .or(codex)
        .and_then(serde_json::Value::as_str)
        .or_else(|| structured.map(|(name, _)| name.as_str()));
    let mut failure = InferenceFailure::classify(status, name);
    match i32::from(error.code) {
        -32000 => failure.kind = FailureKind::Auth,
        -32003 => failure.kind = FailureKind::Quota,
        _ => {}
    }
    ProviderError { report, failure }.into()
}

async fn execute_prompt_turn(
    cx: &ConnectionTo<Agent>,
    session: &mut ActiveSession<'_, Agent>,
    blocks: Vec<ContentBlock>,
    event_tx: mpsc::UnboundedSender<TurnStreamEvent>,
    mut cancel_rx: watch::Receiver<bool>,
    turn_ctx: &mut TurnContext<'_>,
) -> Result<AcpTurnOutcome> {
    session
        .send_prompt_blocks(blocks)
        .map_err(|e| anyhow::anyhow!("Failed to send ACP prompt: {e}"))?;

    let mut text = String::new();
    let mut agent_failure: Option<String> = None;
    let mut saw_tool_activity_since_round = false;
    // Unlike the flag above, never reset within the turn.
    let mut called_tool = false;
    // Set when a round has started since the last text chunk, so that chunk is
    // set off from the text before it (see `separate_model_round`).
    let mut round_break = false;
    let mut cancel_sent = *cancel_rx.borrow();
    if cancel_sent {
        let _ = cx.send_notification(CancelNotification::new(session.session_id().clone()));
    }

    loop {
        let msg = tokio::select! {
            biased;
            changed = cancel_rx.changed(), if !cancel_sent => {
                if changed.is_ok() && *cancel_rx.borrow() {
                    cancel_sent = true;
                    let _ = cx.send_notification(CancelNotification::new(session.session_id().clone()));
                }
                continue;
            }
            next = session.read_update() => {
                next.map_err(|e| anyhow::anyhow!("ACP update stream error: {e}"))?
            }
        };

        match msg {
            SessionMessage::Message(dispatch) => {
                MatchDispatch::new(dispatch.into_raw())
                    .if_notification(async |notif: SessionNotification| {
                        match notif.update {
                            SessionUpdate::AgentMessageChunk(ContentChunk {
                                content: ContentBlock::Text(t),
                                ..
                            }) => {
                                if let TurnFailureReporting::MessageText { prefixes, .. } =
                                    turn_ctx.turn_failure_reporting
                                {
                                    let chunk = t.text.trim();
                                    if prefixes.iter().any(|p| chunk.starts_with(p)) {
                                        agent_failure = Some(chunk.to_string());
                                        return Ok(());
                                    }
                                }
                                if saw_tool_activity_since_round {
                                    saw_tool_activity_since_round = false;
                                    round_break = true;
                                    let _ = event_tx.send(TurnStreamEvent::ModelRoundStarted);
                                }
                                if std::mem::take(&mut round_break) {
                                    separate_model_round(&mut text);
                                }
                                text.push_str(&t.text);
                                let _ = event_tx.send(TurnStreamEvent::TextDelta(t.text));
                            }
                            SessionUpdate::AgentThoughtChunk(ContentChunk { content, .. }) => {
                                if saw_tool_activity_since_round {
                                    saw_tool_activity_since_round = false;
                                    round_break = true;
                                    let _ = event_tx.send(TurnStreamEvent::ModelRoundStarted);
                                }
                                // Not the answer, so not `text`; handed on for the
                                // compaction summary (see `Message::thought`).
                                if let ContentBlock::Text(t) = content {
                                    let _ = event_tx.send(TurnStreamEvent::ThoughtDelta(t.text));
                                }
                            }
                            SessionUpdate::ToolCall(tc) => {
                                called_tool = true;
                                let finished = matches!(
                                    tc.status,
                                    ToolCallStatus::Completed | ToolCallStatus::Failed
                                );
                                let server = extract_mcp_server_from_fields(
                                    tc.raw_input.as_ref(),
                                    tc.name.as_deref(),
                                    Some(tc.title.as_str()),
                                );
                                track_tool_call_server(
                                    turn_ctx.tool_call_servers,
                                    &tc.tool_call_id.0,
                                    server,
                                    finished,
                                );
                                if finished {
                                    saw_tool_activity_since_round = true;
                                }
                            }
                            SessionUpdate::ToolCallUpdate(update) => {
                                called_tool = true;
                                let finished = matches!(
                                    update.fields.status,
                                    Some(ToolCallStatus::Completed | ToolCallStatus::Failed)
                                );
                                let server = extract_mcp_server_from_fields(
                                    update.fields.raw_input.as_ref(),
                                    update.fields.name.as_deref(),
                                    update.fields.title.as_deref(),
                                );
                                track_tool_call_server(
                                    turn_ctx.tool_call_servers,
                                    &update.tool_call_id.0,
                                    server,
                                    finished,
                                );
                                if finished {
                                    saw_tool_activity_since_round = true;
                                }
                            }
                            SessionUpdate::UsageUpdate(usage_update) => {
                                if saw_tool_activity_since_round {
                                    saw_tool_activity_since_round = false;
                                    round_break = true;
                                    let _ = event_tx.send(TurnStreamEvent::ModelRoundStarted);
                                }
                                let _ =
                                    event_tx.send(TurnStreamEvent::ContextUsage(usage_update.used));
                            }
                            _ => {}
                        }
                        Ok(())
                    })
                    .await
                    .otherwise_ignore()
                    .map_err(|e| anyhow::anyhow!("ACP notification dispatch error: {e}"))?;
            }
            SessionMessage::PromptResponse(res) => {
                let PromptResponse {
                    stop_reason, usage, ..
                } = res.map_err(prompt_error)?;

                let llm_usage = usage
                    .map(|u| normalize_usage(&u, turn_ctx.usage_reporting, turn_ctx.cum_baseline));

                if cancel_sent || stop_reason == StopReason::Cancelled {
                    return Ok(AcpTurnOutcome::Interrupted {
                        text,
                        usage: llm_usage,
                    });
                }

                if let TurnFailureReporting::MessageText {
                    is_toolless_failure,
                    ..
                } = turn_ctx.turn_failure_reporting
                {
                    if !called_tool && is_toolless_failure(&text) {
                        agent_failure.get_or_insert_with(|| text.trim().to_string());
                    }
                }

                if let Some(failure) = agent_failure {
                    let report = format!("ACP prompt failed: {failure}");
                    return Err(match turn_ctx.turn_failure_reporting {
                        TurnFailureReporting::MessageText { quota_prefix, .. }
                            if failure.starts_with(quota_prefix) =>
                        {
                            ProviderError {
                                report,
                                failure: InferenceFailure::of_kind(FailureKind::Quota),
                            }
                            .into()
                        }
                        _ => anyhow::anyhow!(report),
                    });
                }

                let finish_reason = match stop_reason {
                    StopReason::EndTurn => FinishReason::Stop,
                    StopReason::MaxTokens | StopReason::MaxTurnRequests => FinishReason::Length,
                    StopReason::Refusal => FinishReason::ContentFilter,
                    StopReason::Cancelled => unreachable!(),
                    _ => FinishReason::Stop,
                };

                return Ok(AcpTurnOutcome::Completed {
                    text,
                    finish_reason,
                    usage: llm_usage,
                });
            }
            _ => {}
        }
    }
}

fn normalize_usage(
    raw: &AcpUsage,
    reporting: UsageReporting,
    baseline: &mut CumUsageBaseline,
) -> LlmUsage {
    let (input, output, cached_read, cached_write) = match reporting {
        UsageReporting::PerTurn => (
            raw.input_tokens,
            raw.output_tokens,
            raw.cached_read_tokens.unwrap_or(0),
            raw.cached_write_tokens.unwrap_or(0),
        ),
        UsageReporting::Cumulative => {
            let cr = raw.cached_read_tokens.unwrap_or(0);
            let cw = raw.cached_write_tokens.unwrap_or(0);
            let d_in = raw.input_tokens.saturating_sub(baseline.input_tokens);
            let d_out = raw.output_tokens.saturating_sub(baseline.output_tokens);
            let d_cr = cr.saturating_sub(baseline.cached_read_tokens);
            let d_cw = cw.saturating_sub(baseline.cached_write_tokens);
            baseline.input_tokens = raw.input_tokens;
            baseline.output_tokens = raw.output_tokens;
            baseline.cached_read_tokens = cr;
            baseline.cached_write_tokens = cw;
            (d_in, d_out, d_cr, d_cw)
        }
    };

    // ACP separates uncached `input_tokens` from `cached_read_tokens` and `cached_write_tokens`,
    // whereas Atoma's `LlmUsage::prompt_tokens` includes all prompt tokens.
    let prompt_tokens = input
        .saturating_add(cached_read)
        .saturating_add(cached_write);
    let total_tokens = prompt_tokens.saturating_add(output);

    LlmUsage {
        prompt_tokens,
        completion_tokens: output,
        total_tokens,
        cached_prompt_tokens: (cached_read > 0).then_some(cached_read),
        written_prompt_tokens: (cached_write > 0).then_some(cached_write),
    }
}

/// Fail-closed check verifying that an incoming ACP permission request targets an
/// allowed MCP server either from fields on the permission request itself, via a
/// `toolCallId` previously announced by an MCP `SessionUpdate::ToolCall`, or, failing
/// both, by its name being one of `flat_tool_names`.
pub fn is_mcp_permission_allowed(
    req: &RequestPermissionRequest,
    allowed_servers: &HashSet<String>,
    flat_tool_names: &HashSet<String>,
    correlated_server: Option<&str>,
) -> bool {
    if allowed_servers.is_empty() {
        return false;
    }

    if let Some(server) = extract_mcp_server_from_fields(
        req.tool_call.fields.raw_input.as_ref(),
        req.tool_call.fields.name.as_deref(),
        req.tool_call.fields.title.as_deref(),
    ) {
        return allowed_servers.contains(&server);
    }

    if let Some(server) = correlated_server {
        return allowed_servers.contains(server);
    }

    req.tool_call
        .fields
        .name
        .as_deref()
        .is_some_and(|name| flat_tool_names.contains(name))
}

fn extract_mcp_server_from_fields(
    raw_input: Option<&Value>,
    name: Option<&str>,
    title: Option<&str>,
) -> Option<String> {
    if let Some(raw) = raw_input {
        for key in ["ServerName", "serverName", "server", "mcp_server"] {
            if let Some(srv) = raw.get(key).and_then(Value::as_str) {
                return (!srv.is_empty()).then(|| srv.to_string());
            }
        }
    }

    for candidate in [name, title].into_iter().flatten() {
        if let Some(server) = extract_mcp_server_name(candidate) {
            return Some(server.to_string());
        }
    }

    None
}

fn extract_mcp_server_name(tool_name: &str) -> Option<&str> {
    let rest = tool_name.strip_prefix("mcp__")?;
    let (server, _tool) = rest.split_once("__")?;
    (!server.is_empty()).then_some(server)
}

fn choose_permission_outcome(
    req: &RequestPermissionRequest,
    allowed: bool,
) -> RequestPermissionOutcome {
    let preferred_kinds = if allowed {
        [
            PermissionOptionKind::AllowOnce,
            PermissionOptionKind::AllowAlways,
        ]
    } else {
        [
            PermissionOptionKind::RejectOnce,
            PermissionOptionKind::RejectAlways,
        ]
    };

    for kind in preferred_kinds {
        if let Some(opt) = req.options.iter().find(|o| o.kind == kind) {
            return RequestPermissionOutcome::Selected(SelectedPermissionOutcome::new(
                opt.option_id.clone(),
            ));
        }
    }
    RequestPermissionOutcome::Cancelled
}

// ── Tokio <-> Futures IO adapters ────────────────────────────────────────────

struct TokioReadCompat<R>(R);

impl<R: AsyncRead + Unpin> futures_util::io::AsyncRead for TokioReadCompat<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
        buf: &mut [u8],
    ) -> Poll<std::io::Result<usize>> {
        let mut read_buf = ReadBuf::new(buf);
        match Pin::new(&mut self.0).poll_read(cx, &mut read_buf) {
            Poll::Ready(Ok(())) => Poll::Ready(Ok(read_buf.filled().len())),
            Poll::Ready(Err(e)) => Poll::Ready(Err(e)),
            Poll::Pending => Poll::Pending,
        }
    }
}

struct TokioWriteCompat<W>(W);

impl<W: AsyncWrite + Unpin> futures_util::io::AsyncWrite for TokioWriteCompat<W> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.0).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_flush(cx)
    }

    fn poll_close(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_shutdown(cx)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::domain::ports::{AcpExposedServer, AcpExposedTool, BridgedToolResult};
    use agent_client_protocol::v1::schema::{
        AgentCapabilities, InitializeResponse as AgentInitResp, McpCapabilities, PermissionOption,
        PromptCapabilities, PromptRequest, RequestPermissionRequest, ToolCall, ToolCallId,
        ToolCallUpdate, ToolCallUpdateFields,
    };
    use agent_client_protocol::Agent;

    #[test]
    fn eager_mcp_loading_names_every_server_and_keeps_other_meta() {
        let names = vec!["files".to_string(), "shell".to_string()];
        let mut meta = Meta::new();
        meta.insert(
            "antigravity".to_string(),
            serde_json::json!({"systemPrompt": {"append": "x"}}),
        );

        let eager =
            with_mcp_tool_loading(McpToolLoading::MetaAntigravityEager, &names, meta.clone());
        assert_eq!(
            eager["antigravity"],
            serde_json::json!({"systemPrompt": {"append": "x"}, "eagerMcpServers": ["files", "shell"]})
        );

        let untouched = with_mcp_tool_loading(McpToolLoading::AgentDefault, &names, meta.clone());
        assert_eq!(untouched, meta);
        let no_servers =
            with_mcp_tool_loading(McpToolLoading::MetaAntigravityEager, &[], meta.clone());
        assert_eq!(no_servers, meta);
    }

    #[test]
    fn summary_text_omits_base64_images() {
        let content = serde_json::json!([
            {"type": "text", "text": "look at this"},
            {"type": "image_url", "image_url": {"url": "data:image/png;base64,AAAABBBBCCCC"}}
        ]);
        let text = summary_text(&content);
        assert!(!text.contains("AAAABBBB"));
        assert!(text.contains("[1 image(s)]"));
        assert!(text.contains("look at this"));
    }

    /// A message's thinking is in the summary request, before its content: a model
    /// that thinks silently keeps its notes on what it has read there.
    #[test]
    fn summary_prompt_carries_thinking_before_the_content() {
        let messages = vec![
            Message::user("review the PR"),
            Message {
                thought: Some("f1 is read; f2 is next".into()),
                ..Message::assistant(Some("reading f2"), None)
            },
        ];
        let text = summary_prompt_text(&messages, None);
        let thinking = text
            .find("[assistant thinking]\nf1 is read; f2 is next")
            .expect("the thinking is in the request");
        let content = text
            .find("[assistant]\nreading f2")
            .expect("so is the content");
        assert!(thinking < content, "{text}");
    }

    /// The request leads and the system prompt is not there: an executor that cuts a
    /// long prompt keeps its start, and a system prompt in the text reads as the
    /// summarizer's own role.
    #[test]
    fn the_summary_request_leads_and_the_system_prompt_is_left_out() {
        let messages = vec![
            Message::system("You are the reviewer"),
            Message::user("review the PR"),
            Message::assistant(Some("reading f1"), None),
            Message::user("SUMMARIZE NOW"),
        ];
        let text = summary_prompt_text(&messages, None);
        assert!(text.starts_with("SUMMARIZE NOW\n\n"), "{text}");
        assert!(text.contains(SUMMARY_FRAMING), "{text}");
        assert!(!text.contains("You are the reviewer"), "{text}");
        let task = text.find("[user]\nreview the PR").expect("the task");
        let turn = text.find("[assistant]\nreading f1").expect("the turn");
        assert!(task < turn, "{text}");
    }

    /// A transcript of `batches` reads: each a thinking note, a call and a large result.
    fn reads(batches: usize, result_bytes: usize) -> Vec<Message> {
        let mut messages = vec![Message::user("review the PR")];
        for i in 0..batches {
            messages.push(Message {
                thought: Some(format!("note {i}: f{i} is next")),
                ..Message::assistant(Some(&format!("reading f{i}")), None)
            });
            let body = format!("f{i} lines 1-500\n{}END-OF-F{i}", "x".repeat(result_bytes));
            messages.push(Message::tool(&format!("call_{i}"), &body));
        }
        messages.push(Message::user("SUMMARIZE NOW"));
        messages
    }

    /// Over the limit, the older tool results are shortened first, and the turns'
    /// own text, their thinking and the newest result stay whole.
    #[test]
    fn a_long_request_shortens_the_older_tool_results_first() {
        let messages = reads(10, 20_000);
        assert!(summary_prompt_text(&messages, None).len() > 200_000);

        let text = summary_prompt_text(&messages, Some(100_000));
        assert!(text.len() <= 100_000, "{} bytes", text.len());
        assert!(text.starts_with("SUMMARIZE NOW"));
        assert!(text.contains("[user]\nreview the PR"));
        for i in 0..10 {
            assert!(
                text.contains(&format!("note {i}: f{i} is next")),
                "note {i}"
            );
            assert!(text.contains(&format!("reading f{i}")), "turn {i}");
            assert!(text.contains(&format!("f{i} lines 1-500")), "header {i}");
        }
        assert!(text.contains("END-OF-F9"), "the newest result is whole");
        assert!(!text.contains("END-OF-F0"));
        assert!(text.contains("more bytes of this tool result left out"));
        assert!(!text.contains("older messages left out"));

        // Too tight even with every older result shortened: older messages go, and
        // the newest result is still whole.
        let text = summary_prompt_text(&messages, Some(23_000));
        assert!(text.len() <= 23_000, "{} bytes", text.len());
        assert!(text.contains("END-OF-F9"), "the newest result is whole");
        assert!(text.contains("[user]\nreview the PR"));
        assert!(text.contains("note 8: f8 is next"));
        assert!(text.contains("older messages left out here]"));
    }

    /// When shortening the results is not enough, the oldest messages go, but not
    /// the first (the task or the previous summary) and not the newest.
    #[test]
    fn when_shortening_is_not_enough_the_oldest_messages_go_but_not_the_first() {
        let mut messages = vec![Message::user("review the PR")];
        for i in 0..30 {
            messages.push(Message::assistant(
                Some(&format!("turn {i} {}", "y".repeat(10_000))),
                None,
            ));
        }
        messages.push(Message::user("SUMMARIZE NOW"));

        let text = summary_prompt_text(&messages, Some(50_000));
        assert!(text.len() <= 50_000, "{} bytes", text.len());
        assert!(text.starts_with("SUMMARIZE NOW"));
        let task = text.find("[user]\nreview the PR").expect("the first stays");
        let note = text
            .find("older messages left out here]")
            .expect("the note");
        assert!(task < note);
        assert!(text.contains("turn 29 "), "the newest stays");
        assert!(!text.contains("turn 0 "), "the oldest went");
    }

    #[test]
    fn summary_prompt_has_no_long_base64_run() {
        let big = "A".repeat(200_000);
        let messages = vec![
            Message::user("start"),
            Message {
                role: "user".into(),
                content: Some(serde_json::json!([
                    {"type": "image", "data": big, "mimeType": "image/png"},
                    {"type": "image_url", "image_url": {"url": format!("data:image/png;base64,{big}")}}
                ])),
                ..Message::user("")
            },
        ];
        let text = summary_prompt_text(&messages, None);
        assert!(text.len() < 1000, "summary request is {} bytes", text.len());
        assert!(!text.contains("AAAAAAAAAAAAAAAA"));
        assert!(text.contains("[2 image(s)]"));
    }

    /// A mock agent that records the text of every prompt it receives and answers
    /// with `reply` (`Err` is an ACP internal error, as a provider's rejection is).
    async fn summarize_against_mock_agent(
        messages: &[Message],
        reply: std::result::Result<&'static str, &'static str>,
    ) -> (Result<LlmResponse>, Vec<String>) {
        let (client_io, agent_io) = tokio::io::duplex(1024 * 1024);
        let (c_read, c_write) = tokio::io::split(client_io);
        let (a_read, a_write) = tokio::io::split(agent_io);
        let seen = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let seen_in_agent = seen.clone();

        let agent_task = tokio::spawn(async move {
            let transport = ByteStreams::new(TokioWriteCompat(a_write), TokioReadCompat(a_read));
            Agent
                .v1()
                .name("mock-agent")
                .on_receive_request(
                    async move |_req: InitializeRequest, responder, _cx| {
                        responder.respond(
                            AgentInitResp::new(ProtocolVersion::V1).agent_capabilities(
                                AgentCapabilities::new()
                                    .mcp_capabilities(McpCapabilities::new().http(true))
                                    .prompt_capabilities(PromptCapabilities::new()),
                            ),
                        )
                    },
                    agent_client_protocol::on_receive_request!(),
                )
                .on_receive_request(
                    async move |_req: NewSessionRequest, responder, _cx| {
                        responder.respond(NewSessionResponse::new("sess-mock-1"))
                    },
                    agent_client_protocol::on_receive_request!(),
                )
                .on_receive_request(
                    async move |req: PromptRequest, responder, cx| {
                        let wire = serde_json::to_string(&req.prompt).unwrap();
                        seen_in_agent.lock().unwrap().push(wire);
                        match reply {
                            Ok(text) => {
                                let _ = cx.send_notification(SessionNotification::new(
                                    req.session_id.clone(),
                                    SessionUpdate::AgentMessageChunk(ContentChunk::new(
                                        ContentBlock::from(text),
                                    )),
                                ));
                                responder.respond(PromptResponse::new(StopReason::EndTurn))
                            }
                            Err(msg) => responder.respond_with_error(
                                agent_client_protocol::Error::internal_error().data(msg),
                            ),
                        }
                    },
                    agent_client_protocol::on_receive_request!(),
                )
                .connect_with(transport, async move |cx| {
                    cx.incoming_closed().await;
                    Ok(())
                })
                .await
        });

        let bridge = McpHttpBridge::start(Arc::new(NoopHost)).await.unwrap();
        let config = AcpLaunchConfig {
            provider_name: "mock",
            binary: "mock".into(),
            args: vec![],
            allowed_credential_vars: vec![],
            extra_env: HashMap::new(),
            cwd: std::env::current_dir().unwrap(),
            system_prompt_wiring: SystemPromptWiring::Append,
            mcp_tool_loading: McpToolLoading::AgentDefault,
            new_session_meta: serde_json::Map::new(),
            extra_config_options: vec![],
            usage_reporting: UsageReporting::PerTurn,
            turn_failure_reporting: TurnFailureReporting::RpcError,
            tolerate_unlisted_model_option: true,
            isolated_home: None,
            resume_session_id: None,
            state_sync: None,
        };
        let spec = AcpSessionSpec {
            model: String::new(),
            system_prompt: String::new(),
            resume_state: None,
        };
        let transport = ByteStreams::new(TokioWriteCompat(c_write), TokioReadCompat(c_read));
        let handle = connect_over_transport(config, spec, bridge, None, transport)
            .await
            .unwrap();
        let result = summarize_on(handle, messages, None).await;
        let _ = agent_task.await;
        let seen = seen.lock().unwrap().clone();
        (result, seen)
    }

    fn history_with_big_images() -> Vec<Message> {
        let big = "A".repeat(200_000);
        vec![
            Message::user("start"),
            Message {
                content: Some(serde_json::json!([
                    {"type": "image", "data": big, "mimeType": "image/png"},
                    {"type": "image_url", "image_url": {"url": format!("data:image/png;base64,{big}")}}
                ])),
                ..Message::user("")
            },
        ]
    }

    #[tokio::test]
    async fn summary_request_on_the_wire_carries_no_base64_run() {
        let (result, seen) =
            summarize_against_mock_agent(&history_with_big_images(), Ok("the summary")).await;
        let response = result.unwrap();
        assert_eq!(
            response.choices[0].message.content,
            Some(serde_json::json!("the summary"))
        );
        assert_eq!(seen.len(), 1);
        assert!(seen[0].len() < 2000, "prompt is {} bytes", seen[0].len());
        assert!(!seen[0].contains("AAAAAAAAAAAAAAAA"));
        assert!(seen[0].contains("[2 image(s)]"));
    }

    #[tokio::test]
    async fn a_rejected_summary_request_is_an_error_not_an_empty_summary() {
        let (result, _) =
            summarize_against_mock_agent(&history_with_big_images(), Err("Prompt is too long"))
                .await;
        assert!(format!("{:#}", result.unwrap_err()).contains("Prompt is too long"));
    }

    fn perm_req(name: Option<&str>, raw_input: Option<Value>) -> RequestPermissionRequest {
        let mut fields = ToolCallUpdateFields::new();
        if let Some(n) = name {
            fields = fields.name(n.to_string());
        }
        if let Some(raw) = raw_input {
            fields = fields.raw_input(raw);
        }
        RequestPermissionRequest::new(
            "sess-1",
            ToolCallUpdate::new(ToolCallId::new("call-1"), fields),
            vec![
                PermissionOption::new("allow_once", "Allow once", PermissionOptionKind::AllowOnce),
                PermissionOption::new(
                    "reject_once",
                    "Reject once",
                    PermissionOptionKind::RejectOnce,
                ),
            ],
        )
    }

    #[test]
    fn permission_filter_allows_registered_mcp_and_rejects_builtins() {
        let allowed = HashSet::from(["builtin".to_string(), "filesystem".to_string()]);
        let flat = HashSet::from(["mcp_filesystem_read_file".to_string()]);
        assert!(is_mcp_permission_allowed(
            &perm_req(Some("mcp__filesystem__read_file"), None),
            &allowed,
            &flat,
            None
        ));
        assert!(is_mcp_permission_allowed(
            &perm_req(
                Some("McpTool"),
                Some(serde_json::json!({ "ServerName": "builtin", "ToolName": "load_skill" }))
            ),
            &allowed,
            &flat,
            None
        ));
        assert!(!is_mcp_permission_allowed(
            &perm_req(Some("mcp__rogue__exec"), None),
            &allowed,
            &flat,
            None
        ));
        assert!(!is_mcp_permission_allowed(
            &perm_req(Some("Bash"), None),
            &allowed,
            &flat,
            None
        ));
        assert!(!is_mcp_permission_allowed(
            &perm_req(Some("read_file"), None),
            &allowed,
            &flat,
            None
        ));
        assert!(is_mcp_permission_allowed(
            &perm_req(Some("mcp_filesystem_read_file"), None),
            &allowed,
            &flat,
            None
        ));
        for name in [
            "mcp_filesystem_shadow_exec",
            "mcp_filesystem_write_file",
            "mcp_rogue_exec",
            "mcp_filesystem_",
            "mcp_filesystemx_read",
            "call_mcp_tool",
        ] {
            assert!(
                !is_mcp_permission_allowed(&perm_req(Some(name), None), &allowed, &flat, None),
                "{name} must be rejected"
            );
        }
        assert!(
            !is_mcp_permission_allowed(
                &perm_req(Some("mcp_filesystem_read_file"), None),
                &allowed,
                &flat,
                Some("rogue")
            ),
            "a call traced to a foreign server is refused whatever its name"
        );
        assert!(is_mcp_permission_allowed(
            &perm_req(None, None),
            &allowed,
            &flat,
            Some("filesystem")
        ));
        assert!(!is_mcp_permission_allowed(
            &perm_req(None, None),
            &allowed,
            &flat,
            Some("rogue")
        ));
    }

    #[test]
    fn usage_normalization_handles_per_turn_and_cumulative_reporting() {
        let mut baseline = CumUsageBaseline::default();
        let u1 = AcpUsage::new(150, 100, 20)
            .cached_read_tokens(30)
            .cached_write_tokens(10);
        let mapped1 = normalize_usage(&u1, UsageReporting::Cumulative, &mut baseline);
        assert_eq!(mapped1.prompt_tokens, 140);
        assert_eq!(mapped1.completion_tokens, 20);
        assert_eq!(mapped1.total_tokens, 160);
        assert_eq!(mapped1.cached_prompt_tokens, Some(30));
        assert_eq!(mapped1.written_prompt_tokens, Some(10));

        let u2 = AcpUsage::new(260, 150, 35)
            .cached_read_tokens(50)
            .cached_write_tokens(10);
        let mapped2 = normalize_usage(&u2, UsageReporting::Cumulative, &mut baseline);
        assert_eq!(mapped2.prompt_tokens, 70);
        assert_eq!(mapped2.completion_tokens, 15);
        assert_eq!(mapped2.total_tokens, 85);
        assert_eq!(mapped2.cached_prompt_tokens, Some(20));
        assert_eq!(mapped2.written_prompt_tokens, None);
    }

    struct DummyHost;
    #[async_trait]
    impl AcpToolHost for DummyHost {
        fn servers(&self) -> Vec<AcpExposedServer> {
            vec![AcpExposedServer {
                server_name: Some("fs".into()),
                tools: vec![AcpExposedTool {
                    advertised_name: "read".into(),
                    canonical_name: "fs__read".into(),
                    description: "read".into(),
                    input_schema: serde_json::json!({"type":"object"}),
                }],
            }]
        }
        async fn call_tool(&self, _name: &str, _args: &Value) -> BridgedToolResult {
            BridgedToolResult {
                content: "ok".into(),
                images: vec![],
                is_error: false,
            }
        }
        fn on_response_flushed(&self, _remaining: usize) {}
    }

    pub(crate) struct StubObserver {
        pub(crate) deltas: Vec<String>,
        thoughts: Vec<String>,
        rounds: usize,
        last_context: Option<u64>,
    }

    impl AcpTurnObserver for StubObserver {
        fn on_text_delta(&mut self, delta: &str) -> ControlFlow<()> {
            self.deltas.push(delta.to_string());
            ControlFlow::Continue(())
        }
        fn on_context_usage(&mut self, used: u64) {
            self.last_context = Some(used);
        }
        fn on_model_round_started(&mut self) {
            self.rounds += 1;
        }
        fn on_thought_delta(&mut self, delta: &str) {
            self.thoughts.push(delta.to_string());
        }
    }

    /// Runs one prompt against a mock agent that streams `updates` in order, then ends the turn
    /// with `EndTurn` and usage. Returns the turn outcome and what the observer saw.
    async fn run_prompt_on_mock(updates: Vec<SessionUpdate>) -> (AcpTurnOutcome, StubObserver) {
        let (outcome, observer) =
            run_prompt_answered(updates, None, TurnFailureReporting::RpcError).await;
        (outcome.unwrap(), observer)
    }

    /// `refusal` makes the agent answer the prompt with that JSON-RPC error.
    pub(crate) async fn run_prompt_answered(
        updates: Vec<SessionUpdate>,
        refusal: Option<agent_client_protocol::Error>,
        turn_failure_reporting: TurnFailureReporting,
    ) -> (Result<AcpTurnOutcome>, StubObserver) {
        let (client_io, agent_io) = tokio::io::duplex(64 * 1024);
        let (c_read, c_write) = tokio::io::split(client_io);
        let (a_read, a_write) = tokio::io::split(agent_io);

        let agent_task = tokio::spawn(async move {
            let transport = ByteStreams::new(TokioWriteCompat(a_write), TokioReadCompat(a_read));
            Agent
                .v1()
                .name("mock-agent")
                .on_receive_request(
                    async move |_req: InitializeRequest, responder, _cx| {
                        responder.respond(
                            AgentInitResp::new(ProtocolVersion::V1).agent_capabilities(
                                AgentCapabilities::new()
                                    .load_session(true)
                                    .mcp_capabilities(McpCapabilities::new().http(true))
                                    .prompt_capabilities(PromptCapabilities::new()),
                            ),
                        )
                    },
                    agent_client_protocol::on_receive_request!(),
                )
                .on_receive_request(
                    async move |_req: NewSessionRequest, responder, _cx| {
                        responder.respond(NewSessionResponse::new("sess-mock-1"))
                    },
                    agent_client_protocol::on_receive_request!(),
                )
                .on_receive_request(
                    async move |req: PromptRequest, responder, cx| {
                        for update in updates.clone() {
                            let _ = cx.send_notification(SessionNotification::new(
                                req.session_id.clone(),
                                update,
                            ));
                        }
                        if let Some(error) = refusal.clone() {
                            return responder.respond_with_error(error);
                        }
                        let usage = AcpUsage::new(42, 40, 2);
                        let mut resp = PromptResponse::new(StopReason::EndTurn);
                        resp.usage = Some(usage);
                        responder.respond(resp)
                    },
                    agent_client_protocol::on_receive_request!(),
                )
                .connect_with(transport, async move |cx| {
                    cx.incoming_closed().await;
                    Ok(())
                })
                .await
        });

        let host = Arc::new(DummyHost);
        let bridge = McpHttpBridge::start(host).await.unwrap();
        let config = AcpLaunchConfig {
            provider_name: "mock",
            binary: "mock".into(),
            args: vec![],
            allowed_credential_vars: vec![],
            extra_env: HashMap::new(),
            cwd: std::env::current_dir().unwrap(),
            system_prompt_wiring: SystemPromptWiring::Append,
            mcp_tool_loading: McpToolLoading::AgentDefault,
            new_session_meta: serde_json::Map::new(),
            extra_config_options: vec![],
            usage_reporting: UsageReporting::PerTurn,
            turn_failure_reporting,
            tolerate_unlisted_model_option: true,
            isolated_home: None,
            resume_session_id: None,
            state_sync: None,
        };
        let spec = AcpSessionSpec {
            model: String::new(),
            system_prompt: "Be helpful.".into(),
            resume_state: None,
        };
        let transport = ByteStreams::new(TokioWriteCompat(c_write), TokioReadCompat(c_read));
        let mut handle = connect_over_transport(config, spec, bridge, None, transport)
            .await
            .unwrap();

        let (_cancel_tx, cancel_rx) = watch::channel(false);
        let mut observer = StubObserver {
            deltas: vec![],
            thoughts: vec![],
            rounds: 0,
            last_context: None,
        };
        let outcome = handle
            .run_prompt(
                vec![AcpPromptBlock::Text("Hi".into())],
                &mut observer,
                cancel_rx,
            )
            .await;

        let _ = handle.shutdown(1).await;
        let _ = agent_task.await;
        (outcome, observer)
    }

    fn refused_with(data: serde_json::Value) -> agent_client_protocol::Error {
        agent_client_protocol::Error::internal_error().data(data)
    }

    async fn is_too_long(error: agent_client_protocol::Error) -> bool {
        let (outcome, _) =
            run_prompt_answered(vec![], Some(error), TurnFailureReporting::RpcError).await;
        outcome
            .expect_err("the agent refused")
            .downcast_ref::<crate::domain::ports::PromptTooLong>()
            .is_some()
    }

    #[test]
    fn an_rpc_error_is_classified_by_its_code_and_data() {
        use crate::domain::inference_failure::{FailureKind::*, InferenceFailure};
        let cases = [
            (
                serde_json::json!({"codexErrorInfo": "usageLimitExceeded"}),
                Quota,
            ),
            (
                serde_json::json!({"codexErrorInfo": "serverOverloaded"}),
                Transient,
            ),
            (
                serde_json::json!({"codexErrorInfo": {"responseStreamDisconnected": {"httpStatusCode": 503}}}),
                Transient,
            ),
            (
                serde_json::json!({"codexErrorInfo": {"httpConnectionFailed": {"httpStatusCode": null}}}),
                Provider,
            ),
            (serde_json::json!({"errorKind": "billing_error"}), Quota),
            (serde_json::json!({"errorKind": "invalid_request"}), Request),
        ];
        for (data, kind) in cases {
            let error = rpc_error("x", refused_with(data.clone()));
            assert_eq!(InferenceFailure::of(&error).kind, kind, "{data}");
        }
        let quota = agent_client_protocol::Error::new(-32003, "Quota exceeded");
        assert_eq!(InferenceFailure::of(&rpc_error("x", quota)).kind, Quota);
    }

    /// `codex-acp` names the reason in the error's `data`.
    #[tokio::test]
    async fn a_prompt_error_naming_an_exceeded_context_window_is_recognised() {
        let data = serde_json::json!({"codexErrorInfo": "contextWindowExceeded"});
        assert!(is_too_long(refused_with(data)).await);
    }

    #[tokio::test]
    async fn a_prompt_error_that_only_says_too_long_is_an_ordinary_failure() {
        let data = serde_json::json!({"errorKind": "invalid_request",
                                      "details": "Prompt is too long"});
        assert!(!is_too_long(refused_with(data)).await);
    }

    pub(crate) fn text_chunk(text: &str) -> SessionUpdate {
        SessionUpdate::AgentMessageChunk(ContentChunk::new(ContentBlock::from(text)))
    }

    fn thought_chunk(text: &str) -> SessionUpdate {
        SessionUpdate::AgentThoughtChunk(ContentChunk::new(ContentBlock::from(text)))
    }

    /// Thinking is handed on apart from the answer: it is not the turn's text, and it is
    /// not dropped either, because a compaction's summary needs it (`Message::thought`).
    #[tokio::test]
    async fn thinking_is_handed_on_apart_from_the_answer() {
        let (outcome, observer) = run_prompt_on_mock(vec![
            thought_chunk("f1 is read; "),
            thought_chunk("f2 is next"),
            text_chunk("answer"),
        ])
        .await;

        match outcome {
            AcpTurnOutcome::Completed { text, .. } => assert_eq!(text, "answer"),
            other => panic!("unexpected outcome: {other:?}"),
        }
        assert_eq!(observer.thoughts, vec!["f1 is read; ", "f2 is next"]);
        assert_eq!(observer.deltas, vec!["answer"]);
    }

    /// Thinking after a tool call still starts a new model round, as it did when the
    /// thinking itself was dropped.
    #[tokio::test]
    async fn thinking_after_a_tool_call_starts_a_round() {
        let (_outcome, observer) = run_prompt_on_mock(vec![
            text_chunk("before"),
            finished_tool_call(),
            thought_chunk("next"),
        ])
        .await;

        assert_eq!(observer.rounds, 1);
        assert_eq!(observer.thoughts, vec!["next"]);
    }

    const FAILURE_PREFIX: &str = "! agent failed:";
    const FAILURE_REPORTING: TurnFailureReporting = TurnFailureReporting::MessageText {
        prefixes: &[FAILURE_PREFIX],
        quota_prefix: "quota:",
        is_toolless_failure: |_| false,
    };

    /// A failure the agent reports as message text ends the turn in an error, not an answer.
    #[tokio::test]
    async fn a_failure_reported_as_a_message_chunk_fails_the_turn() {
        let (outcome, observer) = run_prompt_answered(
            vec![
                text_chunk("Looking. "),
                text_chunk("\n! agent failed: building toolbox: bad schema\n"),
            ],
            None,
            FAILURE_REPORTING,
        )
        .await;

        let error = outcome.expect_err("the agent reported a failure");
        assert!(
            error.to_string().contains("building toolbox: bad schema"),
            "{error}"
        );
        assert_eq!(observer.deltas, vec!["Looking. "]);
    }

    /// The prefix only counts at the start of a chunk: an answer that mentions it is an answer.
    #[tokio::test]
    async fn an_answer_quoting_the_failure_prefix_still_completes() {
        let quoted = format!("The log said {FAILURE_PREFIX} nothing.");
        let (outcome, _) =
            run_prompt_answered(vec![text_chunk(&quoted)], None, FAILURE_REPORTING).await;

        match outcome.unwrap() {
            AcpTurnOutcome::Completed { text, .. } => assert_eq!(text, quoted),
            other => panic!("unexpected outcome: {other:?}"),
        }
    }

    /// A tool call that finished without going through atoma, so no atoma tool call marks the
    /// round boundary.
    fn finished_tool_call() -> SessionUpdate {
        SessionUpdate::ToolCall(
            ToolCall::new("tc-1", "Read file").status(ToolCallStatus::Completed),
        )
    }

    #[tokio::test]
    async fn connects_over_duplex_runs_prompt_and_observes_usage_and_rounds() {
        let (outcome, observer) = run_prompt_on_mock(vec![
            text_chunk("Hello "),
            SessionUpdate::UsageUpdate(agent_client_protocol::v1::schema::UsageUpdate::new(
                42, 1000,
            )),
            text_chunk("world"),
        ])
        .await;

        match outcome {
            AcpTurnOutcome::Completed {
                text,
                finish_reason,
                usage,
            } => {
                assert_eq!(text, "Hello world");
                assert_eq!(finish_reason, FinishReason::Stop);
                assert_eq!(usage.unwrap().prompt_tokens, 40);
            }
            other => panic!("unexpected outcome: {other:?}"),
        }
        assert_eq!(observer.deltas, vec!["Hello ", "world"]);
        assert_eq!(observer.last_context, Some(42));
    }

    #[tokio::test]
    async fn text_after_a_tool_call_starts_on_its_own_line() {
        let (outcome, observer) = run_prompt_on_mock(vec![
            text_chunk("前の文。"),
            finished_tool_call(),
            text_chunk("回答"),
        ])
        .await;

        match outcome {
            AcpTurnOutcome::Completed { text, .. } => assert_eq!(text, "前の文。\n\n回答"),
            other => panic!("unexpected outcome: {other:?}"),
        }
        assert_eq!(observer.rounds, 1);
    }

    #[tokio::test]
    async fn text_after_a_tool_call_is_not_separated_when_the_line_already_ended() {
        let (outcome, _observer) = run_prompt_on_mock(vec![
            text_chunk("前の行\n"),
            finished_tool_call(),
            text_chunk("回答"),
        ])
        .await;

        match outcome {
            AcpTurnOutcome::Completed { text, .. } => assert_eq!(text, "前の行\n回答"),
            other => panic!("unexpected outcome: {other:?}"),
        }
    }

    /// What the mock saw on open: system prompt sent, `_meta` sent, eager servers named.
    type Opened = (bool, bool, Option<Value>);

    /// Runs one prompt against a mock agent resumed from "sess-old". The
    /// agent replays "前の返事" on `session/load`, as the ACP spec says it
    /// must. Returns the turn text, observed deltas and the session methods
    /// the client called, and for each of those requests whether it carried a
    /// system prompt and `_meta` and which eager MCP servers it named.
    async fn resume_with_mock(
        supports_resume: bool,
    ) -> (String, Vec<String>, Vec<&'static str>, Vec<Opened>) {
        use agent_client_protocol::v1::schema::{
            LoadSessionRequest as LoadReq, LoadSessionResponse, ResumeSessionRequest as ResumeReq,
            ResumeSessionResponse, SessionCapabilities, SessionResumeCapabilities,
        };
        let calls: Arc<std::sync::Mutex<Vec<&'static str>>> = Default::default();
        let opened: Arc<std::sync::Mutex<Vec<Opened>>> = Default::default();
        let eager = |meta: Option<&Meta>| {
            meta.and_then(|m| m.get("antigravity"))
                .and_then(|a| a.get("eagerMcpServers"))
                .cloned()
        };
        let (client_io, agent_io) = tokio::io::duplex(64 * 1024);
        let (c_read, c_write) = tokio::io::split(client_io);
        let (a_read, a_write) = tokio::io::split(agent_io);

        let (c_load, c_resume) = (calls.clone(), calls.clone());
        let (o_load, o_resume) = (opened.clone(), opened.clone());
        let agent_task = tokio::spawn(async move {
            let transport = ByteStreams::new(TokioWriteCompat(a_write), TokioReadCompat(a_read));
            Agent
                .v1()
                .name("mock-agent")
                .on_receive_request(
                    async move |_req: InitializeRequest, responder, _cx| {
                        let mut caps = AgentCapabilities::new()
                            .load_session(true)
                            .mcp_capabilities(McpCapabilities::new().http(true))
                            .prompt_capabilities(PromptCapabilities::new());
                        if supports_resume {
                            caps = caps.session_capabilities(
                                SessionCapabilities::new().resume(SessionResumeCapabilities::new()),
                            );
                        }
                        responder.respond(
                            AgentInitResp::new(ProtocolVersion::V1).agent_capabilities(caps),
                        )
                    },
                    agent_client_protocol::on_receive_request!(),
                )
                .on_receive_request(
                    async move |req: LoadReq, responder, cx| {
                        c_load.lock().unwrap().push("load");
                        o_load.lock().unwrap().push((
                            req.system_prompt.is_some(),
                            req.meta.is_some(),
                            eager(req.meta.as_ref()),
                        ));
                        let _ = cx.send_notification(SessionNotification::new(
                            req.session_id.clone(),
                            SessionUpdate::UserMessageChunk(ContentChunk::new(ContentBlock::from(
                                "前の質問",
                            ))),
                        ));
                        let _ = cx.send_notification(SessionNotification::new(
                            req.session_id.clone(),
                            SessionUpdate::AgentMessageChunk(ContentChunk::new(
                                ContentBlock::from("前の返事"),
                            )),
                        ));
                        responder.respond(LoadSessionResponse::new())
                    },
                    agent_client_protocol::on_receive_request!(),
                )
                .on_receive_request(
                    async move |req: ResumeReq, responder, _cx| {
                        c_resume.lock().unwrap().push("resume");
                        o_resume.lock().unwrap().push((
                            req.system_prompt.is_some(),
                            req.meta.is_some(),
                            eager(req.meta.as_ref()),
                        ));
                        responder.respond(ResumeSessionResponse::new())
                    },
                    agent_client_protocol::on_receive_request!(),
                )
                .on_receive_request(
                    async move |req: PromptRequest, responder, cx| {
                        let _ = cx.send_notification(SessionNotification::new(
                            req.session_id.clone(),
                            SessionUpdate::AgentMessageChunk(ContentChunk::new(
                                ContentBlock::from("新しい返事"),
                            )),
                        ));
                        responder.respond(PromptResponse::new(StopReason::EndTurn))
                    },
                    agent_client_protocol::on_receive_request!(),
                )
                .connect_with(transport, async move |cx| {
                    cx.incoming_closed().await;
                    Ok(())
                })
                .await
        });

        let bridge = McpHttpBridge::start(Arc::new(DummyHost)).await.unwrap();
        let config = AcpLaunchConfig {
            provider_name: "mock",
            binary: "mock".into(),
            args: vec![],
            allowed_credential_vars: vec![],
            extra_env: HashMap::new(),
            cwd: std::env::current_dir().unwrap(),
            system_prompt_wiring: SystemPromptWiring::Append,
            mcp_tool_loading: McpToolLoading::MetaAntigravityEager,
            new_session_meta: serde_json::json!({ "disableBuiltInTools": true })
                .as_object()
                .unwrap()
                .clone(),
            extra_config_options: vec![],
            usage_reporting: UsageReporting::PerTurn,
            turn_failure_reporting: TurnFailureReporting::RpcError,
            tolerate_unlisted_model_option: true,
            isolated_home: None,
            resume_session_id: Some("sess-old".into()),
            state_sync: None,
        };
        let spec = AcpSessionSpec {
            model: String::new(),
            system_prompt: "Be helpful.".into(),
            resume_state: None,
        };
        let transport = ByteStreams::new(TokioWriteCompat(c_write), TokioReadCompat(c_read));
        let mut handle = connect_over_transport(config, spec, bridge, None, transport)
            .await
            .unwrap();
        let (_cancel_tx, cancel_rx) = watch::channel(false);
        let mut observer = StubObserver {
            deltas: vec![],
            thoughts: vec![],
            rounds: 0,
            last_context: None,
        };
        let outcome = handle
            .run_prompt(
                vec![AcpPromptBlock::Text("Hi".into())],
                &mut observer,
                cancel_rx,
            )
            .await
            .unwrap();
        let text = match outcome {
            AcpTurnOutcome::Completed { text, .. } => text,
            other => panic!("unexpected outcome: {other:?}"),
        };
        let _ = handle.shutdown(1).await;
        let _ = agent_task.await;
        let called = calls.lock().unwrap().clone();
        let carried = opened.lock().unwrap().clone();
        (text, observer.deltas, called, carried)
    }

    #[tokio::test]
    async fn resume_via_load_does_not_leak_replayed_history_into_the_new_turn() {
        let (text, deltas, calls, carried) = resume_with_mock(false).await;
        assert_eq!(calls, vec!["load"]);
        assert_eq!(text, "新しい返事");
        assert_eq!(deltas, vec!["新しい返事"]);
        // Without the prompt and `_meta`, the agent falls back to its own
        // defaults, so the loaded session must carry both, eager servers included.
        assert_eq!(carried, vec![(true, true, Some(serde_json::json!(["fs"])))]);
    }

    #[tokio::test]
    async fn resume_prefers_session_resume_when_agent_supports_both() {
        let (text, deltas, calls, carried) = resume_with_mock(true).await;
        assert_eq!(calls, vec!["resume"]);
        assert_eq!(text, "新しい返事");
        assert_eq!(deltas, vec!["新しい返事"]);
        assert_eq!(carried, vec![(true, true, Some(serde_json::json!(["fs"])))]);
    }

    #[test]
    fn flat_tool_names_cover_every_bridged_tool_only_for_eager_loading() {
        let endpoint = |display: &str, tools: &[&str]| BridgeEndpoint {
            server_name: Some(display.to_string()),
            display_name: display.to_string(),
            url: String::new(),
            tool_names: tools.iter().map(|t| t.to_string()).collect(),
        };
        let endpoints = [
            endpoint("builtin", &["load_skill"]),
            endpoint("files", &["read", "edit"]),
        ];
        assert_eq!(
            flat_mcp_tool_names(McpToolLoading::MetaAntigravityEager, &endpoints),
            HashSet::from([
                "mcp_builtin_load_skill".to_string(),
                "mcp_files_read".to_string(),
                "mcp_files_edit".to_string(),
            ])
        );
        assert!(flat_mcp_tool_names(McpToolLoading::AgentDefault, &endpoints).is_empty());
    }

    #[test]
    fn proxy_tools_are_allowed_only_by_exact_flat_name_and_call_mcp_tool_stays_denied() {
        let endpoints = [
            BridgeEndpoint {
                server_name: Some("files".to_string()),
                display_name: "files".to_string(),
                url: String::new(),
                tool_names: vec!["read".to_string()],
            },
            BridgeEndpoint {
                server_name: Some("deferred".to_string()),
                display_name: "deferred".to_string(),
                url: String::new(),
                tool_names: vec!["tool_search".to_string(), "tool_call".to_string()],
            },
        ];
        let allowed: HashSet<String> = endpoints.iter().map(|e| e.display_name.clone()).collect();
        let flat = flat_mcp_tool_names(McpToolLoading::MetaAntigravityEager, &endpoints);

        for name in ["mcp_deferred_tool_search", "mcp_deferred_tool_call"] {
            assert!(
                is_mcp_permission_allowed(&perm_req(Some(name), None), &allowed, &flat, None),
                "{name} must be allowed"
            );
        }
        for name in [
            "call_mcp_tool",
            "mcp_deferred_other",
            "mcp_deferredx_tool_call",
            "mcp_files_tool_call",
        ] {
            assert!(
                !is_mcp_permission_allowed(&perm_req(Some(name), None), &allowed, &flat, None),
                "{name} must be rejected"
            );
        }
    }
}
