//! `claude-code`: Claude Code's own CLI, run as a subprocess.
//!
//! One `chat_completion` is one `claude -p` process. There is no endpoint and no
//! request or response body: the conversation goes in on the child's stdin, and the
//! answer comes back as newline-delimited JSON on its stdout.
//!
//! # One credential, and it is the subscription's
//!
//! It advertises `CLAUDE_CODE_OAUTH_TOKEN` — the subscription token the CLI reads —
//! and nothing else. `ANTHROPIC_API_KEY` is removed from the child's environment and
//! never read here: an API key and a subscription are two accounts, and paying per
//! token is what `anthropic` is for. Auto-detection keys on the advertised name, so a
//! run holding only the OAuth token resolves to this provider; one holding both is the
//! ambiguity `detect` refuses, and naming this one is how it is chosen.
//!
//! # One thing it refuses rather than drops
//!
//! `extra_body` and `extra_headers` have nowhere to go here: a subprocess takes an
//! argv and a pipe, so there is no body to merge into and no header set to add to.
//! `validate` refuses both for this provider, and so does this adapter — reaching it
//! with either means a definition that skipped validation, and honouring nothing
//! quietly is the failure this whole provider is written to avoid.
//!
//! # Tools are the CLI's own agent loop
//!
//! A tool definition cannot be put in a request here. The CLI runs Claude Code's own
//! agent loop, so it is the CLI that offers tools to the model and executes the calls;
//! what it can be told is where the run's MCP servers are. `mcp_config` writes those
//! from `domain::tool::ToolDef`, `--mcp-config` names the file, and
//! `--strict-mcp-config` keeps every other source out — `.mcp.json` in the working
//! directory, `~/.claude.json`, a plugin — so a run's tools are the ones this project
//! declared and nothing picked up from wherever it was started.
//!
//! `--tools ""` turns the CLI's built-in tools off, and that is not tidiness: the run
//! starts the CLI with `--permission-mode bypassPermissions`, so a built-in `Bash`,
//! `Read` or `WebFetch` would run on whatever the run was given, which is exactly what
//! atoma's own tools exist to avoid. The flag cannot remove `EndConversation` while an
//! MCP tool remains; that residue is accepted rather than worked around, because it is
//! a tool that ends the conversation and gives the run nothing else.
//!
//! What atoma offers as definitions is therefore not sent, and the two sides' names
//! for the same tool differ: Claude Code calls an MCP tool `mcp__server__tool` and
//! atoma labels a prefixed server's tools `server__tool`, which is what
//! `claude_tool_name` holds together. Atoma's own in-process tool (`load_skill`) has no
//! server behind it, so it reaches this provider the only way a tool can: atoma starts
//! itself as one (`infra::skill_server`), the entry is written into `--mcp-config` with the
//! rest, and the system prompt names the CLI's spelling of it. A tool with no server behind
//! it *and* no such arrangement is still named once, in a warning, rather than dropped in
//! silence.
//!
//! # The transcript travels inside `session.json`
//!
//! The CLI keeps the conversation it answered as newline-delimited JSON under its config
//! directory. That file is its own format and stays that way: nothing here parses it, and
//! `session.json`'s `messages` carries the answers as every provider's does. What atoma
//! carries besides them is the file itself, byte for byte, in
//! [`Session::provider_session`] — one session-level record,
//! `{"provider": "claude-code", "state": {"session_id": …, "covers": …, "transcript": …}}`
//! — so a save and a restore that carries `session.json` alone carries the conversation the
//! CLI needs to continue. That is the whole point of the level: a record on a message is one
//! another dialect's request would carry, and a file beside the session does not travel at
//! all (#107).
//!
//! `CLAUDE_CONFIG_DIR` is pointed at a directory inside the run's session directory, and the
//! record is written back out to `claude-code/transcripts/<id>.jsonl` before a resumed turn.
//! Both are this run's own scratch: what a save carries is the session file. Each completion
//! keeps the transcript the CLI just wrote, with how much of `messages` it covers, and a
//! turn that resumes sends only what the CLI does not already have.
//!
//! `covers` is what keeps a resumed session facing forwards. The record describes a prefix
//! of `messages`, so a session another provider appended to after it is continued by sending
//! that tail, while one that was compacted or edited down to fewer messages than the record
//! covers is not continued at all: the CLI starts a new session from the messages as they
//! are, with a warning, rather than a stale conversation being resumed over them.
//!
//! Only a turn of the conversation does any of that, which is why [`Turn`] exists. Compaction
//! runs one inference over a prefix of the conversation to summarize it, with the same
//! client; resumed, it would be handed a prompt older than the one it is summarizing, and
//! recorded, its transcript would make a summary of part of the conversation into the
//! conversation.
//!
//! A session is resumable by this provider and no other. A record tagged with another
//! provider is neither read nor touched here, and no other dialect ever sees this one — it is
//! a session field, so no request body is built from it. A `claude-code` record whose
//! transcript is gone or unreadable is an error: a session that says it continues elsewhere
//! and cannot is somebody losing history rather than a session beginning. A session written
//! before this record existed — a pointer on the answer that ended the turn, naming a file
//! beside the session — is migrated into the record when that file is there, and a pointer
//! naming nothing is the same error it always was.

use anyhow::{anyhow, bail, Context, Result};
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

use crate::domain::ports::{DeltaHandler, FinishReason, LlmChoice, LlmPort, LlmResponse, LlmUsage};
use crate::domain::session::{provider_item_owner, Message, ProviderSession, Session};
use crate::domain::tool::ToolDef;
use crate::infra::claude_hooks;
use crate::infra::credentials::Credentials;
use crate::infra::llm::shared::{CliAttempts, TurnLost};

use super::loop_guard::{text_of_content, CliCall, CliLoopGuard, CliOutcome};

/// The name in `ATOMA_PROVIDER`, in an agent definition's `provider:`, and the owner
/// this provider tags its `provider_items` entries with.
pub const NAME: &str = "claude-code";

/// Where the CLI is installed unless an operator says otherwise.
pub const DEFAULT_BINARY: &str = "/usr/local/bin/claude";

/// What moves it. Deliberately not `*_BASE_URL`: nothing here is a URL.
pub const BINARY_VAR: &str = "ATOMA_CLAUDE_BIN";

/// `ANTHROPIC_API_KEY`, which this provider does not read: it is removed from the
/// child's environment so an inherited key cannot spend an API account where a
/// subscription was meant. An API key is `anthropic`'s credential.
pub const API_KEY_VAR: &str = "ANTHROPIC_API_KEY";

/// The one credential this provider advertises, and the one the CLI reads.
pub const OAUTH_VAR: &str = "CLAUDE_CODE_OAUTH_TOKEN";

/// The variable that moves the CLI's own config directory.
const CONFIG_DIR_VAR: &str = "CLAUDE_CONFIG_DIR";

/// The directory this provider keeps under the run's session directory: the CLI's own
/// state in `config/`, and the transcript a resumed run hands back to it in `transcripts/`.
///
/// Neither is the session. `session.json` carries the transcript, and this directory is
/// what a run rebuilds from it and works in; a run whose session directory was restored
/// somewhere else writes it again from the record.
const SESSION_DIR_NAME: &str = "claude-code";

/// The keys of the record this provider keeps in [`Session::provider_session`]: the CLI's
/// own name for the session, how much of `messages` the transcript already holds, and the
/// transcript itself.
const TRANSCRIPT_KEY: &str = "transcript";
const SESSION_ID_KEY: &str = "session_id";
const COVERS_KEY: &str = "covers";

/// The binary to run, given what the environment holds for [`BINARY_VAR`].
///
/// Blank counts as unset: a variable exported empty is a workflow that meant to set
/// a secret and did not, and running `/usr/local/bin/claude` with an error about the
/// credential is a better answer than "No such file or directory".
pub fn binary_from(raw: Option<&str>) -> String {
    match raw.map(str::trim) {
        Some(value) if !value.is_empty() => value.to_string(),
        _ => DEFAULT_BINARY.to_string(),
    }
}

/// The credential to hand the CLI, and the variable it expects it under.
///
/// One name, so there is nothing to resolve: the token is the credential, and an API
/// key is not a fallback for it. A blank value counts as unset — a variable exported
/// empty is a workflow that meant to set a secret and did not. The lookup is supplied
/// rather than reached for so the rule is testable without writing into this process's
/// environment.
fn credential_from(lookup: impl Fn(&str) -> Option<String>) -> Result<(&'static str, String)> {
    if let Some(value) = lookup(OAUTH_VAR).filter(|value| !value.is_empty()) {
        return Ok((OAUTH_VAR, value));
    }
    bail!(
        "the claude-code provider needs {OAUTH_VAR}, and it is not set. Set it to a Claude \
         subscription token; an API key is what the anthropic provider reads, not this one."
    )
}

/// The credential for this run, resolved against what the caller holds.
pub fn auth(credentials: &Credentials) -> Result<(&'static str, String)> {
    credential_from(|name| credentials.get(name))
}

/// An `LlmPort` that answers by running `claude -p` once per call.
pub struct ClaudeCodeClient {
    binary: String,
    /// The variable the CLI reads it from, and the value.
    credential: (&'static str, String),
    /// How long one `claude -p` may take, from `ATOMA_LLM_TIMEOUT`.
    ///
    /// A provider that hung up answers this in HTTP's own timeout; a process is not a
    /// request, so without this the child outlives the run's own ceilings — `max_runtime`
    /// and the stop file are only read between iterations — and a stalled CLI hangs a
    /// run that both of them say should already have stopped.
    ceiling: Duration,
    /// The run's tool servers, once the runner has handed them over, and the
    /// `--mcp-config` body generated from them. `None` means a run with no tool
    /// servers at all.
    servers: OnceLock<HandedServers>,
    /// Whether the tools that could not be carried have been named in a warning
    /// already. One line per run, not one per turn: the definitions are the same every
    /// time, and a warning repeated on each of a run's turns is a warning people learn
    /// to skip.
    warned_uncarried: AtomicBool,
    /// Where this run's session is kept, once the runner has said. `None` means the run
    /// keeps no session file: then this provider keeps no transcript either, resumes
    /// nothing, and records nothing.
    session: OnceLock<SessionStore>,
    /// The transcript this run continues: the record taken out of the session before the
    /// first turn, or the one this run's last completion kept.
    ///
    /// In memory rather than on disk because the session file is the record: what is read
    /// at the start and written back at the end is this value, and the file under
    /// `claude-code/transcripts/` exists only so `--resume` and the CLI have a path.
    record: Mutex<Option<Record>>,
    /// What the CLI's own agent loop has repeated. One per run, not per completion: a run
    /// told what it is repeating is judged on what it does next, so the count has to keep
    /// climbing across turns (see `infra::llm::loop_guard`).
    loop_guard: Mutex<CliLoopGuard>,
}

/// Whether a call is a turn of the session this run continues.
///
/// The two are not the same inference, and the difference is exactly what the record is
/// allowed to do. A turn is appended to the conversation: `--resume` continues it, and the
/// utterance it answers is a message in it. A call outside the session — compaction's summary
/// is the only one — is a fresh inference over a prefix of the conversation whose answer
/// replaces that prefix; resuming the record for it would hand the CLI a prompt older than
/// the one being summarized, and recording its answer would make the summary of part of the
/// conversation into the conversation.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Turn {
    Session,
    Outside,
}

/// A transcript this provider keeps for a session, and how much of the session it covers.
#[derive(Debug, Clone)]
struct Record {
    /// The CLI's own name for the session the transcript is filed under.
    session_id: String,
    /// How many of the session's non-system messages the transcript already holds.
    ///
    /// Counted rather than held as an index because a run replaces the system message with
    /// its own prompt: a position would move with that, a count of what the CLI has seen
    /// does not.
    covers: usize,
    /// The CLI's transcript, byte for byte, in the CLI's own format.
    transcript: String,
}

impl Record {
    /// What [`Session::provider_session`] holds for this record.
    fn state(&self) -> Value {
        serde_json::json!({
            SESSION_ID_KEY: self.session_id,
            COVERS_KEY: self.covers,
            TRANSCRIPT_KEY: self.transcript,
        })
    }

    /// The record a session carries, or the error a session cannot be resumed with.
    ///
    /// Nothing here repairs or guesses: a record with no transcript, one whose transcript is
    /// empty, and one that does not say what it covers are all a session that says it
    /// continues elsewhere and cannot. Starting a new CLI session over one would be the
    /// cover-up this error exists to prevent.
    fn from_state(state: &Value) -> Result<Self> {
        let session_id = state
            .get(SESSION_ID_KEY)
            .and_then(Value::as_str)
            .filter(|id| file_name_of(id).is_some())
            .ok_or_else(|| unreadable_record("it names no CLI session"))?;
        let covers = state
            .get(COVERS_KEY)
            .and_then(Value::as_u64)
            .filter(|covers| *covers > 0)
            .ok_or_else(|| {
                unreadable_record("it does not say how much of the conversation it holds")
            })? as usize;
        let transcript = state
            .get(TRANSCRIPT_KEY)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .ok_or_else(|| unreadable_record("it carries no transcript"))?;
        Ok(Record {
            session_id: session_id.to_string(),
            covers,
            transcript: transcript.to_string(),
        })
    }
}

/// The error a session's unreadable record is: what is wrong, and the two ways forward.
fn unreadable_record(what: &str) -> anyhow::Error {
    anyhow::anyhow!(
        "claude-code: this session carries a transcript record that cannot be read: {what}. \
         The record is the CLI's own conversation and cannot be rebuilt from the session's \
         messages, so there is nothing to resume from. Restore the session file from a copy \
         that has it, or run without --in-session to start a new session."
    )
}

/// This run's scratch under the directory it keeps the session in.
///
/// Nothing here is the session: the transcript a session continues travels in the session
/// file, and this is what a run rebuilds it into and where the CLI works.
struct SessionStore {
    /// The directory the run's session file lives in: what a path recorded by a session
    /// written before the record existed is resolved against.
    dir: PathBuf,
    /// `CLAUDE_CONFIG_DIR`: the CLI's own state, so the transcript it writes lands
    /// inside the session directory rather than in `~/.claude`, where nothing would know
    /// to keep it with the session it belongs to.
    config: PathBuf,
    /// The transcript this run hands the CLI: one file per session, at a path atoma chose.
    ///
    /// A copy rather than the CLI's own file, because that one is filed under a
    /// directory named for the working directory — a name this provider would otherwise
    /// have to work out, and one that says where a run happened rather than which
    /// session it was.
    transcripts: PathBuf,
}

/// What the CLI is told about the run's servers, and where the names came from.
struct HandedServers {
    /// The `{"mcpServers": …}` body, written to a file per completion rather than kept
    /// in one for the run. See [`WrittenFile`] for why that lifetime is the only one
    /// that holds.
    config: Value,
    /// The `{"hooks": …}` body carrying the run's tool hooks as Claude Code hooks, and
    /// the one that records a tool ending the run. See [`crate::infra::claude_hooks`].
    settings: Value,
    /// Where that hook records the ending, and what this provider reads after the child
    /// exits.
    ended: Marker,
    /// The same servers, kept for the one thing that cannot be read back out of the
    /// body: telling atoma's tool names from Claude Code's.
    servers: Vec<ToolDef>,
}

/// The file the tool hook writes when a call ended the run.
///
/// A file rather than a value in this process's memory, because the two sides that need
/// it are different programs: `atoma claude-hook` is spawned by the CLI, inside the
/// child, and this provider reads the answer after the child has exited. See
/// [`crate::infra::claude_hooks::session_end_in`] for how the hook decides.
///
/// Cleared before every completion, so it can only ever describe the turn that just ran:
/// a marker left standing would end the next turn of a run that was still working. That
/// is also why it is not consulted for [`Turn::Outside`] — an inference outside the
/// session cannot end it.
struct Marker {
    path: PathBuf,
}

impl Marker {
    /// A path nothing else holds, created when the run's servers are first handed over.
    fn new() -> Result<Self> {
        Ok(Self {
            path: unique_path("session-ended", "txt")?,
        })
    }

