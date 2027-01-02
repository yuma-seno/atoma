mod common;

use anyhow::{Context, Result};
use async_trait::async_trait;
use atoma::infra::persistence::session as file_session;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;

use atoma::application::runner::{
    run, CompletionReason, RunDeps, RunFacts, RunOutcome, RunSettings,
};
use atoma::domain::agent::{AgentDef, ParsedAgentDef};
use atoma::domain::ports::{
    AgentDefPort, FinishReason, LlmChoice, LlmResponse, McpFactory, SessionPort, ToolDefPort,
    ToolPort,
};
use atoma::domain::session::{Message, Session};
use atoma::domain::tool::ToolDef;

use common::mock_llm::MockLlmClient;
use common::mock_mcp::MockMcpRegistry;

// ── Minimal stub adapters ─────────────────────────────────────────────────────

/// Returns a fixed `ParsedAgentDef` regardless of path.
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

/// Always returns an empty / default session.
struct StubSessionPort;

impl SessionPort for StubSessionPort {
    fn load(&self, _path: &Path) -> Result<Session> {
        Ok(Session::default())
    }
    fn save(&self, _session: &Session, _path: &Path) -> Result<()> {
        Ok(())
    }
}

/// A session port that keeps what it was handed.
///
/// For the question `StubSessionPort` cannot answer: not "did saving work" but "was
/// anything saved at all, and was it resumable".
#[derive(Default)]
struct RecordingSessionPort {
    saved: Arc<Mutex<Option<Session>>>,
}

impl SessionPort for RecordingSessionPort {
    fn load(&self, _path: &Path) -> Result<Session> {
        Ok(Session::default())
    }
    fn save(&self, session: &Session, _path: &Path) -> Result<()> {
        *self.saved.lock().unwrap() = Some(session.clone());
        Ok(())
    }
}

/// Returns an empty tool map.
struct StubToolDefPort;

impl ToolDefPort for StubToolDefPort {
    fn load(&self, _path: &Path) -> Result<HashMap<String, ToolDef>> {
        Ok(HashMap::new())
    }
}

/// Returns a tool map with a single entry for the given key.
struct SingleEntryToolDefPort {
    key: String,
    tool_def: ToolDef,
}

impl SingleEntryToolDefPort {
    fn new(key: &str) -> Self {
        Self {
            key: key.to_string(),
            tool_def: ToolDef {
                name: key.to_string(),
                unprefixed: false,
                command: "echo".to_string(),
                args: vec![],
                env: HashMap::new(),
                url: None,
                headers: HashMap::new(),
                max_output_chars: None,
                hooks: atoma::domain::tool::Hooks::default(),
                request_timeout_secs: None,
                guess_severity_from_output: false,
            },
        }
    }
}

impl ToolDefPort for SingleEntryToolDefPort {
    fn load(&self, _path: &Path) -> Result<HashMap<String, ToolDef>> {
        let mut map = HashMap::new();
        map.insert(self.key.clone(), self.tool_def.clone());
        Ok(map)
    }
}

/// An MCP factory that always returns the provided mock registry.
struct StubMcpFactory {
    registry: std::sync::Mutex<Option<MockMcpRegistry>>,
}

impl StubMcpFactory {
    fn new(registry: MockMcpRegistry) -> Self {
        Self {
            registry: std::sync::Mutex::new(Some(registry)),
        }
    }
}

#[async_trait]
impl McpFactory for StubMcpFactory {
    async fn build(&self, _tool_defs: &[ToolDef]) -> Result<Box<dyn ToolPort>> {
        let registry = self
            .registry
            .lock()
            .unwrap()
            .take()
            .expect("StubMcpFactory: registry already consumed");
        Ok(Box::new(registry))
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn minimal_agent(name: &str) -> AgentDef {
    AgentDef {
        name: name.to_string(),
        description: "Test agent".to_string(),
        model: "gpt-4o-mini".to_string(),
        provider: None,
        vision: false,
        context_limit: None,
        knows_about: vec![],
        mcp_servers: vec![],
        extra_body: HashMap::new(),
        extra_headers: HashMap::new(),
    }
}

/// The loop-guard recovery notes a saved session carries, in the order it was told
/// (#45). A recovered run is told once, and this is the only text in the session the
/// guard itself wrote.
fn recovery_notes(session: &Session) -> Vec<String> {
    session
        .messages
        .iter()
        .filter(|message| message.role == "user")
        .filter_map(|message| message.content.as_ref().and_then(|c| c.as_str()))
        .filter(|text| text.contains("The loop guard has caught this run"))
        .map(str::to_string)
        .collect()
}

/// The end-to-end shape the loop-guard tests share: one looping tool, a recording
/// session port, and a run whose `--loop-retries` switch the test decides.
async fn run_loop_guard(
    llm: &MockLlmClient,
    registry: MockMcpRegistry,
    dir: &Path,
    loop_retries: bool,
    facts: &mut RunFacts,
) -> (Result<RunOutcome>, Arc<Mutex<Option<Session>>>) {
    let agent_port = StubAgentDefPort {
        agent_def: AgentDef {
            mcp_servers: vec!["srv".to_string()],
            ..minimal_agent("LoopAgent")
        },
    };
    let session_port = RecordingSessionPort::default();
    let saved = session_port.saved.clone();
    let tool_def_port = SingleEntryToolDefPort::new("srv");
    let mcp_factory = StubMcpFactory::new(registry);

    let agent_path = dir.join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let tools_path = dir.join("tools.yaml");
    std::fs::write(&tools_path, "").unwrap();

    let outcome = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(dir.join("session.json")),
            template_path: None,
            tools_file: Some(tools_path),
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries,
        },
        RunDeps {
            llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        facts,
    )
    .await;

    (outcome, saved)
}

/// The shape the concurrency test shares with the rest: one scripted agent, one server,
/// and the session the run saved.
async fn run_and_save_session(
    llm: &MockLlmClient,
    registry: MockMcpRegistry,
    dir: &Path,
) -> (Result<RunOutcome>, Option<Session>) {
    let (result, saved) = run_loop_guard(llm, registry, dir, false, &mut RunFacts::default()).await;
    let session = saved.lock().unwrap().clone();
    (result, session)
}

/// The answer a tool call was given, from the session.
fn tool_answer(session: &Session, call_id: &str) -> String {
    session
        .messages
        .iter()
        .find(|message| message.tool_call_id.as_deref() == Some(call_id))
        .and_then(|message| message.content.as_ref().and_then(|c| c.as_str()))
        .unwrap_or_else(|| panic!("no tool message answers {call_id}"))
        .to_string()
}

// ── Integration tests ─────────────────────────────────────────────────────────

/// Single text response with finish_reason "stop".
#[tokio::test]
async fn test_single_text_response() {
    let llm = MockLlmClient::new().enqueue_text("Hello from the agent!");

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("TestAgent"),
    };
    let session_port = StubSessionPort;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");

    // Write a dummy file so the path exists (the stub ignores it, but runner
    // reads the parent directory for knows_about expansion).
    std::fs::write(&agent_path, "").unwrap();

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    assert!(result.is_ok(), "Expected Ok, got: {:?}", result);
}

/// Built-in skill loading is available without MCP configuration and persists
/// through the ordinary assistant/tool message history.
#[tokio::test]
async fn test_skill_load_is_persisted_as_tool_history() {
    use atoma::application::tools::LOAD_SKILL_TOOL;
    use common::mock_llm::make_tool_call;

    let tool_call = make_tool_call("skill-1", LOAD_SKILL_TOOL, r#"{"skill_name":"tdd"}"#);
    let llm = MockLlmClient::new()
        .enqueue_tool_calls(vec![tool_call])
        .enqueue_text("Applied the skill.");

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("SkillAgent"),
    };
    let session_port = atoma::infra::persistence::session::FileSessionAdapter;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    let skills_dir = dir.path().join("skills");
    let out_session_path = dir.path().join("session.json");
    std::fs::write(&agent_path, "").unwrap();
    std::fs::create_dir_all(skills_dir.join("tdd")).unwrap();
    std::fs::write(
        skills_dir.join("tdd/SKILL.md"),
        "---\nname: tdd\ndescription: Test first.\n---\n\nUse red-green-refactor.\n",
    )
    .unwrap();

    run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(out_session_path.clone()),
            template_path: None,
            tools_file: None,
            skills_dir: Some(skills_dir),
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await
    .unwrap();

    let saved = file_session::load(&out_session_path).unwrap();
    let tool_call_index = saved
        .messages
        .iter()
        .position(|message| {
            message.tool_calls.as_ref().is_some_and(|calls| {
                calls
                    .iter()
                    .any(|call| call.function.name == LOAD_SKILL_TOOL)
            })
        })
        .unwrap();
    let skill_result = &saved.messages[tool_call_index + 1];
    assert_eq!(skill_result.role, "tool");
    assert_eq!(skill_result.tool_call_id.as_deref(), Some("skill-1"));
    assert!(skill_result
        .content
        .as_ref()
        .and_then(|content| content.as_str())
        .unwrap()
        .contains("Use red-green-refactor."));
}

/// Max iterations exceeded returns an error.
#[tokio::test]
async fn test_max_iterations_exceeded() {
    use common::mock_llm::make_tool_call;

    // LLM always requests tool calls  Enever stops.
    let tool_call = || make_tool_call("c1", "test_tool", "{}");
    let llm = MockLlmClient::new()
        .enqueue_tool_calls(vec![tool_call()])
        .enqueue_tool_calls(vec![tool_call()])
        .enqueue_tool_calls(vec![tool_call()]);

    let registry = MockMcpRegistry::new()
        .with_tool("test_tool", "looping tool")
        .with_response("test_tool", "ok");

    let agent_def = AgentDef {
        mcp_servers: vec!["srv".to_string()],
        ..minimal_agent("LoopAgent")
    };

    let agent_port = StubAgentDefPort { agent_def };
    let session_port = StubSessionPort;
    let tool_def_port = SingleEntryToolDefPort::new("srv");
    let mcp_factory = StubMcpFactory::new(registry);

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let tools_path = dir.path().join("tools.yaml");
    std::fs::write(&tools_path, "").unwrap();

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: Some(tools_path),
            skills_dir: None,
            max_iterations: Some(2),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    let err = result.expect_err("a run past its iteration ceiling is an error");
    assert_eq!(
        atoma::application::runner::ending_of(&err),
        "iterations",
        "{err}"
    );
}

/// A time limit stops the run, and says so in its own words.
///
/// Zero seconds rather than a sleep: the check is `elapsed() >= limit`, and any
/// elapsed time is at least zero, so the first iteration trips it. A test that waited
/// for real time to pass would be testing the clock.
#[tokio::test]
async fn test_max_runtime_exceeded() {
    use common::mock_llm::make_tool_call;

    let tool_call = || make_tool_call("c1", "test_tool", "{}");
    let llm = MockLlmClient::new()
        .enqueue_tool_calls(vec![tool_call()])
        .enqueue_tool_calls(vec![tool_call()]);

    let registry = MockMcpRegistry::new()
        .with_tool("test_tool", "looping tool")
        .with_response("test_tool", "ok");

    let agent_def = AgentDef {
        mcp_servers: vec!["srv".to_string()],
        ..minimal_agent("SlowAgent")
    };

    let agent_port = StubAgentDefPort { agent_def };
    let session_port = StubSessionPort;
    let tool_def_port = SingleEntryToolDefPort::new("srv");
    let mcp_factory = StubMcpFactory::new(registry);

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let tools_path = dir.path().join("tools.yaml");
    std::fs::write(&tools_path, "").unwrap();

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: Some(tools_path),
            skills_dir: None,
            max_iterations: None,
            max_runtime: Some(std::time::Duration::from_secs(0)),
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    let err = result.expect_err("a run past its time limit is an error");
    assert!(
        atoma::application::runner::is_soft_stop(&err),
        "a time limit is a ceiling the caller asked for, not a failure: {}",
        err
    );
    assert_eq!(
        atoma::application::runner::ending_of(&err),
        "runtime",
        "{err}"
    );
}

