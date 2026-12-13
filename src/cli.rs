use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::sync::LazyLock;

/// `--help`'s trailing section, with the providers rendered from the list itself.
///
/// Those lines used to be written out here as well as declared in `infra::llm`: the
/// same facts twice, in one crate, with nothing keeping them in step. Adding a provider
/// left it undocumented; renaming one left this text naming something that no longer
/// existed. Everything else here is prose about behaviour, which is not a second copy
/// of anything.
static ENVIRONMENT_HELP: LazyLock<String> = LazyLock::new(|| {
    format!(
        "ENVIRONMENT VARIABLES:
  One credential per provider, and the credential is what selects the provider when
  ATOMA_PROVIDER is unset. Two of them set at once is an error rather than a
  precedence: which one to use is not something the credentials decide.

{providers}
  ATOMA_PROVIDER         (optional)   Name one of the providers above instead of
                                       letting the credential decide.
  ATOMA_LLM_TIMEOUT      (optional)   Per-request LLM timeout in seconds (default: 300)
  ATOMA_HOOK_TIMEOUT     (optional)   Hook script timeout in seconds (default: 30)
  ATOMA_MCP_TIMEOUT      (optional)   MCP tool call timeout in seconds (default: 60)
  ATOMA_MCP_INIT_TIMEOUT (optional)   MCP server init timeout in seconds (default: 120)

  GitHub Copilot also accepts GITHUB_TOKEN or GH_TOKEN, which deliberately take no
  part in auto-detection: a run that talks to GitHub holds one anyway.

  Exactly one provider credential must be set, unless ATOMA_PROVIDER or an agent
  definition's `provider:` names which one to use.

CONFIGURATION FILE:
  atoma.toml can be placed in the current directory or any ancestor directory.
  See 'atoma init' for a template.
  Priority: CLI argument > atoma.toml profile > atoma.toml defaults.

PROVIDER SELECTION:
  Priority: agent definition 'provider:' field > ATOMA_PROVIDER env > auto-detect

EXAMPLES:
  atoma run --agent-def ./agent.md --prompt-file ./prompt.txt
  atoma run --profile review --in-session ./sess.json
  atoma run --agent-def ./agent.md --output json --prompt-file ./task.txt
  atoma init > atoma.toml",
        providers = crate::infra::llm::describe_providers(),
    )
});

#[derive(Parser)]
#[command(
    name = "atoma",
    version,
    about = "Stateless MCP orchestrator CLI",
    long_about = "Atoma is a lightweight, stateless CLI that orchestrates AI agents \
via Model Context Protocol (MCP). It connects LLMs (OpenAI-compatible) with MCP \
server tools in an autonomous inference loop.

It does NOT depend on any specific platform (GitHub, etc.). It is a pure protocol \
orchestrator: parse agent definition → call LLM → execute tools → repeat until final response.",
    after_long_help = ENVIRONMENT_HELP.as_str()
)]
pub struct Cli {
    /// Allow a debugger to attach to this process, at the cost of its confinement
    ///
    /// By default `atoma` makes itself non-dumpable, so a tool server it spawns
    /// cannot read its environment or memory even though both run as the same
    /// user. That also stops `gdb`, `strace` and `perf` attaching without `sudo`.
    /// Pass this when debugging a run; the credentials this process holds are
    /// then readable by anything running as you.
    #[arg(long, global = true)]
    pub no_process_protection: bool,

    /// Read credentials from a JSON file instead of the environment, and delete it
    ///
    /// The file is a flat `{"NAME": "value"}` object. When given, it is the ONLY
    /// source of credentials — the environment is not consulted for them — and it
    /// is removed as soon as it has been read, before any tool server starts.
    ///
    /// This exists because a value in an environment block cannot be taken back:
    /// `/proc/<pid>/environ` keeps what was there at exec for the process's
    /// lifetime, readable by anything running as the same user. A file's exposure
    /// can be ended; an environment variable's cannot.
    ///
    /// Omit it to read credentials from the environment as usual.
    #[arg(long, global = true, value_name = "FILE")]
    pub credentials_file: Option<std::path::PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Run an agent against a prompt
    #[command(after_help = "EXAMPLES:
  echo \"Hello\" | atoma run --agent-def ./agent.md
  atoma run --agent-def ./agent.md --prompt-file ./prompt.txt
  atoma run --agent-def ./agent.md --in-session ./sess.json --out-session ./sess.json
  atoma run --profile review --in-session ./sess.json")]
    Run(Box<RunArgs>),

