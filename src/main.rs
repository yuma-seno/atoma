mod application;
mod cli;
mod domain;
mod infra;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::EnvFilter;

use crate::application::runner::{envelope, RunDeps, RunFacts, RunOutcome, RunSettings};
use crate::cli::{ClaudeHookArgs, Cli, CodexHookArgs, Command, RunArgs, SkillServerArgs};
use crate::domain::ports::AgentDefPort;
use crate::infra::config::{self as config_module, CliOverrides, OutputFormat};

/// Answer one hook event the claude-code provider's generated settings registered, and
/// return the exit status (always 0 — see `infra::claude_hooks`).
///
/// Built here rather than in `cli.rs` so the arguments stay description and the decision
/// stays in its own module.
async fn answer_hook(args: &ClaudeHookArgs) -> i32 {
    let shim = infra::claude_hooks::Shim {
        // `--phase` names one of those two; falling back to the refusing half keeps an
        // unreadable argument on the side that stops a call rather than the one that
        // lets it through.
        phase: infra::claude_hooks::Phase::from_arg(&args.phase)
            .unwrap_or(infra::claude_hooks::Phase::Before),
        server: args.server.clone(),
        unprefixed: args.unprefixed,
        deny: args.deny.clone(),
        allow: args.allow.clone(),
        before: args.before.clone(),
        after: args.after.clone(),
        ended_marker: args.ended_marker.clone(),
    };
    shim.run().await
}

/// Serve `load_skill` to a CLI provider over stdio, and return the exit status.
///
/// A CLI runs its own agent loop and can only call tools a server offers, so atoma starts
/// itself as one (`infra::skill_server`). Nothing is read from the environment and nothing is
/// written: the skills directory on the command line is the whole of what this process is
/// given.
fn serve_skills(args: &SkillServerArgs) -> i32 {
    infra::skill_server::serve(&args.skills_dir)
}

