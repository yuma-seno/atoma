use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

use crate::domain::agent::ParsedAgentDef;
use crate::domain::session::{Message, Session};
use crate::domain::skill::{SkillCatalog, SkillMetadata};
use crate::domain::tool::ToolDef;

// ── LLM port ──────────────────────────────────────────────────────────────────

/// Response from a single LLM completion request.
#[derive(Debug)]
pub struct LlmResponse {
    pub choices: Vec<LlmChoice>,
    /// Whether a tool ended the run during this completion.
    ///
    /// atoma's own providers always leave this false: the inference loop reads
    /// `_meta.session_ends` off every tool result it executes and ends there, so it never
    /// has to ask. An external CLI provider is the other case  Ethe tools run inside the
    /// CLI's own agent loop, no result comes back through `ToolPort`, and the CLI is the
    /// only party that saw the declaration. So it reports the ending on the completion
    /// it happened in.
    ///
    /// `true` means the text in `choices` was written after the run's work was already
    /// done, by a model that did not know the run was over. The runner discards it and
    /// ends as `SessionEnded` rather than returning it as the run's answer.
    pub session_ended: bool,
    pub usage: Option<LlmUsage>,
    /// The provider's own identifier for the request that produced this response.
    ///
    /// A provider that has one returns it in a response header, and every adapter here
    /// threw it away: `send_json_with_retry` read the body and dropped the headers. That
    /// left one half of a support conversation impossible to have. A run could record
    /// that an inference was billed as fresh, or that a 400 killed it, and could not say
    /// WHICH request on the provider's side that was -- so "why did the cache hit on one
    /// turn and miss on the next" stayed an inference from our own numbers rather than a
    /// question the provider could answer about a specific call.
    ///
    /// `None` when the provider returned no header any adapter here reads. That is a
    /// statement about the report rather than a value, and it is kept apart from an
    /// id the same way `LlmUsage::cached_prompt_tokens` is kept apart from zero: an
    /// empty string would read as an identifier, and would be carried into a support
    /// conversation that could never find it.
    ///
    /// Atoma records it and acts on nothing. What to do with a correlation key belongs
    /// to whoever reads the log.
    pub request_id: Option<String>,
}

/// A single choice returned by the LLM.
#[derive(Debug)]
pub struct LlmChoice {
    pub message: Message,
    pub finish_reason: Option<FinishReason>,
}

/// Token usage statistics.
#[derive(Debug, Default, Clone, Copy)]
pub struct LlmUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
    /// How much of `prompt_tokens` the provider served from its cache.
    ///
    /// `None` means the provider did not say, which is NOT zero and must never be
    /// recorded as it. GitHub Copilot bills per request and reports no tokens at all;
    /// a provider that reports its cache under a name this adapter does not read
    /// answers the same way. Zero would read as `the cache is doing nothing`, which
    /// is the one conclusion an absent measurement must not be allowed to support.
    ///
    /// It matters because a run here is 99% prompt -- the whole conversation is resent
    /// every turn -- and a cached prompt token costs between an eighth and a fiftieth
    /// of an uncached one. Without this the bill is not derivable from the counts, and
    /// `is this cheaper` cannot be answered about any change to what gets resent.
    pub cached_prompt_tokens: Option<u64>,
    /// How much of `prompt_tokens` the provider WROTE into its cache.
    ///
    /// Kept apart from `cached_prompt_tokens` because the two move the bill in
    /// opposite directions: Anthropic charges a cache read at a tenth of an input
    /// token and a cache write at 1.25 times one. Summed into a single `cache`
    /// figure there is no price to apply to the result, which is the whole reason
    /// these counts are kept.
    ///
    /// `None` on the same terms as `cached_prompt_tokens`: no chat-completions
    /// provider read here reports a write, and Anthropic is the one that does.
    pub written_prompt_tokens: Option<u64>,
}

/// Called with each piece of streamed text as it arrives.
///
/// Returning `Err` aborts the request: the adapter stops reading the response and
/// propagates the error, so no further tokens are read or billed. That is the whole
/// mechanism behind the repetition circuit breaker -- see `domain::repetition` -- and
/// it is why this is a callback rather than a returned stream. A stream the caller
/// polls can only be abandoned between polls; a callback can refuse the token that
/// caused the refusal, which is the one that matters.
pub type DeltaHandler<'a> = dyn FnMut(&str) -> Result<()> + Send + 'a;

