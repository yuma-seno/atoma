//! Runner orchestration loop for ACP CLI providers (`antigravity`, `codex`,
//! `claude-code`).
//!
//! Enforces the same domain/application invariants as `execution::inference_loop`
//! (access lists, hooks, `LoopTracker`, `RepetitionDetector`, `max_iterations`,
//! `max_runtime`, `stop_file`, `context_limit` + `before_compaction`,
//! `_meta.session_ends`, `vision: false` withholding, `reask_contentless`,
//! `reads_as_introduction`, atomic `session.messages`, and `RunFacts`).

use super::execution::{
    accumulate_usage, compact_session, content_blocks, is_soft_stop, messages_for_provider,
    reads_as_introduction, reask_contentless, record_summary_usage, tool_result_message,
    CompletionReason, ContextBudgetExceeded, InferenceResult, MaxIterationsReached, OutsideSession,
    RunTimeExceeded, StopRequested, Summarize, IMAGE_WITHHELD, MAX_LOOP_RECOVERIES,
};
use super::report::RunFacts;
use crate::domain::agent::AgentDef;
use crate::domain::context_budget;
use crate::domain::ports::{
    separate_model_round, AcpAgentPort, AcpExposedServer, AcpExposedTool, AcpPromptBlock,
    AcpSessionHandle, AcpSessionSpec, AcpToolHost, AcpTurnObserver, AcpTurnOutcome,
    BridgedToolResult, FinishReason, LlmPort, PromptTooLong, ToolPort,
};
use crate::domain::repetition::RepetitionDetector;
use crate::domain::session::{Message, Session, ToolCall, ToolCallFunction};
use crate::domain::tool_loop::{CallOutcome, LoopTracker, LoopVerdict};
use anyhow::Result;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::watch;

const MAX_REPETITION_RECOVERIES: u8 = 2;
const MAX_INTRODUCTION_NUDGES: u8 = 2;
const STOP_FILE_POLL_INTERVAL: Duration = Duration::from_millis(250);

/// Extract ACP-exposed server groups from `RuntimeTools::tool_definitions()`.
///
/// Built-in skills (`server_for(name) == None`) go into the built-in group (`server_name: None`);
/// external servers strip `<server>__` from their advertised names so CLIs name tools
/// `mcp__<server>__<tool>` without double-prefixing.
pub fn exposed_servers_from_tools(tools: &dyn ToolPort) -> Vec<AcpExposedServer> {
    let mut builtin: Vec<AcpExposedTool> = Vec::new();
    let mut externals: BTreeMap<String, Vec<AcpExposedTool>> = BTreeMap::new();

    for def in tools.tool_definitions() {
        let Some(func) = def.get("function") else {
            continue;
        };
        let Some(canonical_name) = func.get("name").and_then(Value::as_str) else {
            continue;
        };
        let description = func
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let input_schema = func
            .get("parameters")
            .cloned()
            .unwrap_or_else(|| json!({"type": "object"}));

        match tools.server_for(canonical_name) {
            None => builtin.push(AcpExposedTool {
                advertised_name: canonical_name.to_string(),
                canonical_name: canonical_name.to_string(),
                description,
                input_schema,
            }),
            Some(server) => {
                let advertised = canonical_name
                    .strip_prefix(&format!("{server}__"))
                    .unwrap_or(canonical_name)
                    .to_string();
                externals.entry(server).or_default().push(AcpExposedTool {
                    advertised_name: advertised,
                    canonical_name: canonical_name.to_string(),
                    description,
                    input_schema,
                });
            }
        }
    }

    let mut out = Vec::new();
    if !builtin.is_empty() {
        out.push(AcpExposedServer {
            server_name: None,
            tools: builtin,
        });
    }
    for (server_name, server_tools) in externals {
        out.push(AcpExposedServer {
            server_name: Some(server_name),
            tools: server_tools,
        });
    }
    out
}

#[derive(Debug, Clone)]
enum PendingStop {
    SessionEnded,
    LoopRecovery(String),
    LoopAbort(LoopVerdict),
    ContextBudget(context_budget::BudgetExceeded),
    Repetition,
    MaxIterations(u32),
    MaxRuntime(Duration),
    StopFile,
}

impl PendingStop {
    fn priority(&self) -> u8 {
        match self {
            // Hard runtime/iteration/stop-file guards and `_meta.session_ends` beat loop verdicts.
            Self::MaxRuntime(_) | Self::StopFile | Self::MaxIterations(_) => 5,
            Self::SessionEnded => 4,
            Self::ContextBudget(_) => 3,
            Self::LoopAbort(_) | Self::LoopRecovery(_) => 2,
            Self::Repetition => 1,
        }
    }
}

struct PolicyHostState {
    pending_text: String,
    /// A model round started since the last text delta. Applied to `pending_text` when the
    /// next delta arrives, not when the round starts: no text may follow, and an atoma tool
    /// call may take `pending_text` in between, leaving nothing to separate.
    round_break: bool,
    /// The thinking the executor streamed since the last message the turn recorded. It
    /// rides on the next one (see `Message::thought`); thinking after which the turn
    /// records nothing is dropped with the turn.
    pending_thought: String,
    recorded_messages: Vec<Message>,
    server_calls: Vec<(Option<String>, String)>,
    call_seq: u64,
    loop_tracker: LoopTracker,
    loop_recoveries: u8,
    session_ended: bool,
    pending_stop: Option<PendingStop>,
    tools_called_this_turn: usize,
    iterations: u32,
    /// `Some` while a summary turn runs (see [`InSessionSummary`]): the tool calls it
    /// attempted, every one refused.
    summarizing: Option<u32>,
    /// The provider session does not match the stored one: it was restarted and has not
    /// been sent a turn since, or a summary turn ran in it before the run stopped. Its
    /// state is not saved at the end of the run, and a resumed run sends the history
    /// again rather than trusting a session that lacks it or holds more.
    unprimed_session: bool,
}

/// Application-owned tool host wired into `infra::mcp_bridge`.
///
/// Never holds its internal `Mutex` across async `ToolPort::call_tool` calls so
/// parallel MCP calls execute concurrently without deadlock, pushes atomic
/// `[assistant(tool_calls), tool(result)]` pairs, stores unstripped images in
/// `session.messages`, and withholds images only at the CLI MCP boundary when
/// `!vision`.
pub struct AcpPolicyHost {
    agent_name: String,
    tools: Arc<dyn ToolPort>,
    servers: Vec<AcpExposedServer>,
    vision: bool,
    loop_retries: u8,
    max_iterations: Option<u32>,
    state: Mutex<PolicyHostState>,
    cancel_tx: watch::Sender<bool>,
}