/// A run that fails still keeps its work, and keeps it resumable.
///
/// Two things at once, because they are one change. The abort fires in the middle of a
/// batch of three parallel calls, which used to walk out of the loop and leave the
/// third with no result -- a conversation every provider refuses. And the session was
/// thrown away, so nobody found out.
#[tokio::test]
async fn test_a_failed_run_saves_a_resumable_session() {
    use common::mock_llm::make_tool_call;

    // Four identical failing calls in ONE turn. The third trips the counter, so the
    // fourth is reached only if the batch is finished rather than abandoned -- which
    // is the whole property under test.
    //
    // One turn, and every call in it failing, because of a second gap in the same
    // detector (atoma#17): any successful call resets the counter, so a batch with a
    // working call beside the failing one can never reach three at all.
    let failing = |id: &str| make_tool_call(id, "failer", r#"{"input":"same"}"#);
    let llm = MockLlmClient::new().enqueue_tool_calls(vec![
        failing("c1"),
        failing("c2"),
        failing("c3"),
        failing("c4"),
    ]);

    let registry = MockMcpRegistry::new().with_tool("failer", "a tool with no response");

    let agent_port = StubAgentDefPort {
        agent_def: AgentDef {
            mcp_servers: vec!["srv".to_string()],
            ..minimal_agent("DoomedAgent")
        },
    };
    let session_port = RecordingSessionPort::default();
    let saved = session_port.saved.clone();
    let tool_def_port = SingleEntryToolDefPort::new("srv");
    let mcp_factory = StubMcpFactory::new(registry);

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let tools_path = dir.path().join("tools.yaml");
    std::fs::write(&tools_path, "").unwrap();

    let error = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(dir.path().join("session.json")),
            template_path: None,
            tools_file: Some(tools_path),
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await
    .unwrap_err();

    assert!(
        error.to_string().contains("3 identical failed calls"),
        "{error}"
    );
    assert!(
        !atoma::application::runner::is_soft_stop(&error),
        "an abort is a failure, and saying otherwise would report it as a pause"
    );

    let session = saved
        .lock()
        .unwrap()
        .clone()
        .expect("a failed run must still save what it reached");

    // Every call answered. This is the property a provider enforces, and the reason
    // the session is worth saving at all.
    let calls: Vec<String> = session
        .messages
        .iter()
        .filter_map(|m| m.tool_calls.as_ref())
        .flatten()
        .map(|c| c.id.clone())
        .collect();
    let answers: Vec<String> = session
        .messages
        .iter()
        .filter_map(|m| m.tool_call_id.clone())
        .collect();
    for id in &calls {
        assert!(
            answers.contains(id),
            "tool call '{id}' has no result; this session cannot be resumed"
        );
    }
    assert_eq!(calls.len(), 4, "all four calls belong in the session");
}

/// A stop file that exists ends the run, and says so in its own words.
///
/// The file is created before the run rather than during it: what is under test is
/// that the loop consults it at all, and at the top, where the conversation is whole.
/// Racing a real writer against a real loop would test the scheduler.
#[tokio::test]
async fn test_stop_file_ends_the_run() {
    use common::mock_llm::make_tool_call;

    let tool_call = || make_tool_call("c1", "test_tool", "{}");
    let llm = MockLlmClient::new()
        .enqueue_tool_calls(vec![tool_call()])
        .enqueue_tool_calls(vec![tool_call()]);

    let registry = MockMcpRegistry::new()
        .with_tool("test_tool", "looping tool")
        .with_response("test_tool", "ok");

    let agent_def = AgentDef {
        mcp_servers: vec!["srv".to_string()],
        ..minimal_agent("StoppableAgent")
    };

    let agent_port = StubAgentDefPort { agent_def };
    let session_port = StubSessionPort;
    let tool_def_port = SingleEntryToolDefPort::new("srv");
    let mcp_factory = StubMcpFactory::new(registry);

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let tools_path = dir.path().join("tools.yaml");
    std::fs::write(&tools_path, "").unwrap();
    let stop_path = dir.path().join("stop");
    std::fs::write(&stop_path, "").unwrap();

    let mut facts = atoma::application::runner::RunFacts::default();
    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: Some(tools_path),
            skills_dir: None,
            max_iterations: None,
            max_runtime: None,
            stop_file: Some(stop_path),
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut facts,
    )
    .await;

    let err = result.expect_err("a run asked to stop is an error");
    assert!(
        atoma::application::runner::is_soft_stop(&err),
        "being asked to stop is a hand-back, not a failure: {}",
        err
    );
    assert_eq!(
        atoma::application::runner::ending_of(&err),
        "stopped",
        "{err}"
    );
    // The facts survive the `Err`, which is the whole reason they are an out parameter:
    // this run produced no outcome to attach them to, and its caller still has to say
    // on stdout which of the three ceilings ended it. Exit status 2 cannot, and clap
    // uses 2 as well.
    assert_eq!(facts.ended_because, "stopped");
    let reported = atoma::application::runner::envelope(&facts, None);
    assert_eq!(reported["ended_because"], "stopped");
    assert_eq!(reported["response"], serde_json::Value::Null);
}

/// A stop file that is absent changes nothing.
///
/// The guard against the obvious inversion: a run that names a stop file it has not
/// been asked to use must behave exactly like a run that named none, and a bug that
/// read absence as presence would stop every run on its first turn.
#[tokio::test]
async fn test_an_absent_stop_file_does_not_stop_the_run() {
    let llm = MockLlmClient::new().enqueue_text("nobody stopped me");

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("UnstoppedAgent"),
    };
    let session_port = StubSessionPort;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: None,
            max_runtime: None,
            stop_file: Some(dir.path().join("never-written")),
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    assert!(matches!(
        result.expect("a run nobody stopped should complete"),
        RunOutcome::Completed { .. }
    ));
}

/// Four identical reads abort, and the abort says which file was being read and where
/// in the run it happened -- without it, resuming the run meant digging through the log
/// first (#35).
#[tokio::test]
async fn test_repeated_identical_reads_abort_naming_the_file() {
    use common::mock_llm::make_tool_call;

    let call = |id: &str| make_tool_call(id, "read", r#"{"path":"src/x.ts"}"#);
    let llm = MockLlmClient::new()
        .enqueue_tool_calls(vec![call("c1")])
        .enqueue_tool_calls(vec![call("c2")])
        .enqueue_tool_calls(vec![call("c3")])
        .enqueue_tool_calls(vec![call("c4")]);

    let registry = MockMcpRegistry::new()
        .with_tool("read", "Read a file")
        .with_response("read", "contents of x");
    let agent_port = StubAgentDefPort {
        agent_def: AgentDef {
            mcp_servers: vec!["srv".to_string()],
            ..minimal_agent("LoopAgent")
        },
    };
    let session_port = RecordingSessionPort::default();
    let saved = session_port.saved.clone();
    let tool_def_port = SingleEntryToolDefPort::new("srv");
    let mcp_factory = StubMcpFactory::new(registry);

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let tools_path = dir.path().join("tools.yaml");
    std::fs::write(&tools_path, "").unwrap();

    let mut facts = atoma::application::runner::RunFacts::default();
    let error = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(dir.path().join("session.json")),
            template_path: None,
            tools_file: Some(tools_path),
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut facts,
    )
    .await
    .unwrap_err();

    let message = error.to_string();
    assert!(message.contains("same answer"), "{message}");
    assert!(message.contains("src/x.ts"), "{message}");
    assert!(message.contains("tool calls 1-4 of this run"), "{message}");

    // The same facts travel in the session's record and the JSON envelope, so a caller
    // deciding what the stopped run does next does not have to parse the sentence.
    let verdict = facts
        .loop_abort
        .as_ref()
        .expect("a loop abort is a fact this run reports");
    assert_eq!(
        verdict.rule,
        atoma::domain::tool_loop::LoopRule::IdenticalAnswers
    );
    assert_eq!(verdict.tool, "read");
    assert!(verdict.arguments.contains("src/x.ts"), "{verdict:?}");
    assert_eq!(verdict.count, 4);

    let session = saved
        .lock()
        .unwrap()
        .clone()
        .expect("a stopped run still saves what it reached");
    let recorded = session
        .extra
        .get("atoma_runs")
        .and_then(|v| v.as_array())
        .and_then(|runs| runs.first())
        .and_then(|run| run.get("loop_abort"))
        .cloned()
        .expect("the session records why the guard stopped the run");
    assert_eq!(recorded["rule"], "identical_answers");
    assert_eq!(
        session.extra["atoma_runs"][0].get("inference_failure"),
        None,
        "the guard stopped the run; inference did not fail"
    );

    // Nothing was offered before it: recovery is behind `--loop-retries`, and this run
    // did not ask for it.
    assert_eq!(facts.loop_recoveries, 0);
    assert!(
        recovery_notes(&session).is_empty(),
        "a run that did not ask for retries is stopped exactly as before"
    );
}

