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
    /// has to ask. An external CLI provider is the other case — the tools run inside the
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
    /// The loop guard's verdict (#35) on the tool calls this completion's own agent loop
    /// made, when the provider could see them.
    ///
    /// `None` for every provider whose tools run inside this process: their calls reach
    /// `execute_tool_calls`, which reaches the verdict itself. A CLI provider's calls do
    /// not, so it observes them in the CLI's progress report, feeds one `LoopTracker`
    /// (`infra::llm::loop_guard`) and reports here what that tracker said. The runner then
    /// takes the branch it takes for its own loop: one recovery note for a `--loop-retries`
    /// run, otherwise the abort.
    pub loop_verdict: Option<crate::domain::tool_loop::LoopVerdict>,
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
    /// here — the request is a different message list, and its answer is not the session's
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

    /// Hand this run's MCP servers to a provider that runs the tool calls itself.
    ///
    /// A provider reached over HTTP needs nothing here: the tool *definitions* are in
    /// each request, and which process serves them is not its business. So the default
    /// does nothing, which is the whole answer for every provider reached over HTTP.
    ///
    /// The CLI providers are the ones it is not. Each runs its CLI's own agent loop, so it
    /// offers the tools and executes the calls, and the only thing it can be told is where
    /// the servers are (`--mcp-config` for one, `mcp_config.json` for another, `config.toml`
    /// for the third).
    /// The runner owns the answer to "which servers does this run have" — it resolved them
    /// from the tools file and the agent's `mcp_servers` — so it hands them over here,
    /// once, before the first turn.
    ///
    /// Failure is the provider saying it cannot represent one of them. That belongs
    /// before the run starts rather than at its first completion, which is why this is
    /// a call of its own rather than something read out of a request.
    fn use_tool_servers(&self, servers: &[ToolDef]) -> Result<()> {
        let _ = servers;
        Ok(())
    }

    /// The name this provider gives the model for a tool atoma labels `name`, when this
    /// provider runs the tool calls itself.
    ///
    /// `None` is the default, and the answer for every provider reached over HTTP: the tool
    /// definitions are in each request and atoma executes the calls, so atoma's own label is
    /// the name the model sees. The CLI providers are the ones it is not. Each offers tools
    /// from its own MCP clients, and advertises them under a spelling only that CLI knows —
    /// `mcp__<server>__<tool>` for two of them, `mcp_<server>_<tool>` for an eagerly loaded
    /// tool of the third.
    ///
    /// The runner reads two things off the answer, and they are why this is on the port
    /// rather than inside each adapter: a built-in tool has to be *served* over MCP instead
    /// of answered in-process (see `infra::skill_server`), and the system prompt has to name
    /// the CLI's spelling, because a prompt teaching `load_skill` on a run where the CLI
    /// calls it `mcp__atoma_skills__load_skill` costs a turn to discover.
    fn carried_tool_name(&self, name: &str) -> Option<String> {
        let _ = name;
        None
    }

    /// Hand this run's session directory to a provider that keeps state beside it.
    ///
    /// A provider reached over HTTP keeps nothing here: its history is the `messages` it
    /// is given, and a run that lost them has nothing left to resume from. The default
    /// therefore does nothing.
    ///
    /// The CLI providers are the ones it is not. Each writes state of its own — a
    /// transcript in one case, the conversations `--conversation` resumes in another, the
    /// threads `resume` continues in the third — so the run says where it may write rather
    /// than leaving it to `$HOME`,
    /// where it would not travel with the session it belongs to. `dir` is the directory
    /// the run's session file lives in, and a run with no session file passes nothing: the
    /// provider then keeps nothing and starts fresh at its first completion.
    fn use_session_dir(&self, dir: &Path) -> Result<()> {
        let _ = dir;
        Ok(())
    }

    /// Take this session's provider record out before the first turn.
    ///
    /// The CLI providers are the ones this exists for, and the reason is the shape of what
    /// they keep. Their history is the CLI's own — a transcript, a conversation id, a
    /// thread id — a format atoma does not read and must not translate, so it travels in [`Session::provider_session`] — inside
    /// `session.json`, the one file a save and a restore carries. A run handed such a
    /// session calls this before its first completion: the provider validates the record,
    /// puts whatever it needs on disk for this process, and remembers what the record
    /// already covers so the first turn sends only the rest.
    ///
    /// The default does nothing, which is the whole answer for every provider reached over
    /// HTTP: its history is the `messages` it is given.
    ///
    /// Failure is a record naming a transcript that is gone or unreadable. That is raised
    /// here, before the run spends a turn, and it is an error rather than a fresh start: a
    /// session that says it continues elsewhere and cannot is somebody losing history, and
    /// a run that quietly began a new conversation would be the cover-up. A record written
    /// by another provider is not this provider's to read and is not a failure.
    fn resume_session(&self, session: &mut Session) -> Result<()> {
        let _ = session;
        Ok(())
    }

    /// Put back what this run's provider keeps for the session, before it is saved.
    ///
    /// The CLI providers write their record here, for the reason given on
    /// [`LlmPort::resume_session`]. The default leaves the session alone, which is the
    /// whole answer for every provider reached over HTTP.
    ///
    /// Called on every path that saves — a finished run and a failed one — and it cannot
    /// fail it: a session that could not be described is still worth keeping, and the
    /// messages are the part every provider reads. A record that covers more of the
    /// conversation than the session now holds is dropped here rather than written, so no
    /// run saves a record the next one would only discard.
    fn keep_session_state(&self, session: &mut Session) {
        let _ = session;
    }

    /// Forget what this provider's CLI has already repeated, because compaction replaced
    /// the conversation.
    ///
    /// The inference loop resets its own tracker at the same moment, for the reason given
    /// on `LoopTracker::reset_after_compaction`: the session dropped the tool results the
    /// model was working from, so reading the same file again is recovery rather than a
    /// loop. A provider whose CLI keeps its own history needs the same reset here, because
    /// its tracker is the one that saw those calls. The default does nothing, which is the
    /// whole answer for every provider whose calls reach `execute_tool_calls`.
    fn reset_loop_guard(&self) {}
}