/// The provider refused a request because the prompt does not fit its model.
///
/// An adapter returns this only when the refusal says so in its structure (a status, an
/// error code). The text is the provider's own report, kept for the log; nothing reads it
/// to decide anything.
#[derive(Debug)]
pub struct PromptTooLong(pub String);

impl std::fmt::Display for PromptTooLong {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the provider refused the prompt as too long: {}", self.0)
    }
}

impl std::error::Error for PromptTooLong {}

/// Port for LLM chat completion.
///
/// Each infra provider (`OpenAIClient`, `CopilotClient`, `AnthropicClient`)
/// implements this trait. The `application` layer depends only on this port.
#[async_trait]
pub trait LlmPort: Send + Sync {
    async fn chat_completion(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
    ) -> Result<LlmResponse>;

    /// The same call, streamed, with each delta handed to `on_delta` as it arrives.
    ///
    /// The default does not stream: it makes the call above and hands its whole text
    /// over as one delta. An adapter that speaks SSE overrides this, and one that does
    /// not is still correct -- it simply cannot be interrupted mid-completion, which
    /// is a property of the provider rather than a gap here.
    ///
    /// The returned value is the same shape the non-streaming call returns, so a
    /// caller cannot tell which path it took except by the interruption it can now
    /// make. That is deliberate: the inference loop has one way of reading a reply,
    /// and adding a second would mean every field it reads has two spellings.
    async fn chat_completion_streaming(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        let response = self
            .chat_completion(model, messages, tools, extra_body)
            .await?;
        if let Some(text) = response
            .choices
            .first()
            .and_then(|choice| choice.message.content.as_ref())
            .and_then(Value::as_str)
        {
            on_delta(text)?;
        }
        Ok(response)
    }

    /// The same call, for a request that is not a turn of this session.
    ///
    /// Compaction's summary is the one caller: a fresh inference over the part of the
    /// conversation being replaced, whose answer becomes a message in place of that part
    /// rather than an answer to it. A provider that keeps session state must leave it alone
    /// here  Ethe request is a different message list, and its answer is not the session's
    /// next turn. `claude-code` runs the CLI with no `--resume`, `antigravity` with no
    /// `--conversation` and `codex` with no `resume`, and none of them touches its record: recording the summary's own
    /// transcript would make a summary of part of the
    /// conversation into the conversation, and resuming for it would hand the CLI a prompt
    /// older than the one being summarized.
    ///
    /// The default is [`LlmPort::chat_completion_streaming`], which is the whole answer for
    /// every provider whose history is the messages it is given.
    async fn chat_completion_outside_session(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        self.chat_completion_streaming(model, messages, tools, extra_body, on_delta)
            .await
    }

    /// Returns an `AcpAgentPort` if this provider executes as a stateful ACP session.
    ///
    /// Stateless HTTP API providers and mock LLMs return `None`.
    fn as_acp_agent(&self) -> Option<&dyn AcpAgentPort> {
        None
    }
}

/// Why a completion stopped.
///
/// The vocabulary used to exist only as the arms of a `match` in the runner, with each
/// adapter expected to produce one of those strings and nothing checking that it had.
/// Two consequences, both reachable:
///
/// - the Anthropic adapter passed unmapped stop reasons through as-is, so an agent with
///   `extra_body: stop_sequences: [...]`  Ewhich that adapter does not reserve  Egot a
///   perfectly good completion turned into "LLM returned unexpected finish_reason:
///   stop_sequence", and the text was discarded;
/// - the Responses adapter collapsed every `incomplete` reason except
///   `max_output_tokens` to `stop`, so filtered output arrived as an empty `stop` and was
///   reported as "LLM returned empty response … 3 times in a row" after two paid retries,
///   naming the wrong cause.
///
/// As an enum, an adapter cannot invent a fifth value and the runner's match is checked
/// by the compiler. What each dialect calls these stays in that dialect's adapter, which
/// is the only place that knows.
///
/// Serialized under the same spelling [`FinishReason::as_str`] prints, so a session on
/// disk names a reason exactly as a log line does. The naming is written twice  Eonce in
/// the attribute and once in `as_str`  Eand the test
/// `a_session_spelling_and_a_log_spelling_agree` holds the two together: serde derives
/// from the variant names, `as_str` is what a person reads, and a rename that moved one
/// without the other would otherwise be invisible on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishReason {
    /// The model finished of its own accord.
    Stop,
    /// The output hit a token ceiling.
    Length,
    /// The provider refused to return what the model produced.
    ContentFilter,
    /// The model asked for tools.
    ToolCalls,
}