impl AcpPolicyHost {
    pub fn new(
        agent_name: String,
        tools: Arc<dyn ToolPort>,
        vision: bool,
        loop_retries: u8,
        max_iterations: Option<u32>,
        cancel_tx: watch::Sender<bool>,
    ) -> Self {
        let servers = exposed_servers_from_tools(tools.as_ref());
        Self {
            agent_name,
            tools,
            servers,
            vision,
            loop_retries,
            max_iterations,
            state: Mutex::new(PolicyHostState {
                pending_text: String::new(),
                round_break: false,
                pending_thought: String::new(),
                recorded_messages: Vec::new(),
                server_calls: Vec::new(),
                call_seq: 0,
                loop_tracker: LoopTracker::default(),
                loop_recoveries: 0,
                session_ended: false,
                pending_stop: None,
                tools_called_this_turn: 0,
                iterations: 0,
                summarizing: None,
                unprimed_session: false,
            }),
            cancel_tx,
        }
    }

    fn set_stop_if_higher(state: &mut PolicyHostState, next: PendingStop) {
        let replace = state
            .pending_stop
            .as_ref()
            .is_none_or(|cur| next.priority() > cur.priority());
        if replace {
            state.pending_stop = Some(next);
        }
    }

    fn request_immediate_cancel(&self, stop: PendingStop) {
        if let Ok(mut state) = self.state.lock() {
            Self::set_stop_if_higher(&mut state, stop);
        }
        let _ = self.cancel_tx.send(true);
    }

    /// Start a summary turn: every tool call is refused until [`Self::end_summary`].
    ///
    /// A budget stop left by the turn that triggered the compaction is dropped here,
    /// as after the compaction itself: left in place, the first refused call's flush
    /// would cancel the summary turn (`on_response_flushed`).
    ///
    /// Refused while another stop is pending -- the run's deadline or stop file fired
    /// while the compaction hooks ran: the run is ending, and a summary would only delay
    /// it. The budget's own stop is what asked for this summary, and is cleared.
    fn begin_summary(&self) -> Result<()> {
        let mut state = self.state.lock().unwrap();
        match state.pending_stop {
            None | Some(PendingStop::ContextBudget(_)) => state.pending_stop = None,
            Some(_) => anyhow::bail!("a stop is pending"),
        }
        state.summarizing = Some(0);
        Ok(())
    }

    /// Whether a stop other than the context budget's is pending.
    fn stop_pending(&self) -> bool {
        !matches!(
            self.state.lock().unwrap().pending_stop,
            None | Some(PendingStop::ContextBudget(_))
        )
    }

    fn mark_unprimed(&self) {
        self.state.lock().unwrap().unprimed_session = true;
    }

    fn take_unprimed(&self) -> bool {
        std::mem::take(&mut self.state.lock().unwrap().unprimed_session)
    }

    /// End a summary turn; the number of tool calls it attempted.
    fn end_summary(&self) -> u32 {
        self.state.lock().unwrap().summarizing.take().unwrap_or(0)
    }

    /// The answer to a tool call made during a summary turn, or `None` outside one.
    ///
    /// Nothing runs and nothing is recorded: the summary turn is not part of the
    /// conversation, and a tool it ran would act on the world for a turn whose only
    /// output is text. The call is answered as an error, so the model can still write
    /// the summary; after [`SUMMARY_TOOL_ATTEMPTS`] the turn is cancelled, and the
    /// summary is asked outside the session instead.
    fn refuse_during_summary(&self) -> Option<BridgedToolResult> {
        let mut state = self.state.lock().unwrap();
        let attempts = state.summarizing.as_mut()?;
        *attempts += 1;
        if *attempts >= SUMMARY_TOOL_ATTEMPTS {
            let _ = self.cancel_tx.send(true);
        }
        Some(BridgedToolResult {
            content: SUMMARY_TOOL_REFUSAL.to_string(),
            images: Vec::new(),
            is_error: true,
        })
    }

    fn reset_after_compaction(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.loop_tracker.reset_after_compaction();
            if matches!(state.pending_stop, Some(PendingStop::ContextBudget(_))) {
                state.pending_stop = None;
            }
        }
    }

    fn begin_prompt_turn(&self) -> std::result::Result<u32, PendingStop> {
        let mut state = self.state.lock().unwrap();
        state.pending_stop = None;
        state.pending_text.clear();
        state.pending_thought.clear();
        state.tools_called_this_turn = 0;
        state.unprimed_session = false;
        let next_iter = state.iterations + 1;
        if let Some(max) = self.max_iterations {
            if next_iter > max {
                let stop = PendingStop::MaxIterations(max);
                Self::set_stop_if_higher(&mut state, stop.clone());
                return Err(stop);
            }
        }
        state.iterations = next_iter;
        Ok(next_iter)
    }

    fn current_iteration(&self) -> u32 {
        self.state.lock().unwrap().iterations
    }

    fn drain_into_session_and_facts(&self, session: &mut Session, facts: &mut RunFacts) {
        let mut state = self.state.lock().unwrap();
        if !state.recorded_messages.is_empty() {
            session.messages.append(&mut state.recorded_messages);
        }
        for (srv, tool) in state.server_calls.drain(..) {
            facts.record_server_call(srv.as_deref(), &tool);
        }
        facts.iterations = state.iterations as usize;
        facts.loop_recoveries = state.loop_recoveries;
    }

    /// The text the turn has produced since its last tool call, taken out of the host.
    fn take_pending_text(&self) -> String {
        std::mem::take(&mut self.state.lock().unwrap().pending_text)
    }

    fn restore_pending_text(&self, text: String) {
        self.state.lock().unwrap().pending_text = text;
    }

    /// The thinking streamed since the last recorded message, taken out of the host;
    /// `None` when there was none.
    fn take_pending_thought(&self) -> Option<String> {
        take_thought(&mut self.state.lock().unwrap())
    }

    fn restore_pending_thought(&self, thought: Option<String>) {
        self.state.lock().unwrap().pending_thought = thought.unwrap_or_default();
    }

    fn flush_partial_text(&self, session: &mut Session) {
        let mut state = self.state.lock().unwrap();
        let text = std::mem::take(&mut state.pending_text);
        let thought = take_thought(&mut state);
        if !text.trim().is_empty() {
            session.messages.push(Message {
                thought,
                ..Message::assistant(Some(&text), None)
            });
        }
    }

    fn take_pending_stop(&self) -> Option<PendingStop> {
        let mut state = self.state.lock().unwrap();
        state.pending_stop.take()
    }

    fn tools_called_this_turn(&self) -> usize {
        self.state.lock().unwrap().tools_called_this_turn
    }

    fn session_ended(&self) -> bool {
        self.state.lock().unwrap().session_ended
    }
}

#[async_trait]
impl AcpToolHost for AcpPolicyHost {
    fn servers(&self) -> Vec<AcpExposedServer> {
        self.servers.clone()
    }