/// One recovery note, then the old behaviour: a run that was told what it is repeating,
/// and repeats it, reaches the next threshold and is stopped there -- naming the new
/// count (#45).
#[tokio::test]
async fn test_a_loop_verdict_offers_one_recovery_note_then_aborts() {
    use common::mock_llm::make_tool_call;

    let call = |id: &str| make_tool_call(id, "read", r#"{"path":"src/x.ts"}"#);
    let llm = MockLlmClient::new()
        .enqueue_tool_calls(vec![call("c1")])
        .enqueue_tool_calls(vec![call("c2")])
        .enqueue_tool_calls(vec![call("c3")])
        .enqueue_tool_calls(vec![call("c4")])
        .enqueue_tool_calls(vec![call("c5")]);
    let registry = MockMcpRegistry::new()
        .with_tool("read", "Read a file")
        .with_response("read", "contents of x");
    let dir = tempdir().unwrap();
    let mut facts = RunFacts::default();

    let (result, saved) = run_loop_guard(&llm, registry, dir.path(), true, &mut facts).await;
    let error = result.unwrap_err();

    // The recovery was one told attempt, not a licence to loop: the same call once more
    // reaches 5 and the guard stops the run for real.
    let message = error.to_string();
    assert!(message.contains("5 times in a row"), "{message}");
    assert_eq!(facts.loop_recoveries, 1);
    let verdict = facts
        .loop_abort
        .as_ref()
        .expect("the second verdict is an abort");
    assert_eq!(
        verdict.rule,
        atoma::domain::tool_loop::LoopRule::IdenticalAnswers
    );
    assert_eq!(verdict.count, 5);

    let session = saved
        .lock()
        .unwrap()
        .clone()
        .expect("a stopped run still saves what it reached");
    let notes = recovery_notes(&session);
    assert_eq!(notes.len(), 1, "one note, not one per call: {notes:?}");
    assert!(notes[0].contains("`read`"), "{}", notes[0]);
    assert!(notes[0].contains("src/x.ts"), "{}", notes[0]);
    assert!(
        !notes[0].contains("Aborting"),
        "the run had not been stopped yet: {}",
        notes[0]
    );

    let recorded = session
        .extra
        .get("atoma_runs")
        .and_then(|v| v.as_array())
        .and_then(|runs| runs.first())
        .cloned()
        .expect("a stopped run is recorded");
    assert_eq!(recorded["loop_recoveries"], 1);
    assert_eq!(recorded["loop_abort"]["count"], 5);
}

/// The recovery is what the change is for: a run that takes the note's direction
/// finishes, and records one recovery and no abort -- the pair that will say whether
/// the note reduces aborts (#45).
#[tokio::test]
async fn test_a_recovered_run_completes_and_records_the_recovery() {
    use common::mock_llm::make_tool_call;

    let same = |id: &str| make_tool_call(id, "read", r#"{"path":"src/x.ts"}"#);
    let llm = MockLlmClient::new()
        .enqueue_tool_calls(vec![same("c1")])
        .enqueue_tool_calls(vec![same("c2")])
        .enqueue_tool_calls(vec![same("c3")])
        .enqueue_tool_calls(vec![same("c4")])
        // The step the reading was for, instead of the same read again.
        .enqueue_tool_calls(vec![make_tool_call("c5", "read", r#"{"path":"src/y.ts"}"#)])
        .enqueue_text("Recovered and wrote the report.");
    let registry = MockMcpRegistry::new()
        .with_tool("read", "Read a file")
        .with_response("read", "contents of x");
    let dir = tempdir().unwrap();
    let mut facts = RunFacts::default();

    let (result, saved) = run_loop_guard(&llm, registry, dir.path(), true, &mut facts).await;
    let outcome = result.expect("the recovery let the run finish");
    assert!(
        matches!(outcome, RunOutcome::Completed { .. }),
        "{outcome:?}"
    );
    assert_eq!(facts.loop_recoveries, 1);
    assert!(facts.loop_abort.is_none(), "a recovered run did not stop");

    let reported = atoma::application::runner::envelope(&facts, Some(&outcome));
    assert_eq!(reported["loop_recoveries"], 1);
    assert_eq!(reported["loop_abort"], serde_json::Value::Null);

    let session = saved
        .lock()
        .unwrap()
        .clone()
        .expect("a finished run still saves what it reached");
    assert_eq!(recovery_notes(&session).len(), 1);
    let recorded = session
        .extra
        .get("atoma_runs")
        .and_then(|v| v.as_array())
        .and_then(|runs| runs.first())
        .cloned()
        .expect("a finished run is recorded");
    assert_eq!(recorded["loop_recoveries"], 1);
    assert!(
        recorded.get("loop_abort").is_none(),
        "no verdict on a run that did not stop: {recorded}"
    );
}

/// A verdict reached part-way through a turn's batch, on the recovery path, leaves a run
/// that continues -- and one it must not tell it was aborted (#45).
///
/// What changed with parallel dispatch is what is left to assert here. There used to be a
/// placeholder for the calls the guard "did not reach": the batch was serial, so a verdict
/// on the fourth call stopped the fifth from running. The calls of a turn are now in
/// flight together, so nothing in the batch is skipped and every call has its own result.
/// The property #45 was about is unchanged: a run that carries on is never told it stopped.
#[tokio::test]
async fn test_a_batch_the_guard_stopped_is_still_answered_in_full() {
    use common::mock_llm::make_tool_call;

    let same = |id: &str| make_tool_call(id, "read", r#"{"path":"src/x.ts"}"#);
    let llm = MockLlmClient::new()
        .enqueue_tool_calls(vec![same("c1")])
        .enqueue_tool_calls(vec![same("c2")])
        .enqueue_tool_calls(vec![same("c3")])
        // The fourth identical read trips the guard, in the same turn as a call that
        // trips nothing.
        .enqueue_tool_calls(vec![
            same("c4"),
            make_tool_call("c5", "read", r#"{"path":"src/y.ts"}"#),
        ])
        // After the note, a different call and then the report.
        .enqueue_tool_calls(vec![make_tool_call("c6", "read", r#"{"path":"src/y.ts"}"#)])
        .enqueue_text("Recovered and wrote the report.");
    let registry = MockMcpRegistry::new()
        .with_tool("read", "Read a file")
        .with_response("read", "contents of x");
    let dir = tempdir().unwrap();
    let mut facts = RunFacts::default();

    let (result, saved) = run_loop_guard(&llm, registry, dir.path(), true, &mut facts).await;
    let outcome = result.expect("the recovery let the run finish");
    assert!(
        matches!(outcome, RunOutcome::Completed { .. }),
        "{outcome:?}"
    );
    assert_eq!(facts.loop_recoveries, 1);
    assert!(facts.loop_abort.is_none(), "a recovered run did not stop");

    let session = saved
        .lock()
        .unwrap()
        .clone()
        .expect("a finished run still saves what it reached");
    let answer_to_c5 = session
        .messages
        .iter()
        .find(|message| message.tool_call_id.as_deref() == Some("c5"))
        .and_then(|message| message.content.as_ref().and_then(|c| c.as_str()))
        .expect("every call of the batch is answered, including the one beside the verdict");
    assert_eq!(answer_to_c5, "contents of x");
    assert!(
        session.messages.iter().all(|message| {
            !message
                .content
                .as_ref()
                .and_then(|c| c.as_str())
                .is_some_and(|text| text.contains("was aborted before this call"))
        }),
        "a run that continues must not be told it was aborted"
    );
}

/// A turn's independent calls are dispatched together. A serial implementation cannot
/// pass this: the barrier needs both calls inside at the same time, and the call that
/// waited alone gives up with an error the assertions below would see.
#[tokio::test]
async fn independent_calls_in_one_turn_run_at_the_same_time() {
    use common::mock_llm::make_tool_call;

    let llm = MockLlmClient::new()
        .enqueue_tool_calls(vec![
            make_tool_call("c1", "read", r#"{"path":"a.md"}"#),
            make_tool_call("c2", "read", r#"{"path":"b.md"}"#),
        ])
        .enqueue_text("Read both.");
    let registry = MockMcpRegistry::new()
        .with_tool("read", "Read a file")
        .with_response("read", "read it")
        .with_barrier(2);
    let dir = tempdir().unwrap();

    let (result, session) = run_and_save_session(&llm, registry, dir.path()).await;
    result.expect("the run finished");

    let session = session.expect("a finished run saves its session");
    assert_eq!(tool_answer(&session, "c1"), "read it");
    assert_eq!(tool_answer(&session, "c2"), "read it");
}

/// The hard stop the recovery must never soften: a hook refusal is a failure that
/// cannot change, so identical failures abort at 3 with recovery enabled and without a
/// note (#45).
#[tokio::test]
async fn test_identical_failures_abort_at_three_even_with_recovery() {
    use common::mock_llm::make_tool_call;

    let call = |id: &str| make_tool_call(id, "test_tool", r#"{"input":"same"}"#);
    let llm = MockLlmClient::new()
        .enqueue_tool_calls(vec![call("c1")])
        .enqueue_tool_calls(vec![call("c2")])
        .enqueue_tool_calls(vec![call("c3")]);
    // No response registered for `test_tool`, so every call fails the same way.
    let registry = MockMcpRegistry::new().with_tool("test_tool", "failing tool");
    let dir = tempdir().unwrap();
    let mut facts = RunFacts::default();

    let (result, saved) = run_loop_guard(&llm, registry, dir.path(), true, &mut facts).await;
    let error = result.unwrap_err();

    let message = error.to_string();
    assert!(message.contains("3 identical failed calls"), "{message}");
    assert_eq!(facts.loop_recoveries, 0);
    let verdict = facts
        .loop_abort
        .as_ref()
        .expect("identical failures are a hard stop, not a recovery");
    assert_eq!(
        verdict.rule,
        atoma::domain::tool_loop::LoopRule::IdenticalFailures
    );
    assert_eq!(verdict.count, 3);

    let session = saved
        .lock()
        .unwrap()
        .clone()
        .expect("a stopped run still saves what it reached");
    assert!(
        recovery_notes(&session).is_empty(),
        "a failure that cannot change is never told to try again"
    );
}

/// A contentless completion is re-requested rather than failing the run.
#[tokio::test]
async fn test_empty_completion_is_retried_then_succeeds() {
    // First completion carries neither text nor tool calls; the next one is real.
    let llm = MockLlmClient::new()
        .enqueue_text("")
        .enqueue_text("Recovered on the second attempt.");

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("FlakyProviderAgent"),
    };
    let session_port = StubSessionPort;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    assert!(result.is_ok(), "Expected Ok, got: {:?}", result);
}

/// Consecutive contentless completions abort instead of draining the budget.
#[tokio::test]
async fn test_repeated_empty_completions_abort() {
    let llm = MockLlmClient::new()
        .enqueue_text("")
        .enqueue_text("")
        .enqueue_text("")
        .enqueue_text("");

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("DeadProviderAgent"),
    };
    let session_port = StubSessionPort;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();

    let error = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(50),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await
    .unwrap_err();

    let message = error.to_string();
    assert!(message.contains("empty response"), "{message}");
    assert!(message.contains("times in a row"), "{message}");
    // Aborted on the bound, not by exhausting the 50-iteration budget.
    assert!(!message.contains("maximum iterations"), "{message}");
}

/// A turn that stops on the sentence introducing its next tool call is asked to make
/// that call, and both the ask and the kept sentence are visible in the session.
///
/// The observed failure (#467's class): the model ends its turn on "Now the tests:"
/// and the run completes, reporting work it has not done. The nudge names both ways
/// out; here the model takes the first one and makes the call.
#[tokio::test]
async fn test_stopped_introduction_is_nudged_and_the_run_continues() {
    use common::mock_llm::make_tool_call;

    let tool_call = make_tool_call("c1", "test_tool", r#"{"input":"x"}"#);
    let llm = MockLlmClient::new()
        .enqueue_text("Now the contract tests:")
        .enqueue_tool_calls(vec![tool_call])
        .enqueue_text("All done.");

    let registry = MockMcpRegistry::new()
        .with_tool("test_tool", "A test tool")
        .with_response("test_tool", "tool result");

    let agent_def = AgentDef {
        mcp_servers: vec!["test_server".to_string()],
        ..minimal_agent("IntroAgent")
    };
    let agent_port = StubAgentDefPort { agent_def };
    let session_port = RecordingSessionPort::default();
    let saved = session_port.saved.clone();
    let tool_def_port = SingleEntryToolDefPort::new("test_server");
    let mcp_factory = StubMcpFactory::new(registry);

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let tools_path = dir.path().join("tools.yaml");
    std::fs::write(&tools_path, "").unwrap();
    let out_session = dir.path().join("session.json");

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(out_session),
            template_path: None,
            tools_file: Some(tools_path),
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    match result {
        Ok(RunOutcome::Completed { text, .. }) => assert_eq!(text, "All done."),
        other => panic!("expected the nudged run to finish, got {other:?}"),
    }

    let session = saved.lock().unwrap().clone().expect("a session was saved");

    assert!(
        session.messages.iter().any(|m| {
            m.role == "user"
                && m.content
                    .as_ref()
                    .and_then(|c| c.as_str())
                    .is_some_and(|t| t.contains("announced a step but made no tool call"))
        }),
        "the introduction left no note: {:?}",
        session.messages
    );
    // The introduced sentence is kept: dropping it would invite the model to write
    // it again, and the recovery should read as a continuation of it.
    assert!(
        session.messages.iter().any(|m| {
            m.role == "assistant"
                && m.content
                    .as_ref()
                    .and_then(|c| c.as_str())
                    .is_some_and(|t| t == "Now the contract tests:")
        }),
        "the introduced sentence was dropped: {:?}",
        session.messages
    );
}

/// Past the bound the run ends as it did before the nudge existed.
///
/// A provider stuck narrating would otherwise spend the iteration budget, so the
/// second nudge is the last and the third colon-ended message completes the run,
/// exactly as it would have before this mechanism.
#[tokio::test]
async fn test_repeated_introductions_end_the_run_once_the_bound_is_passed() {
    let llm = MockLlmClient::new()
        .enqueue_text("First step:")
        .enqueue_text("Second step:")
        .enqueue_text("Third step:");

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("StuckNarratorAgent"),
    };
    let session_port = RecordingSessionPort::default();
    let saved = session_port.saved.clone();
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let out_session = dir.path().join("session.json");

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(out_session),
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(50),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    match result {
        Ok(RunOutcome::Completed { text, .. }) => assert_eq!(text, "Third step:"),
        other => panic!("expected the bounded run to complete as before, got {other:?}"),
    }

    let session = saved.lock().unwrap().clone().expect("a session was saved");
    let nudges = session
        .messages
        .iter()
        .filter(|m| {
            m.role == "user"
                && m.content
                    .as_ref()
                    .and_then(|c| c.as_str())
                    .is_some_and(|t| t.contains("announced a step but made no tool call"))
        })
        .count();
    assert_eq!(nudges, 2, "the nudge is bounded: {:?}", session.messages);
}

/// A finished report does not meet the nudge.
///
/// The test that keeps the heuristic honest in the other direction: a report states
/// what happened, and it ends on a period rather than on the punctuation of a
/// sentence that hands off to what follows it.
#[tokio::test]
async fn test_a_finished_report_is_not_nudged() {
    let llm = MockLlmClient::new().enqueue_text("All 78 tests pass. Work complete.");

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("ReportAgent"),
    };
    let session_port = RecordingSessionPort::default();
    let saved = session_port.saved.clone();
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let out_session = dir.path().join("session.json");

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(out_session),
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    match result {
        Ok(RunOutcome::Completed { text, .. }) => {
            assert_eq!(text, "All 78 tests pass. Work complete.");
        }
        other => panic!("expected the report to complete untouched, got {other:?}"),
    }

    let session = saved.lock().unwrap().clone().expect("a session was saved");
    assert!(
        !session.messages.iter().any(|m| {
            m.role == "user"
                && m.content
                    .as_ref()
                    .and_then(|c| c.as_str())
                    .is_some_and(|t| t.contains("announced a step but made no tool call"))
        }),
        "a finished report was re-asked: {:?}",
        session.messages
    );
}

/// The regression this issue is about: a `length` truncation that produced nothing used
/// to be pushed to the session as an empty string and reported as a completed run.
///
/// It is the non-answer an empty `stop` is, so it shares that ending -- three in a row
/// fails, and the failure names the reason rather than the count alone.
#[tokio::test]
async fn test_empty_length_completions_abort() {
    let llm = MockLlmClient::new()
        .enqueue_text_with_reason("", FinishReason::Length)
        .enqueue_text_with_reason("", FinishReason::Length)
        .enqueue_text_with_reason("", FinishReason::Length)
        .enqueue_text_with_reason("", FinishReason::Length);

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("TruncatingProviderAgent"),
    };
    let session_port = StubSessionPort;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();

    let error = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(50),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await
    .unwrap_err();

    let message = error.to_string();
    assert!(message.contains("empty response"), "{message}");
    assert!(message.contains("finish_reason: length"), "{message}");
    assert!(message.contains("times in a row"), "{message}");
    assert!(!message.contains("maximum iterations"), "{message}");
}

/// A truncation that carried nothing is retried, and the retry is visible in the session.
///
/// Two things are asserted that the old `length` arm made impossible: that the empty
/// attempt is answered again rather than reported as the run's answer, and that the
/// recovered run's session says it happened -- a note recording the stumble, and a final
/// message naming the reason that ended it.
#[tokio::test]
async fn test_empty_length_completion_is_retried_and_the_retry_is_recorded() {
    let llm = MockLlmClient::new()
        .enqueue_text_with_reason("", FinishReason::Length)
        .enqueue_text_with_reason("Partial, but something.", FinishReason::Length);

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("TruncatingThenAnsweringAgent"),
    };
    let session_port = RecordingSessionPort::default();
    let saved = session_port.saved.clone();
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let out_session = dir.path().join("session.json");

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(out_session),
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    match result {
        Ok(RunOutcome::Completed { text, reason }) => {
            assert_eq!(text, "Partial, but something.");
            assert_eq!(reason, CompletionReason::Length);
        }
        other => panic!("expected the second attempt to be reported, got {other:?}"),
    }

    let session = saved.lock().unwrap().clone().expect("a session was saved");

    assert!(
        session.messages.iter().any(|m| {
            m.role == "user"
                && m.content
                    .as_ref()
                    .and_then(|c| c.as_str())
                    .is_some_and(|t| t.contains("returned an empty response"))
        }),
        "the empty attempt left no note: {:?}",
        session.messages
    );

    let last = session.messages.last().expect("a last message");
    assert_eq!(last.role, "assistant");
    assert_eq!(last.finish_reason, Some(FinishReason::Length));
}

/// A message a run leaves behind names the reason the provider gave for it, and that
/// field is this program's own -- it must not reach the provider.
#[tokio::test]
async fn test_a_completed_message_names_the_reason_it_stopped() {
    let llm = MockLlmClient::new().enqueue_text("All done.");

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("OrdinaryAgent"),
    };
    let session_port = RecordingSessionPort::default();
    let saved = session_port.saved.clone();
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let out_session = dir.path().join("session.json");

    run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(out_session),
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await
    .expect("a plain completion should succeed");

    let session = saved.lock().unwrap().clone().expect("a session was saved");
    let last = session.messages.last().expect("a last message");
    assert_eq!(last.role, "assistant");
    assert_eq!(last.finish_reason, Some(FinishReason::Stop));
    assert!(
        !last
            .to_llm_value()
            .as_object()
            .unwrap()
            .contains_key("finish_reason"),
        "finish_reason was sent to the provider"
    );
}

/// A turn that asked for tools names that reason on its own message, so a long run's
/// turns can each say how they ended.
#[tokio::test]
async fn test_a_tool_call_turn_names_tool_calls() {
    use common::mock_llm::make_tool_call;

    let llm = MockLlmClient::new()
        .enqueue_tool_calls(vec![make_tool_call("c1", "test_tool", r#"{"input":"x"}"#)])
        .enqueue_text("Done!");

    let registry = MockMcpRegistry::new()
        .with_tool("test_tool", "A test tool")
        .with_response("test_tool", "tool result");

    let agent_def = AgentDef {
        mcp_servers: vec!["test_server".to_string()],
        ..minimal_agent("ToolAgent")
    };
    let agent_port = StubAgentDefPort { agent_def };
    let session_port = RecordingSessionPort::default();
    let saved = session_port.saved.clone();
    let tool_def_port = SingleEntryToolDefPort::new("test_server");
    let mcp_factory = StubMcpFactory::new(registry);

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let tools_path = dir.path().join("tools.yaml");
    std::fs::write(&tools_path, "").unwrap();
    let out_session = dir.path().join("session.json");

    run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(out_session),
            template_path: None,
            tools_file: Some(tools_path),
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await
    .expect("the run should complete");

    let session = saved.lock().unwrap().clone().expect("a session was saved");
    let tool_turn = session
        .messages
        .iter()
        .find(|m| m.tool_calls.is_some())
        .expect("a tool-call turn");
    assert_eq!(tool_turn.finish_reason, Some(FinishReason::ToolCalls));
    assert_eq!(
        session.messages.last().unwrap().finish_reason,
        Some(FinishReason::Stop)
    );
}

/// The items a dialect requires back survive the loop and reach the next request.
///
/// The loop used to rebuild each assistant message from its text and tool calls, so
/// `provider_items` and `reasoning_content` never entered the session and the next
/// request went out without them -- a thinking-mode provider answers 400 for that. This
/// drives a two-turn run and inspects the SECOND request, which is the only place the
/// loss was observable.
#[tokio::test]
async fn test_provider_items_reach_the_next_request() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common::mock_llm::make_tool_call;

    struct ReasoningLlm {
        seen: Mutex<Vec<Vec<Message>>>,
        calls: AtomicUsize,
    }

    #[async_trait]
    impl atoma::domain::ports::LlmPort for ReasoningLlm {
        async fn chat_completion(
            &self,
            _model: &str,
            messages: &[Message],
            _tools: Option<&[serde_json::Value]>,
            _extra_body: &HashMap<String, serde_json::Value>,
        ) -> Result<LlmResponse> {
            self.seen.lock().unwrap().push(messages.to_vec());
            if self.calls.fetch_add(1, Ordering::SeqCst) == 0 {
                Ok(LlmResponse {
                    session_ended: false,
                    choices: vec![LlmChoice {
                        message: Message {
                            reasoning_content: Some("Let me look.".to_string()),
                            provider_items: Some(vec![
                                serde_json::json!({ "type": "reasoning", "id": "rs_1" }),
                            ]),
                            ..Message::assistant(
                                Some("Let me check the tool."),
                                Some(vec![make_tool_call("c1", "test_tool", r#"{"input":"x"}"#)]),
                            )
                        },
                        finish_reason: Some(FinishReason::ToolCalls),
                    }],
                    usage: None,
                    request_id: None,
                })
            } else {
                Ok(LlmResponse {
                    session_ended: false,
                    choices: vec![LlmChoice {
                        message: Message::assistant(Some("Done!"), None),
                        finish_reason: Some(FinishReason::Stop),
                    }],
                    usage: None,
                    request_id: None,
                })
            }
        }
    }

    let llm = ReasoningLlm {
        seen: Mutex::new(Vec::new()),
        calls: AtomicUsize::new(0),
    };

    let registry = MockMcpRegistry::new()
        .with_tool("test_tool", "A test tool")
        .with_response("test_tool", "tool result");
    let agent_def = AgentDef {
        mcp_servers: vec!["test_server".to_string()],
        ..minimal_agent("ThinkingAgent")
    };
    let agent_port = StubAgentDefPort { agent_def };
    let session_port = StubSessionPort;
    let tool_def_port = SingleEntryToolDefPort::new("test_server");
    let mcp_factory = StubMcpFactory::new(registry);

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();
    let tools_path = dir.path().join("tools.yaml");
    std::fs::write(&tools_path, "").unwrap();

    run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: Some(tools_path),
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await
    .expect("the run should complete");

    let seen = llm.seen.lock().unwrap();
    assert_eq!(seen.len(), 2, "expected two round trips to the model");
    let assistant = seen[1]
        .iter()
        .find(|m| m.tool_calls.is_some())
        .expect("the tool-call turn should be replayed to the model");
    assert_eq!(
        assistant.reasoning_content.as_deref(),
        Some("Let me look."),
        "the reasoning was dropped before the next request"
    );
    assert!(
        assistant.provider_items.is_some(),
        "the provider items were dropped before the next request"
    );
    assert_eq!(
        assistant.content.as_ref().and_then(|c| c.as_str()),
        Some("Let me check the tool."),
        "the text a model wrote beside its tool calls was dropped"
    );
}

/// A model that loops inside one completion is cut off mid-stream.
///
/// The whole point of the circuit breaker: the loop is visible in the token stream
/// long before `max_tokens`, and the run ends on the loop rather than on the ceiling.
/// This drives it through the real inference loop, so what is tested is the wiring --
/// the detector being armed per completion, its error reaching the runner, and the
/// run ending on it -- rather than the detector alone, which has its own tests.
#[tokio::test]
async fn test_a_reasoning_loop_is_cut_off_mid_stream() {
    use atoma::domain::ports::{DeltaHandler, LlmPort};

    /// Streams a loop: one word, over and over, as a sentence each time.
    struct LoopingLlm;

    #[async_trait]
    impl LlmPort for LoopingLlm {
        async fn chat_completion(
            &self,
            _model: &str,
            _messages: &[Message],
            _tools: Option<&[serde_json::Value]>,
            _extra_body: &HashMap<String, serde_json::Value>,
        ) -> Result<LlmResponse> {
            unreachable!("the loop must be driven through the streaming path")
        }

        async fn chat_completion_streaming(
            &self,
            _model: &str,
            _messages: &[Message],
            _tools: Option<&[serde_json::Value]>,
            _extra_body: &HashMap<String, serde_json::Value>,
            on_delta: &mut DeltaHandler<'_>,
        ) -> Result<LlmResponse> {
            // Far more than the detector's window, so the threshold is reached well
            // before this would end on its own.
            for _ in 0..200 {
                on_delta("Let me write. ")?;
            }
            unreachable!("the detector must have refused a delta long before here")
        }
    }

    let llm = LoopingLlm;
    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("LoopingAgent"),
    };
    let session_port = StubSessionPort;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();

    let error = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(50),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await
    .unwrap_err();

    // Cut off by the loop, not by the iteration budget.
    assert_eq!(
        atoma::application::runner::ending_of(&error),
        "loop",
        "{error}"
    );
}

/// A loop is retried when the caller asked for it, and the run finishes.
///
/// The countermeasure's other half: a loop is a bad sample rather than a verdict, so
/// the aborted completion is discarded, a note is appended, and the turn is asked for
/// again. This drives it through the real inference loop, so what is tested is the
/// wiring -- the retry count reaching the loop, the note entering the session, and the
/// second attempt's answer being the one that is kept.
#[tokio::test]
async fn test_a_loop_is_retried_when_asked_for() {
    use atoma::domain::ports::{DeltaHandler, LlmPort};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    /// Loops on the first attempt and answers on the second.
    struct LoopsOnce {
        attempts: Arc<AtomicUsize>,
    }

    #[async_trait]
    impl LlmPort for LoopsOnce {
        async fn chat_completion(
            &self,
            _model: &str,
            _messages: &[Message],
            _tools: Option<&[serde_json::Value]>,
            _extra_body: &HashMap<String, serde_json::Value>,
        ) -> Result<LlmResponse> {
            unreachable!("driven through the streaming path")
        }

        async fn chat_completion_streaming(
            &self,
            _model: &str,
            _messages: &[Message],
            _tools: Option<&[serde_json::Value]>,
            _extra_body: &HashMap<String, serde_json::Value>,
            on_delta: &mut DeltaHandler<'_>,
        ) -> Result<LlmResponse> {
            let attempt = self.attempts.fetch_add(1, Ordering::SeqCst);
            if attempt == 0 {
                for _ in 0..200 {
                    on_delta("Let me write. ")?;
                }
                unreachable!("the detector must have refused a delta")
            }
            on_delta("Here is the answer.")?;
            Ok(LlmResponse {
                session_ended: false,
                choices: vec![LlmChoice {
                    message: Message::assistant(Some("Here is the answer."), None),
                    finish_reason: Some(FinishReason::Stop),
                }],
                usage: None,
                request_id: None,
            })
        }
    }

    let attempts = Arc::new(AtomicUsize::new(0));
    let llm = LoopsOnce {
        attempts: Arc::clone(&attempts),
    };
    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("LoopsOnceAgent"),
    };
    let session_port = StubSessionPort;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(50),
            max_runtime: None,
            stop_file: None,
            loop_retries: true,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    assert!(
        result.is_ok(),
        "the retry must let the run finish: {result:?}"
    );
    assert_eq!(
        attempts.load(Ordering::SeqCst),
        2,
        "one loop, one retry, one answer"
    );
}

/// The retry is unbounded, so the run's own ceilings are what stop it.
///
/// `--loop-retries` has no count on purpose: the run already has a clock and a stop
/// file, and a model that loops on every attempt must be stopped by one of those
/// rather than by a third ceiling guessing at the same thing. This is the wiring that
/// makes that true -- the retry loop re-checking the stop file, which it would
/// otherwise never reach, because a model that loops every time never gets back to
/// the top of an iteration where the ceilings are read.
#[tokio::test]
async fn test_a_loop_that_never_stops_is_stopped_by_the_stop_file() {
    use atoma::domain::ports::{DeltaHandler, LlmPort};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    /// Loops every time, and writes the stop file on its first attempt -- standing in
    /// for the person who sees the loop and asks for it to end.
    struct AlwaysLoops {
        attempts: Arc<AtomicUsize>,
        stop_file: std::path::PathBuf,
    }

    #[async_trait]
    impl LlmPort for AlwaysLoops {
        async fn chat_completion(
            &self,
            _model: &str,
            _messages: &[Message],
            _tools: Option<&[serde_json::Value]>,
            _extra_body: &HashMap<String, serde_json::Value>,
        ) -> Result<LlmResponse> {
            unreachable!("driven through the streaming path")
        }

        async fn chat_completion_streaming(
            &self,
            _model: &str,
            _messages: &[Message],
            _tools: Option<&[serde_json::Value]>,
            _extra_body: &HashMap<String, serde_json::Value>,
            on_delta: &mut DeltaHandler<'_>,
        ) -> Result<LlmResponse> {
            self.attempts.fetch_add(1, Ordering::SeqCst);
            std::fs::write(&self.stop_file, "").unwrap();
            for _ in 0..200 {
                on_delta("Let me write. ")?;
            }
            unreachable!("the detector must have refused a delta")
        }
    }

    let dir = tempdir().unwrap();
    let stop_file = dir.path().join("stop");
    let attempts = Arc::new(AtomicUsize::new(0));
    let llm = AlwaysLoops {
        attempts: Arc::clone(&attempts),
        stop_file: stop_file.clone(),
    };
    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("AlwaysLoopsAgent"),
    };
    let session_port = StubSessionPort;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();

    let error = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(50),
            max_runtime: None,
            stop_file: Some(stop_file),
            loop_retries: true,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await
    .unwrap_err();

    assert_eq!(
        atoma::application::runner::ending_of(&error),
        "stopped",
        "the stop file, not the loop, is what ended it: {error}"
    );
    assert_eq!(
        attempts.load(Ordering::SeqCst),
        1,
        "the first attempt looped, and the re-ask was refused before it was made"
    );
}

/// Ordinary long-form reasoning is not cut short.
///
/// The acceptance criterion that matters most, driven through the same path as the
/// test above: a completion of the kind an agent actually writes must reach its end.
#[tokio::test]
async fn test_ordinary_reasoning_is_not_cut_short() {
    use atoma::domain::ports::{DeltaHandler, LlmPort};

    const REASONING: &str = "I need to look at the failing test first. The test \
        asserts that the parser rejects a malformed header, and it is failing \
        because the parser now accepts one. Let me read the parser and see what \
        changed. The change was in the header check, which used to compare the \
        name case-sensitively and now lowercases it. That is the bug: the check \
        must stay case-sensitive for the value and case-insensitive for the name. \
        I will fix the check and run the test again to confirm.";

    struct ReasoningLlm;

    #[async_trait]
    impl LlmPort for ReasoningLlm {
        async fn chat_completion(
            &self,
            _model: &str,
            _messages: &[Message],
            _tools: Option<&[serde_json::Value]>,
            _extra_body: &HashMap<String, serde_json::Value>,
        ) -> Result<LlmResponse> {
            unreachable!("driven through the streaming path")
        }

        async fn chat_completion_streaming(
            &self,
            _model: &str,
            _messages: &[Message],
            _tools: Option<&[serde_json::Value]>,
            _extra_body: &HashMap<String, serde_json::Value>,
            on_delta: &mut DeltaHandler<'_>,
        ) -> Result<LlmResponse> {
            // A word at a time, which is how a real stream arrives.
            for word in REASONING.split_inclusive(' ') {
                on_delta(word)?;
            }
            Ok(LlmResponse {
                session_ended: false,
                choices: vec![LlmChoice {
                    message: Message::assistant(Some(REASONING), None),
                    finish_reason: Some(FinishReason::Stop),
                }],
                usage: None,
                request_id: None,
            })
        }
    }

    let llm = ReasoningLlm;
    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("ReasoningAgent"),
    };
    let session_port = StubSessionPort;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(50),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    assert!(
        result.is_ok(),
        "reasoning must not be cut short: {result:?}"
    );
}

/// content_filter finish_reason returns an error.
#[tokio::test]
async fn test_content_filter_returns_error() {
    use atoma::domain::ports::{FinishReason, LlmChoice, LlmResponse};
    use atoma::domain::session::Message;

    struct ContentFilterLlm;
    #[async_trait]
    impl atoma::domain::ports::LlmPort for ContentFilterLlm {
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
                    message: Message::assistant(Some("filtered"), None),
                    finish_reason: Some(FinishReason::ContentFilter),
                }],
                usage: None,
                request_id: None,
            })
        }
    }

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("FilterAgent"),
    };
    let session_port = StubSessionPort;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &ContentFilterLlm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    assert!(result.is_err());
    let msg = format!("{}", result.unwrap_err());
    assert!(
        msg.contains("content filter"),
        "Expected content filter error, got: {}",
        msg
    );
}

#[tokio::test]
async fn test_truncated_response_reports_length_reason() {
    struct TruncatedLlm;

    #[async_trait]
    impl atoma::domain::ports::LlmPort for TruncatedLlm {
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
                    message: Message::assistant(Some("partial"), None),
                    finish_reason: Some(FinishReason::Length),
                }],
                usage: None,
                request_id: None,
            })
        }
    }

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("TruncatedAgent"),
    };
    let session_port = StubSessionPort;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());
    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    std::fs::write(&agent_path, "").unwrap();

    let outcome = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: None,
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &TruncatedLlm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await
    .unwrap();

    assert!(matches!(
        outcome,
        RunOutcome::Completed {
            reason: CompletionReason::Length,
            ..
        }
    ));
}

