//! Agent runner — orchestrates agent definition loading, session management,
//! MCP connection, and the inference loop.

mod execution;
mod report;

use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::application::tools::RuntimeTools;
use crate::domain::ports::{
    AgentDefPort, LlmPort, McpFactory, PromptContext, SessionPort, SkillPort, TemplatePort,
    ToolDefPort, ToolPort,
};
use crate::domain::session::{
    answer_unanswered_tool_calls, Message, Session, TOOL_CALL_UNANSWERED,
};
use crate::domain::skill::{carried_load_skill_tool, SkillCatalog, LOAD_SKILL_TOOL};
use crate::domain::tool::{unknown_server_message, ToolDef};
use crate::domain::tool_loop::LoopVerdict;

// The sentinel types stay unexported on purpose. `is_soft_stop` is the whole
// question anyone outside asks about them, and exporting the types invites each
// caller to answer it again with its own `downcast_ref` -- which is how one of the
// two callers came to know about only one ceiling.
use serde_json::Value;

// The one table of deliberate stops and the ending each is recorded as lives
// beside the types (`execution::soft_stop_ending`). `ending_of` reads it rather
// than downcasting again: two chains were how the context budget got a soft stop
// without an ending, and a run that stopped for its context was recorded as
// `failed`.

pub use execution::{inference_loop, is_soft_stop, CompletionReason, InferenceResult};
pub use report::{envelope, RunFacts, RunOutcome};

// ── Bundled parameter structs ────────────────────────────────────────────────

/// User-supplied settings for a single `run` invocation.
pub struct RunSettings {
    pub agent_def_path: PathBuf,
    pub in_session: Option<PathBuf>,
    pub prompt_file: Option<PathBuf>,
    pub out_session: Option<PathBuf>,
    pub template_path: Option<PathBuf>,
    pub tools_file: Option<PathBuf>,
    pub skills_dir: Option<PathBuf>,
    /// A ceiling on turns, if the caller asked for one. `None` is unbounded.
    pub max_iterations: Option<u32>,
    /// A ceiling on wall-clock time, if the caller asked for one. `None` is unbounded.
    pub max_runtime: Option<Duration>,
    /// A path whose existence means "stop at the next iteration", if the caller wants
    /// to be able to say so. `None` is a run nothing outside it can interrupt.
    ///
    /// Not read from `atoma.toml`, unlike the two ceilings: a path that is fixed in
    /// configuration is a path that might already exist when a run starts, which would
    /// stop every run immediately. It belongs to one invocation.
    pub stop_file: Option<PathBuf>,
    /// Whether a completion cut off for repeating itself is re-asked.
    ///
    /// `false` -- the default -- means the run ends on the loop, which is what the
    /// countermeasure did before this existed. `true` means the loop is treated as a
    /// bad sample rather than a verdict: the aborted completion is discarded, a message
    /// telling the model what happened is appended, and the turn is asked for again.
    ///
    /// Unbounded, and that is deliberate. The run already has two ceilings --
    /// `max_runtime` and `stop_file` -- and the retry loop re-checks both before each
    /// re-ask, so a model that loops on every attempt is stopped by the clock or by a
    /// person. A count here would be a third ceiling guessing at the same thing.
    ///
    /// It also gates the tool-loop guard's one recovery note: with it, a run the guard
    /// catches going round is told what it is repeating and continues once. See
    /// `MAX_LOOP_RECOVERIES`.
    pub loop_retries: bool,
}

/// External dependencies (ports) required by the runner.
pub struct RunDeps<'a> {
    pub llm: &'a dyn LlmPort,
    pub agent_def: &'a dyn AgentDefPort,
    pub session: &'a dyn SessionPort,
    pub tool_def: &'a dyn ToolDefPort,
    pub skill: &'a dyn SkillPort,
    pub mcp_factory: &'a dyn McpFactory,
    pub template: &'a dyn TemplatePort,
}

/// Write the session out, whatever ended the run.
///
/// Repaired first. A tool call with no result is a conversation every provider refuses,
/// so writing one would produce a session that cannot be resumed and an error, later,
/// that says nothing about why. `execute_tool_calls` no longer leaves one; this is here
/// because a path we have not thought of would otherwise reach the disk.
///
/// Nothing here fails the run. It is called on a path that is already reporting
/// something, and a failure to save is a second problem rather than a replacement for
/// the first.
const RUNS_KEY: &str = "atoma_runs";

