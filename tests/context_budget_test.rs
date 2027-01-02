//! The context budget, end to end (#12).
//!
//! The domain fold is tested in `domain::context_budget`; what an integration test
//! adds is the WIRING: a run whose first inference reports a prompt past the
//! definition's `context_limit` compacts between turns and finishes, the summary
//! inference actually happened, the replacement session was saved to the same path,
//! and the hooks saw the session BEFORE it was replaced.

mod common;

use anyhow::Result;
use async_trait::async_trait;
use atoma::application::runner::{is_soft_stop, run, RunDeps, RunFacts, RunOutcome, RunSettings};
use atoma::domain::agent::{AgentDef, ParsedAgentDef};
use atoma::domain::ports::{
    AcpAgentPort, AcpPromptBlock, AcpSessionHandle, AcpSessionSpec, AcpToolHost, AcpTurnObserver,
    AcpTurnOutcome, AgentDefPort, DeltaHandler, FinishReason, LlmChoice, LlmPort, LlmResponse,
    LlmUsage, McpFactory, PromptTooLong, SessionPort, ToolDefPort, ToolPort,
};
use atoma::domain::session::{Message, ProviderSession};
use atoma::domain::tool::ToolDef;
use common::mock_mcp::MockMcpRegistry;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
// `tempdir` is used unqualified in the test bodies via `tempdir::TempDir`-free
// spelling: the calls are `::tempfile::tempdir()` inline.
#[allow(unused_imports)]
use tempfile::tempdir;

// ── Stubs ─────────────────────────────────────────────────────────────────────

struct StubAgentDefPort {
    agent_def: AgentDef,
}

impl AgentDefPort for StubAgentDefPort {
    fn parse(&self, _path: &Path) -> Result<ParsedAgentDef> {
        Ok(ParsedAgentDef {
            frontmatter: self.agent_def.clone(),
            body: None,
        })
    }
}

struct StubToolDefPort;
impl ToolDefPort for StubToolDefPort {
    fn load(&self, _path: &Path) -> Result<HashMap<String, ToolDef>> {
        Ok(HashMap::new())
    }
}

/// A tools file that declares the one server `stub`.
struct ServerToolDefPort;
impl ToolDefPort for ServerToolDefPort {
    fn load(&self, _path: &Path) -> Result<HashMap<String, ToolDef>> {
        let def = ToolDef {
            name: "stub".to_string(),
            command: String::new(),
            args: vec![],
            env: HashMap::new(),
            url: None,
            headers: HashMap::new(),
            hooks: Default::default(),
            unprefixed: false,
            max_output_chars: None,
            request_timeout_secs: None,
            guess_severity_from_output: false,
        };
        Ok(HashMap::from([("stub".to_string(), def)]))
    }
}

struct StubMcpFactory;
#[async_trait::async_trait]
impl McpFactory for StubMcpFactory {
    async fn build(&self, _defs: &[ToolDef]) -> Result<Box<dyn ToolPort>> {
        Ok(Box::new(MockMcpRegistry::new()))
    }
}

/// An LLM that reports a configured prompt size with each response, so the budget
/// check has a measurement to read. Every response carries the same fixed text,
/// which serves as both the run's answer and the compaction's summary -- the test
/// is about the wiring, and the domain fold asserts on the summary's placement.
struct BudgetedLlm {
    prompt_tokens: u64,
    calls: Mutex<u32>,
}

impl BudgetedLlm {
    fn reporting(prompt_tokens: u64) -> Self {
        Self {
            prompt_tokens,
            calls: Mutex::new(0),
        }
    }
}

#[async_trait]
impl LlmPort for BudgetedLlm {
    async fn chat_completion(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
    ) -> Result<LlmResponse> {
        unreachable!("the streaming path is the only one the runner takes")
    }

    async fn chat_completion_streaming(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
        _on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        // The first reply asks for a tool, so the run takes a second turn: the budget
        // is read between turns, and a run that stops on its first reply never reaches
        // the check. Every later reply, the compaction's summary included, stops.
        let first = {
            let mut calls = self.calls.lock().unwrap();
            *calls += 1;
            *calls == 1
        };
        let (message, finish_reason) = if first {
            (
                Message::assistant(
                    None,
                    Some(vec![common::mock_llm::make_tool_call("c1", "probe", "{}")]),
                ),
                FinishReason::ToolCalls,
            )
        } else {
            (
                Message::assistant(Some("work continues"), None),
                FinishReason::Stop,
            )
        };
        Ok(LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message,
                finish_reason: Some(finish_reason),
            }],
            usage: Some(LlmUsage {
                prompt_tokens: self.prompt_tokens,
                completion_tokens: 1,
                total_tokens: self.prompt_tokens + 1,
                cached_prompt_tokens: None,
                written_prompt_tokens: None,
            }),
            request_id: None,
        })
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// A session port whose load hands back a session with enough turns behind it
/// that a compaction has something to drop. A fresh session's handful of
/// messages is entirely recent turns, and `compact` honestly answers `None`
/// to it -- which is the soft stop, not the hook round this file's newest
/// test needs to observe.
///
/// The saves are kept rather than dropped: the replacement is what the NEXT run
/// loads, so its shape -- system prompt at the head, summary after it -- is part
/// of what a compaction promises (#436).
#[derive(Clone, Default)]
struct SeededSessionPort {
    saved: Arc<Mutex<Vec<Vec<Message>>>>,
    /// The provider session the loaded session carries, as a resumed run's does.
    resume_from: Option<ProviderSession>,
    /// The provider session of each save.
    saved_provider: Arc<Mutex<Vec<Option<ProviderSession>>>>,
}

impl SessionPort for SeededSessionPort {
    fn load(&self, _path: &Path) -> Result<atoma::domain::session::Session> {
        let mut messages = vec![Message::user("the task this session works on")];
        for i in 0..30 {
            messages.push(Message::user(&format!("turn {i}: please look at file {i}")));
            messages.push(Message::assistant(
                None,
                Some(vec![common::mock_llm::make_tool_call(
                    &format!("seed-{i}"),
                    "read",
                    &format!("{{\"path\":\"f{i}\"}}"),
                )]),
            ));
            // 2,000 chars a turn: the whole seed is ~62k chars, more than the
            // 40k-token limit's recent-turns window (a third of 160k), so the
            // compaction has history to drop.
            messages.push(Message::tool(&format!("seed-{i}"), &"x".repeat(2_000)));
        }
        Ok(atoma::domain::session::Session {
            messages,
            provider_session: self.resume_from.clone(),
            ..Default::default()
        })
    }
    fn save(&self, session: &atoma::domain::session::Session, _path: &Path) -> Result<()> {
        self.saved.lock().unwrap().push(session.messages.clone());
        self.saved_provider
            .lock()
            .unwrap()
            .push(session.provider_session.clone());
        Ok(())
    }
}

fn agent_with_limit(limit: Option<u64>) -> AgentDef {
    AgentDef {
        name: "BudgetAgent".to_string(),
        description: "Test agent".to_string(),
        model: "test-model".to_string(),
        provider: None,
        vision: false,
        context_limit: limit,
        knows_about: vec![],
        mcp_servers: vec![],
        extra_body: HashMap::new(),
        extra_headers: HashMap::new(),
    }
}

fn settings(dir: &::tempfile::TempDir, in_session: Option<PathBuf>) -> RunSettings {
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    RunSettings {
        agent_def_path: agent_path,
        in_session: in_session.clone(),
        prompt_file: None,
        out_session: Some(in_session.unwrap_or_else(|| dir.path().join("session.json"))),
        template_path: None,
        tools_file: None,
        skills_dir: None,
        max_iterations: Some(10),
        max_runtime: None,
        stop_file: None,
        loop_retries: false,
    }
}