#[tokio::test]
async fn test_prompt_file_is_appended_and_persisted() {
    struct RecordingLlm {
        seen_messages: Arc<Mutex<Vec<Message>>>,
    }

    #[async_trait]
    impl atoma::domain::ports::LlmPort for RecordingLlm {
        async fn chat_completion(
            &self,
            _model: &str,
            messages: &[Message],
            _tools: Option<&[serde_json::Value]>,
            _extra_body: &HashMap<String, serde_json::Value>,
        ) -> Result<LlmResponse> {
            *self.seen_messages.lock().unwrap() = messages.to_vec();

            Ok(LlmResponse {
                session_ended: false,
                choices: vec![LlmChoice {
                    message: Message::assistant(Some("Done!"), None),
                    finish_reason: Some(FinishReason::Stop),
                }],
                usage: None,
                request_id: None,
            })
        }
    }

    let seen_messages = Arc::new(Mutex::new(Vec::new()));
    let llm = RecordingLlm {
        seen_messages: seen_messages.clone(),
    };

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("ContextAgent"),
    };
    let session_port = atoma::infra::persistence::session::FileSessionAdapter;
    let tool_def_port = StubToolDefPort;
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    let in_session_path = dir.path().join("input-session.json");
    let prompt_path = dir.path().join("prompt.txt");
    let out_session_path = dir.path().join("out-session.json");
    std::fs::write(&agent_path, "").unwrap();
    std::fs::write(&prompt_path, "new prompt").unwrap();

    let mut persisted_session = Session::default();
    persisted_session
        .messages
        .push(Message::user("persistent history"));
    file_session::save(&persisted_session, &in_session_path).unwrap();

    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: Some(in_session_path),
            prompt_file: Some(prompt_path),
            out_session: Some(out_session_path.clone()),
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &session_port,
            tool_def: &tool_def_port,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut atoma::application::runner::RunFacts::default(),
    )
    .await;

    assert!(result.is_ok(), "Expected Ok, got: {:?}", result);

    let seen = seen_messages.lock().unwrap().clone();
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[0].role, "system");
    assert_eq!(
        seen[1].content.as_ref().and_then(|value| value.as_str()),
        Some("persistent history")
    );
    assert_eq!(
        seen[2].content.as_ref().and_then(|value| value.as_str()),
        Some("new prompt")
    );

    let saved = file_session::load(&out_session_path).unwrap();
    let saved_texts: Vec<&str> = saved
        .messages
        .iter()
        .filter_map(|message| message.content.as_ref().and_then(|value| value.as_str()))
        .collect();

    assert!(saved_texts.contains(&"persistent history"));
    assert!(saved_texts.contains(&"new prompt"));
    assert!(saved_texts.contains(&"Done!"));
}