    async fn call_tool(&self, canonical_name: &str, arguments: &Value) -> BridgedToolResult {
        if let Some(refused) = self.refuse_during_summary() {
            return refused;
        }
        // Execute the tool WITHOUT holding `self.state` mutex so parallel calls run concurrently.
        let call_outcome = self
            .tools
            .call_tool(&self.agent_name, canonical_name, arguments)
            .await;

        let canonical_args = serde_json::to_string(arguments).unwrap_or_else(|_| "{}".to_string());
        let sig = format!("{canonical_name}:{canonical_args}");

        let mut state = self.state.lock().unwrap();
        state.call_seq += 1;
        let call_id = format!("acp_call_{}", state.call_seq);
        let pending_text = {
            let t = std::mem::take(&mut state.pending_text);
            (!t.is_empty()).then_some(t)
        };
        let thought = take_thought(&mut state);

        let assistant_msg = Message {
            thought,
            ..Message::assistant(
                pending_text.as_deref(),
                Some(vec![ToolCall {
                    id: call_id.clone(),
                    type_: "function".to_string(),
                    function: ToolCallFunction {
                        name: canonical_name.to_string(),
                        arguments: canonical_args,
                    },
                }]),
            )
        };
        state.tools_called_this_turn += 1;

        match call_outcome {
            Err(err) => {
                let err_text = format!("Error: {err}");
                let tool_msg = Message::tool(&call_id, &err_text);
                state.recorded_messages.push(assistant_msg);
                state.recorded_messages.push(tool_msg);
                state.server_calls.push((
                    self.tools.server_for(canonical_name),
                    canonical_name.to_string(),
                ));

                if let Some(verdict) = state.loop_tracker.record(&sig, CallOutcome::Failed) {
                    let verdict = verdict.with_last_error(err.to_string());
                    if let Some(note) = verdict.recovery_note() {
                        if state.loop_recoveries < self.loop_retries {
                            state.loop_recoveries += 1;
                            Self::set_stop_if_higher(&mut state, PendingStop::LoopRecovery(note));
                        } else {
                            Self::set_stop_if_higher(&mut state, PendingStop::LoopAbort(verdict));
                        }
                    } else {
                        Self::set_stop_if_higher(&mut state, PendingStop::LoopAbort(verdict));
                    }
                }

                BridgedToolResult {
                    content: err_text,
                    images: Vec::new(),
                    is_error: true,
                }
            }
            Ok(res) => {
                let tool_msg = tool_result_message(&call_id, &res);
                state.recorded_messages.push(assistant_msg);
                state.recorded_messages.push(tool_msg);
                let srv = res
                    .server
                    .clone()
                    .or_else(|| self.tools.server_for(canonical_name));
                state.server_calls.push((srv, canonical_name.to_string()));

                if res.session_ends {
                    state.session_ended = true;
                    Self::set_stop_if_higher(&mut state, PendingStop::SessionEnded);
                } else {
                    let outcome = if !res.images.is_empty() && res.content.trim().is_empty() {
                        CallOutcome::Informative
                    } else {
                        CallOutcome::Answered(res.answer())
                    };
                    if let Some(verdict) = state.loop_tracker.record(&sig, outcome) {
                        if let Some(note) = verdict.recovery_note() {
                            if state.loop_recoveries < self.loop_retries {
                                state.loop_recoveries += 1;
                                Self::set_stop_if_higher(
                                    &mut state,
                                    PendingStop::LoopRecovery(note),
                                );
                            } else {
                                Self::set_stop_if_higher(
                                    &mut state,
                                    PendingStop::LoopAbort(verdict),
                                );
                            }
                        } else {
                            Self::set_stop_if_higher(&mut state, PendingStop::LoopAbort(verdict));
                        }
                    }
                }

                // Enforce `vision: false` ONLY on the bridged output handed back to the CLI;
                // `session.messages` above preserves raw images for `--resume` with `vision: true`.
                if !self.vision && !res.images.is_empty() {
                    let content = if res.content.trim().is_empty() {
                        IMAGE_WITHHELD.to_string()
                    } else {
                        format!("{}\n\n{IMAGE_WITHHELD}", res.content)
                    };
                    BridgedToolResult {
                        content,
                        images: Vec::new(),
                        is_error: false,
                    }
                } else {
                    BridgedToolResult {
                        content: res.content,
                        images: res.images,
                        is_error: false,
                    }
                }
            }
        }
    }

    fn on_response_flushed(&self, in_flight_remaining: usize) {
        if in_flight_remaining == 0 {
            let should_cancel = self
                .state
                .lock()
                .map(|s| s.pending_stop.is_some())
                .unwrap_or(false);
            if should_cancel {
                let _ = self.cancel_tx.send(true);
            }
        }
    }
}

struct TurnObserver<'a> {
    host: &'a AcpPolicyHost,
    repetition: &'a mut RepetitionDetector,
    context_limit: Option<u64>,
    /// A compaction was refused below the window: the turn is not cut for the budget
    /// until the prompt reaches the window (see `compaction_refused` in the loop).
    budget_suppressed: bool,
    saw_context_usage: bool,
    last_context_usage: Option<u64>,
    /// A report of this turn was below the compaction trigger.
    was_within_budget: bool,
    max_iterations: Option<u32>,
}

impl AcpTurnObserver for TurnObserver<'_> {
    fn on_text_delta(&mut self, delta: &str) -> ControlFlow<()> {
        if self.host.session_ended() {
            return ControlFlow::Continue(());
        }
        {
            let mut state = self.host.state.lock().unwrap();
            if std::mem::take(&mut state.round_break) {
                separate_model_round(&mut state.pending_text);
            }
            state.pending_text.push_str(delta);
        }
        if self.repetition.observe(delta).is_some() {
            let mut state = self.host.state.lock().unwrap();
            AcpPolicyHost::set_stop_if_higher(&mut state, PendingStop::Repetition);
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    }

    fn on_context_usage(&mut self, used_prompt_tokens: u64) {
        self.saw_context_usage = true;
        self.last_context_usage = Some(used_prompt_tokens);
        let Some(exceeded) =
            context_budget::budget_exceeded(self.context_limit, Some(used_prompt_tokens))
        else {
            self.was_within_budget = true;
            return;
        };
        if self.budget_suppressed && exceeded.prompt_tokens < exceeded.context_limit {
            return;
        }
        let mut state = self.host.state.lock().unwrap();
        AcpPolicyHost::set_stop_if_higher(&mut state, PendingStop::ContextBudget(exceeded));
    }

    fn on_thought_delta(&mut self, delta: &str) {
        if self.host.session_ended() {
            return;
        }
        self.host
            .state
            .lock()
            .unwrap()
            .pending_thought
            .push_str(delta);
    }

    fn on_model_round_started(&mut self) {
        let mut state = self.host.state.lock().unwrap();
        state.round_break = true;
        let next = state.iterations + 1;
        if let Some(max) = self.max_iterations {
            if next > max {
                AcpPolicyHost::set_stop_if_higher(&mut state, PendingStop::MaxIterations(max));
                let _ = self.host.cancel_tx.send(true);
                return;
            }
        }
        state.iterations = next;
    }
}

/// The pending thinking, taken; `None` when it is only whitespace.
fn take_thought(state: &mut PolicyHostState) -> Option<String> {
    let thought = std::mem::take(&mut state.pending_thought);
    (!thought.trim().is_empty()).then_some(thought)
}

