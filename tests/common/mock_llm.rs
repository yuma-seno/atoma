use anyhow::Result;
use async_trait::async_trait;
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use atoma::domain::ports::{FinishReason, LlmChoice, LlmPort, LlmResponse, LlmUsage};
use atoma::domain::session::{Message, ProviderSession, Session, ToolCall, ToolCallFunction};
use atoma::domain::tool::ToolDef;

/// A mock LLM client that returns pre-queued responses in order.
pub struct MockLlmClient {
    queue: Mutex<VecDeque<LlmResponse>>,
    /// The directories a run handed over with `use_session_dir`, in order.
    session_dirs: Mutex<Vec<PathBuf>>,
    /// The server names a run handed over with `use_tool_servers`, in order.
    tool_servers: Mutex<Vec<String>>,
    /// The session records a run handed over with `resume_session`, in order.
    resume_calls: Mutex<Vec<Option<ProviderSession>>>,
    /// How many times a run asked for its record back with `keep_session_state`, and the
    /// session record kept at the last of them.
    keep_calls: Mutex<usize>,
    /// Whether this stands in for a provider that runs the tool calls itself, and so has to be
    /// served the built-in tools over MCP instead of being offered them.
    runs_tool_calls: bool,
    /// The prompt each completion was given: the first message, which is where a run puts the
    /// system prompt.
    prompts: Mutex<Vec<String>>,
}

impl MockLlmClient {
    pub fn new() -> Self {
        Self {
            queue: Mutex::new(VecDeque::new()),
            session_dirs: Mutex::new(Vec::new()),
            tool_servers: Mutex::new(Vec::new()),
            resume_calls: Mutex::new(Vec::new()),
            keep_calls: Mutex::new(0),
            runs_tool_calls: false,
            prompts: Mutex::new(Vec::new()),
        }
    }

    /// Stand in for a provider that runs the tool calls itself (`claude-code`, `codex`,
    /// `antigravity`): it is told where the run's servers are, and it is the one that calls
    /// their tools.
    pub fn runs_the_tool_calls_itself(mut self) -> Self {
        self.runs_tool_calls = true;
        self
    }

    /// The prompts this run was given, in the order it asked for them.
    pub fn prompts(&self) -> Vec<String> {
        self.prompts.lock().unwrap().clone()
    }