impl FinishReason {
    /// Read the OpenAI chat-completions spelling, which is the canonical one.
    ///
    /// `None` for anything else, so a provider inventing a value is visible rather than
    /// silently becoming `Stop`.
    pub fn from_openai(raw: &str) -> Option<Self> {
        match raw {
            "stop" => Some(Self::Stop),
            "length" => Some(Self::Length),
            "content_filter" => Some(Self::ContentFilter),
            "tool_calls" => Some(Self::ToolCalls),
            _ => None,
        }
    }

    /// The name to put in a message a person reads.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stop => "stop",
            Self::Length => "length",
            Self::ContentFilter => "content_filter",
            Self::ToolCalls => "tool_calls",
        }
    }
}

impl std::fmt::Display for FinishReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

// ── Tool port ─────────────────────────────────────────────────────────────────

/// Result from a single MCP tool call.
#[derive(Debug, Default)]
pub struct ToolCallResult {
    pub content: String,
    /// Image blocks the tool returned, in MCP's own wire shape
    /// (`{"type":"image","data":"<base64>","mimeType":"image/png"}`).
    ///
    /// Kept beside `content` rather than folded into it because every consumer
    /// of a tool result reads text  Elogs, hooks, the built-in skill tool  Eand
    /// only the message the model receives cares about pictures. MCP's shape is
    /// stored as-is so nothing here has to pick a provider's; each LLM adapter
    /// maps it to its own, which is where that knowledge already lives.
    pub images: Vec<Value>,
    pub session_ends: bool,
    /// Where the tool's own answer ends in `content`, when this client appended
    /// something after it (a server's health note, an `after_tool` notice). `None`
    /// means all of `content` is the answer. Read through [`Self::answer`].
    pub answer_len: Option<usize>,
    /// The server that answered, when one did.
    ///
    /// Carried out of the registry because it is the one fact a call cannot be asked
    /// for afterwards. A tool name reaches the model bare  E`read`, `bash`  Ewith the
    /// server stripped off, deliberately: that is what `unprefixed` buys. So a reader
    /// holding only the session sees a call and cannot say which server made it, and
    /// two servers may legitimately offer one name to two different agents. This is the
    /// registry's own answer, taken from the route it dispatched through, so it is
    /// exact rather than derived.
    ///
    /// `None` for the built-in tools, which no server answers. A caller counting what
    /// the servers were asked for must not read that as a server called `""`.
    pub server: Option<String>,
}

impl ToolCallResult {
    /// What the tool said, without what this client added after it.
    ///
    /// The loop guard compares this, not `content`: a note that comes and goes is not a
    /// change in the answer, and it would otherwise reset the count of a repeated call.
    pub fn answer(&self) -> &str {
        self.answer_len
            .and_then(|n| self.content.get(..n))
            .unwrap_or(&self.content)
    }
}

/// Unified port for tools visible to the LLM.
///
/// Implementations may be external MCP servers or Atoma built-in tools.
///
/// `&self`, not `&mut self`, because the calls one turn asked for run beside each
/// other: the runner holds one port and polls every call's future at once, which it
/// cannot do through an exclusive borrow. A stateful implementation synchronizes
/// internally, and one that reaches a single stream -- an MCP connection, whose
/// request and response are one conversation -- serializes its own calls behind that
/// synchronization. Calls to different servers therefore overlap, and calls to one
/// server queue, which is the truth about the connection rather than a shortcut here.
#[async_trait]
pub trait ToolPort: Send + Sync {
    fn tool_definitions(&self) -> Vec<Value>;

    /// The server that would answer `name`, without calling it.
    ///
    /// `None` for a built-in tool and for a name no server offers. Wanted because a call
    /// that FAILED has no `ToolCallResult` to read the server from, and a refusal is a
    /// server doing its job rather than a call that did not happen -- so a reader counting
    /// what each server was asked for has to be able to attribute one. `McpRegistry`
    /// answers it from the route table it dispatches through, so this is the same fact
    /// `call_tool_with_hooks` puts on a successful result.
    fn server_for(&self, name: &str) -> Option<String>;

    async fn call_tool(
        &self,
        agent_name: &str,
        name: &str,
        arguments: &Value,
    ) -> Result<ToolCallResult>;
}