/// Why a completion stopped.
///
/// The vocabulary used to exist only as the arms of a `match` in the runner, with each
/// adapter expected to produce one of those strings and nothing checking that it had.
/// Two consequences, both reachable:
///
/// - the Anthropic adapter passed unmapped stop reasons through as-is, so an agent with
///   `extra_body: stop_sequences: [...]` — which that adapter does not reserve — got a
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
/// disk names a reason exactly as a log line does. The naming is written twice — once in
/// the attribute and once in `as_str` — and the test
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
    /// of a tool result reads text — logs, hooks, the built-in skill tool — and
    /// only the message the model receives cares about pictures. MCP's shape is
    /// stored as-is so nothing here has to pick a provider's; each LLM adapter
    /// maps it to its own, which is where that knowledge already lives.
    pub images: Vec<Value>,
    pub session_ends: bool,
    /// The server that answered, when one did.
    ///
    /// Carried out of the registry because it is the one fact a call cannot be asked
    /// for afterwards. A tool name reaches the model bare — `read`, `bash` — with the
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
/// strings — an order a caller can get wrong silently.
pub struct PromptContext<'a> {
    pub agent: &'a ParsedAgentDef,
    /// Overrides the built-in template entirely when present.
    pub custom_template: Option<&'a str>,
    pub working_dir: &'a str,
    pub colleagues: &'a [(String, String)],
    pub skills: &'a [SkillMetadata],
    /// The name the prompt tells the model to call to load a skill.
    ///
    /// Not the constant, because it is not the same name on every run: a provider that runs
    /// the tool calls itself advertises it under its own spelling (see
    /// [`LlmPort::carried_tool_name`]), and a prompt naming a tool the provider does not
    /// have is a turn spent finding that out.
    pub load_skill_tool: &'a str,
}

// ── MCP factory port ──────────────────────────────────────────────────────────

/// Port for constructing an MCP registry from a list of tool definitions.
#[async_trait]
pub trait McpFactory: Send + Sync {
    async fn build(&self, tool_defs: &[ToolDef]) -> Result<Box<dyn ToolPort>>;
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