    /// Empty the file, so what is read afterwards belongs to this completion.
    ///
    /// A failure here is not swallowed: a marker that could not be cleared would report
    /// the PREVIOUS turn's ending as this one's, and a run that ends early on that loses
    /// the report it was about to write. The temp directory being unwritable is also
    /// what makes the two `WrittenFile`s fail, before any turn is paid for.
    fn clear(&self) -> Result<()> {
        std::fs::write(&self.path, "").with_context(|| {
            format!(
                "failed to clear the file the claude-code provider records a tool ending \
                 the run in, at {}",
                self.path.display()
            )
        })
    }

    /// How the last completion's tools said the run was over, when one did.
    ///
    /// An unreadable or empty file both mean "nothing was recorded", which is the answer
    /// that leaves the run as it was.
    fn found(&self) -> Option<String> {
        std::fs::read_to_string(&self.path)
            .ok()
            .map(|found| found.trim().to_string())
            .filter(|found| !found.is_empty())
    }
}

impl Drop for Marker {
    fn drop(&mut self) {
        // Best effort, for the reason `WrittenFile` gives: an ending is not allowed to
        // become an error because a file in the temp directory could not be removed.
        if let Err(error) = std::fs::remove_file(&self.path) {
            tracing::warn!(
                path = %self.path.display(),
                %error,
                "could not remove the file the claude-code provider recorded a tool ending \
                 the run in"
            );
        }
    }
}

impl ClaudeCodeClient {
    pub fn new(binary: String, credential: (&'static str, String), ceiling: Duration) -> Self {
        ClaudeCodeClient {
            binary,
            credential,
            ceiling,
            servers: OnceLock::new(),
            warned_uncarried: AtomicBool::new(false),
            session: OnceLock::new(),
            record: Mutex::new(None),
            loop_guard: Mutex::new(CliLoopGuard::default()),
        }
    }

    /// Generate what the CLI is told about the run's servers, once.
    ///
    /// Failure here is a server the CLI cannot be told about, which is a configuration
    /// defect: the caller gets it before the run spends a turn, rather than as a run
    /// whose tools silently did nothing. That includes a tools file whose hooks exist
    /// but cannot be handed over — a run whose lists would not be enforced is a run
    /// that should not start.
    fn remember_tool_servers(&self, servers: &[ToolDef]) -> Result<()> {
        // Nothing to generate, and neither `--mcp-config` nor `--settings` is passed: a
        // run with no tool servers has no MCP tools to gate, which is a different
        // arrangement from a run whose servers all failed to load and worth keeping
        // distinguishable.
        if servers.is_empty() || self.servers.get().is_some() {
            return Ok(());
        }
        let config = mcp_config(servers)?;
        let ended = Marker::new()?;
        let settings = claude_hooks::settings(servers, &ended.path)?;
        tracing::info!(
            "claude-code: {} tool server(s) will be given to the CLI with --mcp-config",
            servers.len()
        );
        // The guard above is the only other writer, so this cannot lose; a loser would
        // simply drop the body it generated.
        let _ = self.servers.set(HandedServers {
            config,
            settings,
            ended,
            servers: servers.to_vec(),
        });
        Ok(())
    }

    /// Name the offered tools Claude Code has no name for, once.
    ///
    /// Not a refusal: the runner always offers `load_skill`, so refusing would refuse
    /// every run of this provider. Silence was the other option and is worse — an agent
    /// told by its own instructions to call a tool the CLI does not have spends a turn
    /// finding out.
    fn warn_about_uncarried(&self, definitions: &[Value]) {
        // Empty when the run has no servers at all, which is not a reason to stay
        // quiet: every definition atoma offers is then one the CLI cannot be given.
        let servers: &[ToolDef] = self
            .servers
            .get()
            .map(|handed| handed.servers.as_slice())
            .unwrap_or_default();
        let uncarried: Vec<&str> = definitions
            .iter()
            .filter_map(definition_name)
            .filter(|name| claude_tool_name(name, servers).is_none())
            .collect();
        if uncarried.is_empty() || self.warned_uncarried.swap(true, Ordering::Relaxed) {
            return;
        }
        tracing::warn!(
            tools = %uncarried.join(", "),
            "claude-code reaches the model only through MCP servers, so these tools have \
             no name on its side: a tool no server of this run offers cannot be given to \
             the CLI at all — atoma serves `load_skill` over MCP for exactly this reason \
             (see `atoma skill-server`) — and a server with `unprefixed` is reached as \
             mcp__<server>__<tool> instead of its bare name"
        );
    }

    /// Ask, and ask again when the process rather than the model ended the turn.
    ///
    /// Each attempt is a new process from the same messages. A lost turn has nothing to
    /// continue — unlike a stream this repository read itself, whose partial answer is
    /// carried into the re-ask — so the whole request is sent again, and text an earlier
    /// attempt already handed to `on_delta` is not withdrawn: the response returned here is
    /// the one that stands. What is not asked for again is a verdict, and [`TurnLost`] says
    /// which failures those are.
    ///
    /// `on_delta` is `None` on the non-streaming path, and the same transport serves
    /// both. The flags that make the CLI emit partial messages are passed either way,
    /// so the two paths differ in whether anyone is listening rather than in how the
    /// answer is produced — one way for a delta to arrive is one way for it to be
    /// checked against the repetition breaker.
    ///
    /// `turn` decides what the record does: a turn resumes it and replaces it, a call
    /// outside the session does neither. See [`Turn`].
    async fn ask(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        mut on_delta: Option<&mut DeltaHandler<'_>>,
        turn: Turn,
    ) -> Result<LlmResponse> {
        let mut attempts = CliAttempts::new(NAME);
        loop {
            let failure = match self
                .ask_once(
                    model,
                    messages,
                    tools,
                    extra_body,
                    on_delta.as_deref_mut(),
                    turn,
                )
                .await
            {
                Ok(response) => return Ok(response),
                Err(error) => error,
            };
            if let Some(error) = attempts.failed(failure).await {
                return Err(error);
            }
        }
    }

    /// Ask once: spawn, stream, and wait.
    ///
    /// `turn` decides what the record does: a turn resumes it and replaces it, a call
    /// outside the session does neither. See [`Turn`].
    async fn ask_once(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        mut on_delta: Option<&mut DeltaHandler<'_>>,
        turn: Turn,
    ) -> Result<LlmResponse> {
        if !extra_body.is_empty() {
            bail!(
                "the claude-code provider does not accept extra_body ({}): it runs a \
                 subprocess, so there is no request body to merge into.",
                extra_body.keys().cloned().collect::<Vec<_>>().join(", ")
            );
        }
        if let Some(definitions) = tools {
            self.warn_about_uncarried(definitions);
        }

        // Written for this completion, not for the run: see [`WrittenFile`]. Bound here
        // so each lives exactly as long as the child that reads it.
        let handed = self.servers.get();
        let config = handed
            .map(|handed| WrittenFile::write("mcp-config", &handed.config))
            .transpose()?;
        let settings = handed
            .map(|handed| WrittenFile::write("settings", &handed.settings))
            .transpose()?;
        // Cleared before the child starts, so what is read after it exits describes this
        // completion and not one before it: see [`Marker`].
        if let Some(handed) = handed {
            handed.ended.clear()?;
        }

        let mut command = tokio::process::Command::new(&self.binary);
        command
            .arg("-p")
            .args(["--output-format", "stream-json"])
            .arg("--verbose")
            .arg("--include-partial-messages")
            .args(["--permission-mode", "bypassPermissions"])
            .args(["--model", model])
            // The CLI's own agent loop is the one that runs, so its built-in tools are
            // not this run's to offer: under `bypassPermissions` they would execute on
            // whatever the run was given, which is what atoma's own tools exist to
            // replace. `""` removes every one of them but `EndConversation`, which the
            // CLI keeps while an MCP tool remains -- accepted, and the one residue of
            // this flag.
            .args(["--tools", ""])
            // `.mcp.json` in the working directory, `~/.claude.json` and any plugin are
            // servers nobody here declared. A run's tools are the ones the tools file
            // lists and nothing else, which is also what keeps a repository atoma was
            // pointed at from adding tools to the run.
            .arg("--strict-mcp-config");
        if let Some(config) = config.as_ref() {
            command.arg("--mcp-config").arg(config.path());
        }
        // The run's hooks, in the CLI's own mechanism: see `infra::claude_hooks` for the
        // mapping and for the shim the handlers run. Written whenever the run has any tool
        // server, whether or not its file declares hooks: every server's section also
        // carries the `PostToolUse` handler that sees a tool ending the run. Restoring the
        // earlier optimization — skipping `--settings` when no hook is declared — would
        // remove that handler from servers that declare nothing, and an ending such a
        // server declares would then go unseen.
        if let Some(settings) = settings.as_ref() {
            command.arg("--settings").arg(settings.path());
        }
        // Not `--bare`: bare mode is exactly what refuses `--settings`, and that is the
        // flag the run's hooks travel in.
        if let Some(system) = system_prompt(messages) {
            command.arg("--system-prompt").arg(system);
        }

        // The history the CLI already has: the transcript this session carries, written out
        // again under the run's session directory by `resume_session`. `--resume` with a
        // path is documented, and a path rather than a session id is what keeps this from
        // depending on where the CLI files its sessions.
        let resume = match (turn, self.record.lock().unwrap().clone()) {
            (Turn::Outside, _) => None,
            (Turn::Session, Some(record)) if record.covers > non_system_count(messages) => {
                // The conversation is shorter than the record describes: compaction replaced
                // its prefix with a summary partway through this run, so the CLI's transcript
                // is a conversation these messages are not a continuation of, and resuming it
                // would send the CLI nothing at all -- `prompt_start` lands past the end. The
                // turn starts a new CLI session from the messages as they are, and its answer
                // becomes the record.
                tracing::warn!(
                    covers = record.covers,
                    messages = non_system_count(messages),
                    "claude-code: the conversation is shorter than this session's transcript \
                     -- a compaction replaced its prefix -- so the CLI is not resumed for this \
                     turn. It starts a new session from the messages as they are."
                );
                None
            }
            (Turn::Session, Some(record)) => {
                let Some(store) = self.session.get() else {
                    bail!(
                        "claude-code: this session continues in a transcript of its own, and \
                         this run has no session directory to hand it to the CLI from. Pass \
                         --in-session or --out-session naming the session this continues."
                    );
                };
                let transcript = store.record_file(&record.session_id);
                if !transcript.is_file() {
                    bail!(
                        "the claude-code session continues in the transcript at {}, and that \
                         file is not there. A record that was there when the session was \
                         loaded and is gone now cannot be resumed: run without --in-session \
                         to start again, or restore the file.",
                        transcript.display()
                    );
                }
                Some((transcript, record.covers))
            }
            (Turn::Session, None) => {
                // A session that names a transcript nobody took out of it: this provider was
                // not handed the session before the turn, and starting fresh would abandon
                // the conversation the record holds.
                if let Some((recorded, _, _)) = legacy_pointer(messages) {
                    bail!(
                        "claude-code: this session continues in the transcript {recorded}, \
                         which was not restored before this turn. The session is handed over \
                         with `LlmPort::resume_session`; without it there is nothing to \
                         resume from, and a new CLI session would silently replace the old \
                         conversation."
                    );
                }
                None
            }
        };
        if let Some((transcript, _)) = resume.as_ref() {
            command.arg("--resume").arg(transcript);
        }

        // Both cleared first, then the one this run resolved: a value inherited from
        // the environment would otherwise sit beside the chosen one and the CLI, not
        // this adapter, would decide which wins.
        command
            .env_remove(API_KEY_VAR)
            .env_remove(OAUTH_VAR)
            .env(self.credential.0, &self.credential.1);

        // Inside the session directory rather than `~/.claude`: the transcript the CLI
        // writes is then in the place a caller keeps the session in, and the next turn
        // of this run reads it back from there.
        if let Some(session) = self.session.get() {
            command.env(CONFIG_DIR_VAR, &session.config);
        }

        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            // Two things end this call before the child does -- a delta handler that
            // refuses a token, and the ceiling below -- and neither may leave a process
            // running with nobody reading its pipes.
            .kill_on_drop(true)
            .spawn()
            .with_context(|| {
                format!(
                    "failed to start the claude CLI at {}; set {BINARY_VAR} to its path",
                    self.binary
                )
            })?;

        // The prompt goes through a task rather than being written before the read
        // begins: a conversation larger than the pipe buffer would deadlock against a
        // child that has not started draining it.
        //
        // On a resumed turn only what the CLI does not already have: the messages the
        // transcript covers are in its context, and sending them again would put the
        // conversation twice into a context the CLI has already paid for.
        let prompt = render_prompt(
            &messages[prompt_start(messages, resume.as_ref().map_or(0, |(_, covers)| *covers))..],
        );
        let mut stdin = child.stdin.take().expect("stdin is piped");
        tokio::spawn(async move {
            // A child that died before reading makes this fail with a broken pipe,
            // and the exit status and its stderr are what report that. Only the close
            // matters here: it is what tells the CLI the prompt is complete.
            let _ = stdin.write_all(prompt.as_bytes()).await;
            drop(stdin);
        });

        // Drained beside stdout, because a child that fills either pipe blocks.
        let stderr = child.stderr.take().expect("stderr is piped");
        let stderr = tokio::spawn(async move {
            let mut out = String::new();
            let _ = BufReader::new(stderr).read_to_string(&mut out).await;
            out
        });

        let stdout = child.stdout.take().expect("stdout is piped");
        let ceiling = self.ceiling;
        let finished = tokio::time::timeout(ceiling, async move {
            let mut lines = BufReader::new(stdout).lines();
            let mut result: Option<ResultMessage> = None;
            // The calls the CLI's own agent loop made this turn, and the ones whose
            // result has not arrived yet. This is the only place a provider can see what
            // its CLI repeated, so it is what the loop guard is fed (#181).
            let mut calls: Vec<CliCall> = Vec::new();
            let mut pending: HashMap<String, PendingCall> = HashMap::new();
            while let Some(line) = lines
                .next_line()
                .await
                .context("failed to read claude -p's output")
                .map_err(TurnLost::of)?
            {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                // A lost turn: a line this CLI was still writing when it died is JSON no
                // parser accepts, and the next attempt prints it whole. A line that parses
                // and holds the wrong shape fails below instead, where it is not re-asked.
                let event: Value = serde_json::from_str(line)
                    .with_context(|| format!("claude -p emitted a line that is not JSON: {line}"))
                    .map_err(TurnLost::of)?;

                match event.get("type").and_then(Value::as_str) {
                    Some("stream_event") => {
                        if let (Some(text), Some(handler)) = (text_delta(&event), on_delta.as_mut())
                        {
                            handler(text)?;
                        }
                    }
                    Some("assistant") => {
                        for call in tool_uses(&event) {
                            pending.insert(call.id.clone(), call);
                        }
                    }
                    Some("user") => {
                        for answer in tool_results(&event) {
                            // A result for a call this turn never made -- a subagent's, or
                            // one from before the resumed transcript -- is not this run's
                            // sequence and is left alone.
                            let Some(call) = pending.remove(&answer.id) else {
                                continue;
                            };
                            calls.push(CliCall::new(&call.name, &call.arguments, answer.outcome));
                        }
                    }
                    // The last one wins. A task notification can start another turn
                    // after a result, and the run ends on the answer to the final turn.
                    Some("result") => {
                        // Not [`TurnLost`]: this is a message that parsed, in a shape this
                        // provider does not read, and a second process sends the same
                        // request and prints the same shape.
                        result = Some(
                            serde_json::from_value(event)
                                .context("failed to read claude -p's result message")?,
                        );
                    }
                    _ => {}
                }
            }

            let status = child
                .wait()
                .await
                .context("claude -p did not exit")
                .map_err(TurnLost::of)?;
            Ok::<_, anyhow::Error>((status, result, calls))
        })
        .await;

        // A timed-out child is dropped with the future, and `kill_on_drop` is what
        // makes that a kill rather than a process left running with nobody reading it.
        let Ok(finished) = finished else {
            return Err(TurnLost::of(anyhow!(
                "claude -p did not finish within {}s, the ceiling one completion has \
                 (ATOMA_LLM_TIMEOUT); the process was killed. Raise that if this provider \
                 legitimately takes longer per turn.",
                ceiling.as_secs()
            )));
        };
        let (status, result, calls) = finished?;
        let stderr = stderr.await.unwrap_or_default();
        let stderr = stderr.trim();

        if let Some(result) = result {
            if result.is_error || result.subtype != "success" {
                // The model's own error answer is a verdict about this request: the same
                // request reaches it again, so it is reported rather than retried.
                bail!(
                    "claude -p ended with {}: {}",
                    result.subtype,
                    result.detail()
                );
            }
            if !status.success() {
                return Err(TurnLost::of(anyhow!(
                    "{}",
                    with_stderr(
                        format!("claude -p exited with {status} after reporting success"),
                        stderr,
                    )
                )));
            }
            let mut response = self.answered(result, messages, turn);
            // The loop guard's input (#181): the calls this turn's own agent loop made,
            // judged by the inference loop's tracker. Only a turn of this session has a
            // sequence a run can be going round in -- a compaction's summary is a
            // different request whose calls are not the conversation's.
            if turn == Turn::Session {
                let mut guard = self.loop_guard.lock().unwrap();
                guard.observe(&calls);
                response.loop_verdict = guard.take_verdict();
            }
            // What the CLI did with the tools it ran: a `session_ends` declaration never
            // came back through `ToolPort`, so the ending is reported here or nowhere.
            // A turn outside the session cannot end it, so its marker is ignored.
            if turn == Turn::Session {
                if let Some(found) = handed.and_then(|handed| handed.ended.found()) {
                    tracing::info!(
                        found,
                        "claude-code: a tool ended the run; the assistant's trailing text is \
                         dropped and the run ends as SessionEnded"
                    );
                    response.session_ended = true;
                    // Dropped rather than returned: the model wrote it after the run's
                    // work was done, not knowing a tool had ended the run, and a
                    // completed response is what would make it the run's answer.
                    for choice in &mut response.choices {
                        choice.message.content = None;
                    }
                }
            }
            return Ok(response);
        }

        // The process died without ever saying it had answered: nothing of this turn
        // reached the messages, so it is a turn the same request can ask for again.
        Err(TurnLost::of(anyhow!(
            "{}",
            with_stderr(
                format!("claude -p exited with {status} without a result message"),
                stderr,
            )
        )))
    }

    /// The response for a completion that answered, with the session's transcript record kept
    /// up to date.
    ///
    /// The transcript is kept before the record is replaced, and a transcript that could not
    /// be kept leaves the previous record in place: an updated record covering a file atoma
    /// failed to write would turn the next run's resume into an error about its own failure.
    /// `messages` is what this turn sent the CLI, so the transcript covers all of it and the
    /// answer about to be appended.
    fn answered(&self, result: ResultMessage, messages: &[Message], turn: Turn) -> LlmResponse {
        let session_id = result.session_id.clone();
        let response = result.into_response();
        if turn == Turn::Outside {
            // Not this session's turn: the CLI's file is left where it wrote it, and the
            // record stays the one the conversation's last turn made.
            return response;
        }
        if let (Some(store), Some(session_id)) = (self.session.get(), session_id) {
            if let Some(transcript) = store.keep_transcript(&session_id) {
                *self.record.lock().unwrap() = Some(Record {
                    session_id,
                    covers: non_system_count(messages) + 1,
                    transcript,
                });
            }
        }
        response
    }
}

/// A failure, with the child's stderr after it when it said anything.
///
/// The CLI reports a bad flag to stderr before the run starts, and a run that failed
/// inside itself on stdout as a result. Both are worth the line that carries them, and
/// an empty stderr is not worth a trailing colon.
fn with_stderr(message: String, stderr: &str) -> String {
    if stderr.is_empty() {
        message
    } else {
        format!("{message}: {stderr}")
    }
}

impl SessionStore {
    /// The store for a run whose session file lives in `dir`.
    ///
    /// Both directories are created here, before the first turn: an unwritable session
    /// directory is worth failing on now rather than after a completion has been paid
    /// for and its transcript cannot be kept.
    fn for_dir(dir: &Path) -> Result<Self> {
        let dir = absolute(dir)?;
        let root = dir.join(SESSION_DIR_NAME);
        let store = SessionStore {
            dir,
            config: root.join("config"),
            transcripts: root.join("transcripts"),
        };
        for path in [&store.config, &store.transcripts] {
            std::fs::create_dir_all(path)
                .with_context(|| format!("claude-code: could not create {}", path.display()))?;
        }
        Ok(store)
    }