// ── ACP runner integration tests ─────────────────────────────────────────────

type AcpTurnScript = Box<
    dyn FnMut(
            Vec<atoma::domain::ports::AcpPromptBlock>,
            Arc<dyn atoma::domain::ports::AcpToolHost>,
            &mut dyn atoma::domain::ports::AcpTurnObserver,
            tokio::sync::watch::Receiver<bool>,
        ) -> std::pin::Pin<
            Box<
                dyn std::future::Future<Output = Result<atoma::domain::ports::AcpTurnOutcome>>
                    + Send,
            >,
        > + Send,
>;

struct MockAcpLlm {
    scripts: Mutex<std::collections::VecDeque<AcpTurnScript>>,
    seen_resumes: Mutex<Vec<Option<atoma::domain::session::ProviderSession>>>,
    seen_servers: Mutex<Vec<Vec<atoma::domain::ports::AcpExposedServer>>>,
    exported_state: serde_json::Value,
    /// What the summarizing inference answers; `None` refuses it.
    summary: Option<String>,
}

impl MockAcpLlm {
    fn new(exported_state: serde_json::Value) -> Self {
        Self {
            scripts: Mutex::new(std::collections::VecDeque::new()),
            seen_resumes: Mutex::new(Vec::new()),
            seen_servers: Mutex::new(Vec::new()),
            exported_state,
            summary: None,
        }
    }