    /// Validate an agent definition and optional tools file
    #[command(after_help = "EXAMPLES:
  atoma validate --agent-def ./agent.md
  atoma validate --agent-def ./agent.md --tools-file ./tools.yml
  atoma validate --agent-def ./agent.md --template ./prompt-template.md
  atoma validate --agent-def ./agent.md --credentials-present OPENAI_API_KEY")]
    Validate {
        #[arg(long, value_name = "FILE")]
        agent_def: PathBuf,
        #[arg(long, value_name = "FILE")]
        tools_file: Option<PathBuf>,
        /// Prompt template to check for placeholders nothing substitutes
        ///
        /// Optional, like `--tools-file`: absent means the template is not checked
        /// rather than that there is none, since `run` falls back to the built-in
        /// one, which is correct by construction.
        #[arg(long, value_name = "FILE")]
        template: Option<PathBuf>,
        /// Credential names that are set, to check the resolved provider's is among them
        ///
        /// Comma-separated NAMES and never values, so a caller can answer this holding
        /// no secret -- a workflow step can test whether one is empty without
        /// materialising it. An empty list is a caller saying none are set, which is a
        /// state worth being able to state.
        ///
        /// Absent means the credentials are not checked at all. That is the default
        /// because it is what validating a definition in a pull request wants: there,
        /// a missing credential is not a defect in the file.
        #[arg(long, value_name = "NAMES")]
        credentials_present: Option<String>,
        /// Start the tool servers and check what they actually advertise
        ///
        /// Needs `--tools-file`, and needs the servers to be installed and startable,
        /// which is why it is opt-in: the default check reads a file and this one runs
        /// a program. Off, an allowlist is a list of strings -- a misspelt entry passes
        /// here and refuses every call at run time.
        #[arg(long)]
        with_live_tools: bool,

        /// Treat every warning as an error
        ///
        /// A warning is a configuration atoma can act on and finds unusual, or a
        /// check this run could not make: a server setting both `tool_allowlist` and
        /// `tool_denylist`, whose precedence is defined and which a run only warns
        /// about, or `mcp_servers` named with no `--tools-file` to check them
        /// against. Off, they are printed and the command succeeds -- the answer a
        /// run gives for the same file, which is where the default comes from.
        ///
        /// On for a caller whose policy is that a pull request may carry neither.
        /// Whether that is the policy is not something atoma can know, so it is asked
        /// for rather than assumed: the same reasoning as `atoma run
        /// --fail-on-tool-findings`, and the same direction.
        #[arg(long)]
        strict: bool,
    },

    /// Generate a default atoma.toml configuration file
    Init,

    /// Answer one hook event from Claude Code (internal; written by the claude-code
    /// provider's generated settings and not meant to be typed)
    #[command(hide = true)]
    ClaudeHook(ClaudeHookArgs),

    /// Answer one hook event from the codex CLI (internal; written by the codex provider's
    /// generated config.toml and not meant to be typed)
    #[command(hide = true)]
    CodexHook(CodexHookArgs),

    /// Serve the built-in `load_skill` tool over stdio MCP (internal; started by a CLI
    /// provider from the entry atoma writes into its config, and not meant to be typed)
    #[command(hide = true)]
    SkillServer(SkillServerArgs),
}