    /// Keep this completion's transcript, and say what it now holds.
    ///
    /// `None`, with a warning, when there is nothing to keep or it could not be read. A turn
    /// that answered is not failed over the record of it: the previous record stays, which
    /// covers what the CLI had before this turn, and the next run sends the messages after it
    /// instead of resuming from a file atoma itself failed to write.
    fn keep_transcript(&self, session_id: &str) -> Option<String> {
        let Some(name) = file_name_of(session_id) else {
            tracing::warn!(
                session = session_id,
                "claude-code: the CLI named a session that is not a file name; this \
                 session's transcript is not kept and it will not resume"
            );
            return None;
        };
        let kept = self.record_file(name);
        if let Some(written) = self.cli_transcript(name) {
            // Which of the two a resumed CLI appends to is checked against the real CLI
            // after merge (docs/configuration.md says so), so take the newer rather than
            // assume: a stale CLI copy must not overwrite the turns added to atoma's.
            if written_is_newer_than(&written, &kept) {
                if let Err(error) = std::fs::copy(&written, &kept) {
                    tracing::warn!(
                        %error,
                        transcript = %kept.display(),
                        "claude-code: could not keep this completion's transcript; the \
                         session will not resume from it"
                    );
                    return None;
                }
            }
        }
        match std::fs::read_to_string(&kept) {
            Ok(transcript) if !transcript.is_empty() => Some(transcript),
            Ok(_) => {
                tracing::warn!(
                    transcript = %kept.display(),
                    "claude-code: the transcript the CLI left is empty; this session will \
                     not resume from it"
                );
                None
            }
            Err(error) => {
                tracing::warn!(
                    %error,
                    transcript = %kept.display(),
                    "claude-code: could not read this completion's transcript; the session \
                     will not resume from it"
                );
                None
            }
        }
    }

    /// Where a recorded transcript is written for this run, absolute.
    ///
    /// The file a record is written out to, and the path `--resume` is given: the CLI is
    /// another process, and a relative path would be relative to its own working directory.
    fn record_file(&self, session_id: &str) -> PathBuf {
        self.transcripts.join(format!("{session_id}.jsonl"))
    }

    /// Write a record's transcript out where this run's CLI can be given it.
    ///
    /// The session file is the copy that travels; this is the working copy a run resumes
    /// from, rebuilt from the record each time rather than carried with the session.
    fn materialise(&self, record: &Record) -> Result<()> {
        let path = self.record_file(&record.session_id);
        std::fs::write(&path, &record.transcript)
            .with_context(|| format!("claude-code: could not write {}", path.display()))
    }

    /// The file a recorded path names, in this run's session directory and absolute.
    ///
    /// `join` leaves an absolute path alone, so a path somebody wrote by hand still
    /// resolves. Only a session written before the record existed has such a path now.
    fn resolved(&self, recorded: &str) -> PathBuf {
        self.dir.join(recorded)
    }