async fn run_with(
    llm: &BudgetedLlm,
    agent: AgentDef,
    dir: &::tempfile::TempDir,
    facts: &mut RunFacts,
) -> Result<RunOutcome> {
    // Seeded, because a fresh session is all recent turns and has nothing to compact.
    let session_port = SeededSessionPort::default();
    run(
        settings(dir, Some(dir.path().join("seeded.json"))),
        RunDeps {
            llm,
            agent_def: &StubAgentDefPort { agent_def: agent },
            session: &session_port,
            tool_def: &StubToolDefPort,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &StubMcpFactory,
        },
        facts,
    )
    .await
}

/// A run whose inference reports a prompt past the limit: the loop compacts
/// between turns and FINISHES, instead of dying on the provider's 400.
#[tokio::test]
async fn a_run_over_its_context_limit_compacts_and_finishes() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = BudgetedLlm::reporting(50_000);
    let mut facts = RunFacts::default();
    let outcome = run_with(&llm, agent_with_limit(Some(40_000)), &dir, &mut facts)
        .await
        .expect("the run should survive its over-budget prompt");
    assert!(
        matches!(outcome, RunOutcome::Completed { .. }),
        "expected a completed run, got {:?}",
        outcome
    );
    assert_eq!(facts.compactions, 1, "the over-budget prompt was compacted");
}

/// A run with no `context_limit` never compacts, whatever the usage says -- the
/// field is opt-in and every agent written before it existed runs unchanged.
#[tokio::test]
async fn a_run_without_a_context_limit_never_compacts() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = BudgetedLlm::reporting(50_000);
    let mut facts = RunFacts::default();
    let outcome = run_with(&llm, agent_with_limit(None), &dir, &mut facts)
        .await
        .expect("a run without a limit cannot trip one");
    assert!(matches!(outcome, RunOutcome::Completed { .. }));
    assert_eq!(facts.compactions, 0);
    assert_eq!(
        *llm.calls.lock().unwrap(),
        2,
        "the tool turn and the final reply, with no summary request between them"
    );
}

/// The hooks the tools file declares REACH the compaction, and see the session
/// before it is replaced.
///
/// This is the test the wiring below needed and did not have: the hooks are
/// gathered while the MCP registry is built, inside an `else` block, and the
/// first cut of that wiring let the block close over the vec -- a second,
/// empty `let` shadowed it below -- so a real delivery's hook never ran and
/// the archive silently never happened. Every other test here passes an agent
/// with no `mcp_servers`, which takes the `None` arm and never exercises the
/// collection at all; this one declares a server, a tools file, and a hook,
/// and asserts on what the hook received. The first real compaction found the bug in
/// production before any test here did.
#[cfg(unix)]
#[tokio::test]
async fn a_tools_file_hook_runs_before_the_session_is_replaced() {
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    // The hook: record the payload it was handed, answer "archived".
    let dir = ::tempfile::tempdir().unwrap();
    let marker = dir.path().join("hook-saw.json");
    let hook = dir.path().join("hook.sh");
    std::fs::write(
        &hook,
        format!(
            "#!/bin/sh\ncat - > \"{}\"\necho '{{\"archived\":true}}'\n",
            marker.display()
        ),
    )
    .unwrap();
    #[cfg(unix)]
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();

    // One tool call whose usage reports an over-budget prompt, then quiet text at
    // an under-budget one. The tool call is what keeps the loop alive past the
    // first inference -- a text-only first response completes the run before the
    // top-of-loop check ever sees a measurement, which is exactly why the tests
    // above could not catch the shadowing: they never reached the check either.
    struct ScriptedLlm {
        calls: Mutex<usize>,
        /// The messages the compaction's summary inference carried, when it came.
        summary_request: Mutex<Vec<Message>>,
    }
    #[async_trait]
    impl LlmPort for ScriptedLlm {
        async fn chat_completion(
            &self,
            _: &str,
            _: &[Message],
            _: Option<&[serde_json::Value]>,
            _: &HashMap<String, serde_json::Value>,
        ) -> Result<LlmResponse> {
            unreachable!("the streaming path is the only one the runner takes")
        }

        async fn chat_completion_streaming(
            &self,
            _: &str,
            messages: &[Message],
            _: Option<&[serde_json::Value]>,
            _: &HashMap<String, serde_json::Value>,
            _: &mut DeltaHandler<'_>,
        ) -> Result<LlmResponse> {
            let n = {
                let mut calls = self.calls.lock().unwrap();
                *calls += 1;
                *calls
            };
            let message = if n == 1 {
                Message {
                    role: "assistant".to_string(),
                    content: None,
                    tool_calls: Some(vec![common::mock_llm::make_tool_call(
                        "call_1", "probe", "{}",
                    )]),
                    tool_call_id: None,
                    name: None,
                    atoma_metadata: None,
                    provider_items: None,
                    reasoning_content: None,
                    finish_reason: None,
                    thought: None,
                }
            } else {
                Message::assistant(Some("work continues"), None)
            };
            // Call 2 is the SUMMARY the compaction generates. Its request is kept
            // so the test can assert what it did NOT carry -- the kept tail -- and
            // its usage is distinct from the run's so the totals say whether it
            // was counted (#436).
            let (prompt_tokens, total_tokens) = match n {
                1 => (22_000, 22_001),
                2 => {
                    *self.summary_request.lock().unwrap() = messages.to_vec();
                    (7_000, 7_001)
                }
                _ => (1_000, 1_001),
            };
            Ok(LlmResponse {
                session_ended: false,
                choices: vec![LlmChoice {
                    message,
                    finish_reason: Some(if n == 1 {
                        FinishReason::ToolCalls
                    } else {
                        FinishReason::Stop
                    }),
                }],
                usage: Some(LlmUsage {
                    prompt_tokens,
                    completion_tokens: 1,
                    total_tokens,
                    cached_prompt_tokens: None,
                    written_prompt_tokens: None,
                }),
                request_id: None,
            })
        }
    }

    // A server with one tool, so the scripted tool call resolves instead of erroring.
    struct ProbeMcpFactory;
    #[async_trait::async_trait]
    impl McpFactory for ProbeMcpFactory {
        async fn build(&self, _defs: &[ToolDef]) -> Result<Box<dyn ToolPort>> {
            Ok(Box::new(
                MockMcpRegistry::new()
                    .with_tool("probe", "the one tool the scripted call makes")
                    .with_response("probe", "the probe answered"),
            ))
        }
    }

    struct GivenToolDefs(std::collections::BTreeMap<String, ToolDef>);
    impl ToolDefPort for GivenToolDefs {
        fn load(&self, _path: &Path) -> Result<HashMap<String, ToolDef>> {
            Ok(self.0.clone().into_iter().collect())
        }
    }

    let mut tool_def = ToolDef {
        name: "stub".to_string(),
        command: String::new(),
        args: vec![],
        env: HashMap::new(),
        url: None,
        headers: HashMap::new(),
        hooks: atoma::domain::tool::Hooks {
            before_compaction: vec![hook.display().to_string()],
            ..Default::default()
        },
        unprefixed: false,
        max_output_chars: None,
        request_timeout_secs: None,
        guess_severity_from_output: false,
    };
    tool_def.name = "stub".to_string();

    let mut agent = agent_with_limit(Some(27_000));
    agent.mcp_servers = vec!["stub".to_string()];

    let out_session = dir.path().join("session.json");
    let settings = RunSettings {
        agent_def_path: dir.path().join("agent.md"),
        in_session: Some(dir.path().join("seeded.json")),
        prompt_file: None,
        out_session: Some(out_session.clone()),
        template_path: None,
        tools_file: Some(dir.path().join("tools.yaml")),
        skills_dir: None,
        max_iterations: Some(10),
        max_runtime: None,
        stop_file: None,
        loop_retries: false,
    };
    std::fs::write(&settings.agent_def_path, "").unwrap();
    std::fs::write(settings.tools_file.as_ref().unwrap(), "").unwrap();

    let mut defs = HashMap::new();
    defs.insert("stub".to_string(), tool_def);

    let llm = ScriptedLlm {
        calls: Mutex::new(0),
        summary_request: Mutex::new(Vec::new()),
    };
    let session_port = SeededSessionPort::default();
    let mut facts = RunFacts::default();
    let outcome = run(
        settings,
        RunDeps {
            llm: &llm,
            agent_def: &StubAgentDefPort { agent_def: agent },
            session: &session_port,
            tool_def: &GivenToolDefs(defs.into_iter().collect()),
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &ProbeMcpFactory,
        },
        &mut facts,
    )
    .await
    .expect("the run should survive its over-budget prompt");
    assert!(
        matches!(outcome, RunOutcome::Completed { .. }),
        "expected a completed run, got {:?}",
        outcome
    );
    assert_eq!(facts.compactions, 1, "one compaction, one hook round");

    // The hook ran, and BEFORE the replacement: the payload names the agent, the
    // over-budget measurement, the limit, and the path the runner was about to
    // overwrite.
    let seen = std::fs::read_to_string(&marker).expect("the hook should have written what it saw");
    let payload: serde_json::Value = serde_json::from_str(&seen).expect("the payload is JSON");
    assert_eq!(payload["agent"], "BudgetAgent");
    assert_eq!(payload["prompt_tokens"], 22_000);
    assert_eq!(payload["context_limit"], 27_000);
    assert_eq!(
        payload["session_path"].as_str().unwrap(),
        out_session.display().to_string(),
        "the hook is told the path the runner will overwrite"
    );

    // The replacement keeps the system prompt at its head (#436), then the
    // notice-and-summary message, then the tail. Without the system message the
    // rest of the run had no report contract or dispatch rules.
    let saved = session_port.saved.lock().unwrap();
    let replacement = saved.last().expect("the run saves its session");
    assert_eq!(
        replacement[0].role, "system",
        "the system prompt survives a compaction"
    );
    assert!(
        replacement[1]
            .content
            .as_ref()
            .and_then(|c| c.as_str())
            .unwrap_or_default()
            .contains("[session compacted:"),
        "the notice-and-summary message follows the system prompt"
    );

    // The summary request carried the system prompt and the part being replaced,
    // NOT the kept tail -- that tail is exactly what it would pay for twice (#436).
    let summary_request = llm.summary_request.lock().unwrap();
    assert_eq!(summary_request[0].role, "system");
    let carried: Vec<&str> = summary_request
        .iter()
        .filter_map(|m| m.tool_call_id.as_deref())
        .collect();
    assert!(
        !carried.contains(&"seed-29"),
        "the kept tail must not be part of the summary request"
    );
    assert!(
        carried.contains(&"seed-0"),
        "the replaced head must be part of the summary request"
    );
    let instruction = summary_request
        .last()
        .and_then(|m| m.content.as_ref())
        .and_then(|c| c.as_str())
        .expect("the summary instruction is the last message");
    assert!(instruction.contains("system prompt is preserved"));
    assert!(instruction.contains("The final "));

    // The summary inference was billed and counted. The two cache counts stay
    // None because this scripted provider reports none, on the same rule as the
    // per-inference path.
    assert_eq!(
        facts.usage.prompt_tokens, 30_000,
        "the summary's prompt is part of the run's usage"
    );
    assert_eq!(facts.usage.completion_tokens, 3);
    assert_eq!(facts.usage.total_tokens, 30_003);
    // ...but it is not the budget's measurement: that stays the last inference of
    // the conversation, whose replacement prompt no longer holds the old history.
    assert_eq!(
        facts.last_prompt_tokens,
        Some(1_000),
        "the summary request must not overwrite the budget's measurement"
    );
}