    /// Enqueue a simple text response with finish_reason "stop".
    pub fn enqueue_text(self, text: &str) -> Self {
        let msg = Message::assistant(Some(text), None);
        let response = LlmResponse {
            loop_verdict: None,
            session_ended: false,
            choices: vec![LlmChoice {
                message: msg,
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: Some(LlmUsage {
                prompt_tokens: 10,
                completion_tokens: 5,
                total_tokens: 15,
                cached_prompt_tokens: None,
                written_prompt_tokens: None,
            }),
            request_id: None,
        };
        self.queue.lock().unwrap().push_back(response);
        self
    }

    /// Enqueue a text response under a finish reason other than `stop`.
    ///
    /// For the arms a truncated or filtered completion reaches: one that carried text
    /// (a partial answer) and one that carried none.
    pub fn enqueue_text_with_reason(self, text: &str, reason: FinishReason) -> Self {
        let response = LlmResponse {
            loop_verdict: None,
            session_ended: false,
            choices: vec![LlmChoice {
                message: Message::assistant(Some(text), None),
                finish_reason: Some(reason),
            }],
            usage: None,
            request_id: None,
        };
        self.queue.lock().unwrap().push_back(response);
        self
    }

    /// The directories the run handed over with `use_session_dir`, in the order it did.
    pub fn session_dirs(&self) -> Vec<PathBuf> {
        self.session_dirs.lock().unwrap().clone()
    }

    /// The server names the run handed over with `use_tool_servers`, in the order it did.
    pub fn tool_servers(&self) -> Vec<String> {
        self.tool_servers.lock().unwrap().clone()
    }

    /// The session records a run handed over with `resume_session`, in the order it did.
    pub fn resume_calls(&self) -> Vec<Option<ProviderSession>> {
        self.resume_calls.lock().unwrap().clone()
    }

    /// How many times a run asked for its session record back with `keep_session_state`.
    pub fn keep_calls(&self) -> usize {
        *self.keep_calls.lock().unwrap()
    }

    /// Enqueue a response from a provider that ran the tools itself and reports that one
    /// of them ended the run (#164): the trailing text is what the model wrote after the
    /// work was done, and the flag is what says so.
    pub fn enqueue_ending(self, trailing_text: &str) -> Self {
        let response = LlmResponse {
            loop_verdict: None,
            session_ended: true,
            choices: vec![LlmChoice {
                message: Message::assistant(Some(trailing_text), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: None,
            request_id: None,
        };
        self.queue.lock().unwrap().push_back(response);
        self
    }

    /// Enqueue a tool_calls response.
    pub fn enqueue_tool_calls(self, tool_calls: Vec<ToolCall>) -> Self {
        let msg = Message {
            role: "assistant".to_string(),
            content: None,
            tool_calls: Some(tool_calls),
            tool_call_id: None,
            name: None,
            atoma_metadata: None,
            provider_items: None,
            reasoning_content: None,
            // The reason travels on `LlmChoice::finish_reason`, as every adapter sends
            // it; the response message itself is built without one, as they build it.
            finish_reason: None,
        };
        let response = LlmResponse {
            loop_verdict: None,
            session_ended: false,
            choices: vec![LlmChoice {
                message: msg,
                finish_reason: Some(FinishReason::ToolCalls),
            }],
            usage: None,
            request_id: None,
        };
        self.queue.lock().unwrap().push_back(response);
        self
    }
}

#[async_trait]
impl LlmPort for MockLlmClient {
    async fn chat_completion(
        &self,
        _model: &str,
        messages: &[Message],
        _tools: Option<&[Value]>,
        _extra_body: &HashMap<String, Value>,
    ) -> Result<LlmResponse> {
        // The system prompt, which is what a run teaches its provider with. Recorded rather
        // than ignored: the name a prompt gives a tool is the half of the arrangement a test
        // cannot see in the tools that reach the provider.
        let prompt = messages
            .first()
            .and_then(|message| message.content.as_ref())
            .map(content_text)
            .unwrap_or_default();
        self.prompts.lock().unwrap().push(prompt);

        let mut queue = self.queue.lock().unwrap();
        queue
            .pop_front()
            .ok_or_else(|| anyhow::anyhow!("MockLlmClient: no more responses queued"))
    }

    /// Recorded rather than ignored: where a run keeps its session is what a provider
    /// that keeps state of its own needs, and that it arrives is the whole of the
    /// wiring a run contributes.
    fn use_session_dir(&self, dir: &Path) -> Result<()> {
        self.session_dirs.lock().unwrap().push(dir.to_path_buf());
        Ok(())
    }

    /// Recorded rather than ignored, for the same reason as `use_session_dir`: a provider
    /// that keeps a record in the session (`claude-code`) is handed the session before the
    /// first turn, and that it arrives carrying what the previous run kept is the whole of
    /// the wiring a run contributes. Nothing is restored here -- this is not that provider.
    fn resume_session(&self, session: &mut Session) -> Result<()> {
        self.resume_calls
            .lock()
            .unwrap()
            .push(session.provider_session.clone());
        Ok(())
    }

    /// Puts a record of its own back, so a test can see that the save path asks for one and
    /// writes what it is given.
    fn keep_session_state(&self, session: &mut Session) {
        *self.keep_calls.lock().unwrap() += 1;
        session.provider_session = Some(ProviderSession {
            provider: "mock".to_string(),
            state: serde_json::json!({ "kept": true }),
        });
    }

    /// A name in the shape the CLIs here use, for the one tool atoma forms itself. Every CLI
    /// this stands in for namespaces an MCP tool under its server.
    fn carried_tool_name(&self, name: &str) -> Option<String> {
        self.runs_tool_calls.then(|| format!("mcp__{name}"))
    }

    /// Recorded rather than ignored: which servers a run has is what a provider that
    /// runs the tool calls itself writes out for its subprocess, and that they arrive
    /// before the registry starts anything is the whole of the wiring a run contributes.
    /// Recording the names, not the defs: which server is which is all the wiring can
    /// say wrong — an absent name here is the run that passed no tools over at all.
    fn use_tool_servers(&self, servers: &[ToolDef]) -> Result<()> {
        self.tool_servers
            .lock()
            .unwrap()
            .extend(servers.iter().map(|def| def.name.clone()));
        Ok(())
    }
}

/// A message's content as text: a plain string, or the `text` parts of a multi-part one.
fn content_text(content: &Value) -> String {
    match content {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        other => other.to_string(),
    }
}

/// Construct a minimal tool call for use in tests.
pub fn make_tool_call(id: &str, name: &str, args: &str) -> ToolCall {
    ToolCall {
        id: id.to_string(),
        type_: "function".to_string(),
        function: ToolCallFunction {
            name: name.to_string(),
            arguments: args.to_string(),
        },
    }
}