/// What a run leaves behind about itself, appended to the session it saved.
///
/// A session records what was said and nothing about the saying of it. That gap is why a
/// delivery template measuring its own agents can count tools and skills but not how long
/// anything took or why it stopped -- and the second is the more useful, because every
/// ending except a finished one is a mechanism giving up.
///
/// Appended rather than replaced: a session is resumed, so one file holds several runs
/// and the interesting questions are about the sequence. The whole array is rewritten on
/// each save, which is what delta compression is good at.
///
/// Beside `metadata` rather than inside it, because `metadata` is whatever the caller put
/// there and this is atoma's own.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct RunRecord {
    /// RFC 3339, UTC. When the run began, not when the job did -- atoma cannot see the
    /// queue it waited in, and a number that silently mixed the two would be worse than
    /// no number at all.
    pub started: String,
    pub ended: String,
    /// Whole seconds. Derivable from the two above and written anyway: every reader wants
    /// it, and every reader computing it is a place to get it wrong.
    pub seconds: u64,
    /// How the run ended, in the terms the runner decides them.
    ///
    /// `completed` is the only one that is not a mechanism giving up. `iterations`,
    /// `runtime`, `stopped`, `context_limit` and `loop` are the deliberate stops;
    /// `failed` is everything else, including a provider hanging up.
    ///
    /// Two endings are `completed`: the agent returning text, and a tool ending the
    /// session — which is how a run that opened a pull request ends. The second used to
    /// be recorded as nothing at all, so this list held the failures and the
    /// interruptions and left out the successes, and every rate taken over it was taken
    /// over the wrong population.
    pub ended_because: String,
    /// Messages in the session when it was saved: the cheapest proxy for how much work
    /// the run did. See `compactions` for the other size fact.
    #[serde(default)]
    pub messages: usize,
    /// How many times this run replaced the session with its compacted form (#12).
    ///
    /// Zero is the ordinary run. A session carrying compactions in its history tells
    /// a resumed run -- and a person reading it -- that the summary near the top is
    /// load-bearing: it replaced messages nobody can read anymore, and the archive
    /// of them, if one was made, lives wherever the embedder's hook put it.
    #[serde(default)]
    pub compactions: usize,
    /// Inferences this run made -- round trips to the model, which is what a run waits
    /// on and what it is billed for.
    ///
    /// `messages` was the only size here and is a poor stand-in: it counts tool results
    /// too, so a run that asks for two tools per turn looks larger than one that asks
    /// for one, having waited the same number of times. Answering `how long does a
    /// round trip take here` meant parsing `Inference iteration N` out of a workflow
    /// log, which is not a thing a report should need.
    ///
    /// Counted by the inference loop as each round trip returns and carried down to this
    /// record. It used to be derived here instead, from the previous run's `messages`
    /// value as written on disk, which recorded zero -- silently -- for any embedder
    /// that compacts or prunes a session's history between runs. A round trip that came
    /// back empty and was re-requested counts: it was waited on and it was billed.
    ///
    /// `#[serde(default)]` because sessions written before this field exists are read
    /// back, and zero is the honest answer for a run that never recorded it.
    #[serde(default)]
    pub iterations: usize,
    /// Which tools each MCP server was asked for, and how many times.
    ///
    /// `server -> tool -> calls`. The one thing a session cannot be asked afterwards:
    /// a tool reaches the model under its own bare name, so the server that answered is
    /// gone from the transcript by the time anything reads it. `unprefixed` is what makes
    /// that true, and it is also what makes this necessary -- two servers may offer
    /// `read`, and a reader deciding whether a server is ever used needs the server.
    ///
    /// Counted where the calls are made, like `iterations`, and for the same reason: a
    /// run that ends by failing still made the calls it made.
    ///
    /// `#[serde(default)]` for the sessions written before it existed. An empty map is
    /// the honest answer there -- it says nothing was recorded, which is true, rather
    /// than claiming no server was called.
    #[serde(default)]
    pub server_calls: BTreeMap<String, BTreeMap<String, usize>>,
    /// The loop guard's verdict, when this run was stopped by it (#35).
    ///
    /// `ended_because` says the run stopped; this says what it was repeating and where
    /// in the run it was. `#[serde(default)]` for the sessions written before it
    /// existed, where `None` is the honest answer: nothing was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loop_abort: Option<LoopVerdict>,
    /// How many loop-guard recovery notes this run was handed (#45).
    ///
    /// Zero on an ordinary run and on a run the guard stopped without offering one. A
    /// run that was caught, told, and went on is one this number counts and `loop_abort`
    /// does not; `#[serde(default)]` for the sessions written before it existed, where
    /// zero is the honest answer.
    #[serde(default)]
    pub loop_recoveries: u8,
}