// ── #299: compaction before the first inference ──────────────────────────────

/// Records every request it is sent, and answers each with a plain reply that
/// reports a small prompt, so the only question left is what was sent, in what order.
#[derive(Default)]
struct RecordingLlm {
    requests: Mutex<Vec<Vec<Message>>>,
}

#[async_trait]
impl LlmPort for RecordingLlm {
    async fn chat_completion(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
    ) -> Result<LlmResponse> {
        unreachable!("the streaming path is the only one the runner takes")
    }

    async fn chat_completion_streaming(
        &self,
        _model: &str,
        messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
        _on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        self.requests.lock().unwrap().push(messages.to_vec());
        Ok(LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message: Message::assistant(Some("done"), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: Some(LlmUsage {
                prompt_tokens: 1,
                completion_tokens: 1,
                total_tokens: 2,
                cached_prompt_tokens: None,
                written_prompt_tokens: None,
            }),
            request_id: None,
        })
    }
}

/// A session port that hands back the given messages as the session on disk.
struct FixedSessionPort(Vec<Message>);

impl SessionPort for FixedSessionPort {
    fn load(&self, _path: &Path) -> Result<atoma::domain::session::Session> {
        Ok(atoma::domain::session::Session {
            messages: self.0.clone(),
            ..Default::default()
        })
    }
    fn save(&self, _session: &atoma::domain::session::Session, _path: &Path) -> Result<()> {
        Ok(())
    }
}

async fn run_over(
    llm: &dyn LlmPort,
    session: &dyn SessionPort,
    limit: u64,
    dir: &::tempfile::TempDir,
    facts: &mut RunFacts,
) -> Result<RunOutcome> {
    run_with_tools(llm, session, &StubMcpFactory, limit, dir, facts).await
}

async fn run_with_tools(
    llm: &dyn LlmPort,
    session: &dyn SessionPort,
    mcp_factory: &dyn McpFactory,
    limit: u64,
    dir: &::tempfile::TempDir,
    facts: &mut RunFacts,
) -> Result<RunOutcome> {
    // One declared server, so that what `mcp_factory` builds is what the run calls.
    let mut agent = agent_with_limit(Some(limit));
    agent.mcp_servers = vec!["stub".to_string()];
    let tools_file = dir.path().join("tools.yaml");
    std::fs::write(&tools_file, "").unwrap();
    let mut settings = settings(dir, Some(dir.path().join("resumed.json")));
    settings.tools_file = Some(tools_file);
    run(
        settings,
        RunDeps {
            llm,
            agent_def: &StubAgentDefPort { agent_def: agent },
            session,
            tool_def: &ServerToolDefPort,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory,
        },
        facts,
    )
    .await
}

/// The #299 resume case: a session loaded from disk with no measured prompt yet,
/// whose estimate (~15k tokens) is past 80% of a 16k window. It must be summarized
/// BEFORE its first inference. Without the estimate on iteration one, the first
/// request is the session itself, and this test fails.
#[tokio::test]
async fn a_resumed_session_past_the_trigger_is_compacted_before_its_first_inference() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = RecordingLlm::default();
    let mut facts = RunFacts::default();
    let outcome = run_over(
        &llm,
        &SeededSessionPort::default(),
        16_000,
        &dir,
        &mut facts,
    )
    .await
    .expect("a resumed session past the trigger should run");
    assert!(
        matches!(outcome, RunOutcome::Completed { .. }),
        "expected a completed run, got {:?}",
        outcome
    );
    assert_eq!(facts.compactions, 1, "the resumed session was compacted");

    let requests = llm.requests.lock().unwrap();
    assert_eq!(
        requests.len(),
        2,
        "the summary request, then the run's own reply"
    );
    let first_asked = requests[0]
        .last()
        .and_then(|m| m.content.as_ref())
        .and_then(|c| c.as_str())
        .unwrap_or_default();
    assert!(
        first_asked.contains("about to be compacted"),
        "the first request was not the summary: {first_asked}"
    );
}