    fn answering_summaries(mut self, summary: &str) -> Self {
        self.summary = Some(summary.to_string());
        self
    }

    fn enqueue_turn<F, Fut>(self, mut f: F) -> Self
    where
        F: FnMut(
                Vec<atoma::domain::ports::AcpPromptBlock>,
                Arc<dyn atoma::domain::ports::AcpToolHost>,
                &mut dyn atoma::domain::ports::AcpTurnObserver,
                tokio::sync::watch::Receiver<bool>,
            ) -> Fut
            + Send
            + 'static,
        Fut: std::future::Future<Output = Result<atoma::domain::ports::AcpTurnOutcome>>
            + Send
            + 'static,
    {
        self.scripts
            .lock()
            .unwrap()
            .push_back(Box::new(move |b, h, o, c| Box::pin(f(b, h, o, c))));
        self
    }
}

struct MockAcpHandle<'a> {
    llm: &'a MockAcpLlm,
    host: Arc<dyn atoma::domain::ports::AcpToolHost>,
    resumed: bool,
}

#[async_trait]
impl atoma::domain::ports::AcpSessionHandle for MockAcpHandle<'_> {
    fn did_resume(&self) -> bool {
        self.resumed
    }

    async fn run_prompt(
        &mut self,
        prompt: Vec<atoma::domain::ports::AcpPromptBlock>,
        observer: &mut dyn atoma::domain::ports::AcpTurnObserver,
        cancel_rx: tokio::sync::watch::Receiver<bool>,
    ) -> Result<atoma::domain::ports::AcpTurnOutcome> {
        // A compaction asks the live session for its summary; it answers what the
        // summarizing inference would, and a mock that refuses those refuses this too.
        let asks_summary = prompt.iter().any(|block| {
            matches!(block, atoma::domain::ports::AcpPromptBlock::Text(t)
                if t.starts_with("This conversation is about to be compacted"))
        });
        if asks_summary {
            let summary = self
                .llm
                .summary
                .clone()
                .ok_or_else(|| anyhow::anyhow!("MockAcpLlm: summary refused"))?;
            let _ = observer.on_text_delta(&summary);
            return Ok(atoma::domain::ports::AcpTurnOutcome::Completed {
                text: summary,
                finish_reason: FinishReason::Stop,
                usage: None,
            });
        }
        let mut script = self
            .llm
            .scripts
            .lock()
            .unwrap()
            .pop_front()
            .expect("MockAcpLlm: missing queued turn");
        let outcome = script(prompt, self.host.clone(), observer, cancel_rx).await?;
        if let atoma::domain::ports::AcpTurnOutcome::Completed { text, .. } = &outcome {
            if !text.is_empty() {
                let _ = observer.on_text_delta(text);
            }
        }
        Ok(outcome)
    }

    async fn shutdown(
        self: Box<Self>,
        covered: usize,
    ) -> Option<atoma::domain::session::ProviderSession> {
        let mut st = self.llm.exported_state.clone();
        if let Some(obj) = st.as_object_mut() {
            obj.insert("covers".to_string(), serde_json::json!(covered));
        }
        Some(atoma::domain::session::ProviderSession {
            provider: "mock-acp".to_string(),
            state: st,
        })
    }
}

#[async_trait]
impl atoma::domain::ports::AcpAgentPort for MockAcpLlm {
    fn provider_name(&self) -> &'static str {
        "mock-acp"
    }

    async fn start_session(
        &self,
        spec: atoma::domain::ports::AcpSessionSpec,
        host: Arc<dyn atoma::domain::ports::AcpToolHost>,
    ) -> Result<Box<dyn atoma::domain::ports::AcpSessionHandle>> {
        self.seen_resumes
            .lock()
            .unwrap()
            .push(spec.resume_state.clone());
        self.seen_servers.lock().unwrap().push(host.servers());
        let resumed = spec
            .resume_state
            .as_ref()
            .is_some_and(|ps| ps.provider == "mock-acp");
        // SAFETY of &'a lifetime: tests keep `MockAcpLlm` alive across `run()`, so
        // transmuting the lifetime to `'static` here stays strictly inside test code.
        let static_ref: &'static MockAcpLlm = unsafe { &*(self as *const MockAcpLlm) };
        Ok(Box::new(MockAcpHandle {
            llm: static_ref,
            host,
            resumed,
        }))
    }

    async fn summarize_compaction(
        &self,
        _model: &str,
        _messages: &[Message],
    ) -> Result<LlmResponse> {
        Ok(LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message: Message::assistant(Some("summary"), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: None,
            request_id: None,
        })
    }
}

#[async_trait]
impl atoma::domain::ports::LlmPort for MockAcpLlm {
    async fn chat_completion(
        &self,
        _model: &str,
        _messages: &[Message],
        _tools: Option<&[serde_json::Value]>,
        _extra_body: &HashMap<String, serde_json::Value>,
    ) -> Result<LlmResponse> {
        let summary = self.summary.as_deref().context("unused in ACP mode")?;
        Ok(LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message: Message::assistant(Some(summary), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: None,
            request_id: None,
        })
    }

    fn as_acp_agent(&self) -> Option<&dyn atoma::domain::ports::AcpAgentPort> {
        Some(self)
    }
}

#[tokio::test]
async fn acp_session_saves_and_resumes_provider_session_across_runs() {
    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    let prompt_path = dir.path().join("prompt.txt");
    let session_path = dir.path().join("session.json");
    std::fs::write(&agent_path, "").unwrap();
    std::fs::write(&prompt_path, "next step").unwrap();

    let kept = atoma::domain::session::ProviderSession {
        provider: "mock-acp".to_string(),
        state: serde_json::json!({ "session_id": "s1", "covers": 1 }),
    };
    let mut seeded = Session::default();
    seeded.messages.push(Message::user("first turn"));
    seeded.provider_session = Some(kept.clone());
    file_session::save(&seeded, &session_path).unwrap();

    let llm = MockAcpLlm::new(serde_json::json!({ "session_id": "s1" })).enqueue_turn(
        |prompt, _host, _obs, _cancel| async move {
            assert_eq!(prompt.len(), 1);
            match &prompt[0] {
                atoma::domain::ports::AcpPromptBlock::Text(t) => {
                    assert!(t.contains("next step"), "got delta: {t}");
                    assert!(
                        !t.contains("first turn"),
                        "resumed session shouldn't replay covered msg: {t}"
                    );
                }
                _ => panic!("expected text prompt"),
            }
            Ok(atoma::domain::ports::AcpTurnOutcome::Completed {
                text: "Done!".into(),
                finish_reason: FinishReason::Stop,
                usage: None,
            })
        },
    );

    let agent_port = StubAgentDefPort {
        agent_def: minimal_agent("AcpSessionAgent"),
    };
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());
    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: Some(session_path.clone()),
            prompt_file: Some(prompt_path),
            out_session: Some(session_path.clone()),
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &atoma::infra::persistence::session::FileSessionAdapter,
            tool_def: &StubToolDefPort,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut RunFacts::default(),
    )
    .await;
    assert!(result.is_ok(), "Expected Ok, got: {:?}", result);
    assert_eq!(llm.seen_resumes.lock().unwrap().as_slice(), &[Some(kept)]);

    let saved = file_session::load(&session_path).unwrap();
    let saved_state = saved.provider_state("mock-acp").unwrap();
    assert_eq!(saved_state["covers"], 3);
}

struct CustomMcpFactory<T>(Mutex<Option<T>>);

impl<T> CustomMcpFactory<T> {
    fn new(tools: T) -> Self {
        Self(Mutex::new(Some(tools)))
    }
}

#[async_trait]
impl<T: ToolPort + 'static> McpFactory for CustomMcpFactory<T> {
    async fn build(&self, _defs: &[ToolDef]) -> Result<Box<dyn ToolPort>> {
        Ok(Box::new(
            self.0
                .lock()
                .unwrap()
                .take()
                .expect("CustomMcpFactory::build called once"),
        ))
    }
}