// ── Persistence ports ─────────────────────────────────────────────────────────

/// Port for loading and saving agent sessions.
pub trait SessionPort: Send + Sync {
    fn load(&self, path: &Path) -> Result<Session>;
    fn save(&self, session: &Session, path: &Path) -> Result<()>;
}

/// Port for parsing agent definition files.
pub trait AgentDefPort: Send + Sync {
    fn parse(&self, path: &Path) -> Result<ParsedAgentDef>;
}

/// Port for loading tool definition files.
pub trait ToolDefPort: Send + Sync {
    fn load(&self, path: &Path) -> Result<HashMap<String, ToolDef>>;
}

/// Port for loading and validating a skill catalog.
pub trait SkillPort: Send + Sync {
    fn load(&self, root: &Path) -> Result<SkillCatalog>;
}

// ── Template port ─────────────────────────────────────────────────────────────

/// Port for rendering the system prompt.
///
/// Every other dependency the runner has arrives through `RunDeps`; this one was reached
/// for directly as `crate::infra::template`, the only `infra` import in `application`
/// outside tests. That is not a crash waiting to happen, it is a hole in the arrangement
/// the rest of the file keeps: with a port, a test can render its own prompt, and nothing
/// in `application` knows how the built-in template is stored.
pub trait TemplatePort: Send + Sync {
    fn build_system_prompt(&self, context: &PromptContext<'_>) -> String;
}

/// Everything the prompt is built from.
///
/// A struct because it was six positional parameters, four of them strings or slices of
/// strings  Ean order a caller can get wrong silently.
pub struct PromptContext<'a> {
    pub agent: &'a ParsedAgentDef,
    /// Overrides the built-in template entirely when present.
    pub custom_template: Option<&'a str>,
    pub working_dir: &'a str,
    pub colleagues: &'a [(String, String)],
    pub skills: &'a [SkillMetadata],
}

// ── MCP factory port ──────────────────────────────────────────────────────────

/// Port for constructing an MCP registry from a list of tool definitions.
#[async_trait]
pub trait McpFactory: Send + Sync {
    async fn build(&self, tool_defs: &[ToolDef]) -> Result<Box<dyn ToolPort>>;
}

// ── ACP session ports ─────────────────────────────────────────────────────────

/// A tool advertised on an ACP session's local tool bridge.
#[derive(Debug, Clone)]
pub struct AcpExposedTool {
    /// Name advertised to the ACP agent (`"read_file"` on an external server endpoint,
    /// `"load_skill"` on the built-in skills endpoint).
    pub advertised_name: String,
    /// Canonical tool key understood by `ToolPort` (`"<server>__<tool>"`, bare name if
    /// `unprefixed: true`, or `"load_skill"`).
    pub canonical_name: String,
    pub description: String,
    pub input_schema: Value,
}

/// Group of tools belonging to either Atoma's built-in skills (`server_name: None`)
/// or one named MCP server from `tools.yaml` (`server_name: Some(name)`).
#[derive(Debug, Clone)]
pub struct AcpExposedServer {
    pub server_name: Option<String>,
    pub tools: Vec<AcpExposedTool>,
}

/// Output of a single bridged tool execution returned back to the ACP CLI.
#[derive(Debug, Clone)]
pub struct BridgedToolResult {
    pub content: String,
    pub images: Vec<Value>,
    pub is_error: bool,
}

/// Domain/application-owned tool execution host passed into `AcpAgentPort::start_session`.
///
/// Transport-agnostic: `infra::acp` exposes these groups over a loopback HTTP MCP bridge,
/// while `application::runner` owns access policy, loop detection, `session_ends`, `vision`
/// withholding, and atomic `session.messages` bookkeeping.
#[async_trait]
pub trait AcpToolHost: Send + Sync {
    fn servers(&self) -> Vec<AcpExposedServer>;
    async fn call_tool(&self, canonical_name: &str, arguments: &Value) -> BridgedToolResult;
    /// Invoked strictly after the HTTP tool response has been flushed to the CLI peer.
    fn on_response_flushed(&self, in_flight_remaining: usize);
}

/// Parameters for opening or resuming an ACP agent session.
#[derive(Debug, Clone)]
pub struct AcpSessionSpec {
    pub model: String,
    pub system_prompt: String,
    pub resume_state: Option<crate::domain::session::ProviderSession>,
}