/// The #299 case that cannot be summarized: one exchange and a system prompt, with an
/// estimate past the trigger. Nothing older exists, so the compaction is refused, and
/// the run must still go on to its inference rather than end before it. This test
/// fails if the compaction's refusal is allowed to end the run.
#[tokio::test]
async fn an_estimate_past_the_trigger_with_nothing_to_summarize_still_runs() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = RecordingLlm::default();
    let session = FixedSessionPort(vec![
        Message::system("the agent's instructions"),
        Message::user(&"x".repeat(20_000)),
    ]);
    let mut facts = RunFacts::default();
    let outcome = run_over(&llm, &session, 4_000, &dir, &mut facts)
        .await
        .expect("a session with nothing to summarize must still run");
    assert!(
        matches!(outcome, RunOutcome::Completed { .. }),
        "expected a completed run, got {:?}",
        outcome
    );
    assert_eq!(facts.compactions, 0);
    assert_eq!(
        llm.requests.lock().unwrap().len(),
        1,
        "the run's own reply, with no summary request before it"
    );
}

/// Answers the run's own turns with a tool call and then a reply, each reporting a
/// measured prompt, and refuses every summary request. The measured prompt is past the
/// trigger and under the window, so the run asks for a compaction that cannot happen.
struct RefusingSummaryLlm {
    prompt_tokens: u64,
    turns: Mutex<u32>,
    summary_requests: Mutex<u32>,
}

#[async_trait]
impl LlmPort for RefusingSummaryLlm {
    async fn chat_completion(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
    ) -> Result<LlmResponse> {
        unreachable!("the streaming path is the only one the runner takes")
    }

    async fn chat_completion_streaming(
        &self,
        _model: &str,
        messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
        _on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        let asks_summary = messages
            .last()
            .and_then(|m| m.content.as_ref())
            .and_then(|c| c.as_str())
            .is_some_and(|text| text.contains("about to be compacted"));
        if asks_summary {
            *self.summary_requests.lock().unwrap() += 1;
            anyhow::bail!("the provider refused the summary request");
        }
        let first = {
            let mut turns = self.turns.lock().unwrap();
            *turns += 1;
            *turns == 1
        };
        let (message, finish_reason) = if first {
            (
                Message::assistant(
                    None,
                    Some(vec![common::mock_llm::make_tool_call("c1", "probe", "{}")]),
                ),
                FinishReason::ToolCalls,
            )
        } else {
            (
                Message::assistant(Some("work continues"), None),
                FinishReason::Stop,
            )
        };
        Ok(LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message,
                finish_reason: Some(finish_reason),
            }],
            usage: Some(LlmUsage {
                prompt_tokens: self.prompt_tokens,
                completion_tokens: 1,
                total_tokens: self.prompt_tokens + 1,
                cached_prompt_tokens: None,
                written_prompt_tokens: None,
            }),
            request_id: None,
        })
    }
}

/// #299: a measured prompt past 80% of the limit but under the limit itself (35k of
/// 40k) asks for a compaction; the summary is refused, and the run goes on to its next
/// inference instead of ending as the context-limit stop. The fold's `prompt < limit`
/// guard is what this test holds: without it the refusal returns an error.
#[tokio::test]
async fn a_refused_compaction_below_the_window_does_not_end_the_run() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = RefusingSummaryLlm {
        prompt_tokens: 35_000,
        turns: Mutex::new(0),
        summary_requests: Mutex::new(0),
    };
    let mut facts = RunFacts::default();
    let outcome = run_over(
        &llm,
        &SeededSessionPort::default(),
        40_000,
        &dir,
        &mut facts,
    )
    .await
    .expect("a refused compaction below the window must not end the run");
    assert!(
        matches!(outcome, RunOutcome::Completed { .. }),
        "expected a completed run, got {:?}",
        outcome
    );
    assert_eq!(
        *llm.summary_requests.lock().unwrap(),
        1,
        "the summary was asked and refused"
    );
    assert_eq!(facts.compactions, 0);
}

// ── #299: a measured prompt past the limit ───────────────────────────────────

/// The run's first turn calls a tool and reports `measured` prompt tokens; every later
/// request is answered plainly and reports a small prompt. Each request is recorded.
struct MeasuredLlm {
    measured: u64,
    requests: Mutex<Vec<Vec<Message>>>,
}

impl MeasuredLlm {
    fn reporting(measured: u64) -> Self {
        Self {
            measured,
            requests: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl LlmPort for MeasuredLlm {
    async fn chat_completion(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
    ) -> Result<LlmResponse> {
        unreachable!("the streaming path is the only one the runner takes")
    }

    async fn chat_completion_streaming(
        &self,
        _model: &str,
        messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
        _on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        let first = {
            let mut requests = self.requests.lock().unwrap();
            requests.push(messages.to_vec());
            requests.len() == 1
        };
        let (message, finish_reason, prompt_tokens) = if first {
            let call = common::mock_llm::make_tool_call("c1", "probe", "{}");
            (
                Message::assistant(None, Some(vec![call])),
                FinishReason::ToolCalls,
                self.measured,
            )
        } else {
            (
                Message::assistant(Some("work continues"), None),
                FinishReason::Stop,
                1,
            )
        };
        Ok(LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message,
                finish_reason: Some(finish_reason),
            }],
            usage: Some(LlmUsage {
                prompt_tokens,
                completion_tokens: 1,
                total_tokens: prompt_tokens + 1,
                cached_prompt_tokens: None,
                written_prompt_tokens: None,
            }),
            request_id: None,
        })
    }
}

struct PictureMcpFactory;
#[async_trait::async_trait]
impl McpFactory for PictureMcpFactory {
    async fn build(&self, _defs: &[ToolDef]) -> Result<Box<dyn ToolPort>> {
        // 200k characters of base64: a picture the provider charges a few thousand
        // tokens for, and 50k tokens if its encoding is read as text.
        Ok(Box::new(
            MockMcpRegistry::new()
                .with_response("probe", "a screenshot")
                .with_image("probe", 200_000),
        ))
    }
}

/// The provider measured the prompt past the limit, and the newest tool result is a
/// picture. A picture is not as large as its encoding, so the compaction must not be
/// refused for not fitting, and the run must not end as the context-limit stop.
#[tokio::test]
async fn a_picture_in_the_newest_result_does_not_stop_a_measured_overflow() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = MeasuredLlm::reporting(45_000);
    let mut facts = RunFacts::default();
    let outcome = run_with_tools(
        &llm,
        &SeededSessionPort::default(),
        &PictureMcpFactory,
        40_000,
        &dir,
        &mut facts,
    )
    .await
    .expect("a picture must not turn a compactable session into a stopped run");
    assert!(
        matches!(outcome, RunOutcome::Completed { .. }),
        "expected a completed run, got {:?}",
        outcome
    );
    assert_eq!(facts.compactions, 1);
}

/// The provider measured the session at about ten times what its characters suggest
/// (160k against ~16k, limit 40k). What the compaction keeps has to fit the window at
/// the measured ratio, not at the estimate's: otherwise the next prompt is still past
/// the limit after a summary has been paid for.
#[tokio::test]
async fn a_compaction_keeps_what_fits_the_window_as_the_provider_measures_it() {
    const MEASURED: u64 = 160_000;
    const LIMIT: u64 = 40_000;
    let dir = ::tempfile::tempdir().unwrap();
    let llm = MeasuredLlm::reporting(MEASURED);
    let mut facts = RunFacts::default();
    run_over(&llm, &SeededSessionPort::default(), LIMIT, &dir, &mut facts)
        .await
        .expect("the run should compact and complete");
    assert_eq!(facts.compactions, 1);

    let requests = llm.requests.lock().unwrap();
    let chars = |messages: &[Message]| -> u64 {
        messages
            .iter()
            .filter_map(|m| m.content.as_ref()?.as_str())
            .map(|text| text.len() as u64)
            .sum()
    };
    let measured_request = chars(&requests[0]);
    let after_compaction = chars(requests.last().unwrap());
    let projected = MEASURED * after_compaction / measured_request;
    assert!(
        projected < LIMIT,
        "the compacted session is about {projected} tokens as the provider measures it"
    );
}