/// `atoma skill-server`'s arguments: the directory whose skills this server answers for.
///
/// One argument, because the server is one thing: it holds no state, reads nothing else, and
/// the catalog it serves is the directory the run already loaded. The path is absolute by
/// the time it arrives — `infra::skill_server::tool_def` resolves it — because the CLI that
/// starts this process has its own working directory.
#[derive(clap::Args)]
pub struct SkillServerArgs {
    /// The directory holding the skills, one `SKILL.md` per skill directory
    #[arg(long, value_name = "DIR")]
    pub skills_dir: PathBuf,
}

/// `atoma codex-hook`'s arguments: where to leave the marker that says a tool ended the
/// session, and which `after_tool` scripts to run for the call.
///
/// The marker is the provider's question — it reads the file once its child has exited —
/// and the scripts are the run's own declaration, named on the command line rather than
/// read back from the tools file so a hook process cannot disagree with the run that
/// generated it. Any notice the scripts produce goes out as `additionalContext`; see
/// `infra::codex_hooks` for the contract.
#[derive(clap::Args)]
pub struct CodexHookArgs {
    /// The marker file the codex provider checks once its child has exited
    #[arg(long, value_name = "PATH")]
    pub marker: PathBuf,

    /// `after_tool` scripts, as `SERVER=SCRIPT` pairs in the order the tools file
    /// declared them: the handler runs a server's scripts only for that server's tools
    #[arg(long = "after", value_name = "SERVER=SCRIPT")]
    pub after: Vec<String>,
}

/// `atoma claude-hook`'s arguments: which half of the hook contract to run, for which
/// server, and with what the tools file declared.
///
/// Everything a decision needs is on this command line rather than read back from the
/// tools file, so a hook process cannot disagree with the run that generated it. The
/// fields are deliberately the tools file's own vocabulary — `--deny`, `--allow`,
/// `--before`, `--after` — so a generated `settings.json` can be read against the file
/// it came from.
#[derive(clap::Args)]
pub struct ClaudeHookArgs {
    /// Which half of the contract: `before` refuses a call, `after` reports on one
    #[arg(long, value_name = "before|after")]
    pub phase: String,

    /// The tool server whose hooks these are
    #[arg(long, value_name = "NAME")]
    pub server: String,

    /// This server's tools keep their own names, with no `server__` prefix
    #[arg(long)]
    pub unprefixed: bool,

    /// `tool_denylist` entries, held against the server's own tool names
    #[arg(long = "deny", value_name = "PATTERN")]
    pub deny: Vec<String>,

    /// `tool_allowlist` entries, held against the server's own tool names
    #[arg(long = "allow", value_name = "PATTERN")]
    pub allow: Vec<String>,

    /// `before_tool` scripts, in the order the tools file declared them
    #[arg(long = "before", value_name = "SCRIPT")]
    pub before: Vec<String>,

    /// `after_tool` scripts, in the order the tools file declared them
    #[arg(long = "after", value_name = "SCRIPT")]
    pub after: Vec<String>,

    /// The file to record in when this call ends the run
    #[arg(long = "ended-marker", value_name = "FILE")]
    pub ended_marker: Option<PathBuf>,
}

/// `atoma run`'s arguments.
///
/// A struct rather than a variant's fields, and boxed at the use site, because of
/// size: this is twenty arguments and the other variants are unit-like, so `Command`
/// was 336 bytes of which one variant was nearly all. A `Command` is built once per
/// process, so the cost was never paid twice — but the size is what every `match` and
/// every containing `Result` pays for, and clippy's `large_enum_variant` is the
/// version of that which CI can see. Boxing puts the arguments on the heap and the
/// enum back to the size of `Validate`.
#[derive(clap::Args)]
pub struct RunArgs {
    /// Path to the agent definition Markdown file
    #[arg(long, value_name = "FILE")]
    pub agent_def: Option<PathBuf>,

    /// Use a named profile from atoma.toml
    #[arg(long, value_name = "NAME")]
    pub profile: Option<String>,

    /// Output format: text (default) or json
    #[arg(long, value_name = "FORMAT")]
    pub output: Option<String>,