/// Answer one hook event the codex provider's generated `config.toml` registered, and return
/// the exit status (always 0 — see `infra::codex_hooks`).
async fn answer_codex_hook(args: &CodexHookArgs) -> i32 {
    infra::codex_hooks::Shim {
        marker: args.marker.clone(),
        after: args.after.clone(),
    }
    .run()
    .await
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();

    // A hook event or a skill request is answered before anything else this process does:
    // no credential is read, no tool server is started, and nothing is written. A generated
    // handler runs this binary in the middle of a tool call the CLI is making, and the skill
    // server is started by the CLI as one of the run's MCP servers, so the only work either
    // may do is its own — see `infra::claude_hooks`, `infra::codex_hooks` and
    // `infra::skill_server` for the contracts they answer in.
    match &cli.command {
        Command::ClaudeHook(args) => std::process::exit(answer_hook(args).await),
        Command::CodexHook(args) => std::process::exit(answer_codex_hook(args).await),
        Command::SkillServer(args) => std::process::exit(serve_skills(args)),
        _ => {}
    }

    // Before anything reads a credential, and before any tool server exists to
    // read this process. See infra/process_protection.rs for what it closes and
    // what it deliberately does not.
    if cli.no_process_protection {
        tracing::warn!(
            "process protection disabled: a tool server running as this user can read this process's environment and memory, including the provider API key"
        );
    } else {
        crate::infra::process_protection::harden_against_same_user_inspection();
    }

    // Before the command runs, so the file is gone before anything could read it,
    // and so a malformed one fails before any work is done.
    let credentials = match cli.credentials_file.as_deref() {
        Some(path) => infra::credentials::Credentials::from_file(path)?,
        None => infra::credentials::Credentials::from_environment(),
    };

    match cli.command {
        Command::Run(args) => {
            // Destructured once here so the body below reads as it did when these were
            // the variant's own fields; see `RunArgs` for why they moved into a box.
            let RunArgs {
                agent_def,
                profile,
                output,
                in_session,
                prompt_file,
                out_session,
                template,
                tools_file,
                skills_dir,
                max_iterations,
                max_runtime_secs,
                stop_file,
                loop_retries,
                fail_on_tool_findings,
            } = *args;

            let config = config_module::discover_and_load()?.1;

            let output_override = output.as_deref().map(OutputFormat::from_arg).transpose()?;

            let resolved = config_module::resolve_run_config(
                CliOverrides {
                    agent_def,
                    tools_file,
                    skills_dir,
                    template,
                    max_iterations,
                    max_runtime_secs,
                    output: output_override,
                },
                profile.as_deref(),
                config.as_ref(),
            )?;
            let output_format = resolved.output.clone();

            // Before the loop below, which may put one of these names into this
            // process's own environment, and long before anything exists that could
            // start a tool server. `declare_protected_env_names` says why the list
            // is registered rather than carried to the one place that spawns.
            let protect = config_module::protected_env_names(config.as_ref());
            infra::credentials::declare_protected_env_names(protect);

            for (key, value) in &resolved.env {
                if std::env::var(key).is_err() {
                    std::env::set_var(key, value);
                }
            }

            let agent_def_port = infra::persistence::agent_def::FileAgentDefAdapter;
            let parsed_agent = AgentDefPort::parse(&agent_def_port, &resolved.agent_def)?;
            let provider_hint = parsed_agent.frontmatter.provider.as_deref();
            let llm = infra::llm::build_llm_client(
                provider_hint,
                &credentials,
                &parsed_agent.frontmatter.extra_headers,
            )
            .await?;
            let session_port = infra::persistence::session::FileSessionAdapter;
            // Moved in after the client is built: the adapter owns the credentials
            // from here on, and is what routes each one to the single tool server
            // whose `env` names it.
            let tool_def_port = infra::persistence::tool_def::FileToolDefAdapter::new(credentials);
            let skill_port = infra::persistence::skill::FileSkillAdapter;
            // Straight from the flag, like `stop_file`: what a run does about a
            // configuration finding belongs to the invocation, not to the agent. See
            // `Command::Run::fail_on_tool_findings` for why it is off by default.
            let mcp_factory = infra::mcp::McpRegistryFactory::new(fail_on_tool_findings);

            // Filled in by the run, on whichever path it takes. See `RunFacts`.
            let mut facts = RunFacts::default();

            let result = application::runner::run(
                RunSettings {
                    agent_def_path: resolved.agent_def,
                    in_session,
                    prompt_file,
                    out_session,
                    template_path: resolved.template,
                    tools_file: resolved.tools_file,
                    skills_dir: resolved.skills_dir,
                    max_iterations: resolved.max_iterations,
                    max_runtime: resolved.max_runtime,
                    // Straight from the flag, not through `resolve_run_config`: there
                    // is no config key for it, and there should not be. See
                    // `RunSettings::stop_file`.
                    stop_file,
                    // The same, and for the same reason: whether to re-ask a looping
                    // turn belongs to the invocation, not to the agent.
                    loop_retries,
                },
                RunDeps {
                    llm: llm.as_ref(),
                    template: &infra::template::FileTemplateAdapter,
                    agent_def: &agent_def_port,
                    session: &session_port,
                    tool_def: &tool_def_port,
                    skill: &skill_port,
                    mcp_factory: &mcp_factory,
                },
                &mut facts,
            )
            .await;

            let outcome = match result {
                Ok(outcome) => outcome,
                // Both of these used to print nothing to stdout whatever `--output`
                // said. A caller learned that a run had been stopped from exit status
                // 2, which all three ceilings share with clap's own parse error, and
                // learned which ceiling it was by opening the session file -- if it had
                // asked for one. The envelope answers it on stdout, where the caller
                // was already reading.
                Err(err) if application::runner::is_soft_stop(&err) => {
                    emit_run_envelope(&output_format, &facts, None)?;
                    std::process::exit(2);
                }
                Err(err) => {
                    // Before the error goes back up: the message it carries goes to
                    // stderr, and what the run spent before dying goes here.
                    emit_run_envelope(&output_format, &facts, None)?;
                    return Err(err);
                }
            };

            emit_run_text(&output_format, &outcome);
            emit_run_envelope(&output_format, &facts, Some(&outcome))?;

            Ok(())
        }
        Command::Validate {
            agent_def,
            tools_file,
            template,
            credentials_present,
            with_live_tools,
            strict,
        } => {
            let agent_def_port = infra::persistence::agent_def::FileAgentDefAdapter;
            let tool_def_port = infra::persistence::tool_def::FileToolDefAdapter::default();
            application::validator::validate(
                agent_def.clone(),
                tools_file.clone(),
                template,
                strict,
                &agent_def_port,
                &tool_def_port,
            )?;
            // A separate question, asked only when a caller opts in. See
            // `validate_credentials` for why it is not a branch inside `validate`.
            if let Some(raw) = credentials_present {
                application::validator::validate_credentials(
                    &agent_def,
                    &application::validator::credentials_from_arg(&raw),
                    &agent_def_port,
                )?;
            }
            // Also opt-in, and for the same reason: it needs more than the default
            // check has. See `validate_live_tools`.
            if with_live_tools {
                // This starts real tool servers with this process's environment, so
                // the caller's declared names have to reach it too -- it is the
                // second spawning path, and the one a change to the run path would
                // silently leave behind.
                //
                // Read here rather than at the top of the arm: a plain `atoma
                // validate` starts nothing, and should not begin failing because an
                // unrelated key in atoma.toml will not parse.
                let config = config_module::discover_and_load()?.1;
                let protect = config_module::protected_env_names(config.as_ref());
                infra::credentials::declare_protected_env_names(protect);

                match tools_file {
                    Some(path) => {
                        application::validator::validate_live_tools(
                            &agent_def,
                            &path,
                            &agent_def_port,
                            &tool_def_port,
                        )
                        .await?
                    }
                    None => anyhow::bail!(
                        "--with-live-tools needs --tools-file: the servers it starts are \
                         the ones that file declares."
                    ),
                }
            }
            Ok(())
        }
        Command::Init => {
            let template = config_module::generate_default_config();
            println!("{}", template);
            Ok(())
        }
        // Answered before any credential was read, so these arms cannot run; they are here
        // because `Command` gained variants and this match has to say what they mean.
        Command::ClaudeHook(args) => std::process::exit(answer_hook(&args).await),
        Command::CodexHook(args) => std::process::exit(answer_codex_hook(&args).await),
        Command::SkillServer(args) => std::process::exit(serve_skills(&args)),
    }
}

