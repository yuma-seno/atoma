//! Inference loop and tool execution logic.

use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::domain::context_budget;
use crate::domain::ports::{FinishReason, LlmPort, PromptTooLong, ToolCallResult, ToolPort};
use crate::domain::repetition::{Repetition, RepetitionDetector};
use crate::domain::session::{Message, Session, ToolCall};
use crate::domain::tool_loop::{CallOutcome, LoopTracker, LoopVerdict};
use crate::infra::llm::shared::{StreamInterrupted, MAX_STREAM_RETRIES};

use super::RunFacts;

/// How many consecutive contentless (degenerate) completions to re-request
/// before giving up.
///
/// A completion carrying neither text nor tool calls is not an answer: there is
/// nothing in it to append to the session for the model to have said or done. The
/// turn is asked again with a note that says so — the shape the dropped-stream and
/// repetition re-asks already use — so a turn that stumbled and recovered is visible
/// in the session rather than looking like it never happened. Bounded because a
/// provider stuck in this state would otherwise silently consume the whole iteration
/// budget.
const MAX_EMPTY_COMPLETION_RETRIES: u8 = 2;

/// How many stopped-short introductions to ask the model to finish before letting
/// the run end as it did.
///
/// The failure this bounds is a model that ends its turn on the sentence that
/// introduced its next tool call — the run then reports work it has not done. One
/// nudge usually recovers it; a provider that keeps stopping there would loop for
/// as long as the counter allows, so past the bound the run ends the way it did
/// before this existed and the prompt-side half of the fix carries the weight.
const MAX_INTRODUCTION_NUDGES: u8 = 2;

/// How many loop-guard recoveries one run may be given before the guard's next verdict
/// stops it, across every recoverable rule.
///
/// One. A run that is told what it is repeating and what to do instead, and repeats it
/// anyway, has already been given the answer; a second note would teach it only that a
/// note can be ignored. Nothing resets this counter -- unlike the tracker's own counts,
/// which keep climbing through the recovery, so the same call again reaches the next
/// threshold and the run stops there.
pub(super) const MAX_LOOP_RECOVERIES: u8 = 1;

/// Count a contentless completion and either ask the turn again or give up.
///
/// The three shapes a contentless completion arrives in — no text under `stop`, no
/// text under `length`, an empty `tool_calls` array — are one problem seen three ways,
/// so they share one counter and one ending. `what` names which shape this was, and
/// the same words go into the log line, the note left in the session and the error a
/// reader finally gets: `an empty response (finish_reason: length)`, `an empty
/// tool_calls array`.
///
/// Returns `Err` once the bound is passed; otherwise the caller `continue`s the loop.
pub(super) fn reask_contentless(
    session: &mut Session,
    consecutive_empty: &mut u8,
    what: &str,
) -> Result<()> {
    *consecutive_empty += 1;
    if *consecutive_empty > MAX_EMPTY_COMPLETION_RETRIES {
        bail!(
            "LLM returned {} {} times in a row",
            what,
            *consecutive_empty
        );
    }
    tracing::warn!(
        "LLM returned {} — re-requesting ({}/{})",
        what,
        *consecutive_empty,
        MAX_EMPTY_COMPLETION_RETRIES
    );
    session.messages.push(Message::user(&format!(
        "Your previous attempt at this turn returned {}. Answer the same request again, \
         and make sure your answer contains something a person can read.",
        what
    )));
    Ok(())
}

/// Whether a final message reads as the introduction to work that never came.
///
/// Crude on purpose, and measured. Every premature stop in this failure class ended
/// its last sentence with a colon — the punctuation of a sentence that hands off to
/// what follows it, "Now the tests:", "Committing, then a push:" — and no completed
/// report did. The half-width and full-width colon are both counted, because a report
/// written in Japanese ends its introductions the same way.
pub(super) fn reads_as_introduction(text: &str) -> bool {
    let trimmed = text.trim_end();
    trimmed.ends_with(':') || trimmed.ends_with('：')
}

/// Sentinel error returned when the inference loop runs out of iterations.
#[derive(Debug)]
pub struct MaxIterationsReached(pub u32);

impl std::fmt::Display for MaxIterationsReached {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Inference loop exceeded maximum iterations ({})", self.0)
    }
}

impl std::error::Error for MaxIterationsReached {}

/// Sentinel error returned when the inference loop runs out of time.
///
/// Separate from `MaxIterationsReached` because the two ceilings mean different
/// things. A count of iterations is a guess about how much work a task needs; a
/// runtime is the wall the caller actually has -- a CI job's own timeout -- moved a
/// little earlier so the run ends on its own terms.
///
/// That earlier ending is the whole point. Being killed by the job is not the same as
/// stopping: the steps that save the session and report never run, so the work is
/// gone rather than resumable.
#[derive(Debug)]
pub struct RunTimeExceeded(pub Duration);

impl std::fmt::Display for RunTimeExceeded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Inference loop exceeded its time limit ({}s)",
            self.0.as_secs()
        )
    }
}

impl std::error::Error for RunTimeExceeded {}

/// Sentinel error returned when something outside the run asked it to stop.
///
/// The third way a run ends on purpose, and the only one that is not a ceiling: a
/// person changed their mind. A run under an orchestrator is watched by someone who
/// can see it going the wrong way an hour before any budget would notice, and until
/// this existed the only thing they could do was kill the job.
///
/// Killing the job is not the same as stopping it, and the difference is the reason
/// this is a file rather than a signal. `atoma` writes the session once, at the end;
/// a run killed mid-request leaves the previous run's session on disk, so "pause"
/// would silently mean "discard". Checked at the top of an iteration -- beside the
/// two ceilings, for the same reason -- the conversation is whole and the session
/// that gets written is the one the work actually reached.
#[derive(Debug)]
pub struct StopRequested(pub PathBuf);

impl std::fmt::Display for StopRequested {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Stop requested via {}", self.0.display())
    }
}

impl std::error::Error for StopRequested {}

/// Sentinel error returned when the session no longer fits the model's context
/// window and a compaction could not rescue it (#12).
///
/// A deliberate stop like the other four. Unlike them, this one usually ends a run
/// an agent believed was going well, so its message names the escape: the session
/// on disk is whole, and resuming it (after a smaller `context_limit`, or after the
/// embedder has compacted it by hand) is the way back.
///
/// Reached when the budget check fires and a compaction could not rescue it: there
/// is nothing older than the recent window to summarize, or the summary and the
/// newest batch would still exceed the window, or the summarizing inference itself
/// failed. Compaction RAN and failed here, which is different from never being
/// attempted: the hook (if any) has already run, so an embedder that archives has
/// the pre-compaction state either way.
#[derive(Debug, Clone, Copy)]
pub struct ContextBudgetExceeded {
    /// The prompt tokens the provider last reported.
    pub prompt_tokens: u64,
    /// The limit the agent definition declared.
    pub context_limit: u64,
}

impl std::fmt::Display for ContextBudgetExceeded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Session exceeded its context limit ({} of {} tokens) and could not be compacted; \
             the session on disk is intact and resumable",
            self.prompt_tokens, self.context_limit
        )
    }
}

impl std::error::Error for ContextBudgetExceeded {}