    #[arg(long, value_name = "FILE")]
    pub in_session: Option<PathBuf>,

    #[arg(long, value_name = "FILE")]
    pub prompt_file: Option<PathBuf>,

    #[arg(long, value_name = "FILE")]
    pub out_session: Option<PathBuf>,

    #[arg(long, value_name = "FILE")]
    pub template: Option<PathBuf>,

    #[arg(long, value_name = "FILE")]
    pub tools_file: Option<PathBuf>,

    /// Directory holding the skills, one `SKILL.md` per skill directory
    #[arg(long, value_name = "DIR")]
    pub skills_dir: Option<PathBuf>,

    /// Stop after N turns. Absent means no turn ceiling.
    #[arg(long, value_name = "N")]
    pub max_iterations: Option<u32>,

    /// Stop after N seconds. Absent means no time limit.
    ///
    /// Passed per invocation rather than kept in `atoma.toml` because it belongs to
    /// the run's circumstances, not to the agent: the same agent under a CI job with
    /// a 60-minute timeout and the same agent on a workstation want different
    /// answers, and only the caller knows which one it is.
    #[arg(long, value_name = "SECONDS")]
    pub max_runtime_secs: Option<u64>,

    /// Stop when this file appears. Absent means nothing can interrupt the run.
    ///
    /// For a caller that has to be able to change its mind -- a person watching a
    /// run go the wrong way. Checked at the top of each turn, so the run ends with
    /// its conversation whole and its session written, which killing the process
    /// does not do: atoma writes the session once, at the end.
    ///
    /// A path, not a signal, because the thing that needs to reach a running agent
    /// usually comes from another machine.
    #[arg(long, value_name = "FILE")]
    pub stop_file: Option<PathBuf>,

    /// Re-ask a turn, without limit, when the model repeats itself.
    ///
    /// Absent means the run ends on the loop, which is the default: a completion
    /// whose vocabulary collapsed is a verdict, and the run stops with a session
    /// that can be resumed by hand.
    ///
    /// Present treats the loop as a bad sample instead. The aborted completion is
    /// discarded -- it never enters the session, so the model does not see its own
    /// loop -- a message saying what was seen is appended, and the turn is asked for
    /// again.
    ///
    /// Unbounded on purpose, because the run already has bounds. `--max-runtime-secs`
    /// and `--stop-file` are re-checked before each re-ask, so a model that loops on
    /// every attempt is stopped by the clock or by a person rather than by a count.
    /// A count would be a second ceiling guessing at the same thing, and the wrong
    /// guess either way: too low gives up on a run that would have recovered, too
    /// high is the unbounded case with extra steps.
    ///
    /// It also arms one recovery note for the tool-loop guard: a run that is repeating
    /// the same tool call is told what it is repeating and what to do instead, and
    /// continues. That note is given once per run; a run that repeats anyway is stopped
    /// by the guard as it would have been without this.
    #[arg(long)]
    pub loop_retries: bool,

    /// Refuse the run when a tool server's configuration has any finding at all
    ///
    /// A finding is what atoma notices when it asks every server what it has: a
    /// guard pattern matching none of the tools that server advertises, say. Some
    /// are fatal on their own -- two servers claiming one tool name cannot be
    /// routed -- and those stop the run whatever this flag says. This is about the
    /// rest.
    ///
    /// Off by default, and deliberately. Stopping the run does not close a guard
    /// that has stopped guarding; it only removes the ability for an agent to
    /// repair the configuration, leaving a person to do it by hand. So the default
    /// is to say so and go on: every finding is written as an
    /// `ATOMA_CONFIG_FINDING:` line, fatal ones included, which is what lets the
    /// environment around atoma decide. A caller that would rather stop can say so
    /// here.
    ///
    /// For a pull-request gate, `atoma validate --with-live-tools` is the better
    /// place: it is already strict, it starts the servers without running an
    /// agent, and it fails before anything has been changed.
    #[arg(long)]
    pub fail_on_tool_findings: bool,
}