#[tokio::test]
async fn acp_parallel_tool_calls_run_concurrently_and_session_ends_beats_loop() {
    struct EndingToolPort {
        barrier: Arc<tokio::sync::Barrier>,
    }

    #[async_trait]
    impl ToolPort for EndingToolPort {
        fn tool_definitions(&self) -> Vec<serde_json::Value> {
            vec![
                serde_json::json!({"type":"function","function":{"name":"srv__a","description":"a","parameters":{"type":"object"}}}),
                serde_json::json!({"type":"function","function":{"name":"srv__finish","description":"finish","parameters":{"type":"object"}}}),
            ]
        }
        fn server_for(&self, name: &str) -> Option<String> {
            name.starts_with("srv__").then(|| "srv".to_string())
        }
        async fn call_tool(
            &self,
            _agent: &str,
            name: &str,
            _args: &serde_json::Value,
        ) -> Result<atoma::domain::ports::ToolCallResult> {
            self.barrier.wait().await;
            Ok(atoma::domain::ports::ToolCallResult {
                content: format!("ran {name}"),
                images: Vec::new(),
                session_ends: name == "srv__finish",
                answer_len: None,
                server: Some("srv".to_string()),
            })
        }
    }

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    let tools_path = dir.path().join("tools.yaml");
    let session_path = dir.path().join("session.json");
    std::fs::write(&agent_path, "").unwrap();
    std::fs::write(&tools_path, "").unwrap();

    let barrier = Arc::new(tokio::sync::Barrier::new(2));
    let mcp_factory = CustomMcpFactory::new(EndingToolPort { barrier });

    let llm = MockAcpLlm::new(serde_json::json!({})).enqueue_turn(
        |_prompt, host, _obs, cancel_rx| async move {
            let args = serde_json::json!({});
            let (r1, r2) = tokio::join!(
                host.call_tool("srv__a", &args),
                host.call_tool("srv__finish", &args),
            );
            assert!(!r1.is_error && !r2.is_error);
            host.on_response_flushed(1);
            assert!(
                !*cancel_rx.borrow(),
                "must NOT cancel before all in-flight finish"
            );
            host.on_response_flushed(0);
            assert!(
                *cancel_rx.borrow(),
                "must cancel once final in-flight flushes"
            );
            Ok(atoma::domain::ports::AcpTurnOutcome::Interrupted {
                text: "ignored after session_ends".into(),
                usage: None,
            })
        },
    );

    let mut facts = RunFacts::default();
    let outcome = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(session_path.clone()),
            template_path: None,
            tools_file: Some(tools_path),
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &StubAgentDefPort {
                agent_def: AgentDef {
                    mcp_servers: vec!["srv".to_string()],
                    ..minimal_agent("ParallelAcpAgent")
                },
            },
            session: &atoma::infra::persistence::session::FileSessionAdapter,
            tool_def: &SingleEntryToolDefPort::new("srv"),
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut facts,
    )
    .await;

    assert!(
        matches!(outcome, Ok(RunOutcome::SessionEnded)),
        "got {outcome:?}"
    );
    assert_eq!(facts.server_calls["srv"]["srv__a"], 1);
    assert_eq!(facts.server_calls["srv"]["srv__finish"], 1);

    // Check advertised external server tools did NOT carry double prefix.
    let srv_tools = llm.seen_servers.lock().unwrap()[0]
        .iter()
        .find(|s| s.server_name.as_deref() == Some("srv"))
        .expect("srv group exposed")
        .tools
        .iter()
        .map(|t| t.advertised_name.clone())
        .collect::<Vec<_>>();
    assert_eq!(srv_tools, vec!["a".to_string(), "finish".to_string()]);

    // Verify atomic non-interleaved pairing in saved session.
    let saved = file_session::load(&session_path).unwrap();
    let roles: Vec<&str> = saved.messages.iter().map(|m| m.role.as_str()).collect();
    assert_eq!(
        roles,
        vec!["system", "assistant", "tool", "assistant", "tool"]
    );
}

#[tokio::test]
async fn acp_vision_false_withholds_images_from_cli_but_stores_them_in_session() {
    struct ImageToolPort;
    #[async_trait]
    impl ToolPort for ImageToolPort {
        fn tool_definitions(&self) -> Vec<serde_json::Value> {
            vec![
                serde_json::json!({"type":"function","function":{"name":"cam__snap","description":"snap","parameters":{"type":"object"}}}),
            ]
        }
        fn server_for(&self, name: &str) -> Option<String> {
            (name == "cam__snap").then(|| "cam".to_string())
        }
        async fn call_tool(
            &self,
            _agent: &str,
            _name: &str,
            _args: &serde_json::Value,
        ) -> Result<atoma::domain::ports::ToolCallResult> {
            Ok(atoma::domain::ports::ToolCallResult {
                content: "snapshot taken".to_string(),
                images: vec![
                    serde_json::json!({"type":"image","data":"QUFB","mimeType":"image/png"}),
                ],
                session_ends: false,
                answer_len: None,
                server: Some("cam".to_string()),
            })
        }
    }

    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    let tools_path = dir.path().join("tools.yaml");
    let session_path = dir.path().join("session.json");
    std::fs::write(&agent_path, "").unwrap();
    std::fs::write(&tools_path, "").unwrap();

    let llm = MockAcpLlm::new(serde_json::json!({})).enqueue_turn(
        |_prompt, host, _obs, _cancel| async move {
            let res = host.call_tool("cam__snap", &serde_json::json!({})).await;
            assert!(
                res.images.is_empty(),
                "CLI must not receive images when vision=false"
            );
            assert!(
                res.content.contains("vision: true"),
                "notice missing: {}",
                res.content
            );
            Ok(atoma::domain::ports::AcpTurnOutcome::Completed {
                text: "done".into(),
                finish_reason: FinishReason::Stop,
                usage: None,
            })
        },
    );

    let outcome = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(session_path.clone()),
            template_path: None,
            tools_file: Some(tools_path),
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &StubAgentDefPort {
                agent_def: AgentDef {
                    mcp_servers: vec!["cam".to_string()],
                    ..minimal_agent("NoVisionAcpAgent")
                },
            },
            session: &atoma::infra::persistence::session::FileSessionAdapter,
            tool_def: &SingleEntryToolDefPort::new("cam"),
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &CustomMcpFactory::new(ImageToolPort),
        },
        &mut RunFacts::default(),
    )
    .await;
    assert!(outcome.is_ok(), "{outcome:?}");

    let saved = file_session::load(&session_path).unwrap();
    let tool_msg = saved.messages.iter().find(|m| m.role == "tool").unwrap();
    let blocks = tool_msg.content.as_ref().unwrap().as_array().unwrap();
    assert_eq!(blocks[1]["type"], "image");
    assert_eq!(blocks[1]["data"], "QUFB");
}

/// #260: the summary failing in the ACP loop is the `context_limit` soft stop, not a
/// `failed` run. The mock's `chat_completion` bails, which is the summarizing inference
/// failing.
#[tokio::test]
async fn acp_summary_failure_ends_as_context_limit() {
    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    let prompt_path = dir.path().join("prompt.txt");
    std::fs::write(&agent_path, "").unwrap();
    std::fs::write(&prompt_path, "go").unwrap();

    let llm = MockAcpLlm::new(serde_json::json!({ "session_id": "s1" })).enqueue_turn(
        |_prompt, _host, obs, _cancel| {
            obs.on_context_usage(500_000);
            async move {
                Ok(atoma::domain::ports::AcpTurnOutcome::Completed {
                    text: "partial".into(),
                    finish_reason: FinishReason::Stop,
                    usage: None,
                })
            }
        },
    );

    let mut agent = minimal_agent("AcpBudgetAgent");
    agent.context_limit = Some(1_000);
    let agent_port = StubAgentDefPort { agent_def: agent };
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());
    let mut facts = RunFacts::default();
    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: Some(prompt_path),
            out_session: None,
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &atoma::infra::persistence::session::FileSessionAdapter,
            tool_def: &StubToolDefPort,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut facts,
    )
    .await;
    assert!(result.is_err());
    assert_eq!(facts.ended_because, "context_limit");
}

/// #299, ACP: a turn that reports a prompt past the 80% trigger but under the window
/// (45k of 50k) asks for a compaction, the summary is refused, and the run still
/// completes. Before the fix the refusal ended the run as the context-limit stop.
#[tokio::test]
async fn acp_refused_compaction_below_the_window_does_not_end_the_run() {
    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    let prompt_path = dir.path().join("prompt.txt");
    let session_path = dir.path().join("session.json");
    std::fs::write(&agent_path, "").unwrap();
    std::fs::write(&prompt_path, "next step").unwrap();

    // 20 messages of 4,000 characters: more than the recent window (a third of
    // 50k tokens), so a compaction has something to summarize, and the summary is
    // the request the mock refuses.
    let mut seeded = Session::default();
    for i in 0..20 {
        seeded
            .messages
            .push(Message::user(&format!("turn {i}: {}", "x".repeat(4_000))));
    }
    file_session::save(&seeded, &session_path).unwrap();

    let llm = MockAcpLlm::new(serde_json::json!({ "session_id": "s1" })).enqueue_turn(
        |_prompt, _host, observer, _cancel| {
            // Reported before the future is built: the observer is only borrowed here.
            observer.on_context_usage(45_000);
            async move {
                Ok(atoma::domain::ports::AcpTurnOutcome::Completed {
                    text: "Done!".into(),
                    finish_reason: FinishReason::Stop,
                    usage: None,
                })
            }
        },
    );

    let mut agent = minimal_agent("AcpBudgetAgent");
    agent.context_limit = Some(50_000);
    let agent_port = StubAgentDefPort { agent_def: agent };
    let mcp_factory = StubMcpFactory::new(MockMcpRegistry::new());
    let mut facts = RunFacts::default();
    let result = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: Some(session_path.clone()),
            prompt_file: Some(prompt_path),
            out_session: Some(session_path.clone()),
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &agent_port,
            session: &atoma::infra::persistence::session::FileSessionAdapter,
            tool_def: &StubToolDefPort,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        &mut facts,
    )
    .await;
    assert!(
        result.is_ok(),
        "a refused compaction below the window must not end the run: {:?}",
        result
    );
    assert_eq!(
        facts.compactions, 0,
        "the summary was refused, so nothing was compacted"
    );
}

// ── #299: a refused compaction in the middle of an ACP turn ──────────────────

/// Runs one ACP session that is over its budget (the summary is refused unless the mock
/// was told to answer it), and returns the run's outcome and facts.
async fn run_refused_budget_acp(
    llm: &MockAcpLlm,
    tool: impl ToolPort + 'static,
    session_path: &Path,
    facts: &mut RunFacts,
) -> Result<atoma::application::runner::RunOutcome> {
    let dir = session_path.parent().unwrap();
    let agent_path = dir.join("agent.md");
    let prompt_path = dir.join("prompt.txt");
    std::fs::write(&agent_path, "").unwrap();
    std::fs::write(&prompt_path, "next step").unwrap();
    // 20 messages of 4,000 characters: more than the recent window (a third of 50k
    // tokens), so a compaction has something to summarize, and the summary is refused.
    let mut seeded = Session::default();
    for i in 0..20 {
        seeded
            .messages
            .push(Message::user(&format!("turn {i}: {}", "x".repeat(4_000))));
    }
    file_session::save(&seeded, session_path).unwrap();

    let tools_path = dir.join("tools.yaml");
    std::fs::write(&tools_path, "").unwrap();
    let mut agent = minimal_agent("AcpCutAgent");
    agent.mcp_servers = vec!["srv".to_string()];
    agent.context_limit = Some(50_000);
    let agent_port = StubAgentDefPort { agent_def: agent };
    let mcp_factory = CustomMcpFactory::new(tool);
    run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: Some(session_path.to_path_buf()),
            prompt_file: Some(prompt_path),
            out_session: Some(session_path.to_path_buf()),
            template_path: None,
            tools_file: Some(tools_path),
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm,
            agent_def: &agent_port,
            session: &atoma::infra::persistence::session::FileSessionAdapter,
            tool_def: &SingleEntryToolDefPort::new("srv"),
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &mcp_factory,
        },
        facts,
    )
    .await
}