/// Print what `--output text` prints: the agent's answer, and nothing else.
///
/// Unchanged behaviour, moved into a function beside its JSON counterpart so the two
/// modes are visibly one decision. A run a tool ended has no answer and printed nothing
/// here before; it still prints nothing here, and now says what it spent in the envelope
/// instead of nowhere.
fn emit_run_text(format: &OutputFormat, outcome: &RunOutcome) {
    let RunOutcome::Completed { text, .. } = outcome else {
        return;
    };
    if matches!(format, OutputFormat::Text) {
        println!("{}", text);
    }
}

/// Print the run's machine-readable envelope, if the caller asked for one.
///
/// Called on every exit path a run has -- a completion, a session a tool ended, the
/// three soft stops and every failure -- which is the whole point: a caller that parses
/// stdout should not have to know in advance which of those happened to get an answer,
/// and until now only the completion printed anything there at all.
///
/// The `--output text` decision is made here rather than at the three call sites so that
/// a path added later cannot forget it, and so text output stays exactly what it was: a
/// caller that did not ask for JSON sees the agent's answer and nothing else.
fn emit_run_envelope(
    format: &OutputFormat,
    facts: &RunFacts,
    outcome: Option<&RunOutcome>,
) -> Result<()> {
    if !matches!(format, OutputFormat::Json) {
        return Ok(());
    }
    println!("{}", serde_json::to_string(&envelope(facts, outcome))?);
    Ok(())
}