/// The ending word for each deliberate stop, or `None` when the error is a failure.
///
/// One table, because a stop and its name are the same fact: [`is_soft_stop`] is
/// this table's `is_some`, and the runner's `ending_of` is its `unwrap_or("failed")`.
/// They used to be two downcast chains, and the context budget was added to one and
/// not the other, so a run that stopped for its context was recorded as `failed`
/// (#441). A new deliberate stop now gets its name in the same edit that teaches
/// this function to recognise it.
pub(crate) fn soft_stop_ending(error: &anyhow::Error) -> Option<&'static str> {
    if error.downcast_ref::<MaxIterationsReached>().is_some() {
        Some("iterations")
    } else if error.downcast_ref::<RunTimeExceeded>().is_some() {
        Some("runtime")
    } else if error.downcast_ref::<StopRequested>().is_some() {
        Some("stopped")
    } else if error.downcast_ref::<Repetition>().is_some() {
        Some("loop")
    } else if error.downcast_ref::<ContextBudgetExceeded>().is_some()
        // Both loops compact and ask again once before letting this one out.
        || error.downcast_ref::<PromptTooLong>().is_some()
    {
        Some("context_limit")
    } else {
        None
    }
}

/// Whether an error is a stop the caller asked for rather than something going wrong.
///
/// Every deliberate stop means the same thing downstream: the session is worth saving
/// and the exit status is the soft-stop one, not a failure. `Repetition` is here for
/// the same reason the ceilings and the stop request are: the run stopped itself with
/// its conversation whole, so the session is worth saving and the caller should be
/// able to resume it. It is not a failure in the sense that matters to a caller --
/// nothing is broken, the model just got stuck.
///
/// The stop and its ending word are one table ([`soft_stop_ending`]); this is only
/// the yes-or-no question callers outside ask.
pub fn is_soft_stop(error: &anyhow::Error) -> bool {
    soft_stop_ending(error).is_some()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionReason {
    Stop,
    Length,
}

/// Result of the inference loop.
///
/// Carries no usage. The totals are written into the caller's `total_usage` as each
/// round trip reports one, for the same reason the inference count is: a completion is
/// the one ending that could have returned them, and the endings that cannot -- the
/// deliberate stops and every failure -- are the ones whose bill somebody still has to
/// be told about.
pub enum InferenceResult {
    /// Normal completion with final text response.
    Completed {
        text: String,
        reason: CompletionReason,
    },
    /// A tool requested session suspension (session_ends: true).
    /// The session has been saved; caller should exit cleanly.
    SessionEnded,
}

/// One call from a turn, with everything about it that a server is not needed for.
///
/// Prepared before anything is sent, because refusing a call whose arguments are not
/// JSON is the turn's decision rather than the call's: nothing reaches a server, and the
/// model is told in the same place a tool failure arrives so it can write the call again.
struct PreparedCall {
    id: String,
    name: String,
    /// What would be sent. Meaningless on the refusal path, where nothing is.
    arguments: Value,
    /// What the loop guard sees: the tool and the arguments it was given.
    signature: String,
    /// The whole answer to give instead of calling a server, prefix included.
    refusal: Option<String>,
}

/// What the loop guard compares calls by: the tool and its arguments.
///
/// Serialized from the arguments the call will be made with, falling back to the text
/// the model wrote when they cannot be serialized at all.
fn signature_of(name: &str, arguments: &Value, tool_call: &ToolCall) -> String {
    format!(
        "{}:{}",
        name,
        serde_json::to_string(arguments).unwrap_or_else(|_| tool_call.function.arguments.clone())
    )
}

/// Decide everything about a turn's calls that does not need a server.
fn prepare_calls(tool_calls: &[ToolCall]) -> Vec<PreparedCall> {
    tool_calls
        .iter()
        .map(|tool_call| {
            let name = tool_call.function.name.clone();
            let (arguments, signature, refusal) =
                match serde_json::from_str::<Value>(&tool_call.function.arguments) {
                    Err(e) => (
                        Value::Null,
                        tool_call.function.arguments.clone(),
                        Some(format!(
                            "Invalid JSON arguments for tool '{}': {}\nRaw: {}",
                            name, e, tool_call.function.arguments,
                        )),
                    ),
                    Ok(parsed) => {
                        let signature = signature_of(&name, &parsed, tool_call);
                        (parsed, signature, None)
                    }
                };
            PreparedCall {
                id: tool_call.id.clone(),
                name,
                arguments,
                signature,
                refusal,
            }
        })
        .collect()
}

/// Execute all tool calls from an LLM response, appending their results to the session.
///
/// The assistant turn that asked for the calls is appended by the caller, not here: it
/// is the response message, and only the caller has it -- with the text, the tool calls
/// and the provider items it arrived with, none of which may be rebuilt.
///
/// # One turn, run together
///
/// Every call of the turn is dispatched before any of them is awaited, so calls to
/// different servers overlap. Calls to ONE server still queue on that server's own
/// connection, which answers one request at a time (`domain::ports::ToolPort`).
///
/// The consequence worth knowing: the loop guard (#35) judges a turn's calls in order
/// once its results are in, so a verdict reached on the third of four calls no longer
/// prevents the fourth from running -- it was dispatched at the same moment as the
/// third. What the verdict still does is stop the run, or buy it the one recovery note,
/// before the model is asked anything else.
///
/// Returns `true` if any tool requested session suspension.
async fn execute_tool_calls(
    agent_name: &str,
    tool_calls: &[ToolCall],
    session: &mut Session,
    tools: &dyn ToolPort,
    loop_tracker: &mut LoopTracker,
    facts: &mut RunFacts,
) -> Result<bool> {
    let prepared = prepare_calls(tool_calls);

    let dispatched: Vec<&PreparedCall> = prepared
        .iter()
        .filter(|call| call.refusal.is_none())
        .collect();
    for call in &dispatched {
        tracing::info!("Executing tool: {} (id: {})", call.name, call.id);
    }
    // Polled together on this task: `join_all` drives every future it is given, so the
    // requests are in flight at once and nothing is spawned.
    let answers = futures_util::future::join_all(
        dispatched
            .iter()
            .map(|call| tools.call_tool(agent_name, &call.name, &call.arguments)),
    )
    .await;

    let mut answers = answers.into_iter();
    let mut session_ends = false;
    // Set instead of returned, so the batch this turn asked for is answered in full
    // before the run is: an assistant turn whose results are some of its calls is a
    // conversation no provider accepts.
    //
    // The FIRST verdict is the one kept. Every call is recorded -- they all ran -- but
    // a later call that trips nothing must not overwrite a verdict an earlier one
    // reached, which is how the guard's one stop stays a stop.
    let mut abort: Option<LoopVerdict> = None;

    for call in &prepared {
        let verdict = match &call.refusal {
            Some(refusal) => {
                // Not dispatched, and not a failure of the tool either: what is wrong
                // is in the call, and the message says so in the same place a tool
                // failure arrives, so the model can write the call again.
                tracing::warn!("Tool '{}' not executed: {}", call.name, refusal);
                session.messages.push(Message::tool(&call.id, refusal));
                loop_tracker.record(&call.signature, CallOutcome::Failed)
            }
            None => {
                let answer = answers
                    .next()
                    .expect("one answer per call that was dispatched");
                match answer {
                    Ok(result) => {
                        // Counted before anything else looks at the result: the call
                        // reached a server and was answered, and both of those are true
                        // whether the answer was a report, a refusal or an empty string.
                        facts.record_server_call(result.server.as_deref(), &call.name);
                        // The result's own text, because the rule that matters is
                        // whether the answer changed -- see `domain::tool_loop`. A call
                        // carrying only images or metadata answered with something,
                        // just not with words.
                        let verdict = if result.content.is_empty() && !result.images.is_empty() {
                            loop_tracker.record(&call.signature, CallOutcome::Informative)
                        } else {
                            loop_tracker
                                .record(&call.signature, CallOutcome::Answered(result.answer()))
                        };
                        tracing::debug!(
                            "Tool '{}' result ({} chars)",
                            call.name,
                            result.content.len()
                        );
                        session
                            .messages
                            .push(tool_result_message(&call.id, &result));
                        if result.session_ends {
                            tracing::info!(
                                "Tool '{}' requested session suspension — will end after this iteration",
                                call.name
                            );
                            session_ends = true;
                        }
                        verdict
                    }
                    Err(e) => {
                        // A call that failed still reached the server that refused it,
                        // and a refusal is that server doing its job -- so it counts.
                        // The name is looked up rather than carried because
                        // `ToolCallResult` is not built on this path; `tool_servers` is
                        // the registry's own table.
                        facts.record_server_call(
                            tools.server_for(&call.name).as_deref(),
                            &call.name,
                        );
                        let msg = format!("Error: {}", e);
                        tracing::warn!("Tool '{}' failed: {}", call.name, e);
                        session.messages.push(Message::tool(&call.id, &msg));
                        loop_tracker
                            .record(&call.signature, CallOutcome::Failed)
                            .map(|verdict| verdict.with_last_error(e.to_string()))
                    }
                }
            }
        };
        if abort.is_none() {
            abort = verdict;
        }
    }

    // An explicit request beats an inference. A tool that asked for the session to end
    // said so on purpose; a loop verdict is this module's guess about a pattern.
    if session_ends {
        return Ok(true);
    }

    if let Some(verdict) = abort {
        // Handed to the caller as the error's own value, because whether this is the
        // abort or the one recovery a `--loop-retries` run may be given is decided
        // there (#45). The caller records the verdict on the abort path only: a
        // recovered run did not stop, so it has no abort to report.
        return Err(verdict.into());
    }

    Ok(session_ends)
}

/// Text put in place of a picture the running model cannot read.
///
/// It names the setting rather than saying the tool failed, because the tool did
/// not fail: it produced an image nobody asked whether this agent could see. An
/// agent told this will report it, so the omission surfaces on the issue instead
/// of looking like the image was never made.
pub(super) const IMAGE_WITHHELD: &str =
    "[image withheld: this agent's model is not configured to read images. \
     Set `vision: true` in its agent definition if the model supports them.]";

/// Where a compaction's summary comes from.
///
/// Everything else about a compaction -- the hooks, what survives, the replacement --
/// is the same whoever writes the summary, so only this is swapped: an HTTP provider is
/// asked outside the conversation ([`OutsideSession`]), and an ACP session is asked as
/// its own next turn, which keeps the provider's cache of the conversation.
#[async_trait::async_trait]
pub(super) trait Summarize: Send {
    async fn summarize(
        &mut self,
        selection: &context_budget::Selection<'_>,
        iteration: u32,
        facts: &mut RunFacts,
    ) -> Result<String>;
}

/// A summary asked of the provider as a request of its own: the system prompt and the
/// part being replaced, then the summary prompt.
pub(super) struct OutsideSession<'a> {
    pub llm_client: &'a dyn LlmPort,
    pub model: &'a str,
    pub extra_body: &'a HashMap<String, Value>,
}