// ── #297: the provider refuses the prompt as too long ────────────────────────

/// Refuses the run's own turn as too long `refusals` times, then answers. A summary
/// request is always answered.
struct TooLongLlm {
    refusals: u32,
    turns: Mutex<u32>,
}

impl TooLongLlm {
    fn refusing(refusals: u32) -> Self {
        Self {
            refusals,
            turns: Mutex::new(0),
        }
    }
}

#[async_trait]
impl LlmPort for TooLongLlm {
    async fn chat_completion(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
    ) -> Result<LlmResponse> {
        unreachable!("the streaming path is the only one the runner takes")
    }

    async fn chat_completion_streaming(
        &self,
        _model: &str,
        messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
        _on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        let asks_summary = messages
            .last()
            .and_then(|m| m.content.as_ref())
            .and_then(|c| c.as_str())
            .is_some_and(|text| text.contains("about to be compacted"));
        if !asks_summary {
            let mut turns = self.turns.lock().unwrap();
            *turns += 1;
            if *turns <= self.refusals {
                return Err(PromptTooLong("context_length_exceeded".into()).into());
            }
        }
        Ok(LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message: Message::assistant(Some("done"), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: None,
            request_id: None,
        })
    }
}

/// No `context_limit` is declared: the refusal alone is what asks for the compaction.
#[tokio::test]
async fn a_prompt_refused_as_too_long_is_compacted_and_asked_again() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = TooLongLlm::refusing(1);
    let session = SeededSessionPort::default();
    let mut facts = RunFacts::default();
    let outcome = run_over_without_limit(&llm, &session, &dir, &mut facts)
        .await
        .expect("the compacted session is accepted");

    assert!(matches!(outcome, RunOutcome::Completed { .. }));
    assert_eq!(facts.compactions, 1);
    assert_eq!(*llm.turns.lock().unwrap(), 2);
}

#[tokio::test]
async fn a_prompt_still_refused_after_compaction_is_the_context_limit_stop() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = TooLongLlm::refusing(u32::MAX);
    let session = SeededSessionPort::default();
    let mut facts = RunFacts::default();
    let error = run_over_without_limit(&llm, &session, &dir, &mut facts)
        .await
        .expect_err("the provider never accepts");

    assert!(is_soft_stop(&error), "exit 2, not a failure: {error:#}");
    assert_eq!(facts.compactions, 1);
    assert_eq!(*llm.turns.lock().unwrap(), 2, "asked again exactly once");
    let saved = session.saved.lock().unwrap();
    let last = saved.last().expect("the session is saved for a resume");
    assert!(
        !format!("{last:?}").contains("turn 0:"),
        "the compacted session is what was saved"
    );
}

#[tokio::test]
async fn a_refused_prompt_with_nothing_to_compact_is_the_context_limit_stop() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = TooLongLlm::refusing(u32::MAX);
    let session = FixedSessionPort(vec![Message::user("the only message")]);
    let mut facts = RunFacts::default();
    let error = run_over_without_limit(&llm, &session, &dir, &mut facts)
        .await
        .expect_err("the provider never accepts");

    assert!(is_soft_stop(&error), "{error:#}");
    assert_eq!(facts.compactions, 0);
    assert_eq!(*llm.turns.lock().unwrap(), 1);
}

async fn run_over_without_limit(
    llm: &dyn LlmPort,
    session: &dyn SessionPort,
    dir: &::tempfile::TempDir,
    facts: &mut RunFacts,
) -> Result<RunOutcome> {
    run(
        settings(dir, Some(dir.path().join("refused.json"))),
        RunDeps {
            llm,
            agent_def: &StubAgentDefPort {
                agent_def: agent_with_limit(None),
            },
            session,
            tool_def: &StubToolDefPort,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &StubMcpFactory,
        },
        facts,
    )
    .await
}

// The same on a CLI provider, where a turn is an ACP prompt.

/// Refuses the first `refusals` prompts as too long, then answers, recording each prompt.
#[derive(Clone)]
struct TooLongAcp {
    refusals: usize,
    prompts: Arc<Mutex<Vec<String>>>,
}

impl TooLongAcp {
    fn refusing(refusals: usize) -> Self {
        Self {
            refusals,
            prompts: Arc::default(),
        }
    }
}

struct TooLongAcpSession(TooLongAcp);

#[async_trait]
impl AcpSessionHandle for TooLongAcpSession {
    fn did_resume(&self) -> bool {
        false
    }

    async fn run_prompt(
        &mut self,
        prompt: Vec<AcpPromptBlock>,
        _observer: &mut dyn AcpTurnObserver,
        _cancel_rx: tokio::sync::watch::Receiver<bool>,
    ) -> Result<AcpTurnOutcome> {
        let mut prompts = self.0.prompts.lock().unwrap();
        prompts.push(format!("{prompt:?}"));
        if prompts.len() <= self.0.refusals {
            return Err(PromptTooLong("contextWindowExceeded".into()).into());
        }
        Ok(AcpTurnOutcome::Completed {
            text: "done".to_string(),
            finish_reason: FinishReason::Stop,
            usage: None,
        })
    }

    async fn shutdown(self: Box<Self>, _covered: usize) -> Option<ProviderSession> {
        None
    }
}

#[async_trait]
impl AcpAgentPort for TooLongAcp {
    fn provider_name(&self) -> &'static str {
        "too-long"
    }

    async fn start_session(
        &self,
        _spec: AcpSessionSpec,
        _host: Arc<dyn AcpToolHost>,
    ) -> Result<Box<dyn AcpSessionHandle>> {
        Ok(Box::new(TooLongAcpSession(self.clone())))
    }

    async fn summarize_compaction(
        &self,
        _model: &str,
        _messages: &[Message],
    ) -> Result<LlmResponse> {
        unreachable!("the runner summarizes through the LLM port")
    }
}

#[async_trait]
impl LlmPort for TooLongAcp {
    async fn chat_completion(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
    ) -> Result<LlmResponse> {
        Ok(LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message: Message::assistant(Some("THE-SUMMARY"), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: None,
            request_id: None,
        })
    }

    fn as_acp_agent(&self) -> Option<&dyn AcpAgentPort> {
        Some(self)
    }
}

#[tokio::test]
async fn an_acp_prompt_refused_as_too_long_is_asked_again_with_the_compacted_session() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = TooLongAcp::refusing(1);
    let mut facts = RunFacts::default();
    let outcome = run_over_without_limit(&llm, &SeededSessionPort::default(), &dir, &mut facts)
        .await
        .expect("the compacted session is accepted");

    assert!(matches!(outcome, RunOutcome::Completed { .. }));
    assert_eq!(facts.compactions, 1);
    let prompts = llm.prompts.lock().unwrap();
    assert_eq!(prompts.len(), 2);
    assert!(
        prompts[1].contains("THE-SUMMARY"),
        "the fresh session is told what the summary says: {}",
        prompts[1]
    );
}

#[tokio::test]
async fn an_acp_prompt_still_refused_after_compaction_is_the_context_limit_stop() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = TooLongAcp::refusing(usize::MAX);
    let mut facts = RunFacts::default();
    let error = run_over_without_limit(&llm, &SeededSessionPort::default(), &dir, &mut facts)
        .await
        .expect_err("the provider never accepts");

    assert!(is_soft_stop(&error), "exit 2, not a failure: {error:#}");
    assert_eq!(facts.compactions, 1);
    assert_eq!(
        llm.prompts.lock().unwrap().len(),
        2,
        "asked again exactly once"
    );
}

// ── #327: several reports inside one ACP turn ────────────────────────────────