fn extract_blocks_and_text(msg: &Message) -> Vec<AcpPromptBlock> {
    if let Some(blocks) = content_blocks(msg) {
        let mut out = Vec::new();
        for b in blocks {
            match b.get("type").and_then(Value::as_str) {
                Some("text") => {
                    if let Some(t) = b.get("text").and_then(Value::as_str) {
                        out.push(AcpPromptBlock::Text(t.to_string()));
                    }
                }
                Some("image") => {
                    if let (Some(data), Some(mime)) = (
                        b.get("data").and_then(Value::as_str),
                        b.get("mimeType").and_then(Value::as_str),
                    ) {
                        out.push(AcpPromptBlock::Image {
                            data: data.to_string(),
                            mime_type: mime.to_string(),
                        });
                    }
                }
                Some("image_url") => {
                    if let Some(url) = b
                        .get("image_url")
                        .and_then(|u| u.get("url"))
                        .and_then(Value::as_str)
                    {
                        if let Some((meta, data)) = url
                            .strip_prefix("data:")
                            .and_then(|s| s.split_once(";base64,"))
                        {
                            out.push(AcpPromptBlock::Image {
                                data: data.to_string(),
                                mime_type: meta.to_string(),
                            });
                        } else {
                            out.push(AcpPromptBlock::Text(format!("[image: {url}]")));
                        }
                    }
                }
                _ => {
                    out.push(AcpPromptBlock::Text(b.to_string()));
                }
            }
        }
        return out;
    }

    match &msg.content {
        Some(Value::String(s)) => vec![AcpPromptBlock::Text(s.clone())],
        Some(other) => vec![AcpPromptBlock::Text(other.to_string())],
        None => Vec::new(),
    }
}

fn format_prompt_from_slice(messages: &[Message], vision: bool) -> Vec<AcpPromptBlock> {
    let filtered = messages_for_provider(messages, vision);
    let non_system: Vec<&Message> = filtered.iter().filter(|m| m.role != "system").collect();
    if non_system.is_empty() {
        return vec![AcpPromptBlock::Text("Continue.".to_string())];
    }

    if non_system.len() == 1 && non_system[0].role == "user" {
        let blocks = extract_blocks_and_text(non_system[0]);
        return if blocks.is_empty() {
            vec![AcpPromptBlock::Text(String::new())]
        } else {
            blocks
        };
    }

    let mut transcript = String::from("<conversation_history>\n");
    let last_idx = non_system.len() - 1;
    let mut tail_images: Vec<AcpPromptBlock> = Vec::new();

    for (idx, msg) in non_system.iter().enumerate() {
        if idx == last_idx && msg.role == "user" {
            break;
        }
        transcript.push_str(&format!("[{}]\n", msg.role));
        let blocks = extract_blocks_and_text(msg);
        let mut img_count = 0usize;
        for block in blocks {
            match block {
                AcpPromptBlock::Text(t) if !t.is_empty() => {
                    transcript.push_str(&t);
                    transcript.push('\n');
                }
                AcpPromptBlock::Image { .. } => img_count += 1,
                _ => {}
            }
        }
        if img_count > 0 {
            transcript.push_str(&format!("[{img_count} image(s)]\n"));
        }
        if let Some(calls) = &msg.tool_calls {
            for c in calls {
                transcript.push_str(&format!(
                    "tool_call {}({})\n",
                    c.function.name, c.function.arguments
                ));
            }
        }
        transcript.push('\n');
    }
    transcript.push_str("</conversation_history>\n\n");

    if non_system[last_idx].role == "user" {
        for b in extract_blocks_and_text(non_system[last_idx]) {
            match b {
                AcpPromptBlock::Text(t) => transcript.push_str(&t),
                img @ AcpPromptBlock::Image { .. } => tail_images.push(img),
            }
        }
    } else {
        transcript.push_str("Continue from the conversation history above.");
    }

    let mut out = vec![AcpPromptBlock::Text(transcript)];
    out.extend(tail_images);
    out
}

fn determine_initial_prompt(
    handle: &dyn AcpSessionHandle,
    session: &Session,
    vision: bool,
    provider_name: &str,
) -> Vec<AcpPromptBlock> {
    let non_system: Vec<Message> = session
        .messages
        .iter()
        .filter(|m| m.role != "system")
        .cloned()
        .collect();

    if handle.did_resume() {
        if let Some(ps) = session
            .provider_session
            .as_ref()
            .filter(|ps| ps.provider == provider_name)
        {
            let covers = ps
                .state
                .get("covers")
                .and_then(Value::as_u64)
                .map(|c| c as usize)
                .unwrap_or(0);
            if covers < non_system.len() {
                return format_prompt_from_slice(&non_system[covers..], vision);
            }
        }
    }

    format_prompt_from_slice(&non_system, vision)
}

#[allow(clippy::too_many_arguments)]
pub async fn run_acp_loop(
    agent: &AgentDef,
    acp_agent: &dyn AcpAgentPort,
    llm_for_summary: &dyn LlmPort,
    session: &mut Session,
    tools: Arc<dyn ToolPort>,
    system_prompt: &str,
    max_iterations: Option<u32>,
    max_runtime: Option<Duration>,
    stop_file: Option<&Path>,
    loop_retries: bool,
    compaction_hooks: &[String],
    session_path: Option<&Path>,
    facts: &mut RunFacts,
) -> Result<InferenceResult> {
    let provider_name = acp_agent.provider_name();
    let max_loop_recoveries = if loop_retries { MAX_LOOP_RECOVERIES } else { 0 };
    if max_iterations == Some(0) {
        return Err(MaxIterationsReached(0).into());
    }
    if let Some(path) = stop_file {
        if path.exists() {
            return Err(StopRequested(path.to_path_buf()).into());
        }
    }

    let start_instant = Instant::now();
    let deadline = max_runtime.map(|d| start_instant + d);
    let extra_empty_body: HashMap<String, Value> = HashMap::new();
    let (cancel_tx, cancel_rx) = watch::channel(false);
    let host = Arc::new(AcpPolicyHost::new(
        agent.name.clone(),
        tools,
        agent.vision,
        max_loop_recoveries,
        max_iterations,
        cancel_tx.clone(),
    ));

    let watchdog_host = host.clone();
    let watchdog_stop_file = stop_file.map(Path::to_path_buf);
    let (wd_done_tx, mut wd_done_rx) = watch::channel(false);
    let watchdog = tokio::spawn(async move {
        let mut poll = tokio::time::interval(STOP_FILE_POLL_INTERVAL);
        loop {
            tokio::select! {
                _ = wd_done_rx.changed() => break,
                _ = poll.tick() => {
                    if let Some(dl) = deadline {
                        if Instant::now() >= dl {
                            watchdog_host.request_immediate_cancel(PendingStop::MaxRuntime(start_instant.elapsed()));
                            break;
                        }
                    }
                    if let Some(ref p) = watchdog_stop_file {
                        if p.exists() {
                            watchdog_host.request_immediate_cancel(PendingStop::StopFile);
                            break;
                        }
                    }
                }
            }
        }
    });

    let mut handle = Some(
        acp_agent
            .start_session(
                AcpSessionSpec {
                    model: agent.model.clone(),
                    system_prompt: system_prompt.to_string(),
                    resume_state: session.provider_session.clone(),
                },
                host.clone(),
            )
            .await?,
    );

    let result = drive_acp_turns(
        agent,
        acp_agent,
        llm_for_summary,
        session,
        &host,
        &mut handle,
        system_prompt,
        provider_name,
        max_iterations,
        start_instant,
        deadline,
        stop_file,
        compaction_hooks,
        session_path,
        &extra_empty_body,
        &cancel_tx,
        &cancel_rx,
        facts,
    )
    .await;

    let _ = wd_done_tx.send(true);
    let _ = watchdog.await;

    host.drain_into_session_and_facts(session, facts);
    if matches!(&result, Err(e) if is_soft_stop(e)) || result.is_err() {
        host.flush_partial_text(session);
    }

    let covered = session
        .messages
        .iter()
        .filter(|m| m.role != "system")
        .count();
    if let Some(h) = handle.take() {
        let unprimed = host.take_unprimed();
        if let Some(ps) = h.shutdown(covered).await {
            if !unprimed {
                session.provider_session = Some(ps);
            }
        }
        if unprimed {
            // Neither this session nor the one the run was resumed from matches the stored
            // history: a resumed run sends the history again.
            session.provider_session = None;
        }
    }

    result
}