    /// The transcript the CLI filed for `session_id`, before any copy of atoma's.
    ///
    /// The one place this provider reads the CLI's on-disk layout, and it reads no
    /// content: the CLI files a session under a directory named for the working
    /// directory, so the file is looked for one level down rather than its name worked
    /// out. What comes back is copied away from it, so a layout that moves costs the
    /// next completion's copy and nothing else.
    fn cli_transcript(&self, name: &str) -> Option<PathBuf> {
        let file = format!("{name}.jsonl");
        let projects = std::fs::read_dir(self.config.join("projects")).ok()?;
        projects
            .flatten()
            .map(|entry| entry.path().join(&file))
            .find(|candidate| candidate.is_file())
    }
}

/// `dir` as an absolute path.
///
/// `--resume` and `CLAUDE_CONFIG_DIR` both name a place a subprocess is sent to, and a
/// relative path is relative to wherever that process was started.
fn absolute(dir: &Path) -> Result<PathBuf> {
    if dir.is_absolute() {
        return Ok(dir.to_path_buf());
    }
    let cwd =
        std::env::current_dir().context("claude-code: could not read the working directory")?;
    Ok(cwd.join(dir))
}

/// The CLI's session id, as a file name.
///
/// The id is joined into a path and comes from another program: a value carrying `/` or
/// `..` would name a file outside the session directory. A uuid is letters, digits and
/// dashes, and anything else is not a name this knows how to keep.
fn file_name_of(session_id: &str) -> Option<&str> {
    (!session_id.is_empty()
        && session_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-'))
    .then_some(session_id)
}

/// Whether `written` is at least as new as `kept`, and therefore the one to copy from.
///
/// A file that is not there has no stamp: `kept` absent means anything is newer than it,
/// `written` absent means nothing is.
fn written_is_newer_than(written: &Path, kept: &Path) -> bool {
    let stamp = |path: &Path| {
        std::fs::metadata(path)
            .and_then(|meta| meta.modified())
            .ok()
    };
    match (stamp(written), stamp(kept)) {
        (Some(written), Some(kept)) => written >= kept,
        (Some(_), None) => true,
        _ => false,
    }
}

/// The transcript a session written before the record existed points at.
///
/// `(recorded path, message index, the CLI's session id)` from the last message that carries
/// one, and `None` for a session that never had one. Read only to migrate such a session into
/// [`Session::provider_session`]; nothing writes these any more, because a path beside the
/// session is exactly what did not travel with it (#107). The pointer is on the answer that
/// ended the turn, so its position is how much of `messages` the transcript covers.
fn legacy_pointer(messages: &[Message]) -> Option<(&str, usize, Option<&str>)> {
    for (index, message) in messages.iter().enumerate().rev() {
        for item in message.provider_items.iter().flatten().rev() {
            if provider_item_owner(item) != Some(NAME) {
                continue;
            }
            if let Some(transcript) = item.get(TRANSCRIPT_KEY).and_then(Value::as_str) {
                return Some((
                    transcript,
                    index,
                    item.get(SESSION_ID_KEY).and_then(Value::as_str),
                ));
            }
        }
    }
    None
}

/// Remove the pointers a session written before the record existed carries, and say how
/// many were removed.
///
/// Called when such a session is migrated, so that a session which has been through this run
/// carries its transcript once, in the one place a provider other than this one never reads.
fn drop_legacy_pointers(messages: &mut [Message]) -> usize {
    let mut removed = 0;
    for message in messages {
        let Some(items) = message.provider_items.as_mut() else {
            continue;
        };
        let before = items.len();
        items.retain(|item| provider_item_owner(item) != Some(NAME));
        removed += before - items.len();
        if items.is_empty() {
            message.provider_items = None;
        }
    }
    removed
}

/// Take the transcript a pointer names out of the file beside the session and into the
/// record the session carries.
///
/// The file is the one thing a session saved by an older build kept outside its own file, so
/// this is the migration path, and it is read-only: the file stays where it is, and the
/// record is what the next save writes.
fn import_legacy_pointer(
    store: &SessionStore,
    messages: &[Message],
    recorded: &str,
    index: usize,
    session_id: Option<&str>,
) -> Result<Record> {
    let path = store.resolved(recorded);
    if !path.is_file() {
        bail!(
            "the claude-code session continues in the transcript at {}, and that file is not \
             there. A transcript kept beside the session does not travel with it: run without \
             --in-session to start a new session, or put the file back.",
            path.display()
        );
    }
    let transcript = std::fs::read_to_string(&path)
        .with_context(|| format!("claude-code: could not read {}", path.display()))?;
    if transcript.is_empty() {
        bail!(
            "the claude-code session continues in the transcript at {}, and it is empty, so \
             there is nothing in it to resume from. Run without --in-session to start a new \
             session.",
            path.display()
        );
    }
    let session_id = session_id
        .filter(|id| file_name_of(id).is_some())
        .map(str::to_string)
        .or_else(|| {
            path.file_stem()
                .and_then(|stem| stem.to_str())
                .filter(|stem| file_name_of(stem).is_some())
                .map(str::to_string)
        })
        .ok_or_else(|| unreadable_record("it names no CLI session"))?;
    let covers = messages[..=index]
        .iter()
        .filter(|message| message.role != "system")
        .count();
    if covers == 0 {
        bail!(
            "the claude-code session's transcript pointer sits on {} and covers none of the \
             conversation, so there is nothing it could be resumed from.",
            path.display()
        );
    }
    Ok(Record {
        session_id,
        covers,
        transcript,
    })
}

/// How many messages of `messages` a provider's own history can be measured in.
///
/// The system message is this run's, not the provider's: it travels as its own argument on
/// every turn and is not part of the conversation kept beside it, and a run replaces it with
/// the prompt it built. So everything a transcript covers is counted in the rest.
fn non_system_count(messages: &[Message]) -> usize {
    messages.iter().filter(|m| m.role != "system").count()
}

/// Where in `messages` the part a transcript does not cover starts.
///
/// The system messages before it are skipped for the same reason: they are passed on every
/// turn, never accumulated.
fn prompt_start(messages: &[Message], covers: usize) -> usize {
    let mut seen = 0;
    for (index, message) in messages.iter().enumerate() {
        if message.role == "system" {
            continue;
        }
        if seen == covers {
            return index;
        }
        seen += 1;
    }
    messages.len()
}

#[async_trait]
impl LlmPort for ClaudeCodeClient {
    async fn chat_completion(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
    ) -> Result<LlmResponse> {
        self.ask(model, messages, tools, extra_body, None, Turn::Session)
            .await
    }

    async fn chat_completion_streaming(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        self.ask(
            model,
            messages,
            tools,
            extra_body,
            Some(on_delta),
            Turn::Session,
        )
        .await
    }

    /// A request that is not a turn of this session: the CLI runs without `--resume`, gets
    /// the whole message list on stdin, and leaves the record alone. See [`Turn`].
    async fn chat_completion_outside_session(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        self.ask(
            model,
            messages,
            tools,
            extra_body,
            Some(on_delta),
            Turn::Outside,
        )
        .await
    }

    fn use_tool_servers(&self, servers: &[ToolDef]) -> Result<()> {
        self.remember_tool_servers(servers)
    }

    /// What Claude Code calls a tool atoma offered as `name`.
    ///
    /// Asked about one tool: `load_skill`, which atoma serves itself
    /// (`infra::skill_server`) and offers as `atoma_skills__load_skill`, so that Claude Code
    /// advertises it as `mcp__atoma_skills__load_skill`.
    fn carried_tool_name(&self, name: &str) -> Option<String> {
        Some(crate::infra::llm::mcp_namespaced_tool_name(name))
    }

    fn reset_loop_guard(&self) {
        self.loop_guard.lock().unwrap().reset_after_compaction();
    }

    fn use_session_dir(&self, dir: &Path) -> Result<()> {
        let store = SessionStore::for_dir(dir)?;
        tracing::info!(
            "claude-code: this run's CLI state is kept under {}",
            store.config.display()
        );
        // The guard above is the only other writer, so this cannot lose; a loser would
        // simply drop the second directory it was handed.
        let _ = self.session.set(store);
        Ok(())
    }

    /// Take this session's transcript record out, and rebuild the CLI's copy of it.
    ///
    /// Three things arrive here that are not a record: nothing at all (a new session, or one
    /// another provider wrote), another provider's record (left untouched -- the tag is the
    /// whole rule), and a session written before the record existed (a pointer on a message,
    /// whose file is taken into the session when it is still there). Everything else is the
    /// record this provider keeps, and a transcript that is gone or unreadable is an error:
    /// the caller asked to continue a session, and a new CLI session over the same messages
    /// would be that history disappearing without a word.
    fn resume_session(&self, session: &mut Session) -> Result<()> {
        let Some(store) = self.session.get() else {
            // No session file, so there is nowhere to rebuild a transcript. A record or a
            // pointer of this provider's is a caller asking to continue a session and
            // handing this run nothing to continue it from.
            if session.provider_state(NAME).is_some() || legacy_pointer(&session.messages).is_some()
            {
                bail!(
                    "claude-code: this session continues in a transcript of its own, and this \
                     run has no session directory to rebuild it in. Pass --in-session or \
                     --out-session naming the session this continues."
                );
            }
            return Ok(());
        };

        match session.provider_session.take() {
            Some(record) if record.provider != NAME => {
                session.provider_session = Some(record);
            }
            Some(record) => {
                let record = Record::from_state(&record.state)?;
                let held = non_system_count(&session.messages);
                if record.covers > held {
                    tracing::warn!(
                        covers = record.covers,
                        messages = held,
                        "claude-code: the session's transcript covers more of the conversation \
                         than the session now holds -- a compaction or an edit removed messages \
                         it was kept after -- so it is not continued. The CLI starts a new \
                         session from the messages as they are."
                    );
                    return Ok(());
                }
                store.materialise(&record)?;
                tracing::info!(
                    transcript = %store.record_file(&record.session_id).display(),
                    covers = record.covers,
                    "claude-code: the session's transcript was written back out of the session \
                     file, and the CLI resumes from it"
                );
                *self.record.lock().unwrap() = Some(record);
            }
            None => {
                let Some((recorded, index, session_id)) = legacy_pointer(&session.messages) else {
                    return Ok(());
                };
                // Owned before the messages are touched: the pointer is about to be removed
                // from them, and its path is worth the line this migration leaves.
                let recorded = recorded.to_string();
                let session_id = session_id.map(str::to_string);
                let record = import_legacy_pointer(
                    store,
                    &session.messages,
                    &recorded,
                    index,
                    session_id.as_deref(),
                )?;
                // The pointer was the old form of the record. Removed, so a session that has
                // been through this run carries its transcript once, where no other dialect
                // reads it.
                let removed = drop_legacy_pointers(&mut session.messages);
                tracing::warn!(
                    pointers = removed,
                    "claude-code: this session kept its transcript in {recorded}, beside \
                     itself, where a save and a restore does not carry it (#107). The \
                     transcript has been taken into the session file, so the session carries \
                     its own conversation from here."
                );
                session.provider_session = Some(ProviderSession {
                    provider: NAME.to_string(),
                    state: record.state(),
                });
                *self.record.lock().unwrap() = Some(record);
            }
        }
        Ok(())
    }

    fn keep_session_state(&self, session: &mut Session) {
        let Some(record) = self.record.lock().unwrap().clone() else {
            // Nothing this run kept and nothing it was handed: whatever record the session
            // carries is another provider's, written by a run that is not this one.
            return;
        };
        let held = non_system_count(&session.messages);
        if record.covers > held {
            tracing::warn!(
                covers = record.covers,
                messages = held,
                "claude-code: the transcript kept for this session covers more messages than \
                 the session now holds, so it is not written back: the next run starts a new \
                 CLI session from the messages as they are."
            );
            if session.provider_state(NAME).is_some() {
                session.provider_session = None;
            }
            return;
        }
        session.provider_session = Some(ProviderSession {
            provider: NAME.to_string(),
            state: record.state(),
        });
    }
}

/// One file a completion hands the CLI (`--mcp-config`, `--settings`), removed when
/// this is dropped.
///
/// Written per completion rather than once per run, and that is the whole point. A run's
/// ordinary endings include `std::process::exit` — the soft stops are an iteration
/// ceiling, a runtime ceiling, a stop file and a repeated turn, and `main` answers every
/// one of them with `exit(2)`, which runs no destructors. A file kept for the run is
/// therefore a file that outlives it, holding what the tools file routes to each server:
/// credentials, as often as not.
///
/// These live exactly as long as the child that reads them. `ask` ends before the run
/// decides anything, so nothing that ends a run can reach them.
///
/// A process killed with SIGKILL mid-completion can still leave one behind, and no
/// arrangement of files prevents that: it is one file, named for its pid and the clock,
/// readable only by this user.
struct WrittenFile {
    path: PathBuf,
}

impl WrittenFile {
    /// Write `body` to a new file named for `kind`, so a leftover says which flag it was
    /// for.
    fn write(kind: &str, body: &Value) -> Result<Self> {
        let path = unique_path(kind, "json")?;
        write_private(&path, &body.to_string())?;
        Ok(Self { path })
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for WrittenFile {
    fn drop(&mut self) {
        // Best effort. Removal is not allowed to turn an ending into an error, and a
        // file that could not be removed is worth a line rather than a failure.
        if let Err(error) = std::fs::remove_file(&self.path) {
            tracing::warn!(
                path = %self.path.display(),
                %error,
                "could not remove a file this completion wrote for the claude CLI; it stays readable to this user until it is deleted"
            );
        }
    }
}

/// The `--mcp-config` body for these servers: Claude Code's shape, not atoma's.
///
/// A server atoma starts is `command`/`args`/`env`. A server somebody else runs is
/// `type: http` with `url` and `headers`, which is the only kind Claude Code has that
/// takes headers. The key is the server's name, and that is what makes the two sides'
/// tool names line up: the CLI calls an MCP tool `mcp__<name>__<tool>`, and atoma
/// labels a prefixed server's tools `<name>__<tool>` — see [`claude_tool_name`].
///
/// A server atoma *starts* and then speaks HTTP to has no equivalent here: the CLI can
/// start a program and speak stdio to it, or connect to a url, not both. Refused rather
/// than written as one of the two, because a server that silently loses its transport is
/// a run whose tools do not work for a reason nothing said.
///
/// `request_timeout_secs` becomes the entry's per-server `timeout`, which is the nearest
/// thing Claude Code has: its clock bounds one tool call, where atoma's bounds every
/// request to the server. Two settings are not carried at all — `max_output_chars` and
/// `guess_severity_from_output` — because the CLI has no per-server setting for either;
/// `docs/configuration.md` says so where a person who set them will look.
pub fn mcp_config(servers: &[ToolDef]) -> Result<Value> {
    let mut entries = serde_json::Map::new();
    for server in servers {
        let mut entry = match server.url.as_deref() {
            Some(url) => {
                if !server.command.trim().is_empty() {
                    bail!(
                        "tool server '{}' is started by atoma and then spoken to over HTTP \
                         ({url}), and Claude Code has no way to express both: an MCP server \
                         there is either a command it starts over stdio or a url it connects \
                         to. Point the server at a url that is already running, or drop the \
                         url to let the CLI start it over stdio.",
                        server.name,
                    );
                }
                serde_json::json!({
                    "type": "http",
                    "url": url,
                    "headers": server.headers,
                })
            }
            None => serde_json::json!({
                "command": server.command,
                "args": server.args,
                "env": server.env,
            }),
        };
        // Milliseconds, because that is what the CLI reads. Written rather than left to
        // its default: a server that needs an hour on this side needs it there too, and
        // the CLI's own default for a call nobody bounded is about 28 hours.
        if let Some(secs) = server.request_timeout_secs {
            entry["timeout"] = Value::from(secs.saturating_mul(1000));
        }
        entries.insert(server.name.clone(), entry);
    }
    Ok(serde_json::json!({ "mcpServers": entries }))
}

/// What Claude Code calls a tool atoma offered as `name`, when the run's servers are
/// `servers`.
///
/// The CLI prefixes every MCP tool with the server it came from (`mcp__server__tool`),
/// and atoma's own label for the same tool is already `server__tool`, so the
/// correspondence is the `mcp__` in front — provided the server entry is keyed by the
/// name atoma gave it, which [`mcp_config`] does.
///
/// `None` for a name no server in the run accounts for. Two kinds arrive that way: a tool
/// no server offers, which cannot be given to the CLI at all — `load_skill` used to be one
/// and is now served over MCP for exactly this reason (`infra::skill_server`) — and the tools
/// of a server that sets `unprefixed`, whose atoma names carry no server, so which name the
/// CLI offers them under is not derivable from a definition alone.
pub fn claude_tool_name(name: &str, servers: &[ToolDef]) -> Option<String> {
    let (server, _) = name.split_once("__")?;
    servers.iter().find(|def| def.name == server)?;
    Some(crate::infra::llm::mcp_namespaced_tool_name(name))
}

/// A tool definition's name, as atoma offered it to the model.
fn definition_name(definition: &Value) -> Option<&str> {
    definition.pointer("/function/name").and_then(Value::as_str)
}

/// A path in the temp directory nothing else holds, for a file of `kind`.
///
/// The pid alone is not enough — a pid is reused, and `/tmp` outlives the processes
/// that wrote there — so the nanosecond clock is in the name as well and the file is
/// created with `create_new`, which is also what refuses a symlink planted at a
/// predictable path.
fn unique_path(kind: &str, extension: &str) -> Result<PathBuf> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    Ok(std::env::temp_dir().join(format!(
        "atoma-claude-{kind}-{}-{nanos}.{extension}",
        std::process::id()
    )))
}

/// Write a file only this user can read.
///
/// A tools file's `env` carries what it routes to a server, and that is a credential as
/// often as not; the mode is what keeps it out of another account's reach for the life
/// of the run. On a platform with no mode the file is written with the default the
/// platform has, which is the best that can be said there.
fn write_private(path: &Path, body: &str) -> Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path).with_context(|| {
        format!(
            "failed to write the file this completion hands the subprocess at {}",
            path.display()
        )
    })?;
    file.write_all(body.as_bytes())
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

/// The prompt the CLI is given in place of the default one.
///
/// The last system message, the same one the Anthropic adapter takes: a session that
/// carried two is a history somebody appended to, and the one the run assembled is
/// the last.
fn system_prompt(messages: &[Message]) -> Option<&str> {
    messages
        .iter()
        .filter(|message| message.role == "system")
        .filter_map(|message| message.content.as_ref())
        .filter_map(Value::as_str)
        .next_back()
}

/// The conversation as one prompt, for a CLI that takes one string.
///
/// A subprocess has no message array, so the transcript is written out with each
/// message's role in front of it. The system messages are absent: they go to
/// `--system-prompt`, which is the CLI's own slot for them, and repeating them here
/// would send them twice.
///
/// It is fed on stdin rather than passed as an argument because a single argv entry
/// is capped at 128 KiB on Linux, and a run resends the whole conversation every
/// turn.
fn render_prompt(messages: &[Message]) -> String {
    let mut out = String::new();
    for message in messages.iter().filter(|m| m.role != "system") {
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        match message.role.as_str() {
            "tool" => out.push_str(&format!(
                "[tool result {}]\n",
                message.tool_call_id.as_deref().unwrap_or("unknown")
            )),
            role => out.push_str(&format!("[{role}]\n")),
        }
        out.push_str(&text_of(message));
        for call in message.tool_calls.iter().flatten() {
            out.push_str(&format!(
                "\n[tool call {}] {}({})",
                call.id, call.function.name, call.function.arguments
            ));
        }
    }
    out
}

/// A message's text, from a plain string or from a content-block array.
///
/// A block of a kind this cannot carry — a picture — becomes a marker rather than
/// vanishing: the CLI takes text, and a silent hole in the conversation is what the
/// model then reasons around.
fn text_of(message: &Message) -> String {
    match message.content.as_ref() {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(blocks)) => blocks
            .iter()
            .map(|block| match block.get("type").and_then(Value::as_str) {
                Some("text") => block
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                Some(other) => format!("[{other}]"),
                None => String::new(),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Some(other) => other.to_string(),
        None => String::new(),
    }
}

/// The text a stream event carried, if it carried any of this turn's.
///
/// `stream_event` wraps one of the Messages API's own events; the text arrives as a
/// `content_block_delta` whose delta is a `text_delta`. Everything else — a thinking
/// delta, a tool call's input — is not text the caller may see.
///
/// A subagent's output travels the same stream tagged with the tool use that started
/// it. It is not this turn's answer, and handing it to the delta handler would feed
/// the repetition breaker somebody else's words.
fn text_delta(event: &Value) -> Option<&str> {
    if !event.get("parent_tool_use_id").is_none_or(Value::is_null) {
        return None;
    }
    let inner = event.get("event")?;
    if inner.get("type").and_then(Value::as_str) != Some("content_block_delta") {
        return None;
    }
    let delta = inner.get("delta")?;
    if delta.get("type").and_then(Value::as_str) != Some("text_delta") {
        return None;
    }
    delta.get("text").and_then(Value::as_str)
}

/// One call of the CLI's own agent loop, as its progress report carries it: the call in
/// the `assistant` event, the answer in the `user` event that follows it.
///
/// # Why these two events and not the incremental ones
///
/// `--include-partial-messages` also streams each call as `stream_event`s
/// (`content_block_start` with a `tool_use`). Those describe the same calls, and reading
/// both would count every call twice -- which for the loop guard is two calls to a file
/// that was read once. The `assistant` event is one message, emitted once, so it is the
/// event this reads. The pairing also makes a duplicate harmless: the call is counted when
/// its *result* arrives, by the CLI's own id, and the second result for an id finds nothing
/// to count.
///
/// # What it deliberately does not carry
///
/// A subagent's turn arrives tagged with the tool use that started it, the same marking
/// [`text_delta`] skips. Its calls are not this run's sequence, so they are not the loop
/// guard's input either.
fn tool_uses(event: &Value) -> Vec<PendingCall> {
    if !event.get("parent_tool_use_id").is_none_or(Value::is_null) {
        return Vec::new();
    }
    message_blocks(event)
        .filter(|block| block.get("type").and_then(Value::as_str) == Some("tool_use"))
        .filter_map(|block| {
            Some(PendingCall {
                id: block.get("id")?.as_str()?.to_string(),
                name: block.get("name")?.as_str()?.to_string(),
                arguments: block.get("input").cloned().unwrap_or(Value::Null),
            })
        })
        .collect()
}

/// The results this turn's `user` event reported, which are the answers to
/// [`tool_uses`]' calls.
///
/// A result names its call by id and nothing else, so the name and arguments are the ones
/// kept from the call. `is_error` is the CLI's own flag for a call that failed, and it is
/// the same distinction the inference loop draws between an answered call and a failed
/// one.
fn tool_results(event: &Value) -> Vec<ToolResult> {
    if !event.get("parent_tool_use_id").is_none_or(Value::is_null) {
        return Vec::new();
    }
    message_blocks(event)
        .filter(|block| block.get("type").and_then(Value::as_str) == Some("tool_result"))
        .filter_map(|block| {
            let id = block.get("tool_use_id")?.as_str()?.to_string();
            let text = block.get("content").and_then(text_of_content);
            let failed = block
                .get("is_error")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let outcome = if failed {
                CliOutcome::failed(text.as_deref())
            } else {
                CliOutcome::from_content(block.get("content"))
            };
            Some(ToolResult { id, outcome })
        })
        .collect()
}

/// The content blocks of the message a stream event wraps.
fn message_blocks(event: &Value) -> std::slice::Iter<'_, Value> {
    const NONES: &[Value] = &[];
    event
        .pointer("/message/content")
        .and_then(Value::as_array)
        .map_or(NONES, |blocks| blocks.as_slice())
        .iter()
}

/// A call the CLI reported, before its result arrived.
struct PendingCall {
    id: String,
    name: String,
    arguments: Value,
}

/// The answer to a [`PendingCall`], by the id that pairs them.
struct ToolResult {
    id: String,
    outcome: CliOutcome,
}

/// The CLI's final `result` message.
///
/// One shape with two variants on the wire: `success`, which carries the answer as
/// `result`, and four error subtypes, which carry `errors`. Nothing here reads the
/// fields it has no use for — the cost, the timings, the per-model breakdown — and
/// they are left out of the struct rather than kept unused.
#[derive(Deserialize)]
struct ResultMessage {
    subtype: String,
    #[serde(default)]
    is_error: bool,
    #[serde(default)]
    result: Option<String>,
    #[serde(default)]
    errors: Vec<String>,
    #[serde(default)]
    usage: Option<UsageMessage>,
    /// The CLI's own name for the session it answered in.
    ///
    /// Kept because it is what the transcript is filed under, so it is where the copy
    /// atoma keeps starts from — and because it reads next to that path in
    /// `session.json`, which is what a person checking a resumable session looks at.
    #[serde(default)]
    session_id: Option<String>,
}

/// The token counts the `result` message reports.
///
/// Anthropic's four numbers, and what each means is Anthropic's own: `input_tokens`
/// excludes both cache figures, and the prompt an operator is billed for is the sum
/// of all three. `Option` rather than zero for the cache figures, because a provider
/// that did not say and a cache that did nothing are different answers.
#[derive(Deserialize, Default)]
struct UsageMessage {
    #[serde(default)]
    input_tokens: Option<u64>,
    #[serde(default)]
    output_tokens: Option<u64>,
    #[serde(default)]
    cache_read_input_tokens: Option<u64>,
    #[serde(default)]
    cache_creation_input_tokens: Option<u64>,
}

impl ResultMessage {
    /// What the CLI said went wrong, for the error this becomes.
    fn detail(&self) -> String {
        if !self.errors.is_empty() {
            return self.errors.join("; ");
        }
        match self.result.as_deref() {
            Some(text) if !text.trim().is_empty() => text.trim().to_string(),
            _ => "no detail".to_string(),
        }
    }

    fn into_response(self) -> LlmResponse {
        LlmResponse {
            loop_verdict: None,
            session_ended: false,
            choices: vec![LlmChoice {
                message: Message::assistant(Some(self.result.as_deref().unwrap_or_default()), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: self.usage.map(UsageMessage::into_usage),
            // The CLI names a session rather than a request, and a session id in this
            // field would point a support conversation at the wrong thing.
            request_id: None,
        }
    }
}

impl UsageMessage {
    fn into_usage(self) -> LlmUsage {
        let cached = self.cache_read_input_tokens;
        let written = self.cache_creation_input_tokens;
        let prompt = self.input_tokens.unwrap_or(0) + cached.unwrap_or(0) + written.unwrap_or(0);
        let completion = self.output_tokens.unwrap_or(0);
        LlmUsage {
            prompt_tokens: prompt,
            completion_tokens: completion,
            total_tokens: prompt + completion,
            cached_prompt_tokens: cached,
            written_prompt_tokens: written,
        }
    }
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use super::*;
    use crate::domain::session::PROVIDER_ITEM_OWNER;
    use crate::domain::tool_loop::{LoopRule, MAX_IDENTICAL_ANSWERS, MAX_IDENTICAL_TOOL_FAILURES};
    use crate::infra::llm::shared::MAX_STREAM_RETRIES;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    const ARGS: &str = "args";
    const STDIN: &str = "stdin";
    /// Where a stub records the `CLAUDE_CONFIG_DIR` the CLI was run with.
    const CONFIG_DIR: &str = "config-dir";
    /// Where a stub counts the attempts a turn was asked for: one process each, so a file.
    const ATTEMPTS: &str = "attempts";

    /// A tools file with both arrangements, and one server whose `env` routes a
    /// credential.
    const TOOLS_FILE: &str = r#"
stub:
  command: npx
  args: ["-y", "@modelcontextprotocol/server-stub", "."]
  request_timeout_secs: 3600
  env:
    GH_TOKEN: ${GH_TOKEN}

warehouse:
  url: https://mcp.internal.example.com/mcp
  headers:
    Authorization: "Bearer ${WAREHOUSE_TOKEN}"
"#;

    /// The servers a run would resolve from a tools file, loaded the way the runner
    /// loads them rather than constructed here.
    ///
    /// The loader is what expands an `env` template from the credentials, so a fixture
    /// written by hand would be testing the fixture.
    fn servers(dir: &Path, yaml: &str) -> Vec<ToolDef> {
        let path = dir.join("tools.yaml");
        std::fs::write(&path, yaml).unwrap();
        let credentials = dir.join("credentials.json");
        std::fs::write(
            &credentials,
            r#"{"GH_TOKEN": "gh-secret", "WAREHOUSE_TOKEN": "wh-secret"}"#,
        )
        .unwrap();
        let credentials = Credentials::from_file(&credentials).unwrap();
        let mut servers: Vec<ToolDef> =
            crate::infra::persistence::tool_def::load(&path, &credentials)
                .expect("the fixture is a valid tools file")
                .into_values()
                .collect();
        servers.sort_by(|a, b| a.name.cmp(&b.name));
        servers
    }

    /// A stand-in for the CLI: it records the argv and stdin it was given, then says
    /// what the test told it to say.
    ///
    /// A script rather than a mock of the process machinery, because what is being
    /// checked is the contract with another program: the flags on its command line,
    /// the bytes on its stdin, and what its stdout means.
    fn stub(dir: &Path, body: &str) -> ClaudeCodeClient {
        stub_with_ceiling(dir, body, Duration::from_secs(30))
    }

    /// The same, with the ceiling a stalled-child test needs to be short.
    fn stub_with_ceiling(dir: &Path, body: &str, ceiling: Duration) -> ClaudeCodeClient {
        let path = dir.join("claude");
        crate::infra::test_scripts::write(&path, &stub_script(dir, body));
        ClaudeCodeClient::new(
            path.to_string_lossy().into_owned(),
            (OAUTH_VAR, "oauth-test".to_string()),
            ceiling,
        )
    }

    /// What the stub's script holds: it records the argv and stdin it was given, counts
    /// the attempt, then says what `body` says.
    ///
    /// Split out so a test can rewrite it once it knows something the client only
    /// decides later — the marker path a hook is told to write, say.
    fn stub_script(dir: &Path, body: &str) -> String {
        format!(
            "#!/bin/sh\n\
             printf '%s\\n' \"$@\" > '{dir}/{ARGS}'\n\
             cat > '{dir}/{STDIN}'\n\
             n=$(cat '{dir}/{ATTEMPTS}' 2>/dev/null || printf 0)\n\
             printf '%s' \"$((n + 1))\" > '{dir}/{ATTEMPTS}'\n\
             {body}\n",
            dir = dir.display(),
        )
    }

    fn recorded(dir: &Path, name: &str) -> String {
        std::fs::read_to_string(dir.join(name)).unwrap_or_default()
    }

    /// A stub body that says exactly these lines, the way the CLI's stdout would.
    ///
    /// A quoted heredoc rather than one quoted argument per `printf`: the lines are
    /// JSON full of quotes, and the shell must see none of them as its own.
    fn says(lines: &[&str]) -> String {
        format!("cat <<'END'\n{}\nEND\n", lines.join("\n"))
    }

    /// How many times the stub was run.
    fn attempts(dir: &Path) -> u32 {
        recorded(dir, ATTEMPTS)
            .trim()
            .parse()
            .expect("the stub counted its attempts")
    }

    /// A stub body that dies on its first `dies` attempts and says `then` on the one after.
    ///
    /// `$n` is what [`stub_script`] counted before this run, so `n < dies` is "this is not
    /// the attempt that answers".
    fn dies_first(dies: u32, then: &str) -> String {
        format!("if [ \"$n\" -lt {dies} ]; then exit 3; fi\n{then}")
    }

    const RESULT: &str = r#"{"type":"result","subtype":"success","is_error":false,"result":"Hello","usage":{"input_tokens":10,"output_tokens":4,"cache_read_input_tokens":100,"cache_creation_input_tokens":5}}"#;

    /// A session id of the shape the CLI reports, and a result message that carries one.
    const SESSION: &str = "3f6b1a3e-7c1d-4a2b-8f00-0c1d2e3f4a5b";

    fn result_for(session_id: &str) -> String {
        serde_json::json!({
            "type": "result",
            "subtype": "success",
            "is_error": false,
            "result": "Hello",
            "session_id": session_id,
        })
        .to_string()
    }

    /// What the CLI does with the config directory it is given: it files the session it
    /// just answered under `projects/<working directory>/<session>.jsonl`.
    ///
    /// A stub that said it had a session and left no file would be a CLI that does not
    /// exist, and the transcript is the whole of what a resume reads.
    fn files_a_transcript(dir: &Path, session_id: &str) -> String {
        format!(
            "mkdir -p \"$CLAUDE_CONFIG_DIR/projects/-a-working-directory\"\n\
             printf '%s\\n' '{{\"type\":\"user\",\"text\":\"the first question\"}}' > \
             \"$CLAUDE_CONFIG_DIR/projects/-a-working-directory/{session_id}.jsonl\"\n\
             printf '%s' \"$CLAUDE_CONFIG_DIR\" > '{dir}/{config}'\n",
            dir = dir.display(),
            config = CONFIG_DIR,
        )
    }

    /// A stub body that files exactly `transcript` as the CLI's own file, and says where the
    /// config directory was.
    ///
    /// Written with `printf '%s'` inside single quotes so the bytes are what the test wrote:
    /// a transcript is a JSONL file, and a shell that interpreted any of it would be testing
    /// the shell.
    fn files_this_transcript(dir: &Path, session_id: &str, transcript: &str) -> String {
        format!(
            "mkdir -p \"$CLAUDE_CONFIG_DIR/projects/-a-working-directory\"\n\
             printf '%s' '{transcript}' > \
             \"$CLAUDE_CONFIG_DIR/projects/-a-working-directory/{session_id}.jsonl\"\n\
             printf '%s' \"$CLAUDE_CONFIG_DIR\" > '{dir}/{config}'\n",
            dir = dir.display(),
            config = CONFIG_DIR,
        )
    }

    /// The session's record, and the transcript it carries.
    ///
    /// The record is a session-level field, not something on a message: that is what makes
    /// `session.json` the only file a session needs.
    fn record_of(session: &Session) -> &Value {
        session
            .provider_state(NAME)
            .expect("the session carries this provider's record")
    }

    fn transcript_of(session: &Session) -> String {
        record_of(session)[TRANSCRIPT_KEY]
            .as_str()
            .expect("the record carries the transcript")
            .to_string()
    }

    /// The session a run has after one completion: what it was given, plus the answer the
    /// runner appends.
    fn session_after(messages: &[Message], response: LlmResponse) -> Session {
        let mut session = Session {
            messages: messages.to_vec(),
            ..Default::default()
        };
        session.messages.push(response.choices[0].message.clone());
        session
    }

    /// A message carrying the pointer a session written before the record existed has,
    /// recorded the way the old build recorded it: relative to the session directory.
    fn pointing_at(recorded: &str, session_id: &str) -> Message {
        let mut message = Message::assistant(Some("the earlier answer"), None);
        message.provider_items = Some(vec![serde_json::json!({
            PROVIDER_ITEM_OWNER: NAME,
            SESSION_ID_KEY: session_id,
            TRANSCRIPT_KEY: recorded,
        })]);
        message
    }

    /// The flags, the model, and the prompt replacement. `--bare` is asserted absent
    /// because it is the flag that would refuse the `--settings` the run's hooks travel
    /// in.
    #[tokio::test]
    async fn the_system_prompt_and_model_reach_the_process_arguments() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));

        let messages = vec![
            Message::system("you are a test agent"),
            Message::user("hello"),
        ];
        let _ = client
            .chat_completion("some-model", &messages, None, &HashMap::new())
            .await;

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(args.contains(&"-p".to_string()), "{args:?}");
        assert!(
            args.windows(2)
                .any(|w| w == ["--output-format", "stream-json"]),
            "{args:?}"
        );
        assert!(
            args.windows(2)
                .any(|w| w == ["--permission-mode", "bypassPermissions"]),
            "{args:?}"
        );
        assert!(
            args.windows(2).any(|w| w == ["--model", "some-model"]),
            "{args:?}"
        );
        assert!(
            args.windows(2)
                .any(|w| w == ["--system-prompt", "you are a test agent"]),
            "{args:?}"
        );
        assert!(args.contains(&"--verbose".to_string()), "{args:?}");
        assert!(
            args.contains(&"--include-partial-messages".to_string()),
            "{args:?}"
        );
        assert!(!args.contains(&"--bare".to_string()), "{args:?}");
    }

    /// The conversation reaches the child on stdin, with the roles named, and without
    /// the system message it was already given as a flag.
    #[tokio::test]
    async fn the_conversation_arrives_on_stdin_without_the_system_message() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));