/// Whether an ACP prompt is a compaction's summary request, asked in the session.
fn is_summary_turn(prompt: &[AcpPromptBlock]) -> bool {
    prompt.iter().any(|block| {
        matches!(block, AcpPromptBlock::Text(text)
            if text.starts_with("This conversation is about to be compacted"))
    })
}

/// Plays one list of context-usage reports per prompt, then answers. A turn cut for
/// the budget stops reporting where a real agent would be cancelled. A summary request
/// is answered without using up a turn.
#[derive(Clone)]
struct ReportingAcp {
    turns: Arc<Mutex<std::collections::VecDeque<Vec<u64>>>>,
}

impl ReportingAcp {
    fn playing(turns: &[&[u64]]) -> Self {
        Self {
            turns: Arc::new(Mutex::new(turns.iter().map(|t| t.to_vec()).collect())),
        }
    }
}

#[async_trait]
impl AcpSessionHandle for ReportingAcp {
    fn did_resume(&self) -> bool {
        false
    }

    async fn run_prompt(
        &mut self,
        prompt: Vec<AcpPromptBlock>,
        observer: &mut dyn AcpTurnObserver,
        _cancel_rx: tokio::sync::watch::Receiver<bool>,
    ) -> Result<AcpTurnOutcome> {
        if is_summary_turn(&prompt) {
            return Ok(AcpTurnOutcome::Completed {
                text: "THE-SUMMARY".to_string(),
                finish_reason: FinishReason::Stop,
                usage: None,
            });
        }
        let reports = self.turns.lock().unwrap().pop_front().unwrap_or_default();
        for used in reports {
            observer.on_context_usage(used);
        }
        Ok(AcpTurnOutcome::Completed {
            text: "done".to_string(),
            finish_reason: FinishReason::Stop,
            usage: None,
        })
    }

    async fn shutdown(self: Box<Self>, _covered: usize) -> Option<ProviderSession> {
        None
    }
}

#[async_trait]
impl AcpAgentPort for ReportingAcp {
    fn provider_name(&self) -> &'static str {
        "reporting"
    }

    async fn start_session(
        &self,
        _spec: AcpSessionSpec,
        _host: Arc<dyn AcpToolHost>,
    ) -> Result<Box<dyn AcpSessionHandle>> {
        Ok(Box::new(self.clone()))
    }

    async fn summarize_compaction(
        &self,
        _model: &str,
        _messages: &[Message],
    ) -> Result<LlmResponse> {
        unreachable!("the runner summarizes through the LLM port")
    }
}

#[async_trait]
impl LlmPort for ReportingAcp {
    async fn chat_completion(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
    ) -> Result<LlmResponse> {
        Ok(LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message: Message::assistant(Some("THE-SUMMARY"), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: None,
            request_id: None,
        })
    }

    fn as_acp_agent(&self) -> Option<&dyn AcpAgentPort> {
        Some(self)
    }
}

/// The limit is 40,000, so the trigger is 32,000: 33,000 is past it and 16,000 is not.
#[tokio::test]
async fn an_acp_turn_that_grows_past_the_trigger_again_is_compacted_again() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = ReportingAcp::playing(&[&[33_000], &[16_000, 33_000]]);
    let mut facts = RunFacts::default();
    let outcome = run_over(
        &llm,
        &SeededSessionPort::default(),
        40_000,
        &dir,
        &mut facts,
    )
    .await
    .expect("the first compaction made progress");

    assert!(matches!(outcome, RunOutcome::Completed { .. }));
    assert_eq!(facts.compactions, 2);
}

#[tokio::test]
async fn an_acp_turn_that_stays_past_the_trigger_after_compaction_is_the_context_limit_stop() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = ReportingAcp::playing(&[&[33_000], &[33_000]]);
    let mut facts = RunFacts::default();
    let error = run_over(
        &llm,
        &SeededSessionPort::default(),
        40_000,
        &dir,
        &mut facts,
    )
    .await
    .expect_err("the compaction brought nothing under the trigger");

    assert!(is_soft_stop(&error), "{error:#}");
    assert_eq!(facts.compactions, 1);
}

// ── An executor's thinking reaches the compaction summary ────────────────────

/// Thinks before each of two tool calls, then reports a prompt past the trigger; the
/// next turn answers. Each tool answers with more than the recent-turns window, so
/// only the newest call is kept and the first one is summarized. It cannot summarize
/// in its session, so the summary is asked outside it, where the thinking is sent.
#[derive(Clone, Default)]
struct ThinkingAcp {
    turns: Arc<Mutex<u32>>,
    summary_requests: Arc<Mutex<Vec<Vec<Message>>>>,
    /// Think, answer and pass the trigger in one turn, and refuse the summary.
    refuse_summary: bool,
}

struct ThinkingAcpSession {
    agent: ThinkingAcp,
    host: Arc<dyn AcpToolHost>,
}

#[async_trait]
impl AcpSessionHandle for ThinkingAcpSession {
    fn did_resume(&self) -> bool {
        false
    }

    async fn run_prompt(
        &mut self,
        prompt: Vec<AcpPromptBlock>,
        observer: &mut dyn AcpTurnObserver,
        _cancel_rx: tokio::sync::watch::Receiver<bool>,
    ) -> Result<AcpTurnOutcome> {
        if is_summary_turn(&prompt) {
            anyhow::bail!("this session cannot summarize");
        }
        let turn = {
            let mut turns = self.agent.turns.lock().unwrap();
            *turns += 1;
            *turns
        };
        if turn == 1 && self.agent.refuse_summary {
            observer.on_thought_delta("NOTE-C: the answer is ready");
            let _ = observer.on_text_delta("ANSWER");
            observer.on_context_usage(33_000);
            return Ok(AcpTurnOutcome::Completed {
                text: "ANSWER".to_string(),
                finish_reason: FinishReason::Stop,
                usage: None,
            });
        }
        if turn == 1 {
            for note in ["NOTE-A: f1 is read, f2 is next", "NOTE-B: f2 is read"] {
                observer.on_thought_delta(note);
                self.host
                    .call_tool("stub__read", &serde_json::json!({}))
                    .await;
            }
            observer.on_context_usage(33_000);
        }
        Ok(AcpTurnOutcome::Completed {
            text: "done".to_string(),
            finish_reason: FinishReason::Stop,
            usage: None,
        })
    }

    async fn shutdown(self: Box<Self>, _covered: usize) -> Option<ProviderSession> {
        None
    }
}

#[async_trait]
impl AcpAgentPort for ThinkingAcp {
    fn provider_name(&self) -> &'static str {
        "thinking"
    }

    async fn start_session(
        &self,
        _spec: AcpSessionSpec,
        host: Arc<dyn AcpToolHost>,
    ) -> Result<Box<dyn AcpSessionHandle>> {
        Ok(Box::new(ThinkingAcpSession {
            agent: self.clone(),
            host,
        }))
    }

    async fn summarize_compaction(
        &self,
        _model: &str,
        _messages: &[Message],
    ) -> Result<LlmResponse> {
        unreachable!("the runner summarizes through the LLM port")
    }
}

#[async_trait]
impl LlmPort for ThinkingAcp {
    async fn chat_completion(
        &self,
        _model: &str,
        messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
    ) -> Result<LlmResponse> {
        self.summary_requests
            .lock()
            .unwrap()
            .push(messages.to_vec());
        if self.refuse_summary {
            anyhow::bail!("the provider refused the summary request");
        }
        Ok(LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message: Message::assistant(Some("THE-SUMMARY"), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: None,
            request_id: None,
        })
    }

    fn as_acp_agent(&self) -> Option<&dyn AcpAgentPort> {
        Some(self)
    }
}