/// One `ATOMA_INFERENCE_USAGE` line per ACP turn (`kind=acp_turn`).
///
/// The HTTP loop writes this line per inference; an ACP turn wrote nothing, so the
/// cache rate of a CLI provider could only be read from the run's totals, which cannot
/// say whether a cold turn came from a restarted session or from the provider itself.
/// `session_turn` tells those apart: 1 is the first turn of a fresh session.
fn log_acp_turn_usage(iteration: u32, session_turn: u32, u: &crate::domain::ports::LlmUsage) {
    tracing::info!(
        "ATOMA_INFERENCE_USAGE: iteration={} prompt={} completion={} cached={} written={} request=unknown kind=acp_turn session_turn={}",
        iteration,
        u.prompt_tokens,
        u.completion_tokens,
        u.cached_prompt_tokens
            .map_or_else(|| "unknown".to_string(), |n| n.to_string()),
        u.written_prompt_tokens
            .map_or_else(|| "unknown".to_string(), |n| n.to_string()),
        session_turn,
    );
}

/// How many tool calls a summary turn may attempt before it is cancelled.
///
/// Two: the first refusal tells the model tools are unavailable, which a model that
/// follows its prompt reads and answers with text. A second call is a model that will
/// not, and waiting longer only spends the window the compaction is there to free.
const SUMMARY_TOOL_ATTEMPTS: u32 = 2;

/// What a tool call made during a summary turn is answered with.
const SUMMARY_TOOL_REFUSAL: &str = "Error: tools are unavailable while the conversation is \
     being summarized. Answer with the summary text only.";

/// A compaction's summary asked as the next turn of the live session.
///
/// The session already holds the conversation, so the provider's cache of it is read
/// and only the request is new. The old way -- a separate process with no system prompt
/// and no tools, whose prompt started with the request -- shared no prefix with
/// anything, and every compaction was billed as fresh input (#A1).
///
/// The turn runs with the session's own guards: each CLI's built-in tools are off for
/// the whole session (`disableBuiltInTools`, Codex's feature switches and read-only
/// sandbox, `agy`'s deny list), and Atoma's tools are refused by the host
/// ([`AcpPolicyHost::refuse_during_summary`]). Nothing the turn says is recorded.
///
/// Any failure -- the turn erred, was cancelled, or answered with no text -- falls back
/// to [`OutsideSession`], the summary as it was asked before, unless the run is being
/// stopped. Once the turn has run, the provider's session holds the request and its
/// answer, which the stored session does not: `ran` tells the caller, which restarts
/// the provider's session if the compaction then fails.
struct InSessionSummary<'a> {
    handle: &'a mut dyn AcpSessionHandle,
    host: &'a AcpPolicyHost,
    cancel_tx: &'a watch::Sender<bool>,
    cancel_rx: &'a watch::Receiver<bool>,
    fallback: OutsideSession<'a>,
    ran: bool,
}

impl InSessionSummary<'_> {
    async fn in_session(
        &mut self,
        selection: &context_budget::Selection<'_>,
        iteration: u32,
        facts: &mut RunFacts,
    ) -> Result<String> {
        let prompt = context_budget::summary_prompt_in_session(
            selection.kept_messages(),
            &selection.carried_skills(),
        );
        self.host.begin_summary()?;
        self.ran = true;
        let _ = self.cancel_tx.send(false);
        let mut observer = SummaryObserver {
            repetition: RepetitionDetector::new(),
        };
        let outcome = self
            .handle
            .run_prompt(
                vec![AcpPromptBlock::Text(prompt)],
                &mut observer,
                self.cancel_rx.clone(),
            )
            .await;
        let attempts = self.host.end_summary();
        let (text, usage, interrupted) = match outcome? {
            AcpTurnOutcome::Completed { text, usage, .. } => (text, usage, false),
            AcpTurnOutcome::Interrupted { text, usage } => (text, usage, true),
        };
        if let Some(u) = usage.as_ref() {
            record_summary_usage(iteration, u, None, facts);
        }
        anyhow::ensure!(
            !interrupted,
            "the summary turn was cut off ({attempts} tool calls refused)"
        );
        anyhow::ensure!(!text.trim().is_empty(), "the summary turn returned no text");
        Ok(text)
    }
}

#[async_trait]
impl Summarize for InSessionSummary<'_> {
    async fn summarize(
        &mut self,
        selection: &context_budget::Selection<'_>,
        iteration: u32,
        facts: &mut RunFacts,
    ) -> Result<String> {
        match self.in_session(selection, iteration, facts).await {
            Ok(summary) => Ok(summary),
            Err(e) if self.host.stop_pending() => Err(e),
            Err(e) => {
                tracing::warn!("summarizing outside the session instead: {e:#}");
                self.fallback.summarize(selection, iteration, facts).await
            }
        }
    }
}

/// The summary turn's observer: nothing it streams is the conversation's, so it only
/// watches for a repeating answer, which it cuts off.
struct SummaryObserver {
    repetition: RepetitionDetector,
}