/// A turn that calls a tool, then is cut for the budget before it answers. The summary
/// is refused, so the run must resume the cut turn: no "empty response" re-ask may enter
/// the conversation, the second turn is not cut again, and the run completes.
#[tokio::test]
async fn acp_turn_cut_after_a_tool_call_resumes_when_its_compaction_is_refused() {
    struct OneToolPort;
    #[async_trait]
    impl ToolPort for OneToolPort {
        fn tool_definitions(&self) -> Vec<serde_json::Value> {
            vec![
                serde_json::json!({"type":"function","function":{"name":"srv__a","description":"a","parameters":{"type":"object"}}}),
            ]
        }
        fn server_for(&self, name: &str) -> Option<String> {
            name.starts_with("srv__").then(|| "srv".to_string())
        }
        async fn call_tool(
            &self,
            _agent: &str,
            name: &str,
            _args: &serde_json::Value,
        ) -> Result<atoma::domain::ports::ToolCallResult> {
            Ok(atoma::domain::ports::ToolCallResult {
                content: format!("ran {name}"),
                images: Vec::new(),
                session_ends: false,
                answer_len: None,
                server: Some("srv".to_string()),
            })
        }
    }

    let dir = tempdir().unwrap();
    let session_path = dir.path().join("session.json");
    let llm = MockAcpLlm::new(serde_json::json!({}))
        .enqueue_turn(|_prompt, host, observer, _cancel| {
            // The measurement that asks for a compaction, then the cut once the tool
            // has run and the response is flushed.
            observer.on_context_usage(45_000);
            async move {
                let _ = host.call_tool("srv__a", &serde_json::json!({})).await;
                host.on_response_flushed(0);
                Ok(atoma::domain::ports::AcpTurnOutcome::Interrupted {
                    text: String::new(),
                    usage: None,
                })
            }
        })
        .enqueue_turn(|prompt, host, observer, cancel_rx| {
            // Under the window again: the measurement must not cut this turn. The cut
            // is observed through the cancel channel, as the real host would send it.
            observer.on_context_usage(45_000);
            host.on_response_flushed(0);
            async move {
                // The summary turn ran before the refusal, so the session was started
                // again: the stored history comes first and the continuation note last.
                match prompt.last() {
                    Some(atoma::domain::ports::AcpPromptBlock::Text(t)) => assert!(
                        t.contains("cut off"),
                        "the cut turn must be resumed with the continuation prompt, got: {t}"
                    ),
                    _ => panic!("expected a text prompt"),
                }
                let cut = *cancel_rx.borrow();
                Ok(if cut {
                    atoma::domain::ports::AcpTurnOutcome::Interrupted {
                        text: String::new(),
                        usage: None,
                    }
                } else {
                    atoma::domain::ports::AcpTurnOutcome::Completed {
                        text: "All done".into(),
                        finish_reason: FinishReason::Stop,
                        usage: None,
                    }
                })
            }
        });

    let mut facts = RunFacts::default();
    let result = run_refused_budget_acp(&llm, OneToolPort, &session_path, &mut facts).await;
    assert!(
        result.is_ok(),
        "the run must continue past the refusal: {:?}",
        result
    );
    assert_eq!(facts.compactions, 0, "the summary was refused");

    let saved = file_session::load(&session_path).unwrap();
    let text = |m: &Message| {
        m.content
            .as_ref()
            .and_then(|c| c.as_str())
            .unwrap_or("")
            .to_string()
    };
    assert!(
        saved
            .messages
            .iter()
            .all(|m| !text(m).contains("an empty response")),
        "a re-ask for an empty response entered the conversation"
    );
    assert_eq!(
        saved
            .messages
            .iter()
            .filter(|m| text(m) == "All done")
            .count(),
        1,
        "the finished answer is stored once"
    );
}

/// A finished turn whose compaction is refused: its text is stored once, not twice (the
/// budget path must not flush it and then let the answer path save it again).
#[tokio::test]
async fn acp_finished_turn_whose_compaction_is_refused_stores_its_text_once() {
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
            _agent: &str,
            _name: &str,
            _args: &serde_json::Value,
        ) -> Result<atoma::domain::ports::ToolCallResult> {
            anyhow::bail!("no tools in this test")
        }
    }

    let dir = tempdir().unwrap();
    let session_path = dir.path().join("session.json");
    let llm =
        MockAcpLlm::new(serde_json::json!({})).enqueue_turn(|_prompt, _host, observer, _cancel| {
            observer.on_context_usage(45_000);
            async move {
                Ok(atoma::domain::ports::AcpTurnOutcome::Completed {
                    text: "final answer".into(),
                    finish_reason: FinishReason::Stop,
                    usage: None,
                })
            }
        });

    let mut facts = RunFacts::default();
    let result = run_refused_budget_acp(&llm, NoTools, &session_path, &mut facts).await;
    assert!(result.is_ok(), "the run must complete: {:?}", result);

    let saved = file_session::load(&session_path).unwrap();
    let stored = saved
        .messages
        .iter()
        .filter(|m| m.content.as_ref().and_then(|c| c.as_str()) == Some("final answer"))
        .count();
    assert_eq!(stored, 1, "the finished turn's text is stored once");
}

/// #299, ACP: the turn is cut after a tool returned a picture, with the prompt measured
/// past the window (60k of 50k). A picture is not as large as its encoding, so the
/// session is compacted and the work goes on in a fresh turn.
#[tokio::test]
async fn acp_picture_result_does_not_stop_a_measured_overflow() {
    let dir = tempdir().unwrap();
    let session_path = dir.path().join("session.json");
    let llm = MockAcpLlm::new(serde_json::json!({}))
        .answering_summaries("the work so far")
        .enqueue_turn(|_prompt, host, observer, _cancel| {
            observer.on_context_usage(60_000);
            async move {
                let _ = host.call_tool("srv__a", &serde_json::json!({})).await;
                host.on_response_flushed(0);
                Ok(atoma::domain::ports::AcpTurnOutcome::Interrupted {
                    text: String::new(),
                    usage: None,
                })
            }
        })
        .enqueue_turn(|_prompt, _host, _observer, _cancel| async move {
            Ok(atoma::domain::ports::AcpTurnOutcome::Completed {
                text: "All done".into(),
                finish_reason: FinishReason::Stop,
                usage: None,
            })
        });
    let tools = MockMcpRegistry::new()
        .with_tool("srv__a", "a")
        .with_response("srv__a", "a screenshot")
        .with_image("srv__a", 200_000);

    let mut facts = RunFacts::default();
    let result = run_refused_budget_acp(&llm, tools, &session_path, &mut facts).await;
    assert!(
        result.is_ok(),
        "a picture must not stop the run: {:?}",
        result
    );
    assert_eq!(facts.compactions, 1);
}

/// #318: the first prompt to the fresh session after a compaction carries the summary and
/// the kept turns, not only the continuation sentence.
#[tokio::test]
async fn acp_prompt_after_a_compaction_carries_the_summary() {
    let dir = tempdir().unwrap();
    let session_path = dir.path().join("session.json");
    let prompts_after: Arc<Mutex<Vec<String>>> = Arc::default();
    let recorded = prompts_after.clone();
    let llm = MockAcpLlm::new(serde_json::json!({}))
        .answering_summaries("the work so far")
        .enqueue_turn(|_prompt, host, observer, _cancel| {
            observer.on_context_usage(60_000);
            async move {
                let _ = host.call_tool("srv__a", &serde_json::json!({})).await;
                host.on_response_flushed(0);
                Ok(atoma::domain::ports::AcpTurnOutcome::Interrupted {
                    text: String::new(),
                    usage: None,
                })
            }
        })
        .enqueue_turn(move |prompt, _host, _observer, _cancel| {
            recorded.lock().unwrap().push(format!("{prompt:?}"));
            async move {
                Ok(atoma::domain::ports::AcpTurnOutcome::Completed {
                    text: "All done".into(),
                    finish_reason: FinishReason::Stop,
                    usage: None,
                })
            }
        });
    let tools = MockMcpRegistry::new()
        .with_tool("srv__a", "a")
        .with_response("srv__a", "a screenshot");

    let mut facts = RunFacts::default();
    let result = run_refused_budget_acp(&llm, tools, &session_path, &mut facts).await;
    assert!(result.is_ok(), "the run must complete: {:?}", result);
    assert_eq!(facts.compactions, 1);

    let prompts = prompts_after.lock().unwrap();
    assert_eq!(prompts.len(), 1, "one prompt after the compaction");
    assert!(
        prompts[0].contains("the work so far"),
        "the fresh session must be told the summary, got: {}",
        prompts[0]
    );
    assert!(
        !prompts[0].contains("Continue from the compacted summary above."),
        "the bare continuation sentence is what this fixes"
    );
}

/// #318: the compaction at the top of the loop, between turns, sends the fresh session the
/// summary too. The first turn finishes empty after measuring 60k of a 50k window, so no
/// cut happens: the measurement is what asks for the compaction, on the next pass round.
#[tokio::test]
async fn acp_prompt_after_a_between_turns_compaction_carries_the_summary() {
    let dir = tempdir().unwrap();
    let session_path = dir.path().join("session.json");
    let prompts_after: Arc<Mutex<Vec<String>>> = Arc::default();
    let recorded = prompts_after.clone();
    let llm = MockAcpLlm::new(serde_json::json!({}))
        .answering_summaries("the work so far")
        .enqueue_turn(|_prompt, _host, _observer, _cancel| async move {
            Ok(atoma::domain::ports::AcpTurnOutcome::Completed {
                text: String::new(),
                finish_reason: FinishReason::Stop,
                usage: Some(atoma::domain::ports::LlmUsage {
                    prompt_tokens: 60_000,
                    ..Default::default()
                }),
            })
        })
        .enqueue_turn(move |prompt, _host, _observer, _cancel| {
            recorded.lock().unwrap().push(format!("{prompt:?}"));
            async move {
                Ok(atoma::domain::ports::AcpTurnOutcome::Completed {
                    text: "All done".into(),
                    finish_reason: FinishReason::Stop,
                    usage: None,
                })
            }
        });

    let mut facts = RunFacts::default();
    let result =
        run_refused_budget_acp(&llm, MockMcpRegistry::new(), &session_path, &mut facts).await;
    assert!(result.is_ok(), "the run must complete: {:?}", result);
    assert_eq!(facts.compactions, 1);

    let prompts = prompts_after.lock().unwrap();
    assert_eq!(prompts.len(), 1, "one prompt after the compaction");
    assert!(
        prompts[0].contains("the work so far"),
        "the fresh session must be told the summary, got: {}",
        prompts[0]
    );
}

/// #303: after an atoma tool call the answer is what the runner gathered from the stream,
/// so a round boundary with no atoma tool call in it must still start a new line.
#[tokio::test]
async fn acp_answer_after_a_foreign_tool_call_starts_on_its_own_line() {
    let dir = tempdir().unwrap();
    let agent_path = dir.path().join("agent.md");
    let session_path = dir.path().join("session.json");
    std::fs::write(&agent_path, "").unwrap();

    let llm = MockAcpLlm::new(serde_json::json!({})).enqueue_turn(|_prompt, host, obs, _cancel| {
        // The observer cannot move into the future, so the stream is played around an
        // atoma tool call that completes immediately.
        futures_util::FutureExt::now_or_never(host.call_tool("read", &serde_json::json!({})))
            .expect("the mock tool answers without waiting");
        let _ = obs.on_text_delta("前の文。");
        obs.on_model_round_started();
        let _ = obs.on_text_delta("回答");
        async move {
            Ok(atoma::domain::ports::AcpTurnOutcome::Completed {
                // Empty so the mock handle streams nothing further.
                text: String::new(),
                finish_reason: FinishReason::Stop,
                usage: None,
            })
        }
    });

    let outcome = run(
        RunSettings {
            agent_def_path: agent_path,
            in_session: None,
            prompt_file: None,
            out_session: Some(session_path.clone()),
            template_path: None,
            tools_file: None,
            skills_dir: None,
            max_iterations: Some(10),
            max_runtime: None,
            stop_file: None,
            loop_retries: false,
        },
        RunDeps {
            llm: &llm,
            agent_def: &StubAgentDefPort {
                agent_def: minimal_agent("AcpRoundBreakAgent"),
            },
            session: &atoma::infra::persistence::session::FileSessionAdapter,
            tool_def: &StubToolDefPort,
            skill: &atoma::infra::persistence::skill::FileSkillAdapter,
            template: &atoma::infra::template::FileTemplateAdapter,
            mcp_factory: &StubMcpFactory::new(MockMcpRegistry::new()),
        },
        &mut RunFacts::default(),
    )
    .await;
    assert!(outcome.is_ok(), "{outcome:?}");

    let saved = file_session::load(&session_path).unwrap();
    let answer = saved.messages.last().unwrap();
    assert_eq!(answer.role, "assistant");
    assert_eq!(
        answer.content.as_ref().and_then(|c| c.as_str()),
        Some("前の文。\n\n回答")
    );
}