#[async_trait::async_trait]
impl Summarize for OutsideSession<'_> {
    async fn summarize(
        &mut self,
        selection: &context_budget::Selection<'_>,
        iteration: u32,
        facts: &mut RunFacts,
    ) -> Result<String> {
        // A prefix of the session rather than the whole of it (#436), which is what lets
        // the provider's prefix cache match, and is also why the request can tell the
        // model that the tail follows verbatim.
        let mut summary_request: Vec<Message> = Vec::with_capacity(selection.replaced().len() + 2);
        if let Some(system) = selection.system() {
            summary_request.push(system.clone());
        }
        summary_request.extend(selection.replaced_for_summary());
        summary_request.push(Message::user(&context_budget::summary_prompt(
            selection.kept_messages(),
            &selection.carried_skills(),
        )));
        let mut detector = RepetitionDetector::new();
        let mut on_delta = |delta: &str| -> Result<()> {
            match detector.observe(delta) {
                Some(repetition) => Err(anyhow::Error::new(repetition)),
                None => Ok(()),
            }
        };
        // Not a turn of the session: `chat_completion_outside_session` is what keeps a
        // provider that keeps session state from resuming it for a request built from a
        // prefix, or from recording the summary as the conversation (#107).
        let response = self
            .llm_client
            .chat_completion_outside_session(
                self.model,
                &summary_request,
                None,
                self.extra_body,
                &mut on_delta,
            )
            .await
            .context("the summarizing inference failed")?;
        if let Some(u) = response.usage {
            record_summary_usage(iteration, &u, response.request_id.as_deref(), facts);
        }
        let summary = response
            .choices
            .into_iter()
            .next()
            .context("the summarizing inference returned no choices")?
            .message
            .content
            .as_ref()
            .and_then(|c| c.as_str())
            .unwrap_or("")
            .to_owned();
        anyhow::ensure!(
            !summary.trim().is_empty(),
            "the summarizing inference returned no text"
        );
        Ok(summary)
    }
}

/// The summary's usage: a round trip the run paid for, so it belongs in the run's
/// totals (#436). It is deliberately NOT `last_prompt_tokens`: that number measures the
/// conversation the next inference carries, and the summary request is not it --
/// recording it would make the budget compare a prompt that no longer exists against
/// the limit.
pub(super) fn record_summary_usage(
    iteration: u32,
    u: &crate::domain::ports::LlmUsage,
    request_id: Option<&str>,
    facts: &mut RunFacts,
) {
    tracing::info!(
        "ATOMA_INFERENCE_USAGE: iteration={} prompt={} completion={} cached={} written={} request={} kind=compaction",
        iteration,
        u.prompt_tokens,
        u.completion_tokens,
        u.cached_prompt_tokens
            .map_or_else(|| "unknown".to_string(), |n| n.to_string()),
        u.written_prompt_tokens
            .map_or_else(|| "unknown".to_string(), |n| n.to_string()),
        request_id.unwrap_or("unknown"),
    );
    accumulate_usage(&mut facts.usage, u);
}