struct BigReadMcpFactory;
#[async_trait::async_trait]
impl McpFactory for BigReadMcpFactory {
    async fn build(&self, _defs: &[ToolDef]) -> Result<Box<dyn ToolPort>> {
        Ok(Box::new(
            MockMcpRegistry::new()
                .with_tool("stub__read", "read")
                .with_response("stub__read", &"y".repeat(60_000)),
        ))
    }
}

/// A model told to think silently keeps its notes on what it has read in its thinking.
/// The thinking before a tool call rides on that call's message, so the summary of the
/// part a compaction replaces is asked with the notes, and the resumed run does not
/// read again what it had read.
#[tokio::test]
async fn an_acp_executors_thinking_is_in_the_summary_request() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = ThinkingAcp::default();
    let mut facts = RunFacts::default();
    let outcome = run_with_tools(
        &llm,
        &SeededSessionPort::default(),
        &BigReadMcpFactory,
        40_000,
        &dir,
        &mut facts,
    )
    .await
    .expect("the compaction made progress");

    assert!(matches!(outcome, RunOutcome::Completed { .. }));
    assert_eq!(facts.compactions, 1);
    let requests = llm.summary_requests.lock().unwrap();
    assert_eq!(requests.len(), 1, "one summary was asked");
    let summarized = requests[0]
        .iter()
        .find(|m| m.thought.is_some())
        .expect("a message the summary replaces carries its thinking");
    assert_eq!(
        summarized.thought.as_deref(),
        Some("NOTE-A: f1 is read, f2 is next")
    );
    assert!(
        summarized.tool_calls.is_some(),
        "the thinking rides on the call it came before"
    );
}

/// A refused summary gives the session back as it was, and the turn's thinking with
/// it: the answer the turn then records still carries the thinking that came before it.
#[tokio::test]
async fn a_refused_summary_gives_the_thinking_back_to_the_turn() {
    let dir = ::tempfile::tempdir().unwrap();
    let llm = ThinkingAcp {
        refuse_summary: true,
        ..Default::default()
    };
    let session = SeededSessionPort::default();
    let mut facts = RunFacts::default();
    let outcome = run_with_tools(&llm, &session, &BigReadMcpFactory, 40_000, &dir, &mut facts)
        .await
        .expect("a refused compaction below the window does not end the run");

    assert!(
        matches!(outcome, RunOutcome::Completed { .. }),
        "{outcome:?}"
    );
    assert_eq!(
        llm.summary_requests.lock().unwrap().len(),
        1,
        "asked and refused"
    );
    assert_eq!(facts.compactions, 0);
    let saved = session.saved.lock().unwrap();
    let last = saved
        .last()
        .and_then(|messages| messages.iter().rev().find(|m| m.role == "assistant"))
        .expect("the run recorded an answer");
    assert_eq!(
        last.content.as_ref().and_then(|c| c.as_str()),
        Some("ANSWER")
    );
    assert_eq!(last.thought.as_deref(), Some("NOTE-C: the answer is ready"));
}

// ── A1: the summary is asked in the live ACP session ─────────────────────────

/// What the summary turn of [`SummaryTurnAcp`] does.
#[derive(Clone, Copy, PartialEq)]
enum SummaryTurn {
    /// Answers with the summary.
    Answers,
    /// Calls a tool once, then answers with the summary.
    CallsOnceThenAnswers,
    /// Keeps calling a tool until the turn is cancelled (at most ten times), then
    /// answers -- which is reached only when nothing cancels it.
    KeepsCalling,
    /// Answers with a summary too long for any replacement to fit the window.
    AnswersTooLong,
}

/// The first turn passes the trigger; the summary turn does what `summary` says; every
/// other turn answers. Records each prompt, each answer a summary-turn tool call got,
/// and each summary asked outside the session.
#[derive(Clone)]
struct SummaryTurnAcp {
    summary: SummaryTurn,
    prompts: Arc<Mutex<Vec<String>>>,
    refusals: Arc<Mutex<Vec<(String, bool)>>>,
    outside: Arc<Mutex<usize>>,
    starts: Arc<Mutex<usize>>,
    /// Whether the first turn is cut off after passing the trigger.
    interrupt_first: bool,
    /// The context usage the first turn reports.
    first_usage: u64,
    /// Whether a session hands back state to resume from when it is shut down.
    resumable: bool,
}

impl SummaryTurnAcp {
    fn new(summary: SummaryTurn) -> Self {
        Self {
            summary,
            prompts: Arc::default(),
            refusals: Arc::default(),
            outside: Arc::default(),
            starts: Arc::default(),
            interrupt_first: false,
            first_usage: 33_000,
            resumable: false,
        }
    }
}

struct SummaryTurnSession {
    agent: SummaryTurnAcp,
    host: Arc<dyn AcpToolHost>,
}

#[async_trait]
impl AcpSessionHandle for SummaryTurnSession {
    fn did_resume(&self) -> bool {
        false
    }

    async fn run_prompt(
        &mut self,
        prompt: Vec<AcpPromptBlock>,
        observer: &mut dyn AcpTurnObserver,
        cancel_rx: tokio::sync::watch::Receiver<bool>,
    ) -> Result<AcpTurnOutcome> {
        let first = {
            let mut prompts = self.agent.prompts.lock().unwrap();
            prompts.push(format!("{prompt:?}"));
            prompts.len() == 1
        };
        let answer = |text: &str| AcpTurnOutcome::Completed {
            text: text.to_string(),
            finish_reason: FinishReason::Stop,
            usage: None,
        };
        if is_summary_turn(&prompt) {
            let calls = match self.agent.summary {
                SummaryTurn::Answers | SummaryTurn::AnswersTooLong => 0,
                SummaryTurn::CallsOnceThenAnswers => 1,
                SummaryTurn::KeepsCalling => 10,
            };
            for _ in 0..calls {
                if *cancel_rx.borrow() {
                    return Ok(AcpTurnOutcome::Interrupted {
                        text: String::new(),
                        usage: None,
                    });
                }
                let result = self
                    .host
                    .call_tool("stub__read", &serde_json::json!({}))
                    .await;
                self.agent
                    .refusals
                    .lock()
                    .unwrap()
                    .push((result.content, result.is_error));
            }
            if *cancel_rx.borrow() {
                return Ok(AcpTurnOutcome::Interrupted {
                    text: String::new(),
                    usage: None,
                });
            }
            if self.agent.summary == SummaryTurn::AnswersTooLong {
                return Ok(answer(&"S".repeat(400_000)));
            }
            return Ok(answer("IN-SESSION-SUMMARY"));
        }
        if first {
            observer.on_context_usage(self.agent.first_usage);
            if self.agent.interrupt_first {
                let _ = observer.on_text_delta("PARTIAL-WORK");
                return Ok(AcpTurnOutcome::Interrupted {
                    text: "PARTIAL-WORK".to_string(),
                    usage: None,
                });
            }
        }
        Ok(answer("done"))
    }

    async fn shutdown(self: Box<Self>, _covered: usize) -> Option<ProviderSession> {
        self.agent.resumable.then(|| ProviderSession {
            provider: "summary-turn".to_string(),
            state: serde_json::json!("the session that ran the summary turn"),
        })
    }
}

#[async_trait]
impl AcpAgentPort for SummaryTurnAcp {
    fn provider_name(&self) -> &'static str {
        "summary-turn"
    }

    async fn start_session(
        &self,
        _spec: AcpSessionSpec,
        host: Arc<dyn AcpToolHost>,
    ) -> Result<Box<dyn AcpSessionHandle>> {
        *self.starts.lock().unwrap() += 1;
        Ok(Box::new(SummaryTurnSession {
            agent: self.clone(),
            host,
        }))
    }

    async fn summarize_compaction(
        &self,
        _model: &str,
        _messages: &[Message],
    ) -> Result<LlmResponse> {
        unreachable!("the runner summarizes through the LLM port")
    }
}