/// Append this run to the session's own record of its runs.
///
/// Never fails the save. A session that could not be described is still a session worth
/// keeping, and this runs immediately before a run that may already be failing writes
/// whatever it reached.
///
/// Every field comes out of the `RunFacts` the envelope is also built from, so the
/// history and the machine-readable output are the same measurement written twice rather
/// than two measurements that can disagree. This record is no longer the only channel:
/// it is the per-run history, which is what a resumed session needs and what a single
/// run's envelope cannot be.
fn record_run(session: &mut Session, facts: &RunFacts) {
    let mut runs: Vec<Value> = session
        .extra
        .get(RUNS_KEY)
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default();

    // `iterations` is counted where the round trips are made, not derived here.
    // `inference_loop` says what it used to be derived from and why that was wrong.
    let record = RunRecord {
        started: facts.started.clone(),
        ended: facts.ended.clone(),
        seconds: facts.seconds,
        ended_because: facts.ended_because.to_string(),
        messages: session.messages.len(),
        compactions: facts.compactions,
        iterations: facts.iterations,
        server_calls: facts.server_calls.clone(),
        loop_abort: facts.loop_abort.clone(),
        loop_recoveries: facts.loop_recoveries,
    };
    match serde_json::to_value(&record) {
        Ok(value) => runs.push(value),
        Err(e) => {
            tracing::warn!("could not describe this run: {}", e);
            return;
        }
    }
    session
        .extra
        .insert(RUNS_KEY.to_string(), Value::Array(runs));
}

/// Which word describes an ending, from the error that produced it.
///
/// `execution::soft_stop_ending` is the one table of deliberate stops and their
/// names; every other error is `failed`. Naming them in one place is what keeps an
/// ending from being recorded as a failure just because it was added to one of the
/// two chains.
fn ending_of(error: &anyhow::Error) -> &'static str {
    execution::soft_stop_ending(error).unwrap_or("failed")
}

fn save_whatever_was_reached(
    session: &mut Session,
    out_path: Option<&std::path::Path>,
    port: &dyn SessionPort,
    llm: &dyn LlmPort,
    facts: &RunFacts,
) {
    let Some(path) = out_path else { return };

    record_run(session, facts);

    // Before the write: a provider that keeps its own state for the session puts it back
    // now, which is what makes the file saved here the whole of a resumable session.
    // Here rather than at the end of the loop because every ending comes through this
    // function, including the ones a provider never got to describe itself on.
    llm.keep_session_state(session);

    let repaired = answer_unanswered_tool_calls(session, TOOL_CALL_UNANSWERED);
    if repaired > 0 {
        tracing::warn!(
            "{} tool call(s) had no result; answered them so the session can be resumed",
            repaired
        );
    }

    match port.save(session, path) {
        Ok(()) => tracing::info!("Session saved to: {:?}", path),
        Err(e) => tracing::error!("Failed to save session to {:?}: {}", path, e),
    }
}

/// How long a piped prompt is given to arrive before the run fails instead of waiting.
///
/// Long, because the ordinary case never reaches it: a caller that pipes a prompt writes
/// it and closes the pipe at start-up, so the read returns in milliseconds. The wait is
/// for the case that is not ordinary -- a writer that inherited the descriptor and keeps
/// it open -- where `read_to_string` never returns and the run hangs before its first
/// turn with nothing said about why (#80). Sixty seconds is far longer than delivering a
/// prompt needs and far shorter than a job anyone is waiting on.
///
/// A constant, not a setting: `--prompt-file` already exists for a caller that would
/// rather not use a pipe at all, and a knob here would only be turned by somebody
/// guessing at how long their own pipe takes to close.
const STDIN_PROMPT_TIMEOUT: Duration = Duration::from_secs(60);

/// Read a prompt from `reader` -- stdin, in the one caller -- giving up after `timeout`.
///
/// The read runs on its own thread because `Read` has no deadline of its own:
/// `read_to_string` returns when the source closes, and a source that never closes never
/// returns, so there is nothing for a `?` or a wrapper to interrupt. When the deadline
/// fires the thread is left behind, still blocked on the read it cannot be told to
/// abandon; the run ends with the error immediately afterwards, and process exit takes
/// the thread with it.
///
/// Generic over the reader only so the tests can hand it a pipe instead of this
/// process's own stdin, which a test cannot arrange.
fn read_stdin_prompt<R: Read + Send + 'static>(mut reader: R, timeout: Duration) -> Result<String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut text = String::new();
        // Nobody may be listening by the time this finishes -- the deadline fired and the
        // run is already ending -- and a panic in a thread nobody joins is not how that
        // should be reported.
        let _ = sender.send(reader.read_to_string(&mut text).map(|_| text));
    });

    match receiver.recv_timeout(timeout) {
        Ok(read) => read.context("Failed to read prompt from stdin"),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => anyhow::bail!(
            "stdin did not close within {:?} -- a writer is probably holding the pipe \
             open. Failing the run rather than hanging before its first turn; pass the \
             prompt with --prompt-file to avoid the pipe entirely.",
            timeout
        ),
        // A thread this function spawns always sends exactly once, so this is a statement
        // about that thread and not a second kind of timeout: reporting it as one would
        // hide a panic behind a setting the caller could not have changed.
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => anyhow::bail!(
            "the thread reading the stdin prompt ended without returning; the prompt was \
             not read"
        ),
    }
}