/// Compact the session in place: summarize the old history, keep the recent turns.
///
/// The order is the whole design (#12, #436):
///
/// 1. the `before_compaction` hooks run FIRST, each told the session's path and the
///    numbers that triggered this -- so whoever embeds atoma archives the session
///    BEFORE it is replaced. Archiving is the embedder's decision; atoma is a
///    stateless CLI and does not know where archives live;
/// 2. `context_budget::select` chooses the recent turns to keep, BEFORE the summary
///    is asked for. The request then carries the system prompt and only the part
///    being replaced -- not the tail that survives -- so the summarizer does not pay
///    for turns it will keep, and the summary prompt can name the kept count exactly;
/// 3. the [`Summarize`] the caller passed produces the summary: one inference whose
///    request is a prefix of the session the model has been reading, or, for an ACP
///    session, the session's own next turn -- either way the provider's cache of the
///    conversation can be read;
/// 4. `context_budget::assemble` builds the replacement -- system prompt, notice,
///    summary, recent turns, never splitting a tool batch -- and it is written over
///    the session in place.
///
/// The summarizing inference's usage is added to `facts.usage` and not to
/// `facts.last_prompt_tokens`: the summary request is a separate prompt, and the
/// budget's measurement has to stay the one the conversation's next inference will
/// carry. Dropping this usage made 31 observed compactions spend at least six
/// million tokens that no report counted (#436).
///
/// `Err(ContextBudgetExceeded)` whatever the cause: nothing to compact (`select` found
/// no older history, or even the smallest replacement would overflow the window), the
/// summarizing inference failed, or it returned nothing. The session is untouched on
/// every failure path, and the cause is logged here. Every caller -- the HTTP loop and
/// both ACP call sites -- therefore ends in the soft stop whose message says the
/// session on disk is intact and resumable (#9, #441). The error text is deliberately
/// not inspected: splitting on "Prompt is too long" would leave other failures `failed`.
///
/// On success `facts.compactions` is counted here, so no caller can forget it.
///
/// Eight parameters, and the clippy lint is allowed rather than obeyed for the same
/// reason `inference_loop`'s is: they are one call's own facts, and a struct to carry
/// them would move the names one hop away from the code that reads them.
#[allow(clippy::too_many_arguments)]
pub(super) async fn compact_session(
    session: &mut Session,
    session_path: Option<&Path>,
    summarizer: &mut dyn Summarize,
    agent_name: &str,
    compaction_hooks: &[String],
    exceeded: context_budget::BudgetExceeded,
    iteration: u32,
    facts: &mut RunFacts,
) -> std::result::Result<(), ContextBudgetExceeded> {
    match summarize_and_replace(
        session,
        session_path,
        summarizer,
        agent_name,
        compaction_hooks,
        exceeded,
        iteration,
        facts,
    )
    .await
    {
        Ok(()) => {
            facts.compactions += 1;
            Ok(())
        }
        Err(e) => {
            tracing::warn!("{:#}", e);
            Err(ContextBudgetExceeded {
                prompt_tokens: exceeded.prompt_tokens,
                context_limit: exceeded.context_limit,
            })
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn summarize_and_replace(
    session: &mut Session,
    session_path: Option<&Path>,
    summarizer: &mut dyn Summarize,
    agent_name: &str,
    compaction_hooks: &[String],
    exceeded: context_budget::BudgetExceeded,
    iteration: u32,
    facts: &mut RunFacts,
) -> Result<()> {
    // 1. The hooks, before anything moves. Each is told the same facts; any of
    // them may make the archive copy. Fail-open, and the "archived" answer is
    // recorded per hook -- the log is where a missing archive is diagnosed from.
    for script in compaction_hooks {
        let payload = serde_json::json!({
            "agent": agent_name,
            // The path the caller passed, not a field of the session: the session
            // does not know where it lives, and the hook is the embedder's script
            // reading the same value the runner will save over.
            "session_path": session_path.map(|p| p.to_string_lossy()).unwrap_or_default(),
            "prompt_tokens": exceeded.prompt_tokens,
            "context_limit": exceeded.context_limit,
        });
        let archived = crate::infra::hooks::run_before_compaction_hook(script, payload).await;
        tracing::info!(
            "before_compaction hook '{}' {}",
            script,
            if archived {
                "archived the session"
            } else {
                "reported no archive"
            }
        );
    }

    // 2. Choose what survives BEFORE asking for the summary. The choice is what
    // lets the request carry only the part being replaced: the kept tail would be
    // paid for here and then carried again verbatim, and the summary prompt could
    // not name how many messages follow it.
    let Some(selection) = context_budget::select(
        &session.messages,
        exceeded.context_limit,
        exceeded.prompt_tokens,
    ) else {
        anyhow::bail!(
            "the session cannot be compacted: there is nothing older to summarize, \
             or even the notice and the summary would exceed the context budget"
        );
    };

    // 3. The summary, from whichever source the caller chose.
    let summary = summarizer.summarize(&selection, iteration, facts).await?;

    // 4. The replacement, over the session in place. The caller saves it -- this
    // function only builds it, because saving is the caller's one remaining act
    // and the caller saves on EVERY path.
    let total = session.messages.len();
    match context_budget::assemble(selection, &summary, exceeded.context_limit) {
        Some(compacted) => {
            let replaced = compacted.dropped_messages;
            session.messages = compacted.messages;
            // The measurement that triggered this described the history that just
            // got replaced. It is not the summary request's number either (that was
            // deliberately not recorded), so it is cleared rather than overwritten:
            // the next inference reports the compacted conversation's own prompt.
            facts.last_prompt_tokens = None;
            tracing::info!(
                "ATOMA_COMPACTION: {} of {} messages replaced by a summary",
                replaced,
                total
            );
            Ok(())
        }
        None => {
            anyhow::bail!(
                "the session cannot be compacted: there is nothing older to summarize, \
                 or even the notice and the summary would exceed the context budget"
            );
        }
    }
}

/// Build the session message for a tool result.
///
/// A text-only result keeps the plain-string form every session written so far holds,
/// so this is invisible to the runs that do not use pictures.
///
/// It does NOT consult `vision`, and that is the fix rather than an omission. It used
/// to: a `vision: false` agent had the picture replaced by `IMAGE_WITHHELD` *before the
/// message entered the session*, so what was written to `atoma-data` was not what
/// happened. Turn `vision: true` and resume that session and the picture is gone for
/// good, while the model reads a line asserting it cannot see images.
///
/// Withholding belongs where messages LEAVE — see `messages_for_provider` — and having
/// it in both places meant the earlier one only had side effects on disk.
pub(super) fn accumulate_usage(
    total: &mut crate::domain::ports::LlmUsage,
    delta: &crate::domain::ports::LlmUsage,
) {
    total.prompt_tokens += delta.prompt_tokens;
    total.completion_tokens += delta.completion_tokens;
    total.total_tokens += delta.total_tokens;
    if let Some(cached) = delta.cached_prompt_tokens {
        total.cached_prompt_tokens = Some(total.cached_prompt_tokens.unwrap_or(0) + cached);
    }
    if let Some(written) = delta.written_prompt_tokens {
        total.written_prompt_tokens = Some(total.written_prompt_tokens.unwrap_or(0) + written);
    }
}

pub(super) fn tool_result_message(tool_call_id: &str, result: &ToolCallResult) -> Message {
    if result.images.is_empty() {
        return Message::tool(tool_call_id, &result.content);
    }
    Message::tool_blocks(tool_call_id, &result.content, &result.images)
}

/// The messages to send, with pictures withheld from a model that cannot read them.
///
/// The only place this decision is made. A picture reaches a session two ways — a tool
/// returned it, or a caller embedded one it was given, such as a screenshot a person
/// pasted on an issue — and the gate used to sit on the first path only, so the second
/// went to the provider unchanged and a text-only model answered with an API error that
/// lost the run.
///
/// Here it cannot be missed by either: this is the only call site of `chat_completion`,
/// so a new way of getting a picture in, and a new adapter, are both covered.
///
/// The session is left alone, and now genuinely is. What is stored is the record of what
/// happened; this is only what one provider is asked to read.
pub(super) fn messages_for_provider(messages: &[Message], vision: bool) -> Cow<'_, [Message]> {
    if vision || !messages.iter().any(carries_image) {
        return Cow::Borrowed(messages);
    }
    Cow::Owned(messages.iter().map(withhold_images).collect())
}

/// The content blocks of a message, if it has blocks rather than plain text.
pub(super) fn content_blocks(message: &Message) -> Option<&[Value]> {
    message
        .content
        .as_ref()
        .and_then(Value::as_array)
        .map(Vec::as_slice)
}

/// Whether a block is a picture, in either dialect's spelling.
///
/// `image_url` is what an OpenAI-compatible body calls one and `image` is what
/// Anthropic calls it. Both are checked here rather than per adapter, because the
/// session holds whichever the caller wrote and the gate runs before the adapter
/// sees it.
fn is_image_block(block: &Value) -> bool {
    matches!(
        block.get("type").and_then(Value::as_str),
        Some("image_url" | "image")
    )
}

fn carries_image(message: &Message) -> bool {
    content_blocks(message).is_some_and(|blocks| blocks.iter().any(is_image_block))
}

/// One message with each picture replaced by the text that explains its absence.
fn withhold_images(message: &Message) -> Message {
    let mut out = message.clone();
    if let Some(blocks) = content_blocks(message) {
        let rewritten: Vec<Value> = blocks
            .iter()
            .map(|block| {
                if is_image_block(block) {
                    serde_json::json!({ "type": "text", "text": IMAGE_WITHHELD })
                } else {
                    block.clone()
                }
            })
            .collect();
        out.content = Some(Value::Array(rewritten));
    }
    out
}

/// Run the inference loop: call LLM, handle tool calls or final response.
///
/// `inferences` counts the round trips this run made, and is written straight into
/// `facts` rather than returned: every ending that is not a plain completion leaves
/// this function through `Err` -- the three soft stops and every failure -- and those
/// are exactly the runs whose inference count is worth having, a run cut off by
/// `--max-iterations` being the one somebody most wants the size of. A field on the
/// returned value would only ever describe the runs that finished, while the caller
/// records a run for all of them.
///
/// `facts.usage` is written for the same reason, and used to be a field on the returned
/// value: a run that spent 200k tokens and then hit its time limit reported no tokens at
/// all, because the only path that carried them was the path that did not happen. It is
/// summed here rather than by the caller because this is where the per-inference numbers
/// arrive, and the two cache counts stay `None` until a provider reports one.
///
/// One `&mut RunFacts` rather than one parameter per field: they are all fields of it,
/// and splitting them out made the caller hold several mutable borrows of the same value
/// -- which the borrow checker refused, correctly, once a third field was added here.
#[allow(clippy::too_many_arguments)]
pub async fn inference_loop(
    llm_client: &dyn LlmPort,
    agent_name: &str,
    model: &str,
    session: &mut Session,
    tool_definitions: Option<&[Value]>,
    extra_body: &HashMap<String, Value>,
    tools: &dyn ToolPort,
    max_iterations: Option<u32>,
    max_runtime: Option<Duration>,
    stop_file: Option<&Path>,
    vision: bool,
    loop_retries: bool,
    context_limit: Option<u64>,
    compaction_hooks: &[String],
    // The path this run saves its session to, when it saves one -- the
    // `before_compaction` hooks are told it, so the embedder's script can find the
    // file it is archiving without being told twice.
    out_session_path: Option<&Path>,
    facts: &mut RunFacts,
) -> Result<InferenceResult> {
    let mut loop_tracker = LoopTracker::default();
    let mut consecutive_empty: u8 = 0;
    let mut introduction_nudges: u8 = 0;
    let started = Instant::now();

    let mut iteration: u32 = 0;
    loop {
        iteration += 1;

        // All three stops are checked here, at the top, and that placement is
        // load-bearing: the previous iteration appended its tool results before coming
        // back here, so the conversation is whole. Stopping between exchanges is what
        // leaves a session another run can resume from -- across 18 cut-off sessions,
        // every one ended on a tool result with no unanswered call.
        if let Some(path) = stop_file {
            if path.exists() {
                tracing::info!(
                    "Stop requested ({}) after {} iterations",
                    path.display(),
                    iteration - 1,
                );
                return Err(anyhow::Error::new(StopRequested(path.to_path_buf())));
            }
        }
        if let Some(limit) = max_iterations {
            if iteration > limit {
                return Err(anyhow::Error::new(MaxIterationsReached(limit)));
            }
        }
        if let Some(limit) = max_runtime {
            let spent = started.elapsed();
            if spent >= limit {
                tracing::warn!(
                    "Time limit reached after {}s over {} iterations",
                    spent.as_secs(),
                    iteration - 1,
                );
                return Err(anyhow::Error::new(RunTimeExceeded(limit)));
            }
        }

        // The context budget (#12), checked beside the three stops and for the same
        // reason: a session saved between exchanges is a resumable one. The limit
        // comes from the agent definition (`context_limit`); the measurement is the
        // PREVIOUS inference's own report of its prompt, which is the one number
        // nobody has to estimate.
        //
        // Two outcomes, both through `compact_session` below: a compaction replaces
        // the session in place and the loop continues, or the ending is the soft
        // stop a rescuable-but-uncompacted session deserves. Either way the
        // session saved this iteration is one a run can pick up.
        // Before the first inference of this run there is no provider count yet. A
        // session resumed past the trigger must still be compacted before it is
        // sent again (#299), so the estimate stands in for the count on that one turn.
        let measured = facts.last_prompt_tokens.or_else(|| {
            (iteration == 1).then(|| context_budget::estimated_prompt_tokens(&session.messages))
        });
        if let Some(exceeded) = context_budget::budget_exceeded(context_limit, measured) {
            let from_estimate = facts.last_prompt_tokens.is_none();
            match compact_session(
                session,
                out_session_path,
                &mut OutsideSession {
                    llm_client,
                    model,
                    extra_body,
                },
                agent_name,
                compaction_hooks,
                exceeded,
                iteration,
                facts,
            )
            .await
            {
                Ok(()) => {
                    // The session no longer holds what the model had read, so reading
                    // the same file again is recovery rather than a loop.
                    loop_tracker.reset_after_compaction();
                    // The count rides the run's record and the envelope; this log
                    // line is the person-facing note that the session changed
                    // shape underneath the work (the per-compaction detail is in
                    // the ATOMA_COMPACTION line the helper wrote).
                    tracing::info!(
                        "Context budget compacted the session (prompt was {} of {} tokens)",
                        exceeded.prompt_tokens,
                        exceeded.context_limit
                    );
                }
                // The trigger sits below the window, so a compaction that cannot run
                // there does not end the run: the prompt still fits, and the inference
                // goes ahead. An estimate that cannot be compacted is no measurement of
                // an overflow, so it never ends the run either. Past the window itself
                // the soft stop stands: the next prompt is the one the provider refuses.
                Err(_) if from_estimate || exceeded.prompt_tokens < exceeded.context_limit => {
                    tracing::info!(
                        "Context budget not compacted (prompt {} of {} tokens); continuing",
                        exceeded.prompt_tokens,
                        exceeded.context_limit
                    );
                }
                Err(stop) => return Err(stop.into()),
            }
        }

        match max_iterations {
            Some(limit) => tracing::info!(
                "Inference iteration {}/{} ({} messages in session)",
                iteration,
                limit,
                session.messages.len()
            ),
            None => tracing::info!(
                "Inference iteration {} ({} messages in session)",
                iteration,
                session.messages.len()
            ),
        }

        // The repetition circuit breaker, armed for this one completion. It watches the
        // text as it streams and refuses the delta that tips the vocabulary over the
        // threshold, which aborts the request -- see `domain::repetition` for why the
        // window is over tokens and why the measure is distinct words rather than the
        // frequency of one.
        //
        // Armed per completion rather than per run: a loop is something one response
        // does, and a detector carried across turns would accumulate the ordinary
        // repetition of a long conversation until it tripped on nothing.
        //
        // The retry loop is here rather than around the whole iteration because a loop
        // is a property of one sample. Re-asking is a fresh sample of the same turn,
        // and the aborted completion is discarded -- it is not appended to the session,
        // so the model does not see its own loop and is not led back into it.
        //
        // `outgoing` is rebuilt each attempt, because a retry appends the note about
        // the loop to the session and the request must carry it.
        //
        // The two ceilings are re-checked here, and that is what makes an unbounded
        // retry safe. They are otherwise only read at the top of an iteration, and a
        // model that loops on every attempt never reaches the top of one -- so without
        // this a `--loop-retries` run against such a model would spin forever, past the
        // clock and past a stop file, which is the opposite of what either is for.
        let mut attempt: u32 = 0;
        // Once per turn: a prompt still refused after its compaction ends the run.
        let mut compacted_for_refusal = false;
        let response = loop {
            if let Some(path) = stop_file {
                if path.exists() {
                    tracing::warn!(
                        "Stop requested ({}) while re-asking a looping turn",
                        path.display(),
                    );
                    return Err(anyhow::Error::new(StopRequested(path.to_path_buf())));
                }
            }
            if let Some(limit) = max_runtime {
                let spent = started.elapsed();
                if spent >= limit {
                    tracing::warn!(
                        "Time limit reached after {}s while re-asking a looping turn",
                        spent.as_secs(),
                    );
                    return Err(anyhow::Error::new(RunTimeExceeded(limit)));
                }
            }

            let outgoing = messages_for_provider(&session.messages, vision);
            let mut detector = RepetitionDetector::new();
            let mut on_delta = |delta: &str| -> Result<()> {
                match detector.observe(delta) {
                    Some(repetition) => Err(anyhow::Error::new(repetition)),
                    None => Ok(()),
                }
            };

            match llm_client
                .chat_completion_streaming(
                    model,
                    &outgoing,
                    tool_definitions,
                    extra_body,
                    &mut on_delta,
                )
                .await
            {
                Ok(response) => break response,
                Err(e) => {
                    // The answer stopped arriving. The request is over, but the turn is
                    // not: no tool ran (calls are executed from the assembled response,
                    // which never assembled), so the same turn can be asked for again
                    // without duplicating anything.
                    //
                    // Handled before the repetition case and separately from it, because
                    // the endings differ. A loop is refused and discarded -- the model is
                    // not shown its own loop. An interruption is kept and continued: the
                    // part that arrived was billed for, and the model does better
                    // finishing a sentence it can already see than starting over.
                    if let Some(interrupted) = e.downcast_ref::<StreamInterrupted>() {
                        attempt += 1;
                        if attempt > u32::from(MAX_STREAM_RETRIES) {
                            tracing::warn!(
                                "The answer stopped arriving {} times in a row; giving up on \
                                 this turn.",
                                MAX_STREAM_RETRIES,
                            );
                            return Err(e);
                        }
                        tracing::warn!(
                            "{} Re-asking this turn (attempt {}/{}), carrying the {} char(s) \
                             that did arrive.",
                            interrupted,
                            attempt,
                            MAX_STREAM_RETRIES,
                            interrupted.received.len(),
                        );
                        // The assistant's own words first, as an assistant message, so
                        // what follows reads as a continuation of that message rather
                        // than as a second, contradictory answer. Then the note, which is
                        // a user message because that is the role the model reads as
                        // instruction -- the same shape the loop re-ask uses.
                        if !interrupted.received.is_empty() {
                            session
                                .messages
                                .push(Message::assistant(Some(&interrupted.received), None));
                        }
                        session.messages.push(Message::user(
                            "Your previous attempt at this turn was cut off mid-answer \
                             because the connection dropped. Continue from where it stopped \
                             and finish the same request; do not repeat what you already \
                             wrote.",
                        ));
                        continue;
                    }

                    if e.downcast_ref::<PromptTooLong>().is_some() {
                        if compacted_for_refusal {
                            return Err(e);
                        }
                        tracing::warn!("{:#}", e);
                        let refused =
                            context_budget::refused_prompt(context_limit, &session.messages);
                        if compact_session(
                            session,
                            out_session_path,
                            &mut OutsideSession {
                                llm_client,
                                model,
                                extra_body,
                            },
                            agent_name,
                            compaction_hooks,
                            refused,
                            iteration,
                            facts,
                        )
                        .await
                        .is_err()
                        {
                            return Err(e);
                        }
                        compacted_for_refusal = true;
                        loop_tracker.reset_after_compaction();
                        continue;
                    }

                    let Some(repetition) = e.downcast_ref::<Repetition>() else {
                        return Err(e);
                    };
                    if !loop_retries {
                        // Retrying was never asked for. The loop is the ending, and the
                        // error carries the sentence that says so.
                        return Err(e);
                    }
                    attempt += 1;
                    tracing::warn!(
                        "Re-asking this turn (attempt {}) with a note about the loop.",
                        attempt,
                    );
                    // The note is a user message, because that is the role the model
                    // reads as instruction. It names what was seen rather than saying
                    // "try again", so the model has something to change.
                    session.messages.push(Message::user(&format!(
                        "Your previous attempt at this turn was cut off: {} \
                         Answer the same request again, without repeating yourself.",
                        repetition,
                    )));
                }
            }
        };

        // Counted here, where the round trip actually happened, rather than worked out
        // afterwards from the session. `record_run` used to read the previous run
        // record's `messages` value back off disk and count the assistant messages past
        // it, which assumed the session's `messages` array is only ever appended to
        // between runs. An embedder that compacts or prunes history makes that stored
        // number exceed the current length, the skip then yields nothing, and the run is
        // recorded as having made zero inferences -- no error, no warning, just a run
        // that reads afterwards as one that never called the model.
        //
        // Incremented on the response rather than on an assistant message, so a round
        // trip that came back empty and was re-requested is counted too: it was waited
        // on and it was billed, which is what this number claims to measure.
        facts.iterations += 1;

        if let Some(u) = response.usage {
            // Per inference, not only per run. The run total cannot answer how the
            // prompt grows turn by turn, and that is the whole cost of resending the
            // conversation: a result read early is paid again on every turn after it.
            // Answering it once meant parsing a workflow log for iteration timestamps
            // and guessing at a characters-per-token ratio, which was wrong by three
            // times and was believed for an hour.
            //
            // `request=` is the provider's own id for this one call, and it is here
            // because this line is already the per-inference record -- a second line
            // saying the same thing about the same call would have to be joined back
            // up by iteration number. It says `unknown` when the provider returned no
            // id, on the same rule as `cached=`: an empty value would read as an
            // identifier that no support conversation could find. What it buys is the
            // step from "this iteration was billed as fresh" to a question the
            // provider can answer about a specific request of theirs.
            tracing::info!(
                "ATOMA_INFERENCE_USAGE: iteration={} prompt={} completion={} cached={} written={} request={}",
                iteration,
                u.prompt_tokens,
                u.completion_tokens,
                u.cached_prompt_tokens
                    .map_or_else(|| "unknown".to_string(), |n| n.to_string()),
                u.written_prompt_tokens
                    .map_or_else(|| "unknown".to_string(), |n| n.to_string()),
                response.request_id.as_deref().unwrap_or("unknown"),
            );
            facts.usage.prompt_tokens += u.prompt_tokens;
            facts.usage.completion_tokens += u.completion_tokens;
            facts.usage.total_tokens += u.total_tokens;
            // The budget's measurement (#12): what the provider just said about THIS
            // request, held for the top-of-loop check. The provider's number, not an
            // estimate -- the same reason the totals above are summed here.
            facts.last_prompt_tokens = Some(u.prompt_tokens);
            // Summed only over the inferences that reported one, and left as `None`
            // when not one did. Starting the accumulator at zero would turn a run
            // against a provider that says nothing about its cache into a run whose
            // cache did nothing, and the two look identical afterwards.
            if let Some(cached) = u.cached_prompt_tokens {
                facts.usage.cached_prompt_tokens =
                    Some(facts.usage.cached_prompt_tokens.unwrap_or(0) + cached);
            }
            if let Some(written) = u.written_prompt_tokens {
                facts.usage.written_prompt_tokens =
                    Some(facts.usage.written_prompt_tokens.unwrap_or(0) + written);
            }
        }

        // Counted and billed above, decided here: an external CLI provider runs the
        // tools in its own loop, so a `session_ends` declaration never reaches
        // `execute_tool_calls` and the provider reports it on the completion instead.
        // The text below is what the model wrote afterwards, so it is not read at all —
        // this is the same ending a tool that asks for the session to end produces, and
        // the run's answer is not the model's afterthought about it.
        if response.session_ended {
            tracing::info!("A tool ended the run during this completion; ending inference loop");
            return Ok(InferenceResult::SessionEnded);
        }

        let choice = response
            .choices
            .into_iter()
            .next()
            .context("No choices returned from LLM")?;

        // A provider that stated no reason is taken as a normal finish, as before. What
        // changed is that a reason it DID state and no adapter recognised no longer
        // arrives here as an unknown string: each adapter maps its own dialect, so this
        // is either one of four values or absent.
        let finish_reason = choice.finish_reason.unwrap_or(FinishReason::Stop);

        // The adapter has already built the message this turn is: its text, its tool
        // calls, and the provider items a dialect requires back. Keeping that message
        // rather than rebuilding one from `content`/`tool_calls` is what hands the items
        // on -- `provider_items` and `reasoning_content` are read out of the SESSION by
        // the next request, so a message rebuilt here would arrive without them and a
        // thinking-mode provider would answer 400. It is also what keeps the text a model
        // wrote beside its tool calls, which a rebuild dropped.
        let message = choice.message;
        let tool_calls = message.tool_calls.clone();

        if let Some(calls) = tool_calls {
            if calls.is_empty() {
                reask_contentless(session, &mut consecutive_empty, "an empty tool_calls array")?;
                continue;
            }
            consecutive_empty = 0;
            if finish_reason != FinishReason::ToolCalls {
                tracing::debug!(
                    "LLM returned finish_reason '{}' with tool_calls — processing anyway",
                    finish_reason
                );
            }

            tracing::info!("LLM requested {} tool call(s)", calls.len());
            session
                .messages
                .push(message.with_finish_reason(finish_reason));
            let executed =
                execute_tool_calls(agent_name, &calls, session, tools, &mut loop_tracker, facts)
                    .await;
            let session_ends = match executed {
                Ok(ends) => ends,
                Err(e) => {
                    // The loop guard's verdict (#35), caught here rather than propagated
                    // (#45). A `--loop-retries` run is handed one note saying what it is
                    // repeating and what to do instead, and continues; anything else --
                    // no retries asked for, the one recovery already spent, or a rule that
                    // is never recovered -- stops the run exactly as it did before.
                    //
                    // The batch this turn asked for was already answered by
                    // `execute_tool_calls`, so the conversation is whole on both paths.
                    let verdict = match e.downcast::<LoopVerdict>() {
                        Ok(verdict) => verdict,
                        Err(e) => return Err(e),
                    };
                    if loop_retries && facts.loop_recoveries < MAX_LOOP_RECOVERIES {
                        if let Some(note) = verdict.recovery_note() {
                            // No counter reset: the tracker keeps climbing, so the same
                            // call again reaches the next threshold and this time the run
                            // stops. That is the one told attempt.
                            facts.loop_recoveries += 1;
                            tracing::warn!(
                                "Loop guard verdict ({:?}); handing this run one recovery note",
                                verdict.rule
                            );
                            session.messages.push(Message::user(&note));
                            continue;
                        }
                    }
                    // In `facts` as well as in the error. The `--output json` envelope
                    // and the session's run history are both built from the facts, and
                    // whoever offers this stopped run a second turn needs the rule, the
                    // repeated call and where the run was -- not a sentence to parse.
                    // Deliberately only here: a recovered run did not stop, so it records
                    // no verdict.
                    facts.loop_abort = Some(verdict.clone());
                    return Err(verdict.into());
                }
            };

            if session_ends {
                tracing::info!("Tool requested session suspension; ending inference loop");
                return Ok(InferenceResult::SessionEnded);
            }
        } else {
            let text = message
                .content
                .as_ref()
                .and_then(|c| c.as_str())
                .unwrap_or("")
                .to_owned();

            // A completion that carried no text and no tool calls is contentless
            // whatever the provider called it, and the two reasons a text answer can be
            // absent are the same problem seen twice. They used to be read apart: the
            // `stop` arm counted and retried, while the `length` arm pushed the empty
            // string and reported a COMPLETED run -- so a truncation that produced
            // nothing was recorded as an answer, and nothing downstream could tell it
            // from one. They share a counter and an ending now. A `length` that carried
            // text is a partial answer and still completes; one that carried nothing is
            // the non-answer an empty `stop` is.
            //
            // No counter reset here: every arm below returns or retries, so the
            // tool_calls branch above is the only one that loops back with the count
            // still live.
            if text.is_empty() && matches!(finish_reason, FinishReason::Stop | FinishReason::Length)
            {
                reask_contentless(
                    session,
                    &mut consecutive_empty,
                    &format!("an empty response (finish_reason: {})", finish_reason),
                )?;
                continue;
            }

            match finish_reason {
                // `end_turn` used to be an arm here and was dead: the Anthropic adapter
                // has always translated it before this point.
                FinishReason::Stop => {
                    // A message can also stop short of its work in a way the empty
                    // check above cannot see: the text is there, and it reads as the
                    // introduction to a tool call the turn ended before making. The
                    // model stopped where it meant to continue, this message becomes
                    // the run's final answer, and the run reports work it has not
                    // done. The sentence is kept in the session — dropping it would
                    // invite the model to write it a second time — and the note names
                    // both ways out: the call, or a report that states what happened.
                    // Past the bound the run ends as it did before this existed; the
                    // prompt teaches the same shape, and a provider stuck here would
                    // otherwise spend the iteration budget narrating.
                    if introduction_nudges < MAX_INTRODUCTION_NUDGES && reads_as_introduction(&text)
                    {
                        introduction_nudges += 1;
                        tracing::warn!(
                            "LLM stopped on an unfinished introduction — re-requesting ({}/{})",
                            introduction_nudges,
                            MAX_INTRODUCTION_NUDGES
                        );
                        session
                            .messages
                            .push(message.with_finish_reason(finish_reason));
                        session.messages.push(Message::user(
                            "Your last message announced a step but made no tool call, \
                             and a message with no tool call ends the run, so the step \
                             it announced never happened. Make that tool call now. If \
                             the work is actually complete, write the report instead: \
                             a finished report states what happened and does not end \
                             with a colon.",
                        ));
                        continue;
                    }
                    session
                        .messages
                        .push(message.with_finish_reason(finish_reason));
                    tracing::info!("LLM returned final response ({} chars)", text.len());
                    return Ok(InferenceResult::Completed {
                        text,
                        reason: CompletionReason::Stop,
                    });
                }
                FinishReason::Length => {
                    session
                        .messages
                        .push(message.with_finish_reason(finish_reason));
                    tracing::warn!(
                        "LLM response truncated (finish_reason: length, {} chars)",
                        text.len()
                    );
                    return Ok(InferenceResult::Completed {
                        text,
                        reason: CompletionReason::Length,
                    });
                }
                FinishReason::ContentFilter => {
                    bail!("LLM response was blocked by content filter")
                }
                FinishReason::ToolCalls => {
                    bail!("LLM returned finish_reason 'tool_calls' but no tool_calls in message")
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The deliberate stops, and only those. Something going wrong must not be
    /// mistaken for one: that would save a session, exit 2 and read as a pause, which
    /// is a failure reported as a hand-back.
    ///
    /// `Repetition` is one of the deliberate stops, and it belongs here rather than
    /// with the failures: the run stopped itself with its conversation whole, so the
    /// session is worth saving and a caller can resume it. A provider hanging up is
    /// the contrast -- it is not something a caller can act on.
    #[test]
    fn a_deliberate_stop_is_one_and_a_failure_is_not() {
        assert!(is_soft_stop(&anyhow::Error::new(MaxIterationsReached(50))));
        assert!(is_soft_stop(&anyhow::Error::new(RunTimeExceeded(
            Duration::from_secs(60)
        ))));
        assert!(is_soft_stop(&anyhow::Error::new(StopRequested(
            PathBuf::from("/tmp/stop")
        ))));
        assert!(is_soft_stop(&anyhow::Error::new(Repetition {
            distinct: 3,
            window: 500,
            word: "write".to_string(),
            count: 120,
        })));
        assert!(is_soft_stop(&anyhow::Error::new(ContextBudgetExceeded {
            prompt_tokens: 200_430,
            context_limit: 200_000,
        })));
        assert!(!is_soft_stop(&anyhow::anyhow!("the provider hung up")));
    }

    fn tool_call(id: &str, name: &str, arguments: &str) -> ToolCall {
        use crate::domain::session::ToolCallFunction;
        ToolCall {
            id: id.to_string(),
            type_: "function".to_string(),
            function: ToolCallFunction {
                name: name.to_string(),
                arguments: arguments.to_string(),
            },
        }
    }

    /// Unparseable arguments are refused without a server being asked: the message is
    /// the model's, and it must not change shape underneath it.
    #[test]
    fn arguments_that_are_not_json_are_refused_as_before() {
        let prepared = prepare_calls(&[tool_call("c1", "write", "{not json")]);

        let refusal = prepared[0].refusal.as_deref().expect("refused");
        assert!(
            refusal.starts_with("Invalid JSON arguments for tool 'write'"),
            "{refusal}"
        );
    }

    fn user_with_image(url: &str) -> Message {
        Message {
            role: "user".to_string(),
            content: Some(serde_json::json!([
                { "type": "text", "text": "look at this" },
                { "type": "image_url", "image_url": { "url": url } },
            ])),
            tool_calls: None,
            tool_call_id: None,
            name: None,
            atoma_metadata: None,
            provider_items: None,
            reasoning_content: None,
            finish_reason: None,
            thought: None,
        }
    }

    /// The hole this closes: a picture that a CALLER put in the session, which
    /// `tool_result_message` never sees. A text-only model answered one of these
    /// with an API error and the run was lost.
    #[test]
    fn a_pasted_image_does_not_reach_a_model_that_cannot_read_it() {
        let messages = vec![user_with_image("https://example.com/x.png")];
        let sent = messages_for_provider(&messages, false);

        let blocks = content_blocks(&sent[0]).expect("blocks");
        assert_eq!(blocks.len(), 2, "the text block stays");
        assert_eq!(blocks[0]["text"], "look at this");
        assert_eq!(blocks[1]["type"], "text");
        assert_eq!(blocks[1]["text"], IMAGE_WITHHELD);
    }

    #[test]
    fn the_session_itself_is_left_alone() {
        let messages = vec![user_with_image("https://example.com/x.png")];
        let _ = messages_for_provider(&messages, false);
        let blocks = content_blocks(&messages[0]).expect("blocks");
        assert_eq!(
            blocks[1]["type"], "image_url",
            "what happened is still recorded"
        );
    }

    /// The half this test used to leave out, and where the claim was false.
    ///
    /// A tool result went through a second gate that replaced the picture BEFORE the
    /// message entered the session, so the record on `atoma-data` said an image was
    /// withheld where an image had been. Resuming that session with `vision: true` could
    /// never get it back.
    #[test]
    fn a_tool_result_is_stored_as_it_arrived_whatever_the_agent_can_read() {
        let result = ToolCallResult {
            content: "Here is the screen:".to_string(),
            images: vec![
                serde_json::json!({"type": "image", "data": "AAAA", "mimeType": "image/png"}),
            ],
            ..Default::default()
        };

        let stored = tool_result_message("call_1", &result);
        let blocks = content_blocks(&stored).expect("the images are still blocks");
        assert_eq!(
            blocks[1]["type"], "image",
            "the session records the picture"
        );

        // And the agent that cannot read it still does not receive it.
        let stored_messages = [stored];
        let sent = messages_for_provider(&stored_messages, false);
        assert_eq!(
            content_blocks(&sent[0]).expect("blocks")[1]["text"],
            IMAGE_WITHHELD
        );
    }

    #[test]
    fn a_model_that_can_read_images_gets_them() {
        let messages = vec![user_with_image("https://example.com/x.png")];
        let sent = messages_for_provider(&messages, true);
        assert!(
            matches!(sent, Cow::Borrowed(_)),
            "nothing to rewrite, nothing copied"
        );
        assert_eq!(
            content_blocks(&sent[0]).expect("blocks")[1]["type"],
            "image_url"
        );
    }

    #[test]
    fn a_run_without_pictures_copies_nothing() {
        let messages = vec![Message::user("plain text")];
        let sent = messages_for_provider(&messages, false);
        assert!(matches!(sent, Cow::Borrowed(_)));
    }

    /// Anthropic spells it `image`, an OpenAI-compatible body spells it
    /// `image_url`, and the session holds whichever the caller wrote.
    #[test]
    fn both_dialects_of_picture_are_recognised() {
        let anthropic = Message {
            role: "user".to_string(),
            content: Some(serde_json::json!([
                { "type": "image", "source": { "type": "base64", "data": "..." } },
            ])),
            tool_calls: None,
            tool_call_id: None,
            name: None,
            atoma_metadata: None,
            provider_items: None,
            reasoning_content: None,
            finish_reason: None,
            thought: None,
        };
        let messages = [anthropic];
        let sent = messages_for_provider(&messages, false);
        assert_eq!(
            content_blocks(&sent[0]).expect("blocks")[0]["text"],
            IMAGE_WITHHELD
        );
    }

    /// A provider rejecting the summary request ("Prompt is too long") ends the run as
    /// the `context_limit` soft stop, with the session untouched.
    #[tokio::test]
    async fn a_rejected_summary_request_is_the_context_limit_soft_stop() {
        use crate::domain::ports::{LlmPort, LlmResponse};
        use async_trait::async_trait;

        struct Rejecting;
        #[async_trait]
        impl LlmPort for Rejecting {
            async fn chat_completion(
                &self,
                _model: &str,
                _messages: &[Message],
                _tools: Option<&[Value]>,
                _extra_body: &HashMap<String, Value>,
            ) -> Result<LlmResponse> {
                bail!("ACP prompt failed: Internal error: Prompt is too long")
            }
        }

        let mut session = Session {
            messages: vec![
                Message::system("sys"),
                Message::user("one"),
                Message::assistant(Some("two"), None),
                Message::user("three"),
                Message::assistant(Some("four"), None),
            ],
            ..Session::default()
        };
        let before = session.messages.len();
        let mut facts = RunFacts::default();
        let err = compact_session(
            &mut session,
            None,
            &mut OutsideSession {
                llm_client: &Rejecting,
                model: "m",
                extra_body: &HashMap::new(),
            },
            "agent",
            &[],
            context_budget::BudgetExceeded {
                prompt_tokens: 20,
                context_limit: 10,
            },
            1,
            &mut facts,
        )
        .await
        .unwrap_err();
        assert!(is_soft_stop(&anyhow::Error::new(err)));
        assert_eq!(session.messages.len(), before);
        assert_eq!(facts.compactions, 0);
    }
}