#[async_trait]
impl LlmPort for SummaryTurnAcp {
    async fn chat_completion(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
    ) -> Result<LlmResponse> {
        *self.outside.lock().unwrap() += 1;
        Ok(LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message: Message::assistant(Some("OUTSIDE-SUMMARY"), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: None,
            request_id: None,
        })
    }

    fn as_acp_agent(&self) -> Option<&dyn AcpAgentPort> {
        Some(self)
    }
}

struct SmallReadMcpFactory;
#[async_trait::async_trait]
impl McpFactory for SmallReadMcpFactory {
    async fn build(&self, _defs: &[ToolDef]) -> Result<Box<dyn ToolPort>> {
        Ok(Box::new(
            MockMcpRegistry::new()
                .with_tool("stub__read", "read")
                .with_response("stub__read", "FILE-CONTENTS"),
        ))
    }
}

async fn run_summary_turn(llm: &SummaryTurnAcp) -> (RunFacts, Vec<Vec<Message>>) {
    let dir = ::tempfile::tempdir().unwrap();
    let session = SeededSessionPort::default();
    let mut facts = RunFacts::default();
    let outcome = run_with_tools(
        llm,
        &session,
        &SmallReadMcpFactory,
        40_000,
        &dir,
        &mut facts,
    )
    .await
    .expect("the compaction made progress");
    assert!(
        matches!(outcome, RunOutcome::Completed { .. }),
        "{outcome:?}"
    );
    let saved = session.saved.lock().unwrap().clone();
    (facts, saved)
}

/// A compaction over ACP asks the live session for the summary, so the provider reads
/// the conversation from its cache; nothing is asked outside it. The summary is what
/// the fresh session is told, and the request says no tool can be called.
#[tokio::test]
async fn an_acp_compaction_asks_the_live_session_for_the_summary() {
    let llm = SummaryTurnAcp::new(SummaryTurn::Answers);
    let (facts, _) = run_summary_turn(&llm).await;

    assert_eq!(facts.compactions, 1);
    assert_eq!(
        *llm.outside.lock().unwrap(),
        0,
        "nothing asked outside the session"
    );
    let prompts = llm.prompts.lock().unwrap();
    assert_eq!(
        prompts.len(),
        3,
        "the turn, the summary turn, the fresh session"
    );
    assert!(
        prompts[1].contains("Do not call any tool"),
        "the summary request: {}",
        prompts[1]
    );
    assert!(
        prompts[2].contains("IN-SESSION-SUMMARY"),
        "the fresh session is told the summary: {}",
        prompts[2]
    );
}

/// A tool called during the summary turn is refused: it does not run, it is not
/// recorded, and the model is told why, so it can still answer with the summary.
#[tokio::test]
async fn a_tool_called_during_the_summary_turn_is_refused_and_not_run() {
    let llm = SummaryTurnAcp::new(SummaryTurn::CallsOnceThenAnswers);
    let (facts, saved) = run_summary_turn(&llm).await;

    let refusals = llm.refusals.lock().unwrap();
    assert_eq!(refusals.len(), 1);
    let (content, is_error) = &refusals[0];
    assert!(is_error, "the call is answered as an error");
    assert!(content.contains("tools are unavailable"), "{content}");
    assert!(
        !content.contains("FILE-CONTENTS"),
        "the tool ran: {content}"
    );
    assert!(
        facts.server_calls.is_empty(),
        "a call ran: {:?}",
        facts.server_calls
    );
    assert!(
        saved.iter().flatten().all(|m| !m
            .content
            .as_ref()
            .and_then(|c| c.as_str())
            .is_some_and(|t| t.contains("tools are unavailable"))),
        "the refused call was recorded in the session"
    );
    assert_eq!(*llm.outside.lock().unwrap(), 0);
    assert_eq!(facts.compactions, 1);
    assert!(llm.prompts.lock().unwrap()[2].contains("IN-SESSION-SUMMARY"));
}

/// A model that keeps calling tools in the summary turn is cut off after the second
/// refusal, and the summary is asked outside the session instead.
#[tokio::test]
async fn a_summary_turn_that_keeps_calling_tools_falls_back_to_a_summary_outside_the_session() {
    let llm = SummaryTurnAcp::new(SummaryTurn::KeepsCalling);
    let (facts, _) = run_summary_turn(&llm).await;

    assert_eq!(
        llm.refusals.lock().unwrap().len(),
        2,
        "cut off at the second call"
    );
    assert!(
        facts.server_calls.is_empty(),
        "a call ran: {:?}",
        facts.server_calls
    );
    assert_eq!(*llm.outside.lock().unwrap(), 1, "asked outside once");
    assert_eq!(facts.compactions, 1);
    let prompts = llm.prompts.lock().unwrap();
    assert!(
        prompts.last().unwrap().contains("OUTSIDE-SUMMARY"),
        "the fresh session is told the fallback summary: {}",
        prompts.last().unwrap()
    );
}

/// A compaction refused after its summary turn leaves the summary exchange in the
/// provider's session but not in the stored one, so the session is started again and
/// sent the stored history -- here with the note that resumes the cut-off turn.
#[tokio::test]
async fn a_compaction_refused_after_its_summary_turn_restarts_the_session_from_the_stored_history()
{
    let llm = SummaryTurnAcp {
        interrupt_first: true,
        ..SummaryTurnAcp::new(SummaryTurn::AnswersTooLong)
    };
    let (facts, _) = run_summary_turn(&llm).await;

    assert_eq!(facts.compactions, 0, "the compaction was refused");
    assert_eq!(*llm.outside.lock().unwrap(), 0, "the summary turn answered");
    assert_eq!(
        *llm.starts.lock().unwrap(),
        2,
        "the session was started again"
    );
    let prompts = llm.prompts.lock().unwrap();
    assert_eq!(
        prompts.len(),
        3,
        "the turn, the summary turn, the resumed turn"
    );
    let resumed = &prompts[2];
    assert!(
        resumed.contains("PARTIAL-WORK"),
        "the stored history is replayed: {resumed}"
    );
    assert!(resumed.contains("cut off before it finished"), "{resumed}");
    assert!(
        !resumed.contains("about to be compacted"),
        "the summary request is not replayed: {resumed}"
    );
}

/// A compaction refused at the window after its summary turn ends the run with the
/// summary exchange in the provider's session but not in the stored one. Neither that
/// session nor the one the run resumed from is saved to resume from: the next run
/// sends the stored history again.
#[tokio::test]
async fn a_run_stopped_after_a_summary_turn_saves_no_provider_session_to_resume_from() {
    let llm = SummaryTurnAcp {
        first_usage: 45_000,
        resumable: true,
        ..SummaryTurnAcp::new(SummaryTurn::AnswersTooLong)
    };
    let session = SeededSessionPort {
        resume_from: Some(ProviderSession {
            provider: "summary-turn".to_string(),
            state: serde_json::json!("the session the run resumed from"),
        }),
        ..SeededSessionPort::default()
    };
    let dir = ::tempfile::tempdir().unwrap();
    let mut facts = RunFacts::default();
    let error = run_with_tools(
        &llm,
        &session,
        &SmallReadMcpFactory,
        40_000,
        &dir,
        &mut facts,
    )
    .await
    .expect_err("a compaction refused at the window stops the run");

    assert!(is_soft_stop(&error), "{error:#}");
    assert_eq!(*llm.outside.lock().unwrap(), 0, "the summary turn answered");
    let prompts = llm.prompts.lock().unwrap();
    assert_eq!(prompts.len(), 2, "the turn, the summary turn");
    assert!(
        prompts[1].contains("about to be compacted"),
        "{}",
        prompts[1]
    );
    let saved = session.saved_provider.lock().unwrap();
    assert!(!saved.is_empty(), "the session was saved");
    assert_eq!(
        saved.last().unwrap(),
        &None,
        "a provider session was saved to resume from"
    );
}