/// Run the agent: parse agent def, load session, connect MCP, run inference loop, save session.
///
/// `facts` is filled in as the run goes, and is the caller's channel for everything that
/// is not the agent's answer: why the run ended, how long it took, how many round trips
/// it made and what they cost. An out parameter because the endings that are not a
/// completion leave through `Err` and could carry none of it -- which is how the three
/// soft stops came to be indistinguishable from each other, and from a clap parse error,
/// at exit status 2.
pub async fn run(
    settings: RunSettings,
    deps: RunDeps<'_>,
    facts: &mut RunFacts,
) -> Result<RunOutcome> {
    let outcome = run_inner(settings, deps, facts).await;
    // Every `?` inside leaves without naming an ending: a tools file that will not
    // parse, a server that will not start, an agent listed in `knows_about` that is not
    // there. Those failures can carry a minute of tool-server startup with them, and
    // `conclude` is what stamps the clock -- so an ending that never reached one would
    // report `seconds: 0` for a run that really spent that minute. Named here, once,
    // for whatever got past the inner function without saying how it ended.
    //
    // `ended` is empty exactly until something concludes, which is why it is the test.
    if facts.ended.is_empty() {
        let because = match &outcome {
            Ok(_) => "completed",
            Err(e) => ending_of(e),
        };
        facts.conclude(because);
    }
    outcome
}