        let messages = vec![
            Message::system("the system prompt"),
            Message::user("first question"),
            Message::assistant(Some("first answer"), None),
            Message::user("second question"),
        ];
        let _ = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await;

        let stdin = recorded(dir.path(), STDIN);
        assert!(stdin.contains("first question"), "{stdin:?}");
        assert!(stdin.contains("[assistant]\nfirst answer"), "{stdin:?}");
        assert!(stdin.contains("[user]\nsecond question"), "{stdin:?}");
        assert!(
            !stdin.contains("the system prompt"),
            "the system prompt is a flag, not part of the transcript: {stdin:?}"
        );
    }

    /// Each text delta reaches the handler as it arrives, in order.
    #[tokio::test]
    async fn text_deltas_reach_the_handler() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                r#"{"type":"system","subtype":"init","session_id":"s"}"#,
                r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hel"}}}"#,
                r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"lo"}}}"#,
                RESULT,
            ]),
        );

        let mut seen = String::new();
        let mut on_delta = |delta: &str| -> Result<()> {
            seen.push_str(delta);
            Ok(())
        };
        let response = client
            .chat_completion_streaming(
                "m",
                &[Message::user("hi")],
                None,
                &HashMap::new(),
                &mut on_delta,
            )
            .await
            .expect("the stub answered");

        assert_eq!(seen, "Hello");
        assert_eq!(
            response.choices[0].message.content,
            Some(Value::from("Hello"))
        );
    }

    /// A subagent's text is not this turn's answer, and the handler must not see it.
    #[tokio::test]
    async fn a_subagents_text_is_not_handed_to_the_handler() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                r#"{"type":"stream_event","parent_tool_use_id":"toolu_1","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"not mine"}}}"#,
                r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"mine"}}}"#,
                r#"{"type":"result","subtype":"success","is_error":false,"result":"mine"}"#,
            ]),
        );

        let mut seen = String::new();
        let mut on_delta = |delta: &str| -> Result<()> {
            seen.push_str(delta);
            Ok(())
        };
        client
            .chat_completion_streaming(
                "m",
                &[Message::user("hi")],
                None,
                &HashMap::new(),
                &mut on_delta,
            )
            .await
            .expect("the stub answered");

        assert_eq!(seen, "mine");
    }

    /// The result message becomes one choice: its text, `stop`, and the token counts
    /// with the cache figures kept apart from zero.
    ///
    /// The prompt a run resends is all three of Anthropic's input figures: its
    /// `input_tokens` excludes what came from and went into the cache.
    #[tokio::test]
    async fn the_result_becomes_a_response_with_usage_and_a_finish_reason() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));

        let response = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        let choice = &response.choices[0];
        assert_eq!(choice.message.role, "assistant");
        assert_eq!(choice.message.content, Some(Value::from("Hello")));
        assert_eq!(choice.finish_reason, Some(FinishReason::Stop));

        let usage = response.usage.expect("usage");
        assert_eq!(usage.prompt_tokens, 115);
        assert_eq!(usage.completion_tokens, 4);
        assert_eq!(usage.total_tokens, 119);
        assert_eq!(usage.cached_prompt_tokens, Some(100));
        assert_eq!(usage.written_prompt_tokens, Some(5));
        assert_eq!(response.request_id, None);
    }

    /// A usage object that says nothing about the cache is not a cache that missed.
    #[tokio::test]
    async fn an_absent_cache_figure_is_not_recorded_as_zero() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                r#"{"type":"result","subtype":"success","is_error":false,"result":"x","usage":{"input_tokens":10,"output_tokens":4}}"#,
            ]),
        );

        let response = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        let usage = response.usage.expect("usage");
        assert_eq!(usage.prompt_tokens, 10);
        assert_eq!(usage.cached_prompt_tokens, None);
        assert_eq!(usage.written_prompt_tokens, None);
    }

    /// A process that fails is an atoma error, and the exit status and its stderr are
    /// what it says. Without this the run would be handed an empty answer from a
    /// process that never produced one.
    #[tokio::test]
    async fn a_failing_process_is_reported_as_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), "echo 'the binary is broken' >&2\nexit 3");

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("a non-zero exit is not an answer");

        let error = error.to_string();
        assert!(error.contains('3'), "{error}");
        assert!(error.contains("the binary is broken"), "{error}");
    }

    /// A process that dies has decided nothing, so the same turn is asked for again and the
    /// answer that stands is the second attempt's.
    #[tokio::test]
    async fn a_process_that_dies_is_asked_for_again() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &dies_first(1, &says(&[RESULT])));

        let response = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the second attempt answered");

        assert_eq!(attempts(dir.path()), 2);
        assert_eq!(
            response.choices[0].message.content,
            Some(Value::from("Hello"))
        );
    }

    /// The bound is the one a re-asked stream gets, and the error at the end of it is the
    /// one the last attempt failed with rather than a note about how often it was tried.
    #[tokio::test]
    async fn a_process_that_always_dies_is_given_up_after_the_stream_retries() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &dies_first(u32::MAX, ""));

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("no attempt answered");

        assert_eq!(
            attempts(dir.path()),
            u32::from(MAX_STREAM_RETRIES) + 1,
            "the initial attempt and the retries a stream would get"
        );
        let error = error.to_string();
        assert!(error.contains("without a result message"), "{error}");
        assert!(
            error.contains('3'),
            "the exit status is what it says: {error}"
        );
    }

    /// A delta handler that refuses a token has made a verdict about the answer rather than
    /// lost a process: the refusal travels out as itself and is not asked for again.
    #[tokio::test]
    async fn a_delta_handlers_refusal_is_not_asked_for_again() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"again and again"}}}"#,
                RESULT,
            ]),
        );

        let mut on_delta = |_: &str| -> Result<()> { Err(anyhow!("this answer is a loop")) };
        let error = client
            .chat_completion_streaming(
                "m",
                &[Message::user("hi")],
                None,
                &HashMap::new(),
                &mut on_delta,
            )
            .await
            .expect_err("the handler refused the delta");

        assert_eq!(
            attempts(dir.path()),
            1,
            "the same answer produces the same refusal"
        );
        assert!(
            error.to_string().contains("this answer is a loop"),
            "{error}"
        );
    }

    /// The CLI's own account of a failed run is better than the exit status, and its
    /// error subtypes are the ones it documents.
    #[tokio::test]
    async fn an_error_result_is_reported_with_the_cli_reason() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                r#"{"type":"result","subtype":"error_during_execution","is_error":true,"errors":["missing authentication"]}"#,
            ]),
        );

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("an error result is not an answer");

        assert_eq!(
            attempts(dir.path()),
            1,
            "the model answered with an error, so the same request reaches it again"
        );
        let error = error.to_string();
        assert!(error.contains("error_during_execution"), "{error}");
        assert!(error.contains("missing authentication"), "{error}");
    }

    /// A CLI that never finishes is bounded. The run's own ceilings are read between
    /// iterations, so a child left running here would hang a run that both of them say
    /// should already have stopped.
    #[tokio::test]
    async fn a_stalled_process_is_killed_at_the_completion_ceiling() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub_with_ceiling(dir.path(), "sleep 30", Duration::from_millis(100));

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("a process that never answers is not an answer");

        let error = error.to_string();
        assert!(error.contains("ATOMA_LLM_TIMEOUT"), "{error}");
        assert!(error.contains("killed"), "{error}");
    }

    /// A binary that is not there is an error naming the variable that moves it, not
    /// a bare "No such file or directory".
    #[tokio::test]
    async fn a_missing_binary_names_the_variable_that_moves_it() {
        let client = ClaudeCodeClient::new(
            "/nonexistent/claude".to_string(),
            (OAUTH_VAR, "oauth-test".to_string()),
            Duration::from_secs(30),
        );

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("there is no such binary");

        let error = error.to_string();
        assert!(error.contains(BINARY_VAR), "{error}");
    }

    /// `extra_body` is still refused; tool definitions are not, because they now have
    /// somewhere to go. A definition that skipped validation must not be obeyed with the
    /// setting dropped, which is what this refusal is for.
    #[tokio::test]
    async fn extra_body_is_refused_rather_than_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));

        let mut extra = HashMap::new();
        extra.insert("temperature".to_string(), Value::from(0.2));
        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &extra)
            .await
            .expect_err("extra_body has nowhere to go");
        assert!(error.to_string().contains("extra_body"), "{error}");
    }

    /// A run's tool servers become a file the CLI is pointed at, and nothing else about
    /// the command line changes: the definitions atoma carried are not refused, and the
    /// built-in tools are off.
    #[tokio::test]
    async fn the_tools_are_reached_through_the_config_and_the_built_ins_are_off() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));
        client
            .use_tool_servers(&servers(dir.path(), TOOLS_FILE))
            .expect("the servers are representable");

        // What the runner offers: atoma's built-in, and the definitions the servers
        // listed. Neither is put in a request body here, and none of them may be refused.
        let tools = vec![
            serde_json::json!({"type": "function", "function": {"name": "load_skill"}}),
            serde_json::json!({"type": "function", "function": {"name": "stub__echo"}}),
        ];
        client
            .chat_completion("m", &[Message::user("hi")], Some(&tools), &HashMap::new())
            .await
            .expect("the stub answered");

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();

        // `--tools ""` with an empty value, which is the spelling the CLI documents for
        // "no built-in tools". Named together because `--tools` without its value would
        // read as the default set.
        let tools_at = args
            .iter()
            .position(|arg| arg == "--tools")
            .unwrap_or_else(|| panic!("no --tools in {args:?}"));
        assert_eq!(
            args.get(tools_at + 1).map(String::as_str),
            Some(""),
            "built-in tools are off: {args:?}"
        );

        // The CLI's own sources of MCP servers are skipped, so the run's tools are the
        // ones the tools file declares.
        assert!(
            args.iter().any(|arg| arg == "--strict-mcp-config"),
            "{args:?}"
        );

        // What the file holds is the subject of `the_config_mirrors_the_tools_file`, and
        // how long it lives is the subject of the test after this one; the flag and its
        // value are the subject here.
        let config_at = args
            .iter()
            .position(|arg| arg == "--mcp-config")
            .unwrap_or_else(|| panic!("no --mcp-config in {args:?}"));
        assert!(
            !args
                .get(config_at + 1)
                .map(String::as_str)
                .unwrap_or_default()
                .is_empty(),
            "{args:?}"
        );

        // Under `bypassPermissions` an MCP tool runs without a prompt, which is the
        // arrangement the whole provider is built on. A per-tool permission flag would be
        // the opposite: it would allow the built-ins back and gate the MCP tools.
        assert!(
            !args.iter().any(|arg| arg == "--allowedTools"
                || arg == "--allowed-tools"
                || arg == "--disallowedTools"
                || arg == "--disallowed-tools"),
            "{args:?}"
        );
    }

    /// A run with no tool servers passes no config and still turns the built-ins off:
    /// nothing is a valid run, and the CLI's default toolset is never one.
    #[tokio::test]
    async fn a_run_without_servers_has_no_config_and_no_built_in_tools() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[RESULT]));
        client.use_tool_servers(&[]).expect("nothing to write");

        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(
            !args.iter().any(|arg| arg == "--mcp-config"),
            "there is nothing to point at: {args:?}"
        );
        assert!(
            !args.iter().any(|arg| arg == "--settings"),
            "there are no hooks to carry either: {args:?}"
        );
        assert!(
            args.iter().any(|arg| arg == "--strict-mcp-config"),
            "{args:?}"
        );
        assert!(args.windows(2).any(|w| w == ["--tools", ""]), "{args:?}");
    }

    /// A tools file that gates its tools, with a script the loader can find.
    fn hooked_tools(dir: &Path) -> String {
        let guard = dir.join("guard.sh");
        crate::infra::test_scripts::write(
            &guard,
            "#!/bin/sh\ncat > /dev/null\nprintf '{\"allow\": true}'\n",
        );
        format!(
            "\
stub:
  command: npx
  args: []
  hooks:
    tool_denylist: [\"write*\"]
    before_tool: {guard}
",
            guard = guard.display()
        )
    }

    /// The run's hooks reach the CLI as its own hook settings, and the file they travel in
    /// lives for the completion like the config does.
    ///
    /// What this pins is the handover: the flag, the value, and the body inside it. What
    /// the CLI then does with a `PreToolUse` hook is the CLI's to do, and the contract the
    /// handler answers in is covered in `infra::claude_hooks` and by
    /// `tests/claude_hooks_test.rs` running this binary.
    #[tokio::test]
    async fn the_run_hooks_reach_the_cli_as_settings() {
        let dir = tempfile::tempdir().unwrap();
        // The stub copies the file it was pointed at, so the body is read back rather
        // than the path assumed to hold anything.
        let copier = format!(
            r#"prev=
for arg in "$@"; do
  [ "$prev" = "--settings" ] && cp "$arg" '{dir}/settings'
  prev="$arg"
done
"#,
            dir = dir.path().display(),
        );
        let client = stub(dir.path(), &format!("{copier}{}", says(&[RESULT])));
        client
            .use_tool_servers(&servers(dir.path(), &hooked_tools(dir.path())))
            .expect("the servers are representable");

        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        let given: Value = serde_json::from_str(&recorded(dir.path(), "settings"))
            .expect("the CLI was given a JSON settings body");
        let matcher = given
            .pointer("/hooks/PreToolUse/0/matcher")
            .and_then(Value::as_str)
            .unwrap_or_default();
        assert_eq!(matcher, "mcp__stub__.*", "{given}");
        let command = given
            .pointer("/hooks/PreToolUse/0/hooks/0/command")
            .and_then(Value::as_str)
            .unwrap_or_default();
        assert!(
            command.contains("claude-hook --phase before --server 'stub'"),
            "{command}"
        );
        assert!(command.contains("--deny 'write*'"), "{command}");

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        let at = args
            .iter()
            .position(|arg| arg == "--settings")
            .unwrap_or_else(|| panic!("no --settings in {args:?}"));
        let path = PathBuf::from(&args[at + 1]);
        assert!(
            !path.exists(),
            "the completion takes its hooks with it: {}",
            path.display()
        );
        // The built-ins are still off: a hook is not a permission for the CLI's own tools.
        assert!(args.windows(2).any(|w| w == ["--tools", ""]), "{args:?}");
    }

    /// A tool that ended the run, seen from this provider's side (#164).
    ///
    /// The CLI executes the run's tools in its own loop, so a `session_ends` declaration
    /// never comes back through `ToolPort`; what comes back is the marker the tool hook
    /// wrote, and the text the model wrote afterwards because it did not know the run was
    /// over. Both are asserted here: the ending is reported, and the text is not.
    #[tokio::test]
    async fn a_marker_from_the_tool_hook_ends_the_completion() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), "");
        client
            .use_tool_servers(&servers(dir.path(), TOOLS_FILE))
            .expect("the servers are representable");
        let marker = client
            .servers
            .get()
            .expect("the servers were handed over")
            .ended
            .path
            .clone();
        // The hook runs during the turn and the CLI answers after it; a stub that writes
        // the marker and then answers says the same thing from this side.
        let writing = format!(
            "printf '%s' '`_meta.session_ends`' > '{}'\n{}",
            marker.display(),
            says(&[RESULT]),
        );
        crate::infra::test_scripts::write(
            &dir.path().join("claude"),
            &stub_script(dir.path(), &writing),
        );

        let response = client
            .chat_completion(
                "m",
                &[Message::user("open the pull request")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");

        assert!(response.session_ended, "the ending reaches the runner");
        assert_eq!(
            response.choices[0].message.content, None,
            "the text the model wrote after the run's work was done is dropped"
        );

        // And an ordinary completion after it answers exactly as before, which is what
        // makes this a detection rather than a change to every turn: the marker is
        // cleared before the child starts.
        crate::infra::test_scripts::write(
            &dir.path().join("claude"),
            &stub_script(dir.path(), &says(&[RESULT])),
        );
        let response = client
            .chat_completion("m", &[Message::user("and again")], None, &HashMap::new())
            .await
            .expect("the stub answered");
        assert!(!response.session_ended);
        assert_eq!(
            response.choices[0].message.content,
            Some(Value::from("Hello"))
        );
    }

    /// [`says`] for events built up as owned strings.
    fn prints(events: &[String]) -> String {
        let lines: Vec<&str> = events.iter().map(String::as_str).collect();
        says(&lines)
    }

    /// One turn's events: the calls the CLI made in its own agent loop (the `assistant`
    /// event that announced each, the `user` event that carried its result), then the
    /// answer -- the shape a real stream prints, so what the provider reads is what a run
    /// prints.
    fn a_turn_of(calls: &[(&str, &str)]) -> Vec<String> {
        let mut events = vec![r#"{"type":"system","subtype":"init","session_id":"s"}"#.to_string()];
        for (index, (arguments, answer)) in calls.iter().enumerate() {
            events.push(
                serde_json::json!({
                    "type": "assistant",
                    "parent_tool_use_id": null,
                    "message": {"role": "assistant", "content": [{
                        "type": "tool_use",
                        "id": format!("toolu_{index}"),
                        "name": "mcp__stub__echo",
                        "input": serde_json::from_str::<Value>(arguments).unwrap(),
                    }]},
                })
                .to_string(),
            );
            events.push(
                serde_json::json!({
                    "type": "user",
                    "parent_tool_use_id": null,
                    "message": {"role": "user", "content": [{
                        "type": "tool_result",
                        "tool_use_id": format!("toolu_{index}"),
                        "content": [{"type": "text", "text": answer}],
                    }]},
                })
                .to_string(),
            );
        }
        events.push(RESULT.to_string());
        events
    }

    /// The CLI's own agent loop going round (#181): the same call and the same answer four
    /// times is the verdict the inference loop reaches by dispatching its own calls. The
    /// CLI is not in CI, so what is exercised is this provider's side of the contract --
    /// the events a real stream prints in, one `LoopVerdict` out.
    #[tokio::test]
    async fn the_same_tool_call_and_answer_four_times_is_the_loop_guards_verdict() {
        let dir = tempfile::tempdir().unwrap();
        let call = (r#"{"text":"hi"}"#, "echo: hi");
        let turn = vec![call; MAX_IDENTICAL_ANSWERS as usize];
        let client = stub(dir.path(), &prints(&a_turn_of(&turn)));

        let response = client
            .chat_completion(
                "m",
                &[Message::user("echo it again")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");

        let verdict = response
            .loop_verdict
            .expect("four identical calls is a loop the guard stops");
        assert_eq!(verdict.rule, LoopRule::IdenticalAnswers);
        assert_eq!(verdict.tool, "mcp__stub__echo");
        assert_eq!(verdict.count, MAX_IDENTICAL_ANSWERS);
        assert!(verdict.arguments.contains(r#""text":"hi""#), "{verdict:?}");
    }

    /// A repeat with a different answer is work, not a loop: the world moved between
    /// the calls.
    #[tokio::test]
    async fn the_same_call_returning_something_new_is_work() {
        let dir = tempfile::tempdir().unwrap();
        let answers: Vec<String> = (0..MAX_IDENTICAL_ANSWERS)
            .map(|run| format!("run {run}"))
            .collect();
        let turn: Vec<(&str, &str)> = answers
            .iter()
            .map(|answer| (r#"{"text":"hi"}"#, answer.as_str()))
            .collect();
        let client = stub(dir.path(), &prints(&a_turn_of(&turn)));

        let response = client
            .chat_completion("m", &[Message::user("again")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        assert!(
            response.loop_verdict.is_none(),
            "the same call answering differently is a run consulting the world"
        );
    }

    /// A call the CLI reported as failed reaches the failure rule, and that rule is the
    /// tracker's: three in a row, and never a recovery note.
    #[tokio::test]
    async fn the_same_call_failing_in_a_row_is_the_guards_verdict() {
        let dir = tempfile::tempdir().unwrap();
        let mut events = vec![r#"{"type":"system","subtype":"init","session_id":"s"}"#.to_string()];
        for index in 0..MAX_IDENTICAL_TOOL_FAILURES {
            events.push(
                serde_json::json!({
                    "type": "assistant",
                    "message": {"role": "assistant", "content": [{
                        "type": "tool_use",
                        "id": format!("toolu_{index}"),
                        "name": "mcp__stub__echo",
                        "input": {"text": "hi"},
                    }]},
                })
                .to_string(),
            );
            events.push(
                serde_json::json!({
                    "type": "user",
                    "message": {"role": "user", "content": [{
                        "type": "tool_result",
                        "tool_use_id": format!("toolu_{index}"),
                        "is_error": true,
                        "content": "Error: it broke",
                    }]},
                })
                .to_string(),
            );
        }
        events.push(RESULT.to_string());
        let client = stub(dir.path(), &prints(&events));

        let response = client
            .chat_completion("m", &[Message::user("again")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        let verdict = response.loop_verdict.expect("three identical failures");
        assert_eq!(verdict.rule, LoopRule::IdenticalFailures);
        assert_eq!(verdict.last_error.as_deref(), Some("Error: it broke"));
    }

    /// The one told attempt, from the CLI's side: the tracker belongs to the run, so the
    /// turn after the recovery note reaches the next threshold rather than starting over.
    /// The runner turns that into "one recovery note, then the stop".
    #[tokio::test]
    async fn a_repeat_after_the_first_verdict_is_the_next_threshold() {
        let dir = tempfile::tempdir().unwrap();
        let call = (r#"{"text":"hi"}"#, "echo: hi");
        let turn = vec![call; MAX_IDENTICAL_ANSWERS as usize];
        let client = stub(dir.path(), &prints(&a_turn_of(&turn)));

        let first = client
            .chat_completion("m", &[Message::user("again")], None, &HashMap::new())
            .await
            .expect("the stub answered");
        assert_eq!(
            first.loop_verdict.expect("the first verdict").count,
            MAX_IDENTICAL_ANSWERS
        );

        // The turn after the recovery note: the same call, once.
        crate::infra::test_scripts::write(
            &dir.path().join("claude"),
            &stub_script(dir.path(), &prints(&a_turn_of(&[call]))),
        );
        let second = client
            .chat_completion("m", &[Message::user("again")], None, &HashMap::new())
            .await
            .expect("the stub answered");
        assert_eq!(
            second.loop_verdict.expect("the next threshold").count,
            MAX_IDENTICAL_ANSWERS + 1,
            "the count keeps climbing, which is what makes the one recovery one"
        );
    }

    /// A subagent's turn travels the same stream, tagged with the tool use that started
    /// it. Its calls are not this run's sequence: counting them would stop a run for what
    /// its helper did.
    #[tokio::test]
    async fn a_subagents_calls_are_not_this_runs_sequence() {
        let dir = tempfile::tempdir().unwrap();
        let mut events = vec![r#"{"type":"system","subtype":"init","session_id":"s"}"#.to_string()];
        for index in 0..MAX_IDENTICAL_ANSWERS {
            let tagged = |event: Value| {
                let mut event = event;
                event["parent_tool_use_id"] = Value::from("toolu_parent");
                event.to_string()
            };
            events.push(tagged(serde_json::json!({
                "type": "assistant",
                "message": {"role": "assistant", "content": [{
                    "type": "tool_use",
                    "id": format!("toolu_{index}"),
                    "name": "mcp__stub__echo",
                    "input": {"text": "hi"},
                }]},
            })));
            events.push(tagged(serde_json::json!({
                "type": "user",
                "message": {"role": "user", "content": [{
                    "type": "tool_result",
                    "tool_use_id": format!("toolu_{index}"),
                    "content": [{"type": "text", "text": "echo: hi"}],
                }]},
            })));
        }
        events.push(RESULT.to_string());
        let client = stub(dir.path(), &prints(&events));

        let response = client
            .chat_completion("m", &[Message::user("again")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        assert!(
            response.loop_verdict.is_none(),
            "a subagent repeating itself is not this run going round"
        );
    }

    /// A warm turn: the model called a tool through the MCP server and answered from
    /// what came back.
    ///
    /// What atoma sees is the CLI's `result`; the `assistant`/`user` pair before it is
    /// the tool call and its result travelling inside the CLI's own loop, which is where
    /// the definitions and the result met. Two things could go wrong here and only one
    /// of them is visible in the answer — a tool event read as text would reach the
    /// delta handler and be counted as this turn's words by the repetition breaker — so
    /// both are asserted.
    #[tokio::test]
    async fn a_tool_call_and_its_result_are_part_of_the_turn_that_answers() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                r#"{"type":"system","subtype":"init","session_id":"s"}"#,
                r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"tool_use","id":"toolu_1","name":"mcp__stub__echo","input":{"text":"hi"}}]}}"#,
                r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"toolu_1","content":[{"type":"text","text":"echo: hi"}]}]}}"#,
                r#"{"type":"stream_event","parent_tool_use_id":null,"event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"the tool said echo: hi"}}}"#,
                r#"{"type":"result","subtype":"success","is_error":false,"result":"the tool said echo: hi","usage":{"input_tokens":10,"output_tokens":4}}"#,
            ]),
        );
        client
            .use_tool_servers(&servers(dir.path(), TOOLS_FILE))
            .expect("the servers are representable");

        let tools = vec![serde_json::json!({
            "type": "function",
            "function": {"name": "stub__echo"}
        })];
        let mut seen = String::new();
        let mut on_delta = |delta: &str| -> Result<()> {
            seen.push_str(delta);
            Ok(())
        };
        let response = client
            .chat_completion_streaming(
                "m",
                &[Message::user("echo hi")],
                Some(&tools),
                &HashMap::new(),
                &mut on_delta,
            )
            .await
            .expect("the stub answered");

        assert_eq!(seen, "the tool said echo: hi");
        assert_eq!(
            response.choices[0].message.content,
            Some(Value::from("the tool said echo: hi"))
        );
    }

    /// The config is what the tools file declares, in Claude Code's shape: a server
    /// atoma starts is a command with its arguments and environment, and a server
    /// somebody else runs is a url with its headers.
    #[test]
    fn the_config_mirrors_the_tools_file() {
        let dir = tempfile::tempdir().unwrap();
        let config = mcp_config(&servers(dir.path(), TOOLS_FILE)).expect("both are representable");

        let stub = &config["mcpServers"]["stub"];
        assert_eq!(stub["command"], Value::from("npx"), "{config}");
        assert_eq!(
            stub["args"],
            serde_json::json!(["-y", "@modelcontextprotocol/server-stub", "."]),
            "the arguments are passed through in order: {config}"
        );
        assert_eq!(
            stub["env"]["GH_TOKEN"],
            Value::from("gh-secret"),
            "the credential the entry routes is the value it was routed: {config}"
        );

        let warehouse = &config["mcpServers"]["warehouse"];
        assert_eq!(warehouse["type"], Value::from("http"), "{config}");
        assert_eq!(
            warehouse["url"],
            Value::from("https://mcp.internal.example.com/mcp"),
            "{config}"
        );
        assert_eq!(
            warehouse["headers"]["Authorization"],
            Value::from("Bearer wh-secret"),
            "{config}"
        );

        // atoma's `request_timeout_secs` in the milliseconds the CLI reads, and absent
        // where the tools file set none rather than written as the CLI's own default.
        assert_eq!(stub["timeout"], Value::from(3_600_000), "{config}");
        assert!(
            warehouse.get("timeout").is_none(),
            "nothing was set, so nothing is invented: {config}"
        );
    }

    /// Adding or removing a server in the tools file is what the config says, with no
    /// list of its own to keep in step.
    #[test]
    fn the_config_follows_what_the_tools_file_declares() {
        let dir = tempfile::tempdir().unwrap();
        let only_stub = r#"
stub:
  command: npx
  args: ["-y", "@modelcontextprotocol/server-stub"]
"#;
        let one = mcp_config(&servers(dir.path(), only_stub)).unwrap();
        assert_eq!(
            one.pointer("/mcpServers")
                .and_then(Value::as_object)
                .map(|entries| entries.keys().cloned().collect::<Vec<_>>()),
            Some(vec!["stub".to_string()]),
            "{one}"
        );

        let added = r#"
stub:
  command: npx
  args: ["-y", "@modelcontextprotocol/server-stub"]

echo:
  command: ./echo
  args: []
"#;
        let two = mcp_config(&servers(dir.path(), added)).unwrap();
        let names: Vec<&String> = two["mcpServers"]
            .as_object()
            .expect("an object")
            .keys()
            .collect();
        assert_eq!(names, vec!["echo", "stub"], "{two}");
    }

    /// The correspondence the CLI's `mcp__` prefix creates: atoma labels a tool
    /// `server__tool`, the config keys the entry by `server`, and Claude Code offers it
    /// as `mcp__server__tool`.
    #[test]
    fn a_tool_claude_code_offers_is_named_by_the_server_the_config_wrote() {
        let dir = tempfile::tempdir().unwrap();
        let servers = servers(dir.path(), TOOLS_FILE);

        assert_eq!(
            claude_tool_name("stub__echo", &servers),
            Some("mcp__stub__echo".to_string())
        );
        // atoma's own, which no server answers.
        assert_eq!(claude_tool_name("load_skill", &servers), None);
        assert_eq!(claude_tool_name("atoma_builtin__read", &servers), None);
        // A name whose server is not in the run: nothing would be listening for it.
        assert_eq!(claude_tool_name("elsewhere__echo", &servers), None);
    }

    /// The one tool atoma forms a name for itself: `load_skill`, served over MCP.
    ///
    /// A CLI can only call a tool a server of its own offers, so atoma starts itself as
    /// `atoma_skills` and the built-in reaches Claude Code the way every other tool does. The
    /// name the prompt must teach is the CLI's, and it follows the same rule as any other.
    #[test]
    fn the_skill_loader_is_served_and_carried_under_the_clis_name() {
        let dir = tempfile::tempdir().unwrap();
        let skills = dir.path().join("skills");
        std::fs::create_dir_all(skills.join("tdd")).unwrap();
        std::fs::write(
            skills.join("tdd/SKILL.md"),
            "---\nname: tdd\ndescription: Test first.\n---\n\nUse it.\n",
        )
        .unwrap();
        let definition = crate::infra::skill_server::tool_def(
            std::path::Path::new("/usr/local/bin/atoma"),
            &skills,
        )
        .expect("a definition");
        let servers = vec![definition];

        let config = mcp_config(&servers).expect("a stdio server is representable");
        let entry = &config["mcpServers"][crate::domain::skill::SKILL_SERVER];
        assert_eq!(entry["command"], "/usr/local/bin/atoma");
        assert_eq!(entry["args"][0], "skill-server");

        let label = crate::domain::skill::carried_load_skill_tool();
        assert_eq!(
            claude_tool_name(&label, &servers),
            Some("mcp__atoma_skills__load_skill".to_string()),
            "no warning is owed for it either: a server of this run accounts for the name"
        );
    }

    /// A server atoma starts and then speaks HTTP to has no Claude Code equivalent, and
    /// the run says so instead of silently writing one of the two halves.
    #[test]
    fn a_server_started_and_spoken_to_over_http_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let both = r#"
both:
  command: ./server
  args: []
  url: http://127.0.0.1:9411/mcp
"#;
        let error = mcp_config(&servers(dir.path(), both))
            .expect_err("the CLI cannot start a command and speak HTTP to it");
        let error = error.to_string();
        assert!(error.contains("both"), "{error}");
        assert!(error.contains("stdio"), "{error}");
    }

    /// The file the CLI reads the servers from exists for the completion and not after
    /// it.
    ///
    /// A soft stop ends a run with `std::process::exit`, which runs no destructors, so a
    /// file kept for the run is a file that outlives it -- holding what the tools file
    /// routes to each server, which is a credential as often as not. This is the
    /// lifetime that does hold: `ask` ends before the run decides anything.
    #[tokio::test]
    async fn the_config_file_lives_for_the_completion_and_not_after_it() {
        let dir = tempfile::tempdir().unwrap();
        // The stub copies whatever file it was pointed at, so the test can see what the
        // CLI was given rather than only that some path was passed.
        let copier = format!(
            r#"prev=
for arg in "$@"; do
  [ "$prev" = "--mcp-config" ] && cp "$arg" '{dir}/config'
  prev="$arg"
done
"#,
            dir = dir.path().display(),
        );
        let client = stub(dir.path(), &format!("{copier}{}", says(&[RESULT])));
        client
            .use_tool_servers(&servers(dir.path(), TOOLS_FILE))
            .expect("the servers are representable");

        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        // A completion given no config would satisfy the assertion below for the wrong
        // reason, so the config the child saw is checked first.
        let given: Value = serde_json::from_str(&recorded(dir.path(), "config"))
            .expect("the CLI was given a JSON config");
        assert_eq!(
            given.pointer("/mcpServers/stub/command"),
            Some(&Value::from("npx")),
            "{given}"
        );

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        let at = args
            .iter()
            .position(|arg| arg == "--mcp-config")
            .expect("--mcp-config was passed");
        let path = PathBuf::from(&args[at + 1]);
        assert!(
            !path.exists(),
            "the completion takes its config with it: {}",
            path.display()
        );
    }

    /// The file is readable only by this user. What it carries is a tools file's `env`,
    /// which is where a credential goes, and a mode of 0644 would put it in reach of
    /// every account on the machine for as long as the run lasts.
    #[test]
    fn the_config_file_is_private() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mcp.json");
        write_private(&path, "{\"mcpServers\":{}}").expect("the temp directory is writable");

        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "{mode:o}");
        assert!(
            write_private(&path, "{}").is_err(),
            "`create_new` refuses a path somebody else may have planted"
        );
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "{\"mcpServers\":{}}"
        );
    }

    /// The binary is `/usr/local/bin/claude` unless an operator says otherwise, and an
    /// exported-but-empty variable is not an override.
    #[test]
    fn the_binary_defaults_and_follows_one_variable() {
        assert_eq!(binary_from(None), DEFAULT_BINARY);
        assert_eq!(binary_from(Some("  ")), DEFAULT_BINARY);
        assert_eq!(binary_from(Some("/opt/claude")), "/opt/claude");
        assert_eq!(binary_from(Some(" /opt/claude ")), "/opt/claude");
    }

    /// One credential, and it is the OAuth token: a set `ANTHROPIC_API_KEY` is not a
    /// fallback for it, so a run holding both hands the CLI the token and nothing else.
    #[test]
    fn the_credential_is_the_oauth_token_and_nothing_else() {
        let both = |name: &str| match name {
            API_KEY_VAR => Some("sk-ant".to_string()),
            OAUTH_VAR => Some("oauth".to_string()),
            _ => None,
        };
        assert_eq!(
            credential_from(both).unwrap(),
            (OAUTH_VAR, "oauth".to_string())
        );

        let only_api_key = |name: &str| (name == API_KEY_VAR).then(|| "sk-ant".to_string());
        let error = credential_from(only_api_key).unwrap_err().to_string();
        assert!(error.contains(OAUTH_VAR), "{error}");
        assert!(
            !error.contains(API_KEY_VAR),
            "the key is not offered as an alternative: {error}"
        );

        let blank = |name: &str| (name == OAUTH_VAR).then(String::new);
        let error = credential_from(blank).unwrap_err().to_string();
        assert!(error.contains(OAUTH_VAR), "{error}");
    }

    /// A completion's transcript is kept inside the session, in the session-level record a
    /// later `--in-session` run resumes from. Nothing points at a path any more: the record
    /// is a field of the file that travels.
    #[tokio::test]
    async fn a_completion_keeps_its_transcript_in_the_session() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let result = result_for(SESSION);
        // The transcript is written by the shell, then the answer is printed: `says`
        // is a heredoc, so what runs before it has to be outside it.
        let client = stub(
            dir.path(),
            &format!(
                "{}\n{}",
                files_a_transcript(dir.path(), SESSION),
                says(&[&result])
            ),
        );
        client
            .use_session_dir(&session_dir)
            .expect("the session directory is writable");

        let messages = vec![
            Message::system("the system prompt"),
            Message::user("the first question"),
        ];
        let response = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        // The CLI wrote into the session directory, not into `~/.claude`.
        assert_eq!(
            recorded(dir.path(), CONFIG_DIR),
            session_dir
                .join(SESSION_DIR_NAME)
                .join("config")
                .to_string_lossy(),
            "the CLI is told where its config directory is"
        );

        let mut session = session_after(&messages, response);
        client.keep_session_state(&mut session);

        let record = record_of(&session);
        assert_eq!(record[SESSION_ID_KEY], SESSION);
        assert_eq!(
            record[COVERS_KEY], 2,
            "the transcript covers the question and the answer: {record}"
        );
        assert!(
            transcript_of(&session).contains("the first question"),
            "the CLI's own bytes, kept as they were: {record}"
        );
    }

    /// A run with no session file has nothing that travels, so there is no record to keep.
    #[tokio::test]
    async fn a_run_without_a_session_directory_keeps_no_transcript() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&result_for(SESSION)]));

        let messages = vec![Message::user("hello")];
        let response = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let mut session = session_after(&messages, response);
        client.keep_session_state(&mut session);

        assert!(
            session.provider_session.is_none(),
            "a run with no session file has nowhere to keep a transcript"
        );
    }

    /// What the CLI wrote, as bytes no round trip through a session file may alter.
    const TRANSCRIPT: &str = "{\"type\":\"user\",\"text\":\"the first question — \\\"whole\\\"\\ttab\"}\n{\"type\":\"assistant\",\"text\":\"answer\"}\n";

    /// The acceptance shape: `session.json` carried into another directory on its own, with
    /// no `claude-code/` beside it, continues the CLI's session.
    ///
    /// This is #107 itself. The first half is a run in one place whose transcript is kept in
    /// the session; the second is a different directory, a different client and only that
    /// file, and the CLI is handed the same bytes back.
    #[tokio::test]
    async fn a_session_file_moved_on_its_own_resumes_the_cli_session() {
        let first = tempfile::tempdir().unwrap();
        let first_sessions = first.path().join("sessions");
        let result = result_for(SESSION);
        let client = stub(
            first.path(),
            &format!(
                "{}\n{}",
                files_this_transcript(first.path(), SESSION, TRANSCRIPT),
                says(&[&result])
            ),
        );
        client.use_session_dir(&first_sessions).unwrap();

        let messages = vec![
            Message::system("the system prompt"),
            Message::user("the first question"),
        ];
        let response = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let mut session = session_after(&messages, response);
        client.keep_session_state(&mut session);
        assert_eq!(transcript_of(&session), TRANSCRIPT, "kept byte for byte");

        // Only the session file travels.
        let moved = tempfile::tempdir().unwrap();
        let moved_sessions = moved.path().join("sessions");
        std::fs::create_dir_all(&moved_sessions).unwrap();
        let file = moved_sessions.join("session.json");
        std::fs::write(&file, serde_json::to_string_pretty(&session).unwrap()).unwrap();
        assert!(
            !moved_sessions.join(SESSION_DIR_NAME).exists(),
            "nothing but the session file was carried"
        );

        // The next run, in the new place, with a client of its own.
        let next = stub(
            moved.path(),
            &format!(
                "{}\n{}",
                files_a_transcript(moved.path(), SESSION),
                says(&[&result_for(SESSION)])
            ),
        );
        next.use_session_dir(&moved_sessions).unwrap();
        let mut restored: Session =
            serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        next.resume_session(&mut restored)
            .expect("the session file carries everything the CLI needs");

        let materialised = moved_sessions
            .join(SESSION_DIR_NAME)
            .join("transcripts")
            .join(format!("{SESSION}.jsonl"));
        assert_eq!(
            std::fs::read_to_string(&materialised).unwrap(),
            TRANSCRIPT,
            "the CLI's bytes came back out of the session file exactly"
        );

        restored.messages.push(Message::user("the next question"));
        let _ = next
            .chat_completion("m", &restored.messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let args: Vec<String> = recorded(moved.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(
            args.windows(2)
                .any(|w| w == ["--resume", materialised.to_string_lossy().as_ref()]),
            "the resumed transcript is the one the session file carried: {args:?}"
        );
        let stdin = recorded(moved.path(), STDIN);
        assert!(stdin.contains("the next question"), "{stdin:?}");
        assert!(
            !stdin.contains("the first question"),
            "the CLI already has what the record covers: {stdin:?}"
        );
    }

    /// A conversation that got shorter than the record — compaction replaced its prefix
    /// mid-run — is not resumed: the CLI would be handed an empty prompt, because the part
    /// left is smaller than what the record says it already has. The turn starts a new CLI
    /// session from the messages as they are, and its answer becomes the record.
    #[tokio::test]
    async fn a_turn_on_a_shorter_conversation_starts_a_new_cli_session() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let result = result_for(SESSION);
        let client = stub(
            dir.path(),
            &format!(
                "{}\n{}",
                files_a_transcript(dir.path(), SESSION),
                says(&[&result])
            ),
        );
        client.use_session_dir(&session_dir).unwrap();

        // A record of a longer conversation than the one the turn is about to see.
        let mut session = Session {
            messages: vec![
                Message::system("the system prompt"),
                Message::user("the first question"),
                Message::assistant(Some("the first answer"), None),
                Message::user("the second question"),
                Message::assistant(Some("the second answer"), None),
            ],
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: serde_json::json!({
                    SESSION_ID_KEY: SESSION,
                    COVERS_KEY: 4,
                    TRANSCRIPT_KEY: TRANSCRIPT,
                }),
            }),
            ..Default::default()
        };
        client.resume_session(&mut session).unwrap();

        // What compaction leaves: a summary in place of the prefix, then the new prompt.
        let compacted = vec![
            Message::system("the system prompt"),
            Message::user("a summary of the conversation above"),
            Message::user("the next question"),
        ];
        let _ = client
            .chat_completion("m", &compacted, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(
            !args.contains(&"--resume".to_string()),
            "a transcript that covers more than the conversation is not resumed: {args:?}"
        );
        let stdin = recorded(dir.path(), STDIN);
        assert!(
            stdin.contains("a summary of the conversation above"),
            "the CLI was given the compacted conversation, not an empty prompt: {stdin:?}"
        );
        assert!(stdin.contains("the next question"), "{stdin:?}");
    }

    /// A call that is not a turn of the session neither resumes the record nor replaces it.
    ///
    /// Compaction's summary is that call: a fresh inference over a prefix of the
    /// conversation, whose answer becomes a message in place of the prefix. Resuming for it
    /// would hand the CLI a prompt older than the one being summarized, and keeping its
    /// transcript would make a summary of part of the conversation into the conversation.
    #[tokio::test]
    async fn an_inference_outside_the_session_leaves_the_record_alone() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        // Appended rather than written, so a record kept from the wrong call would differ in
        // the transcript as well as in what it says it covers.
        let body = format!(
            "mkdir -p \"$CLAUDE_CONFIG_DIR/projects/-a-working-directory\"\n\
             printf '%s\\n' '{{\"type\":\"user\",\"text\":\"the first question\"}}' >> \
             \"$CLAUDE_CONFIG_DIR/projects/-a-working-directory/{SESSION}.jsonl\"\n\
             printf '%s' \"$CLAUDE_CONFIG_DIR\" > '{dir}/{config}'\n\
             {}\n",
            says(&[&result_for(SESSION)]),
            dir = dir.path().display(),
            config = CONFIG_DIR,
        );
        let client = stub(dir.path(), &body);
        client.use_session_dir(&session_dir).unwrap();

        let messages = vec![
            Message::system("the system prompt"),
            Message::user("the first question"),
        ];
        let response = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let mut after_turn = session_after(&messages, response);
        client.keep_session_state(&mut after_turn);

        // The shape `compact_session` builds: the system prompt, the part of the
        // conversation being replaced, and the instruction.
        let summary_request = vec![
            Message::system("the system prompt"),
            Message::user("the first question"),
            Message::assistant(Some("the earlier answer"), None),
            Message::user("summarise the conversation above"),
        ];
        let mut on_delta = |_: &str| -> Result<()> { Ok(()) };
        let summary = client
            .chat_completion_outside_session(
                "m",
                &summary_request,
                None,
                &HashMap::new(),
                &mut on_delta,
            )
            .await
            .expect("the stub answered");

        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(
            !args.contains(&"--resume".to_string()),
            "a request that is not a turn does not resume the conversation: {args:?}"
        );
        let stdin = recorded(dir.path(), STDIN);
        assert!(
            stdin.contains("summarise the conversation above"),
            "the summary request reached the CLI whole: {stdin:?}"
        );
        assert!(
            stdin.contains("the earlier answer"),
            "the part being summarized reached the CLI: {stdin:?}"
        );

        let mut after_summary = session_after(&summary_request, summary);
        client.keep_session_state(&mut after_summary);
        assert_eq!(
            record_of(&after_summary),
            record_of(&after_turn),
            "the summary's inference replaced the session's record"
        );
    }

    /// A session written before the record existed carries the transcript beside itself and
    /// a pointer on the answer. When that file is still there it is taken into the session,
    /// and the pointer is removed so the session is in the one form from then on.
    #[tokio::test]
    async fn a_transcript_beside_a_session_is_taken_into_it() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let beside = format!("{SESSION_DIR_NAME}/transcripts/8a1b2c3d.jsonl");
        let path = session_dir.join(&beside);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            "{\"type\":\"user\",\"text\":\"the first question\"}\n",
        )
        .unwrap();

        let result = result_for(SESSION);
        let client = stub(
            dir.path(),
            &format!(
                "{}\n{}",
                files_a_transcript(dir.path(), SESSION),
                says(&[&result])
            ),
        );
        client.use_session_dir(&session_dir).unwrap();

        let mut session = Session {
            messages: vec![
                Message::system("the system prompt"),
                Message::user("the first question"),
                pointing_at(&beside, "8a1b2c3d"),
                Message::user("the next question"),
            ],
            ..Default::default()
        };
        client
            .resume_session(&mut session)
            .expect("the transcript beside the session is taken in");

        assert_eq!(
            transcript_of(&session),
            "{\"type\":\"user\",\"text\":\"the first question\"}\n",
            "the file is carried whole, in the CLI's own bytes"
        );
        assert_eq!(
            record_of(&session)[COVERS_KEY],
            2,
            "the pointer sat on the answer to the first question"
        );
        assert!(
            session.messages.iter().all(|m| m.provider_items.is_none()),
            "the old pointer is gone: {:?}",
            session.messages[2].provider_items
        );

        // And the run continues from it, sending only what the CLI does not have.
        let _ = client
            .chat_completion("m", &session.messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(
            args.windows(2)
                .any(|w| w == ["--resume", path.to_string_lossy().as_ref()]),
            "the migrated transcript is resumed from where the session directory puts it: \
             {args:?}"
        );
        let stdin = recorded(dir.path(), STDIN);
        assert!(stdin.contains("the next question"), "{stdin:?}");
        assert!(!stdin.contains("the first question"), "{stdin:?}");
    }

    /// A pointer whose transcript has gone is an error naming the path, not a silent
    /// fresh start: nobody starts a session by losing one.
    #[tokio::test]
    async fn a_pointer_to_a_transcript_that_is_gone_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let gone = format!("{SESSION_DIR_NAME}/transcripts/weeks-ago.jsonl");
        let client = stub(dir.path(), &says(&[&result_for(SESSION)]));
        client.use_session_dir(&session_dir).unwrap();

        let mut session = Session {
            messages: vec![
                Message::user("the first question"),
                pointing_at(&gone, "8a1b2c3d"),
                Message::user("the next question"),
            ],
            ..Default::default()
        };
        let error = client
            .resume_session(&mut session)
            .expect_err("a transcript that is not there cannot be resumed")
            .to_string();

        assert!(
            error.contains(&*session_dir.join(&gone).to_string_lossy()),
            "{error}"
        );
        assert!(error.contains("--in-session"), "{error}");
        assert!(
            recorded(dir.path(), ARGS).is_empty(),
            "no process is started for a session that cannot be resumed"
        );
    }

    /// A record this provider wrote and cannot read is an error. Starting a new CLI session
    /// over it would be the cover-up, not the recovery.
    #[tokio::test]
    async fn a_record_with_nothing_to_resume_from_is_an_error() {
        for state in [
            serde_json::json!({ SESSION_ID_KEY: SESSION, COVERS_KEY: 2 }),
            serde_json::json!({ SESSION_ID_KEY: SESSION, COVERS_KEY: 2, TRANSCRIPT_KEY: "" }),
            serde_json::json!({ SESSION_ID_KEY: SESSION, TRANSCRIPT_KEY: "x\n" }),
            serde_json::json!({ COVERS_KEY: 2, TRANSCRIPT_KEY: "x\n" }),
            serde_json::json!({ SESSION_ID_KEY: "../../etc/passwd", COVERS_KEY: 2, TRANSCRIPT_KEY: "x\n" }),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let client = stub(dir.path(), &says(&[&result_for(SESSION)]));
            client
                .use_session_dir(&dir.path().join("sessions"))
                .unwrap();

            let mut session = Session {
                messages: vec![Message::system("s"), Message::user("q")],
                provider_session: Some(ProviderSession {
                    provider: NAME.to_string(),
                    state: state.clone(),
                }),
                ..Default::default()
            };
            let error = client
                .resume_session(&mut session)
                .expect_err("a record with nothing in it cannot be resumed")
                .to_string();

            assert!(error.contains("cannot be read"), "{state}: {error}");
            assert!(error.contains("--in-session"), "{state}: {error}");
            assert!(
                recorded(dir.path(), ARGS).is_empty(),
                "{state}: no process is started"
            );
        }
    }

    /// A record that describes more of the conversation than the session holds — a
    /// compaction or an edit removed messages it was kept after — is dropped rather than
    /// resumed over the shorter conversation, and the CLI starts from the messages as they
    /// are.
    #[tokio::test]
    async fn a_record_that_covers_more_than_the_session_is_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let client = stub(dir.path(), &says(&[&result_for(SESSION)]));
        client.use_session_dir(&session_dir).unwrap();

        let mut session = Session {
            messages: vec![
                Message::system("s"),
                Message::user("a summary of the conversation"),
            ],
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: serde_json::json!({
                    SESSION_ID_KEY: SESSION,
                    COVERS_KEY: 9,
                    TRANSCRIPT_KEY: TRANSCRIPT,
                }),
            }),
            ..Default::default()
        };
        client
            .resume_session(&mut session)
            .expect("a record that no longer describes the session is not fatal");
        assert!(
            session.provider_session.is_none(),
            "a record that cannot describe this session is not kept"
        );

        let _ = client
            .chat_completion("m", &session.messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(
            !args.contains(&"--resume".to_string()),
            "nothing is resumed over a shorter conversation: {args:?}"
        );
        let stdin = recorded(dir.path(), STDIN);
        assert!(
            stdin.contains("a summary of the conversation"),
            "a fresh CLI session is given the messages as they are: {stdin:?}"
        );
    }

    /// Another provider's record is neither read nor touched, and a run that kept nothing of
    /// its own leaves it exactly as it was.
    #[tokio::test]
    async fn another_providers_record_is_not_read_or_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&result_for(SESSION)]));
        client.use_session_dir(dir.path()).unwrap();

        let theirs = serde_json::json!({ "reasoning": "kept" });
        let mut session = Session {
            messages: vec![Message::user("the first question")],
            provider_session: Some(ProviderSession {
                provider: "openai-responses".to_string(),
                state: theirs.clone(),
            }),
            ..Default::default()
        };
        client
            .resume_session(&mut session)
            .expect("another provider's record is not this one's to read");
        assert_eq!(session.provider_state("openai-responses"), Some(&theirs));

        // A run that never completed has nothing of its own to put back.
        let mut saved = session.clone();
        client.keep_session_state(&mut saved);
        assert_eq!(
            saved.provider_state("openai-responses"),
            Some(&theirs),
            "another provider's record was overwritten by a run that kept nothing"
        );

        let _ = client
            .chat_completion("m", &session.messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let args: Vec<String> = recorded(dir.path(), ARGS)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(
            !args.contains(&"--resume".to_string()),
            "nothing this provider wrote is there to resume: {args:?}"
        );
        let stdin = recorded(dir.path(), STDIN);
        assert!(
            stdin.contains("the first question"),
            "a fresh session is given the conversation atoma holds: {stdin:?}"
        );
    }

    /// A session record in a run with no session directory says so rather than starting
    /// fresh: there is nowhere to rebuild the CLI's transcript, and a caller that asked to
    /// continue a session would otherwise be given a new one without being told.
    #[tokio::test]
    async fn a_record_with_no_session_directory_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&result_for(SESSION)]));

        let mut session = Session {
            messages: vec![Message::user("the first question")],
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: serde_json::json!({
                    SESSION_ID_KEY: SESSION,
                    COVERS_KEY: 1,
                    TRANSCRIPT_KEY: TRANSCRIPT,
                }),
            }),
            ..Default::default()
        };
        let error = client
            .resume_session(&mut session)
            .expect_err("a record needs a directory to rebuild its transcript in")
            .to_string();

        assert!(error.contains("--in-session"), "{error}");
    }

    /// A session id the CLI reports is joined into a path, so a value that is not a file
    /// name is refused rather than followed.
    #[test]
    fn a_session_id_that_is_not_a_file_name_is_not_kept() {
        assert_eq!(file_name_of(SESSION), Some(SESSION));
        assert_eq!(file_name_of(""), None);
        assert_eq!(file_name_of("../../etc/passwd"), None);
        assert_eq!(file_name_of("a/b"), None);
    }
}