impl AcpTurnObserver for SummaryObserver {
    fn on_text_delta(&mut self, delta: &str) -> ControlFlow<()> {
        if self.repetition.observe(delta).is_some() {
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    }
    fn on_context_usage(&mut self, _used_prompt_tokens: u64) {}
    fn on_model_round_started(&mut self) {}
}

/// Replace the provider's session with a fresh one, after the session was compacted:
/// the old one still holds the history the summary replaced.
async fn restart_session(
    acp_agent: &dyn AcpAgentPort,
    agent: &AgentDef,
    system_prompt: &str,
    host: &Arc<AcpPolicyHost>,
    session: &mut Session,
    handle_slot: &mut Option<Box<dyn AcpSessionHandle>>,
) -> Result<()> {
    let covered = session
        .messages
        .iter()
        .filter(|m| m.role != "system")
        .count();
    if let Some(old) = handle_slot.take() {
        let _ = old.shutdown(covered).await;
    }
    session.provider_session = None;
    let fresh = acp_agent
        .start_session(
            AcpSessionSpec {
                model: agent.model.clone(),
                system_prompt: system_prompt.to_string(),
                resume_state: None,
            },
            host.clone(),
        )
        .await?;
    *handle_slot = Some(fresh);
    host.mark_unprimed();
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn drive_acp_turns(
    agent: &AgentDef,
    acp_agent: &dyn AcpAgentPort,
    llm_for_summary: &dyn LlmPort,
    session: &mut Session,
    host: &Arc<AcpPolicyHost>,
    handle_slot: &mut Option<Box<dyn AcpSessionHandle>>,
    system_prompt: &str,
    provider_name: &str,
    max_iterations: Option<u32>,
    start_instant: Instant,
    deadline: Option<Instant>,
    stop_file: Option<&Path>,
    compaction_hooks: &[String],
    session_path: Option<&Path>,
    extra_empty_body: &HashMap<String, Value>,
    cancel_tx: &watch::Sender<bool>,
    cancel_rx: &watch::Receiver<bool>,
    facts: &mut RunFacts,
) -> Result<InferenceResult> {
    let mut repetition = RepetitionDetector::new();
    let mut repetition_recoveries: u8 = 0;
    let mut consecutive_empty: u8 = 0;
    let mut consecutive_intros: u8 = 0;
    let mut compacted_without_progress = false;
    // Set once a prompt refused as too long has been compacted, until a turn gets through.
    let mut compacted_for_refusal = false;
    // Set when a compaction below the window was refused. The turns that follow are not
    // cut for the budget again until the prompt reaches the window itself: each cut would
    // ask for the same summary again, and a cut turn is one the model has not finished.
    let mut compaction_refused = false;
    // Turns sent on the current provider session, counted from 1. Reset when the
    // session is restarted, so the usage line shows which turns a cold cache costs.
    let mut session_turn: u32 = 0;
    // The provider session was restarted after the history it holds diverged from the
    // stored one, and the next turn must carry the whole stored history.
    let mut replay_history = false;

    let mut next_prompt = {
        let h = handle_slot.as_ref().expect("handle open");
        determine_initial_prompt(h.as_ref(), session, agent.vision, provider_name)
    };

    loop {
        if let Some(dl) = deadline {
            if Instant::now() >= dl {
                return Err(RunTimeExceeded(start_instant.elapsed()).into());
            }
        }
        if let Some(p) = stop_file {
            if p.exists() {
                return Err(StopRequested(p.to_path_buf()).into());
            }
        }

        // Between-turn context budget compaction. Not asked again after a refusal below
        // the window: the refused turn's own measurement already asked, and the next
        // summary would be the same request.
        let budget = context_budget::budget_exceeded(agent.context_limit, facts.last_prompt_tokens)
            .filter(|e| !(compaction_refused && e.prompt_tokens < e.context_limit));
        if let Some(exceeded) = budget {
            if compacted_without_progress {
                return Err(ContextBudgetExceeded {
                    prompt_tokens: exceeded.prompt_tokens,
                    context_limit: exceeded.context_limit,
                }
                .into());
            }
            compacted_without_progress = true;
            let iter = host.current_iteration();
            let mut summarizer = InSessionSummary {
                handle: handle_slot.as_mut().expect("handle open").as_mut(),
                host: host.as_ref(),
                cancel_tx,
                cancel_rx,
                fallback: OutsideSession {
                    llm_client: llm_for_summary,
                    model: &agent.model,
                    extra_body: extra_empty_body,
                },
                ran: false,
            };
            let compacted = compact_session(
                session,
                session_path,
                &mut summarizer,
                &agent.name,
                compaction_hooks,
                exceeded,
                iter,
                facts,
            )
            .await;
            let summary_turn_ran = summarizer.ran;
            match compacted {
                Ok(()) => {
                    compaction_refused = false;
                    host.reset_after_compaction();
                    restart_session(acp_agent, agent, system_prompt, host, session, handle_slot)
                        .await?;
                    session_turn = 0;
                    // The fresh session holds no history: the prompt must carry the summary
                    // and the kept turns, as on the refusal path below.
                    next_prompt = format_prompt_from_slice(&session.messages, agent.vision);
                }
                // Below the window a refused compaction does not end the run, as in
                // `execution::inference_loop`: the turn goes ahead, and the turns after it
                // are not cut for the budget until the window itself (`compaction_refused`).
                Err(_) if exceeded.prompt_tokens < exceeded.context_limit => {
                    compacted_without_progress = false;
                    compaction_refused = true;
                    if summary_turn_ran {
                        // The provider's session holds the summary request and its answer,
                        // which the stored session does not: start again from the stored one.
                        restart_session(
                            acp_agent,
                            agent,
                            system_prompt,
                            host,
                            session,
                            handle_slot,
                        )
                        .await?;
                        session_turn = 0;
                        replay_history = true;
                    }
                }
                Err(stop) => {
                    if summary_turn_ran {
                        // The provider's session holds the summary exchange: it is not the
                        // one to resume.
                        host.mark_unprimed();
                    }
                    return Err(stop.into());
                }
            }
        }

        if let Err(PendingStop::MaxIterations(limit)) = host.begin_prompt_turn() {
            return Err(MaxIterationsReached(limit).into());
        }
        let _ = cancel_tx.send(false);
        if std::mem::take(&mut replay_history) {
            next_prompt = format_prompt_from_slice(&session.messages, agent.vision);
        }

        let mut observer = TurnObserver {
            host: host.as_ref(),
            repetition: &mut repetition,
            context_limit: agent.context_limit,
            budget_suppressed: compaction_refused,
            saw_context_usage: false,
            last_context_usage: None,
            was_within_budget: false,
            max_iterations,
        };

        let outcome = handle_slot
            .as_mut()
            .expect("handle open")
            .run_prompt(next_prompt.clone(), &mut observer, cancel_rx.clone())
            .await;
        let outcome = match outcome {
            Ok(outcome) => outcome,
            Err(e) if e.downcast_ref::<PromptTooLong>().is_some() => {
                // What the turn did before the refusal is part of what gets compacted.
                host.drain_into_session_and_facts(session, facts);
                host.flush_partial_text(session);
                if host.session_ended() {
                    return Ok(InferenceResult::SessionEnded);
                }
                if compacted_for_refusal {
                    return Err(e);
                }
                tracing::warn!("{:#}", e);
                let refused =
                    context_budget::refused_prompt(agent.context_limit, &session.messages);
                if compact_session(
                    session,
                    session_path,
                    &mut OutsideSession {
                        llm_client: llm_for_summary,
                        model: &agent.model,
                        extra_body: extra_empty_body,
                    },
                    &agent.name,
                    compaction_hooks,
                    refused,
                    host.current_iteration(),
                    facts,
                )
                .await
                .is_err()
                {
                    return Err(e);
                }
                compacted_for_refusal = true;
                host.reset_after_compaction();
                restart_session(acp_agent, agent, system_prompt, host, session, handle_slot)
                    .await?;
                session_turn = 0;
                // A fresh session holds no history, so the prompt carries the whole of it.
                next_prompt = format_prompt_from_slice(&session.messages, agent.vision);
                continue;
            }
            Err(e) => return Err(e),
        };
        compacted_for_refusal = false;

        let saw_context_usage = observer.saw_context_usage;
        let last_context_usage = observer.last_context_usage;
        let was_within_budget = observer.was_within_budget;
        let _ = observer;

        host.drain_into_session_and_facts(session, facts);

        let interrupted = matches!(outcome, AcpTurnOutcome::Interrupted { .. });
        let (text, finish_reason, usage) = match outcome {
            AcpTurnOutcome::Completed {
                text,
                finish_reason,
                usage,
            } => (text, finish_reason, usage),
            AcpTurnOutcome::Interrupted { text, usage } => (text, FinishReason::Stop, usage),
        };

        session_turn += 1;
        if let Some(u) = usage.as_ref() {
            log_acp_turn_usage(host.current_iteration(), session_turn, u);
            accumulate_usage(&mut facts.usage, u);
            if !saw_context_usage {
                facts.last_prompt_tokens = Some(u.prompt_tokens);
            }
        }
        if let Some(ctx_used) = last_context_usage {
            facts.last_prompt_tokens = Some(ctx_used);
        }
        let pending = host.take_pending_stop();
        // A compaction that brought the prompt under the trigger was progress, even when
        // the same turn then grew past it again.
        if was_within_budget || !matches!(pending, Some(PendingStop::ContextBudget(_))) {
            compacted_without_progress = false;
        }

        match pending {
            Some(PendingStop::SessionEnded) => {
                return Ok(InferenceResult::SessionEnded);
            }
            Some(PendingStop::MaxIterations(limit)) => {
                host.flush_partial_text(session);
                return Err(MaxIterationsReached(limit).into());
            }
            Some(PendingStop::MaxRuntime(elapsed)) => {
                host.flush_partial_text(session);
                return Err(RunTimeExceeded(elapsed).into());
            }
            Some(PendingStop::StopFile) => {
                host.flush_partial_text(session);
                return Err(StopRequested(
                    stop_file
                        .map(Path::to_path_buf)
                        .unwrap_or_else(|| PathBuf::from("stop")),
                )
                .into());
            }
            Some(PendingStop::LoopAbort(verdict)) => {
                host.flush_partial_text(session);
                facts.loop_abort = Some(verdict.clone());
                return Err(verdict.into());
            }
            Some(PendingStop::LoopRecovery(note)) => {
                host.flush_partial_text(session);
                session.messages.push(Message::user(&note));
                next_prompt = vec![AcpPromptBlock::Text(note)];
                continue;
            }
            Some(PendingStop::Repetition) => {
                host.flush_partial_text(session);
                repetition_recoveries += 1;
                if repetition_recoveries > MAX_REPETITION_RECOVERIES {
                    anyhow::bail!(
                        "The model entered a repetition loop that recovery prompts could not resolve"
                    );
                }
                repetition = RepetitionDetector::new();
                let nudge = "Your previous response repeated itself. Stop repeating and give a clear, direct final answer or next distinct step.";
                session.messages.push(Message::user(nudge));
                next_prompt = vec![AcpPromptBlock::Text(nudge.to_string())];
                continue;
            }
            Some(PendingStop::ContextBudget(exceeded)) => {
                if compacted_without_progress {
                    host.flush_partial_text(session);
                    return Err(ContextBudgetExceeded {
                        prompt_tokens: exceeded.prompt_tokens,
                        context_limit: exceeded.context_limit,
                    }
                    .into());
                }
                compacted_without_progress = true;
                let iter = host.current_iteration();
                // The turn's text is in the session while the summary is asked, so the
                // summary covers it. A refusal takes it back out: the session is then as
                // it was, and the turn's text is still the turn's to answer or resume.
                let turn_text = host.take_pending_text();
                let turn_thought = host.take_pending_thought();
                let recorded = !turn_text.trim().is_empty();
                if recorded {
                    session.messages.push(Message {
                        thought: turn_thought.clone(),
                        ..Message::assistant(Some(&turn_text), None)
                    });
                }
                let mut summarizer = InSessionSummary {
                    handle: handle_slot.as_mut().expect("handle open").as_mut(),
                    host: host.as_ref(),
                    cancel_tx,
                    cancel_rx,
                    fallback: OutsideSession {
                        llm_client: llm_for_summary,
                        model: &agent.model,
                        extra_body: extra_empty_body,
                    },
                    ran: false,
                };
                let compacted = compact_session(
                    session,
                    session_path,
                    &mut summarizer,
                    &agent.name,
                    compaction_hooks,
                    exceeded,
                    iter,
                    facts,
                )
                .await;
                let summary_turn_ran = summarizer.ran;
                match compacted {
                    Ok(()) => {
                        compaction_refused = false;
                        host.reset_after_compaction();
                        restart_session(
                            acp_agent,
                            agent,
                            system_prompt,
                            host,
                            session,
                            handle_slot,
                        )
                        .await?;
                        session_turn = 0;
                        next_prompt = format_prompt_from_slice(&session.messages, agent.vision);
                        continue;
                    }
                    Err(_) if exceeded.prompt_tokens < exceeded.context_limit => {
                        // `compact_session` leaves the session as it was: the turn's text goes
                        // back to where the turn left it.
                        if recorded {
                            session.messages.pop();
                        }
                        host.restore_pending_text(turn_text);
                        host.restore_pending_thought(turn_thought);
                        compacted_without_progress = false;
                        compaction_refused = true;
                        if summary_turn_ran {
                            // As on the pre-turn path: the provider's session holds the
                            // summary exchange, so it is started again from the stored one.
                            restart_session(
                                acp_agent,
                                agent,
                                system_prompt,
                                host,
                                session,
                                handle_slot,
                            )
                            .await?;
                            session_turn = 0;
                            replay_history = true;
                        }
                        if interrupted {
                            // Cut before it finished: its text becomes a message, and the work
                            // is resumed rather than answered. Nothing is re-asked as empty.
                            host.flush_partial_text(session);
                            let resume = AcpPromptBlock::Text(
                                "Your previous response was cut off before it finished. \
                                 Continue the work from where it stopped."
                                    .to_string(),
                            );
                            // The note is not stored, so a replayed history is sent with it.
                            next_prompt = if std::mem::take(&mut replay_history) {
                                let mut prompt =
                                    format_prompt_from_slice(&session.messages, agent.vision);
                                prompt.push(resume);
                                prompt
                            } else {
                                vec![resume]
                            };
                            continue;
                        }
                        // A finished turn falls through to the answer below, which reads its
                        // text once.
                    }
                    Err(stop) => {
                        if summary_turn_ran {
                            host.mark_unprimed();
                        }
                        return Err(stop.into());
                    }
                }
            }
            None => {}
        }

        if host.session_ended() {
            return Ok(InferenceResult::SessionEnded);
        }

        if finish_reason == FinishReason::ContentFilter {
            if !text.trim().is_empty() {
                session.messages.push(Message {
                    finish_reason: Some(finish_reason),
                    ..Message::assistant(Some(&text), None)
                });
            }
            anyhow::bail!("Model response was blocked by provider content filtering");
        }

        let trailing_text = {
            let mut st = host.state.lock().unwrap();
            std::mem::take(&mut st.pending_text)
        };
        let trailing_thought = host.take_pending_thought();
        let answer_text = if host.tools_called_this_turn() > 0 {
            trailing_text
        } else {
            text
        };

        if host.tools_called_this_turn() > 0 {
            consecutive_empty = 0;
        }

        if answer_text.trim().is_empty() {
            let what = if finish_reason == FinishReason::Length {
                "an empty truncated response"
            } else {
                "an empty response"
            };
            reask_contentless(session, &mut consecutive_empty, what)?;
            let last_msg = session
                .messages
                .last()
                .and_then(|m| m.content.as_ref())
                .and_then(Value::as_str)
                .unwrap_or("Please provide your response.")
                .to_string();
            next_prompt = vec![AcpPromptBlock::Text(last_msg)];
            continue;
        }

        if finish_reason == FinishReason::Stop
            && reads_as_introduction(&answer_text)
            && consecutive_intros < MAX_INTRODUCTION_NUDGES
        {
            consecutive_intros += 1;
            session.messages.push(Message {
                finish_reason: Some(finish_reason),
                thought: trailing_thought.clone(),
                ..Message::assistant(Some(&answer_text), None)
            });
            let nudge = "You ended with an introductory statement without completing the work. Please proceed and finish the task.";
            session.messages.push(Message::user(nudge));
            next_prompt = vec![AcpPromptBlock::Text(nudge.to_string())];
            continue;
        }

        session.messages.push(Message {
            finish_reason: Some(finish_reason),
            thought: trailing_thought,
            ..Message::assistant(Some(&answer_text), None)
        });

        let reason = match finish_reason {
            FinishReason::Length => CompletionReason::Length,
            _ => CompletionReason::Stop,
        };
        return Ok(InferenceResult::Completed {
            text: answer_text,
            reason,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The transcript a restarted ACP session is sent carries the calls and the answers,
    /// never the thinking kept for the summary.
    #[test]
    fn the_restart_transcript_leaves_the_thinking_out() {
        let messages = vec![
            Message::user("review the PR"),
            Message {
                thought: Some("NOTE: f1 is read".into()),
                ..Message::assistant(Some("reading f2"), None)
            },
            Message::user("go on"),
        ];
        let text: String = format_prompt_from_slice(&messages, false)
            .into_iter()
            .filter_map(|block| match block {
                AcpPromptBlock::Text(text) => Some(text),
                _ => None,
            })
            .collect();
        assert!(text.contains("reading f2"), "{text}");
        assert!(!text.contains("NOTE: f1 is read"), "{text}");
    }

    /// A stop that fired while the compaction was being prepared (the deadline, the stop
    /// file) ends the run: no summary turn is sent and nothing is asked outside the
    /// session, because either would only delay the stop.
    #[tokio::test]
    async fn a_pending_stop_asks_for_no_summary_at_all() {
        use crate::domain::ports::{LlmResponse, ToolCallResult};
        use crate::domain::session::ProviderSession;
        use std::sync::atomic::{AtomicUsize, Ordering};

        struct NoTools;
        #[async_trait]
        impl ToolPort for NoTools {
            fn tool_definitions(&self) -> Vec<serde_json::Value> {
                Vec::new()
            }
            fn server_for(&self, _name: &str) -> Option<String> {
                None
            }
            async fn call_tool(
                &self,
                _agent_name: &str,
                _name: &str,
                _arguments: &serde_json::Value,
            ) -> Result<ToolCallResult> {
                unreachable!("no tool is called")
            }
        }
        struct NeverPrompted;
        #[async_trait]
        impl AcpSessionHandle for NeverPrompted {
            fn did_resume(&self) -> bool {
                false
            }
            async fn run_prompt(
                &mut self,
                _prompt: Vec<AcpPromptBlock>,
                _observer: &mut dyn AcpTurnObserver,
                _cancel_rx: watch::Receiver<bool>,
            ) -> Result<AcpTurnOutcome> {
                panic!("a summary turn was sent while a stop was pending")
            }
            async fn shutdown(self: Box<Self>, _covered: usize) -> Option<ProviderSession> {
                None
            }
        }
        struct Counting(AtomicUsize);
        #[async_trait]
        impl LlmPort for Counting {
            async fn chat_completion(
                &self,
                _model: &str,
                _messages: &[Message],
                _tools: Option<&[serde_json::Value]>,
                _extra_body: &HashMap<String, serde_json::Value>,
            ) -> Result<LlmResponse> {
                self.0.fetch_add(1, Ordering::SeqCst);
                anyhow::bail!("asked outside the session")
            }
        }

        let (cancel_tx, cancel_rx) = watch::channel(false);
        let host = AcpPolicyHost::new(
            "agent".into(),
            Arc::new(NoTools),
            false,
            0,
            None,
            cancel_tx.clone(),
        );
        host.request_immediate_cancel(PendingStop::StopFile);
        let outside = Counting(AtomicUsize::new(0));
        let mut handle = NeverPrompted;
        let extra = HashMap::new();
        let mut summarizer = InSessionSummary {
            handle: &mut handle,
            host: &host,
            cancel_tx: &cancel_tx,
            cancel_rx: &cancel_rx,
            fallback: OutsideSession {
                llm_client: &outside,
                model: "m",
                extra_body: &extra,
            },
            ran: false,
        };
        let messages: Vec<Message> = std::iter::once(Message::system("sys"))
            .chain((0..20).flat_map(|i| {
                [
                    Message::user(&format!("question {i} {}", "x".repeat(400))),
                    Message::assistant(Some(&format!("answer {i} {}", "y".repeat(400))), None),
                ]
            }))
            .collect();
        let selection =
            context_budget::select(&messages, 2_000, 2_000).expect("something to compact");
        let mut facts = RunFacts::default();
        let result = summarizer.summarize(&selection, 1, &mut facts).await;

        assert!(result.is_err(), "the stop ends the compaction");
        assert!(!summarizer.ran, "no summary turn was sent");
        assert_eq!(outside.0.load(Ordering::SeqCst), 0, "nothing asked outside");
        assert!(host.stop_pending(), "the stop is still pending");
    }
}