/// The run itself. Wrapped only so that the endings it leaves through `?` are named.
async fn run_inner(
    settings: RunSettings,
    deps: RunDeps<'_>,
    facts: &mut RunFacts,
) -> Result<RunOutcome> {
    let RunSettings {
        agent_def_path,
        in_session,
        prompt_file,
        out_session,
        template_path,
        tools_file,
        skills_dir,
        max_iterations,
        max_runtime,
        stop_file,
        loop_retries,
    } = settings;

    // Before anything else, so the duration covers what the run actually spent --
    // including parsing an agent definition and starting every tool server, which is
    // fixed overhead anybody looking at a slow run wants counted.
    facts.start();

    // 1. Parse agent definition
    let parsed_agent = deps
        .agent_def
        .parse(&agent_def_path)
        .context("Failed to parse agent definition")?;
    let agent = &parsed_agent.frontmatter;

    tracing::info!("Loaded agent: {} (model: {})", agent.name, agent.model);

    // 2. Read or create session
    let mut session = match in_session.as_ref() {
        Some(path) => deps.session.load(path)?,
        None => Session::default(),
    };

    tracing::info!("Session has {} messages", session.messages.len());

    // Where this run's session goes, known from the settings alone and recorded here --
    // before the first step that can fail with nothing to show for it. The prompt read
    // below is one of those now: a writer that holds the pipe open fails the run before
    // its first turn (see `STDIN_PROMPT_TIMEOUT`), and that failure's report has to say
    // where the session is, because the path is the first thing a caller needs to resume
    // it.
    let out_path = out_session.or(in_session);
    facts.session_path = out_path.clone();

    // Handed over before the first turn: `claude-code` keeps its own transcript beside
    // the session rather than in `messages`, and the file's directory is the only place
    // that belongs to this session. Every other provider does nothing here. A run with
    // no session file hands nothing over, because there is nowhere a transcript could
    // be kept that would travel with the session.
    if let Some(dir) = out_path.as_deref().and_then(Path::parent) {
        deps.llm.use_session_dir(dir)?;
    }

    // Then the session itself, before the prompt is appended and before the first turn: a
    // provider that keeps a record inside the session reads it here, and raises a record it
    // cannot use now rather than after the run has spent a completion. Nothing is done for
    // a provider that keeps no such record.
    deps.llm.resume_session(&mut session)?;

    // 3. Resolve this run's tool servers, its skills, and the server atoma starts for them
    let external_defs: Vec<ToolDef> = if agent.mcp_servers.is_empty() {
        Vec::new()
    } else {
        let tools_path = tools_file
            .as_ref()
            .context("Agent has mcp_servers configured but --tools-file was not specified")?;
        let tools_map = deps.tool_def.load(tools_path)?;

        agent
            .mcp_servers
            .iter()
            .map(|name| {
                tools_map.get(name).cloned().with_context(|| {
                    format!(
                        "{} (tools file: {:?})",
                        unknown_server_message(name, tools_map.keys().map(String::as_str)),
                        tools_path
                    )
                })
            })
            .collect::<Result<Vec<_>>>()?
    };

    // The compaction hooks (#12): the tools file's file-wide `before_compaction` scripts. A
    // session is the run's, not one server's, so the scripts are gathered once here and
    // de-duplicated -- a delivery that ships a required archiver onto every server it
    // declares would otherwise run the shared script once per server.
    let mut compaction_hooks: Vec<String> = external_defs
        .iter()
        .flat_map(|def| def.hooks.before_compaction.clone())
        .collect();
    compaction_hooks.sort();
    compaction_hooks.dedup();

    let skill_catalog = match skills_dir.as_ref() {
        Some(path) => deps.skill.load(path)?,
        None => SkillCatalog::default(),
    };
    let skill_metadata = skill_catalog.metadata();

    // The name the built-in `load_skill` is offered under, and the name the system prompt has
    // to use. Both are `load_skill` unless this run's provider runs the tool calls itself: a
    // CLI can only call a tool a server offers, so atoma starts itself as one
    // (`infra::skill_server`) and offers the built-in under a label that provider's own name
    // table turns into the spelling its CLI advertises.
    //
    // Where both have to hold -- a provider that cannot answer it, and a directory for the
    // server to read -- because a server with no skills behind it is a tool whose every call
    // fails. Everywhere else the built-in stays what it was, and a tool nothing can carry is
    // named in the provider's own warning.
    let carried_name = deps
        .llm
        .carried_tool_name(&carried_load_skill_tool())
        .filter(|_| skills_dir.is_some());
    let (offered_as, prompt_name) = match carried_name.as_ref() {
        Some(name) => (carried_load_skill_tool(), name.clone()),
        None => (LOAD_SKILL_TOOL.to_string(), LOAD_SKILL_TOOL.to_string()),
    };

    let mut handed_defs = external_defs.clone();
    if let (true, Some(dir)) = (carried_name.is_some(), skills_dir.as_ref()) {
        handed_defs.push(crate::infra::skill_server::tool_def(
            &std::env::current_exe()
                .context("Failed to resolve this binary's path for the skill server")?,
            dir,
        )?);
    }

    // Handed over before the registry starts anything: a provider that runs the tool calls
    // itself (`claude-code`) writes these out for its subprocess, and one that does not has
    // nothing to do -- the definitions in each request are its whole view of the tools. Here
    // rather than at the first completion because a server the provider cannot represent is a
    // configuration defect, and a run should say so before it spends a turn.
    deps.llm.use_tool_servers(&handed_defs)?;

    let external_tools: Option<Box<dyn ToolPort>> = if external_defs.is_empty() {
        None
    } else {
        let reg = deps.mcp_factory.build(&external_defs).await?;
        tracing::info!(
            "Connected to {} MCP server(s), discovered {} tool(s)",
            external_defs.len(),
            reg.tool_definitions().len()
        );
        Some(reg)
    };

    let runtime_tools: Box<dyn ToolPort> = Box::new(RuntimeTools::new(
        skill_catalog,
        external_tools,
        &offered_as,
    )?);

    let tool_definitions = runtime_tools.tool_definitions();

    // 4. Build system prompt
    let custom_template: Option<String> = if let Some(ref path) = template_path {
        let t = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read template file: {:?}", path))?;
        Some(t)
    } else {
        None
    };
    let working_dir = std::env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| ".".to_string());

    let agent_def_dir = agent_def_path
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."));
    let colleagues: Vec<(String, String)> = agent
        .knows_about
        .iter()
        .map(|name| {
            let candidate = agent_def_dir.join(format!("{}.md", name));
            let parsed = deps.agent_def.parse(&candidate).with_context(|| {
                format!(
                    "Agent '{}' listed in knows_about but its definition was not found at: {:?}",
                    name, candidate
                )
            })?;
            Ok((name.clone(), parsed.frontmatter.description))
        })
        .collect::<Result<Vec<_>>>()?;

    let system_prompt = deps.template.build_system_prompt(&PromptContext {
        agent: &parsed_agent,
        custom_template: custom_template.as_deref(),
        working_dir: &working_dir,
        colleagues: &colleagues,
        skills: &skill_metadata,
        load_skill_tool: &prompt_name,
    });
    tracing::debug!("System prompt:\n{}", system_prompt);

    // 5. Replace system message
    session.messages.retain(|m| m.role != "system");
    session.messages.insert(0, Message::system(&system_prompt));

    // 6. Resolve user prompt
    let prompt_text: Option<String> = if let Some(ref prompt_path) = prompt_file {
        let text = std::fs::read_to_string(prompt_path)
            .with_context(|| format!("Failed to read prompt file: {:?}", prompt_path))?;
        tracing::info!("Read prompt from file: {:?}", prompt_path);
        Some(text)
    } else if !std::io::stdin().is_terminal() {
        // Bounded (#80). Nothing said so when this read never returned: the run sat
        // before its first turn, wrote nothing, and reported nothing. The session file is
        // left exactly as it was read, since nothing has been said yet, so the caller
        // still has it -- and this error, through the ordinary failure path, says why.
        let text = read_stdin_prompt(std::io::stdin(), STDIN_PROMPT_TIMEOUT)?;
        if text.trim().is_empty() {
            None
        } else {
            tracing::info!("Read prompt from stdin ({} bytes)", text.len());
            Some(text)
        }
    } else {
        tracing::debug!("No prompt provided; running with existing session only");
        None
    };

    if let Some(ref text) = prompt_text {
        session.messages.push(Message::user(text));
    }

    // 7. Run inference loop
    let tools: Option<Vec<serde_json::Value>> = if tool_definitions.is_empty() {
        None
    } else {
        Some(tool_definitions)
    };

    // The count and the token totals are written by the loop as it goes, so that they
    // are still right on the paths that never return an `InferenceResult`: a ceiling
    // reached, a stop file, a provider hanging up. Zero is the honest starting value --
    // a run that fails before its first response really did make no round trip and
    // really was billed for nothing.
    let inference_result = inference_loop(
        deps.llm,
        &agent.name,
        &agent.model,
        &mut session,
        tools.as_deref(),
        &agent.extra_body,
        runtime_tools.as_ref(),
        max_iterations,
        max_runtime,
        stop_file.as_deref(),
        agent.vision,
        loop_retries,
        // The context budget (#12): the limit is the definition's, the hooks are
        // the tools file's file-wide `before_compaction` list, and the path the
        // hooks are told is the one this run saves to.
        agent.context_limit,
        &compaction_hooks,
        out_path.as_deref(),
        facts,
    )
    .await;
    let (response_text, completion_reason) = match inference_result {
        Ok(InferenceResult::Completed { text, reason }) => (text, reason),
        Ok(InferenceResult::SessionEnded) => {
            tracing::info!("Session suspended by tool request");
            // Through the same door as every other ending, which it was not before:
            // this arm saved the session itself and returned, so it never reached
            // `record_run`. A tool ending the session is how a run that FINISHED ends --
            // `create_pr` does it -- so the runs missing from `atoma_runs` were the
            // successful ones, and every rate computed over that list was computed over
            // the failures alone. Measured: a session with 426 messages carried one run
            // record, for the run that had been interrupted.
            //
            // `completed`, because nothing gave up here. The mechanism did not stop this
            // run; the agent reached an outcome and said so with a tool.
            facts.conclude("completed");
            save_whatever_was_reached(
                &mut session,
                out_path.as_deref(),
                deps.session,
                deps.llm,
                facts,
            );
            return Ok(RunOutcome::SessionEnded);
        }
        Err(e) => {
            // Saved whichever it was. Two questions used to be one, and answering
            // them together was throwing work away: whether this was the ending
            // somebody asked for decides the exit status and what gets said, and
            // whether the conversation is whole decides whether it is worth keeping.
            //
            // A provider that hangs up three times used to take the whole run's
            // history with it. The next run started from nothing, on an issue where
            // the work had already been done once.
            //
            // Discarding was never the machinery's decision to make, either: the
            // person has `--session-mode recover`, which archives the session and
            // starts fresh. Keeping it leaves them both options; discarding takes
            // one away, silently, and cannot be undone.
            if is_soft_stop(&e) {
                tracing::warn!("{}", e);
            } else {
                tracing::error!("Run failed: {}", e);
            }
            facts.conclude(ending_of(&e));
            save_whatever_was_reached(
                &mut session,
                out_path.as_deref(),
                deps.session,
                deps.llm,
                facts,
            );
            return Err(e);
        }
    };

    facts.conclude("completed");

    // Unchanged, down to the words it uses. The two cache counts are now in the
    // `--output json` envelope as well, which is the point -- this line used to be the
    // only place they existed, so the human-readable channel carried more than the
    // machine-readable one -- but a caller that greps this line keeps working.
    //
    // `cached=` says `unknown` rather than `0` when no inference reported one. The
    // reader of this line is a delivery script and then a person, and `0` is a claim
    // about the cache while `unknown` is a claim about the measurement.
    let total_usage = facts.usage;
    tracing::info!(
        "ATOMA_TOKEN_USAGE: prompt={} completion={} total={} cached={} written={}",
        total_usage.prompt_tokens,
        total_usage.completion_tokens,
        total_usage.total_tokens,
        total_usage
            .cached_prompt_tokens
            .map_or_else(|| "unknown".to_string(), |n| n.to_string()),
        total_usage
            .written_prompt_tokens
            .map_or_else(|| "unknown".to_string(), |n| n.to_string()),
    );

    // 8. Save session, through the helper the failing path already used -- which is what
    // puts every ending in `atoma_runs` rather than only the unhappy ones.
    save_whatever_was_reached(
        &mut session,
        out_path.as_deref(),
        deps.session,
        deps.llm,
        facts,
    );

    Ok(RunOutcome::Completed {
        text: response_text,
        reason: completion_reason,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A run's facts as the runner would have left them, with the count the loop made.
    fn facts_for(ended_because: &'static str, iterations: usize) -> RunFacts {
        let mut facts = RunFacts {
            iterations,
            ..RunFacts::default()
        };
        facts.start();
        facts.conclude(ended_because);
        facts
    }

    fn run_field(session: &Session, index: usize, field: &str) -> Option<Value> {
        let runs = session
            .extra
            .get(RUNS_KEY)
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default();
        runs.get(index)?.get(field).cloned()
    }

    fn iterations_of(session: &Session, index: usize) -> Option<u64> {
        run_field(session, index, "iterations")?.as_u64()
    }

    /// The case that used to record zero. The previous run wrote `messages: 400`, then
    /// whoever embeds atoma compacted the history down to one message before this run
    /// started. The old derivation skipped 400 messages of a one-message session,
    /// counted nothing, and wrote a run that reads as one that never called the model.
    #[test]
    fn a_compacted_history_does_not_erase_this_runs_inferences() {
        let mut session = Session::default();
        session.messages.push(Message::assistant(Some("x"), None));
        let previous = serde_json::json!([{ "messages": 400 }]);
        session.extra.insert(RUNS_KEY.to_string(), previous);

        record_run(&mut session, &facts_for("completed", 7));

        assert_eq!(iterations_of(&session, 1), Some(7));
    }

    /// The ordinary case, kept beside it: a session with no record of earlier runs
    /// reports what the loop counted, not what its messages imply.
    #[test]
    fn a_first_run_reports_the_count_it_was_given() {
        let mut session = Session::default();

        record_run(&mut session, &facts_for("completed", 3));

        assert_eq!(iterations_of(&session, 0), Some(3));
    }

    /// Which server each call went to, which is the one thing the transcript cannot say.
    ///
    /// A tool reaches the model under its own bare name -- `read`, `bash` -- so a reader
    /// holding only the session sees the call and not the server. This is the record that
    /// answers it, and the reason a deployment can still tell which of its servers is
    /// never used once every name is unprefixed.
    #[test]
    fn the_servers_each_tool_was_asked_for_are_recorded() {
        let mut session = Session::default();
        let mut facts = facts_for("completed", 4);
        facts.record_server_call(Some("files"), "read");
        facts.record_server_call(Some("files"), "read");
        facts.record_server_call(Some("files"), "grep");
        facts.record_server_call(Some("github"), "create_pr");
        // A built-in tool has no server, and counting it under one that does not exist
        // would make `load_skill` read as a server of its own.
        facts.record_server_call(None, "load_skill");

        record_run(&mut session, &facts);

        let recorded = run_field(&session, 0, "server_calls").expect("server_calls");
        assert_eq!(recorded["files"]["read"], 2);
        assert_eq!(recorded["files"]["grep"], 1);
        assert_eq!(recorded["github"]["create_pr"], 1);
        assert_eq!(recorded.as_object().map(|m| m.len()), Some(2));
        assert!(
            recorded.get("load_skill").is_none(),
            "a tool with no server must not become one: {recorded}"
        );
    }

    /// Every run says so, even the ones that called nothing: a reader adding these up
    /// must not have to tell "no calls" apart from "no field".
    #[test]
    fn a_run_that_called_no_server_still_carries_an_empty_map() {
        let mut session = Session::default();

        record_run(&mut session, &facts_for("completed", 1));

        assert_eq!(
            run_field(&session, 0, "server_calls"),
            Some(serde_json::json!({}))
        );
    }

    /// A run that was caught by the guard, told what it was repeating, and went on is a
    /// run that did not stop: it records the recovery and no verdict. The pair is what
    /// says afterwards whether the note avoided an abort or merely preceded one (#45).
    #[test]
    fn a_recovered_run_records_the_recovery_and_no_verdict() {
        let mut session = Session::default();
        let mut facts = facts_for("completed", 6);
        facts.loop_recoveries = 1;

        record_run(&mut session, &facts);

        assert_eq!(
            run_field(&session, 0, "loop_recoveries"),
            Some(serde_json::json!(1))
        );
        assert_eq!(run_field(&session, 0, "loop_abort"), None);
    }

    /// The session and the envelope have to say the same thing about the same run. They
    /// are two channels now -- the session file is no longer the only place a caller can
    /// learn why a run ended -- and two channels built from two sources are two channels
    /// that drift. Both are built from one `RunFacts`, and this is what says so.
    #[test]
    fn the_session_and_the_envelope_name_the_same_ending() {
        let mut session = Session::default();
        let facts = facts_for("iterations", 12);

        record_run(&mut session, &facts);

        let reported = envelope(&facts, None);
        let recorded_ending = run_field(&session, 0, "ended_because");
        let recorded_seconds = run_field(&session, 0, "seconds");
        assert_eq!(reported["ended_because"], "iterations");
        assert_eq!(reported["iterations"], 12);
        assert_eq!(Some(reported["ended_because"].clone()), recorded_ending);
        assert_eq!(Some(reported["seconds"].clone()), recorded_seconds);
    }

    /// Every deliberate stop has a name, and a failure does not. In particular the
    /// context budget was a soft stop with no ending arm, so an exit 2 was recorded
    /// as `failed` (#441).
    #[test]
    fn every_deliberate_stop_is_named_and_a_failure_is_not() {
        use crate::application::runner::execution::{
            ContextBudgetExceeded, MaxIterationsReached, RunTimeExceeded, StopRequested,
        };

        let repetition = crate::domain::repetition::Repetition {
            distinct: 3,
            window: 500,
            word: "write".to_string(),
            count: 120,
        };

        assert_eq!(
            ending_of(&anyhow::Error::new(MaxIterationsReached(50))),
            "iterations"
        );
        assert_eq!(
            ending_of(&anyhow::Error::new(RunTimeExceeded(
                std::time::Duration::from_secs(60)
            ))),
            "runtime"
        );
        assert_eq!(
            ending_of(&anyhow::Error::new(StopRequested(
                std::path::PathBuf::from("/tmp/stop")
            ))),
            "stopped"
        );
        assert_eq!(ending_of(&anyhow::Error::new(repetition)), "loop");
        assert_eq!(
            ending_of(&anyhow::Error::new(ContextBudgetExceeded {
                prompt_tokens: 200_430,
                context_limit: 200_000,
            })),
            "context_limit"
        );
        assert_eq!(
            ending_of(&anyhow::anyhow!("the provider hung up")),
            "failed"
        );
    }

    /// The ordinary case, and the one that must not change: the write end is closed, so
    /// the read returns what was written and the deadline is never reached.
    #[test]
    fn a_closed_pipe_is_read_without_waiting_for_the_deadline() {
        use std::io::Write;

        let (reader, mut writer) = std::io::pipe().expect("pipe");
        writer.write_all(b"do the thing").expect("write");
        drop(writer);

        let text = read_stdin_prompt(reader, Duration::from_secs(60)).expect("a closed pipe reads");

        assert_eq!(text, "do the thing");
    }

    /// #80 itself: the read that never returns. A writer still holding the pipe must be a
    /// failure the caller is told about, and promptly -- the real deadline is only
    /// honoured through the argument, so a test can prove the wait is bounded without
    /// spending the minute.
    #[test]
    fn a_writer_that_holds_the_pipe_open_fails_the_run_instead_of_hanging_it() {
        let (reader, _held_open) = std::io::pipe().expect("pipe");
        let started = std::time::Instant::now();

        let error = read_stdin_prompt(reader, Duration::from_millis(50))
            .expect_err("a writer still holding the pipe must not produce a prompt");
        let message = format!("{:#}", error);

        assert!(message.contains("stdin did not close"), "{message}");
        assert!(
            message.contains("--prompt-file"),
            "the error has to say what to do instead: {message}"
        );
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "the deadline must decide, not the writer: {:?}",
            started.elapsed()
        );
    }

    /// A pipe that closes with nothing in it is no prompt rather than a failure -- what
    /// `run_inner` turns into `None`.
    #[test]
    fn a_pipe_that_closes_empty_is_read_as_no_prompt() {
        let (reader, writer) = std::io::pipe().expect("pipe");
        drop(writer);

        assert_eq!(
            read_stdin_prompt(reader, Duration::from_secs(60)).expect("empty pipe"),
            ""
        );
    }
}