/// Content block supplied to an ACP `session/prompt` turn without leaking ACP SDK types
/// into `domain` or `application`.
#[derive(Debug, Clone)]
pub enum AcpPromptBlock {
    Text(String),
    Image { data: String, mime_type: String },
}

/// Joins the body text before a model round that starts after a tool call with the text of that
/// round. A body that ends mid-line gets a blank line, so the round's first line starts a line.
/// An empty body, or one that already ends in a newline, is left as it is.
pub fn separate_model_round(body: &mut String) {
    if !body.is_empty() && !body.ends_with('\n') {
        body.push_str("\n\n");
    }
}

/// Streaming callbacks received by the application runner during one ACP `session/prompt`.
pub trait AcpTurnObserver: Send {
    fn on_text_delta(&mut self, delta: &str) -> std::ops::ControlFlow<()>;
    fn on_context_usage(&mut self, used_prompt_tokens: u64);
    fn on_model_round_started(&mut self);
    /// A piece of the thinking the executor streamed apart from its answer. Only some
    /// executors send any; the default ignores it.
    fn on_thought_delta(&mut self, _delta: &str) {}
}

/// Result of one ACP `session/prompt` turn.
#[derive(Debug, Clone)]
pub enum AcpTurnOutcome {
    Completed {
        text: String,
        finish_reason: FinishReason,
        usage: Option<LlmUsage>,
    },
    Interrupted {
        text: String,
        usage: Option<LlmUsage>,
    },
}

/// Handle to a live ACP agent session subprocess and its attached tool bridge.
#[async_trait]
pub trait AcpSessionHandle: Send + Sync {
    /// Whether this handle successfully resumed an existing native CLI session.
    ///
    /// When `false` despite `spec.resume_state` being provided (for example if the
    /// remote session expired), the caller re-seeds full message history.
    fn did_resume(&self) -> bool;

    async fn run_prompt(
        &mut self,
        prompt: Vec<AcpPromptBlock>,
        observer: &mut dyn AcpTurnObserver,
        cancel_rx: tokio::sync::watch::Receiver<bool>,
    ) -> Result<AcpTurnOutcome>;

    async fn shutdown(
        self: Box<Self>,
        covered_non_system_messages: usize,
    ) -> Option<crate::domain::session::ProviderSession>;
}

/// Port for CLI providers executed through the Agent Client Protocol (`agy`, `codex`,
/// `claude-code`).
#[async_trait]
pub trait AcpAgentPort: Send + Sync {
    fn provider_name(&self) -> &'static str;

    async fn start_session(
        &self,
        spec: AcpSessionSpec,
        host: std::sync::Arc<dyn AcpToolHost>,
    ) -> Result<Box<dyn AcpSessionHandle>>;

    async fn summarize_compaction(&self, model: &str, messages: &[Message]) -> Result<LlmResponse>;
}

#[cfg(test)]
mod tests {
    use super::FinishReason;

    /// The word a session stores and the word a log prints are one vocabulary.
    ///
    /// They are written down twice -- serde's `rename_all` derives from the variant
    /// names, `as_str` is what a person reads -- and nothing but this test stops a
    /// rename from moving one and leaving the other. A session that spelled a reason
    /// differently from the log would be exactly the un-checked vocabulary the enum was
    /// introduced to end.
    #[test]
    fn a_session_spelling_and_a_log_spelling_agree() {
        for reason in [
            FinishReason::Stop,
            FinishReason::Length,
            FinishReason::ContentFilter,
            FinishReason::ToolCalls,
        ] {
            let on_disk = serde_json::to_value(reason).unwrap();
            assert_eq!(
                on_disk,
                serde_json::json!(reason.as_str()),
                "{reason:?} is stored as {on_disk} but printed as {}",
                reason.as_str()
            );
        }
    }

    /// A spelling this program never writes is not one it reads back either.
    ///
    /// The field is written by `as_str` and nothing else, so a value outside the four is
    /// a session this program did not write. Reading it back is then an error rather than
    /// a silent `Stop`, the same choice `from_openai` makes at the provider boundary.
    #[test]
    fn an_unknown_spelling_does_not_load_as_stop() {
        let loaded: Result<FinishReason, _> = serde_json::from_value(serde_json::json!("banana"));
        assert!(loaded.is_err(), "an unknown reason loaded as {loaded:?}");
    }
}
