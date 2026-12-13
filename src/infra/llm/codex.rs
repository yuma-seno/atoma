//! `codex`: OpenAI Codex's CLI, run as a subprocess.
//!
//! One `chat_completion` is one `codex exec` process. There is no endpoint and no request
//! or response body: the conversation goes in on the child's stdin, and the answer comes
//! back on its stdout as one JSON object per state change (`--json`).
//!
//! # One credential, and it is the API key
//!
//! It advertises `CODEX_API_KEY` — the name the CLI's own non-interactive documentation
//! gives for CI (`CODEX_API_KEY=<api-key> codex exec --json …`), and the one credential
//! auto-detection can answer with here. `OPENAI_API_KEY` is `openai`'s and is removed from
//! the child's environment rather than spent: an API key and a `codex login` session are
//! two ways to pay, and one credential name must not stand for both.
//!
//! A `codex login` session (a ChatGPT subscription, kept in `auth.json` under the CLI's own
//! directory) is **not** carried into a run. This provider points `CODEX_HOME` at a
//! directory of the run's own — that is what keeps a repository's or a user's other MCP
//! servers out of a run whose tools are the ones its tools file declares — so the CLI's
//! saved login is not where this run looks. Carrying it would mean a credential of a shape
//! atoma has no name for; see `docs/configuration.md`.
//!
//! # One thing it refuses rather than drops
//!
//! `extra_body` and `extra_headers` have nowhere to go here: a subprocess takes an argv and
//! a pipe, so there is no body to merge into and no header set to add to. `validate`
//! refuses both for this provider, and so does this adapter — reaching it with either means
//! a definition that skipped validation, and honouring nothing quietly is the failure this
//! whole provider is written to avoid.
//!
//! # Tools are the CLI's own agent loop
//!
//! A tool definition cannot be put in a request here. The CLI runs Codex's own agent loop,
//! so it is the CLI that offers tools to the model and executes the calls; what it can be
//! told is where the run's MCP servers are. [`mcp_config`] writes those from
//! `domain::tool::ToolDef` as `config.toml`'s `[mcp_servers.<name>]` tables, into the
//! `CODEX_HOME` this completion gives the child.
//!
//! Two settings there are this provider's whole tool policy:
//!
//! - `default_tools_approval_mode = "approve"` per server, because a headless run cannot
//!   answer an approval prompt, and a soft-denied tool is a run whose tools silently did
//!   nothing. This is the opposite half of `claude-code`'s `--permission-mode
//!   bypassPermissions`.
//! - `--sandbox read-only` on the command line, which is what keeps the CLI's *own* tools —
//!   its shell, its file edits — from changing the workspace. They cannot be removed by a
//!   flag, so they are bounded instead: what writes during a run is atoma's tools, reached
//!   over MCP, which is the arrangement `claude-code` gets by turning its built-ins off
//!   with `--tools ""`.
//!
//! What atoma offers as definitions is therefore not sent, and the two sides' names for the
//! same tool need not line up: atoma labels a prefixed server's tools `<server>__<tool>`,
//! and which name Codex shows the model for the same tool is not derivable from a
//! definition. Nothing from a tools file is renamed; a tool whose server is in the run is one
//! the CLI can reach, and every other name is named once, in a warning, rather than dropped
//! in silence. The one name derived here is atoma's own loader's, in
//! `carried_tool_name` — its server is one atoma starts (`infra::skill_server`), so the
//! prompt can be taught the spelling this CLI advertises.
//!
//! # A tool that ends the session
//!
//! `_meta.session_ends` never reaches this adapter: the CLI runs the tool call itself, so the
//! result goes to the model rather than through `McpRegistry::call_tool_with_hooks`, and the
//! run would carry on into the closing message the model writes after it (#164). What the
//! CLI offers is its own hook events, so every completion writes one `PostToolUse` handler
//! into the same `config.toml` — see `infra::codex_hooks` for its shape and its matcher —
//! which leaves a marker file in the CLI's home when a result says the run is over. Once the
//! child has exited, that marker is what makes this adapter return the completion as
//! `session_ended`, which the runner turns into `SessionEnded` with the closing message
//! dropped: the ending a tool reaches on a provider atoma drives itself.
//!
//! # The thread travels inside `session.json`
//!
//! The CLI's first event names the thread it opened (`thread.started`,
//! `{"thread_id": …}`), and `codex exec resume <thread_id>` continues it. That id, how much
//! of the conversation it covers, and the files the CLI filed it under are what
//! [`Session::provider_session`] carries — `{"provider": "codex", "state": {"thread_id": …,
//! "covers": …, "thread_files": [{"path": …, "contents": …}]}}`.
//!
//! The files are the half that makes the id mean anything. `resume` looks the thread up
//! under `$CODEX_HOME`, which is a directory of the run's own — a temporary one, removed
//! when the run ends — while what a save and a restore carries is `session.json` alone. An
//! id on its own would therefore resume nothing: the next run would hand `resume <id>` to a
//! CLI whose home has never heard of it. So the thread's files travel in the record, byte
//! for byte, and are written back under the home before the first turn — the arrangement
//! `claude-code` has for its transcript (#107). Only `sessions/` is read, because
//! `$CODEX_HOME`'s top level holds `auth.json` and a session file carrying a credential into
//! the data branch would be the worst thing this provider could do.
//!
//! A run whose CLI left no file it can find records nothing and warns: a session that claims
//! to continue and cannot is worse than one that starts over from the messages it holds.
//!
//! `covers` is what keeps a resumed session facing forwards. The record describes a prefix
//! of `messages`, so a session another provider appended to after it is continued by
//! sending that tail, while one that was compacted or edited down to fewer messages than
//! the record covers is not continued at all: the CLI starts a new thread from the messages
//! as they are, with a warning, rather than a stale conversation being resumed over them.
//!
//! Only a turn of the conversation does any of that, which is why [`Turn`] exists.
//! Compaction runs one inference over a prefix of the conversation to summarize it, with
//! the same client; resumed, it would be handed a prompt older than the one it is
//! summarizing, and recorded, its answer would make a summary of part of the conversation
//! into the conversation.
//!
//! A session is resumable by this provider and no other. A record tagged with another
//! provider is neither read nor touched here, and no other dialect ever sees this one — it
//! is a session field, so no request body is built from it. A `codex` record that cannot be
//! read is an error: a session that says it continues elsewhere and cannot is somebody
//! losing history rather than a session beginning.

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
use crate::domain::session::{Message, ProviderSession, Session};
use crate::domain::tool::ToolDef;
use crate::domain::tool_output;
use crate::infra::codex_hooks;
use crate::infra::credentials::Credentials;
use crate::infra::llm::shared::{CliAttempts, TurnLost};

use super::loop_guard::{CliCall, CliLoopGuard, CliOutcome};

/// The name in `ATOMA_PROVIDER` and in an agent definition's `provider:`.
pub const NAME: &str = "codex";

/// Where the CLI is installed unless an operator says otherwise.
pub const DEFAULT_BINARY: &str = "/usr/local/bin/codex";

/// What moves it. Deliberately not `*_BASE_URL`: nothing here is a URL.
pub const BINARY_VAR: &str = "ATOMA_CODEX_BIN";

/// The one credential this provider advertises, and the one the CLI reads for a
/// non-interactive run.
pub const API_KEY_VAR: &str = "CODEX_API_KEY";

/// `OPENAI_API_KEY`, which this provider does not read: it is `openai`'s, and it is removed
/// from the child's environment so an inherited key cannot spend an API account where a
/// Codex one was meant.
pub const OPENAI_API_KEY_VAR: &str = "OPENAI_API_KEY";

/// The variable that moves the CLI's own directory — its `auth.json`, its `config.toml` and
/// the threads it keeps. Pointed at a directory of this run's own; see the module docs.
const HOME_VAR: &str = "CODEX_HOME";

/// The directory this provider keeps under the run's session directory, and the CLI's
/// `CODEX_HOME` inside it.
const SESSION_DIR_NAME: &str = "codex";
const HOME_DIR_NAME: &str = "home";

/// The file the CLI reads its configuration from, under `CODEX_HOME`.
const CONFIG_FILE: &str = "config.toml";

/// The directory the CLI files its threads under, inside `CODEX_HOME`.
///
/// The conversation of a thread is a file here, and `codex exec resume <id>` looks for it.
/// A run's `CODEX_HOME` is a temporary directory, so the file has to travel with the session
/// for a resumed run to find it; see [`Record`].
const SESSIONS_DIR: &str = "sessions";

/// The keys of the record this provider keeps in [`Session::provider_session`]: the CLI's
/// own name for the thread, and how much of `messages` it already holds.
const THREAD_KEY: &str = "thread_id";
const COVERS_KEY: &str = "covers";
const FILES_KEY: &str = "thread_files";
const PATH_KEY: &str = "path";
const CONTENTS_KEY: &str = "contents";

/// The binary to run, given what the environment holds for [`BINARY_VAR`].
///
/// Blank counts as unset: a variable exported empty is a workflow that meant to set a
/// secret and did not, and running `/usr/local/bin/codex` with an error about the
/// credential is a better answer than "No such file or directory".
pub fn binary_from(raw: Option<&str>) -> String {
    match raw.map(str::trim) {
        Some(value) if !value.is_empty() => value.to_string(),
        _ => DEFAULT_BINARY.to_string(),
    }
}

/// The credential to hand the CLI, and the variable it expects it under.
///
/// One name, so there is nothing to resolve: the key is the credential, and a saved
/// `codex login` session is not a fallback for it. A blank value counts as unset — a
/// variable exported empty is a workflow that meant to set a secret and did not. The lookup
/// is supplied rather than reached for so the rule is testable without writing into this
/// process's environment.
fn credential_from(lookup: impl Fn(&str) -> Option<String>) -> Result<(&'static str, String)> {
    if let Some(value) = lookup(API_KEY_VAR).filter(|value| !value.is_empty()) {
        return Ok((API_KEY_VAR, value));
    }
    bail!(
        "the codex provider needs {API_KEY_VAR}, and it is not set. Set it to an OpenAI API \
         key; OPENAI_API_KEY is what the openai provider reads, not this one."
    )
}

/// The credential for this run, resolved against what the caller holds.
pub fn auth(credentials: &Credentials) -> Result<(&'static str, String)> {
    credential_from(|name| credentials.get(name))
}

/// An `LlmPort` that answers by running `codex exec` once per call.
pub struct CodexClient {
    binary: String,
    /// The variable the CLI reads it from, and the value.
    credential: (&'static str, String),
    /// How long one `codex exec` may take, from `ATOMA_LLM_TIMEOUT`.
    ///
    /// A provider that hung up answers this in HTTP's own timeout; a process is not a
    /// request, so without this the child outlives the run's own ceilings — `max_runtime`
    /// and the stop file are only read between iterations — and a stalled CLI hangs a run
    /// that both of them say should already have stopped.
    ceiling: Duration,
    /// The run's tool servers, once the runner has handed them over, and the `config.toml`
    /// body generated from them. `None` means a run with no tool servers at all.
    servers: OnceLock<HandedServers>,
    /// Whether the tools that could not be carried have been named in a warning already.
    /// One line per run, not one per turn: the definitions are the same every time, and a
    /// warning repeated on each of a run's turns is a warning people learn to skip.
    warned_uncarried: AtomicBool,
    /// This run's `CODEX_HOME`, once the runner has said where the session is kept. `None`
    /// means the run keeps no session file: then every completion gets a directory of its
    /// own, nothing is recorded, and nothing resumes.
    home: OnceLock<PathBuf>,
    /// The thread this run continues: the record taken out of the session before the first
    /// turn, or the one this run's last completion kept.
    record: Mutex<Option<Record>>,
    /// What the CLI's own agent loop has repeated. One per run, not per completion: a run
    /// told what it is repeating is judged on what it does next, so the count has to keep
    /// climbing across turns (see `super::loop_guard`).
    loop_guard: Mutex<CliLoopGuard>,
}

/// Whether a call is a turn of the session this run continues.
///
/// The two are not the same inference, and the difference is exactly what the record is
/// allowed to do. A turn is appended to the conversation: `codex exec resume` continues it,
/// and the utterance it answers is a message in it. A call outside the session —
/// compaction's summary is the only one — is a fresh inference over a prefix of the
/// conversation whose answer replaces that prefix; resuming the record for it would hand
/// the CLI a prompt older than the one being summarized, and recording its answer would
/// make the summary of part of the conversation into the conversation.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Turn {
    Session,
    Outside,
}

/// A thread this provider keeps for a session: its name, how much of the session it holds,
/// and the files the CLI filed it under.
///
/// The files are the record's other half, and the reason it is a record at all. `resume`
/// looks the thread up in `$CODEX_HOME`, which is a directory of the run's own — a
/// temporary one, gone when the run ends — while what a save and a restore carries is
/// `session.json` alone. An id with no files would therefore resume nothing: the second run
/// would pass `resume <id>` to a CLI whose home has never heard of it. So the files travel
/// here, byte for byte, and are written back under the home before the first turn — the
/// same arrangement `claude-code` has for its transcript (#107).
#[derive(Debug, Clone)]
struct Record {
    /// The CLI's own name for the thread.
    thread_id: String,
    /// How many of the session's non-system messages the thread already holds.
    ///
    /// Counted rather than held as an index because a run replaces the system message with
    /// its own prompt: a position would move with that, a count of what the CLI has seen
    /// does not.
    covers: usize,
    /// The thread's files, each relative to `CODEX_HOME`, as the CLI left them.
    files: Vec<ThreadFile>,
}

/// One of a thread's files: where the CLI filed it, and its bytes.
#[derive(Debug, Clone)]
struct ThreadFile {
    /// Relative to `CODEX_HOME`. Relative rather than absolute so a session restored
    /// somewhere else lands under the home that run has.
    path: String,
    contents: String,
}

impl Record {
    /// What [`Session::provider_session`] holds for this record.
    fn state(&self) -> Value {
        let files: Vec<Value> = self
            .files
            .iter()
            .map(|file| serde_json::json!({ PATH_KEY: file.path, CONTENTS_KEY: file.contents }))
            .collect();
        serde_json::json!({
            THREAD_KEY: self.thread_id,
            COVERS_KEY: self.covers,
            FILES_KEY: files,
        })
    }

    /// The record a session carries, or the error a session cannot be resumed with.
    ///
    /// Nothing here repairs or guesses: a record that names no thread, one that does not say
    /// what it covers, and one carrying none of the thread's files are all a session that
    /// says it continues elsewhere and cannot. Starting a new thread over one would be the
    /// cover-up this error exists to prevent.
    fn from_state(state: &Value) -> Result<Self> {
        let thread_id = state
            .get(THREAD_KEY)
            .and_then(Value::as_str)
            .filter(|id| thread_name_of(id).is_some())
            .ok_or_else(|| unreadable_record("it names no CLI thread"))?;
        let covers = state
            .get(COVERS_KEY)
            .and_then(Value::as_u64)
            .filter(|covers| *covers > 0)
            .ok_or_else(|| {
                unreadable_record("it does not say how much of the conversation it holds")
            })? as usize;
        let files: Vec<ThreadFile> = state
            .get(FILES_KEY)
            .and_then(Value::as_array)
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(|entry| {
                        Some(ThreadFile {
                            path: entry.get(PATH_KEY).and_then(Value::as_str)?.to_string(),
                            contents: entry.get(CONTENTS_KEY).and_then(Value::as_str)?.to_string(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        if files.is_empty() {
            return Err(unreadable_record(
                "it carries none of the thread's files, so the CLI has nothing to resume",
            ));
        }
        Ok(Record {
            thread_id: thread_id.to_string(),
            covers,
            files,
        })
    }
}

/// The error a session's unreadable record is: what is wrong, and the two ways forward.
fn unreadable_record(what: &str) -> anyhow::Error {
    anyhow::anyhow!(
        "codex: this session carries a thread record that cannot be read: {what}. The thread \
         is the CLI's own conversation and cannot be rebuilt from the session's messages, so \
         there is nothing to resume from. Restore the session file from a copy that has it, \
         or run without --in-session to start a new session."
    )
}

/// A thread id, as something that may be handed back to the CLI on its command line.
///
/// The id is an argv entry and comes out of a session file, which is another program's
/// output: a value starting with `-` would be read as a flag — `--last` resumes somebody
/// else's conversation — and one carrying anything but letters, digits and dashes names
/// nothing this knows about. A uuid is those three, and a leading dash is not a uuid.
fn thread_name_of(thread_id: &str) -> Option<&str> {
    (!thread_id.is_empty()
        && !thread_id.starts_with('-')
        && thread_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-'))
    .then_some(thread_id)
}

/// The files the CLI filed a thread under, relative to `CODEX_HOME`.
///
/// Found by name rather than by a path this would have to know: the layout under
/// `sessions/` is the CLI's, and it is free to date the directories. A file whose name
/// carries the thread id is that thread's, whatever directory it is in.
///
/// Only `sessions/` is searched, and that is deliberate: `$CODEX_HOME`'s top level holds
/// `auth.json`, and a session file that carried a credential into the data branch would be
/// the worst thing this provider could do.
fn thread_files(home: &Path, thread_id: &str) -> Vec<ThreadFile> {
    let root = home.join(SESSIONS_DIR);
    let mut found = Vec::new();
    collect_thread_files(&root, &root, thread_id, &mut found);
    // Sorted so the record is the same for the same thread whatever order the directory
    // walk happened to return.
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

fn collect_thread_files(root: &Path, dir: &Path, thread_id: &str, found: &mut Vec<ThreadFile>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_thread_files(root, &path, thread_id, found);
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.contains(thread_id) {
            continue;
        }
        let Ok(contents) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(relative) = path.strip_prefix(root) else {
            continue;
        };
        found.push(ThreadFile {
            path: Path::new(SESSIONS_DIR)
                .join(relative)
                .to_string_lossy()
                .to_string(),
            contents,
        });
    }
}

/// Write a recorded thread back under this run's `CODEX_HOME`, before the CLI looks for it.
fn write_thread_files(home: &Path, files: &[ThreadFile]) -> Result<()> {
    for file in files {
        let relative = inside_home(&file.path)?;
        write_private(&home.join(relative), &file.contents)?;
    }
    Ok(())
}

/// A recorded path, as one that stays inside the home it is written under.
///
/// The path comes out of a session file, which is another program's output, and it is used
/// to write: an absolute path or one climbing out with `..` would let a session file name
/// somewhere else on disk. Nothing legitimate is either.
fn inside_home(path: &str) -> Result<PathBuf> {
    let relative = Path::new(path);
    // `all` on no components is true, and a path with none is the home itself rather than a
    // file under it, which is why the length is asked for separately.
    let confined = !relative.is_absolute()
        && relative.components().next().is_some()
        && relative
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)));
    if !confined {
        bail!(
            "codex: this session files its thread under {path:?}, which is not a path inside \
             the CLI's own directory; nothing is written there"
        );
    }
    Ok(relative.to_path_buf())
}

/// What the CLI is told about the run's servers, and where the names came from.
struct HandedServers {
    /// The `config.toml` body, written per completion rather than kept for the run. See
    /// [`ConfigFile`] for why that lifetime is the only one that holds.
    config: Option<String>,
    /// The same servers, kept for the one thing that cannot be read back out of the body:
    /// telling atoma's tool names from the CLI's.
    servers: Vec<ToolDef>,
}

impl CodexClient {
    pub fn new(binary: String, credential: (&'static str, String), ceiling: Duration) -> Self {
        CodexClient {
            binary,
            credential,
            ceiling,
            servers: OnceLock::new(),
            warned_uncarried: AtomicBool::new(false),
            home: OnceLock::new(),
            record: Mutex::new(None),
            loop_guard: Mutex::new(CliLoopGuard::default()),
        }
    }

    /// Generate what the CLI is told about the run's servers, once.
    ///
    /// Failure here is a server the CLI cannot be told about, which is a configuration
    /// defect: the caller gets it before the run spends a turn, rather than as a run whose
    /// tools silently did nothing.
    fn remember_tool_servers(&self, servers: &[ToolDef]) -> Result<()> {
        if self.servers.get().is_some() {
            return Ok(());
        }
        let config = match servers.is_empty() {
            true => None,
            false => Some(mcp_config(servers)?),
        };
        if config.is_some() {
            tracing::info!(
                "codex: {} tool server(s) will be written into the run's config.toml",
                servers.len()
            );
        }
        // `codex` has a hook mechanism of its own and its shape is not this run's, so the
        // lists and the before scripts a tools file may declare do not reach it. Named
        // rather than dropped: a run whose allowlist was the point of the file is a run
        // somebody has to hear about. The `after_tool` scripts DO reach it — carried on
        // the generated handler's command line, see `infra::codex_hooks` — so they are
        // not warned about, and `before_tool`'s refusal shape is the reason its
        // counterpart is not carried: a `PostToolUse` notice cannot replace a decision
        // made before the call.
        if servers.iter().any(|server| {
            !server.hooks.tool_allowlist.is_empty()
                || !server.hooks.tool_denylist.is_empty()
                || !server.hooks.before_tool.is_empty()
        }) {
            tracing::warn!(
                "codex: the tools file declares tool access lists or before_tool scripts, \
                 and they are not carried to the codex CLI: the only hooks this provider \
                 writes are its own, for a tool that ends the session and for after_tool \
                 notices. The lists and the before scripts do not apply to this run."
            );
        }
        // The guard above is the only other writer, so this cannot lose; a loser would
        // simply drop the body it generated.
        let _ = self.servers.set(HandedServers {
            config,
            servers: servers.to_vec(),
        });
        Ok(())
    }

    /// Name the offered tools the CLI has no name for, once.
    ///
    /// Not a refusal: the runner always offers `load_skill`, so refusing would refuse every
    /// run of this provider. Silence was the other option and is worse — an agent told by
    /// its own instructions to call a tool the CLI does not have spends a turn finding out.
    fn warn_about_uncarried(&self, definitions: &[Value]) {
        let servers: &[ToolDef] = self
            .servers
            .get()
            .map(|handed| handed.servers.as_slice())
            .unwrap_or_default();
        let uncarried: Vec<&str> = definitions
            .iter()
            .filter_map(definition_name)
            .filter(|name| !served_by(name, servers))
            .collect();
        if uncarried.is_empty() || self.warned_uncarried.swap(true, Ordering::Relaxed) {
            return;
        }
        tracing::warn!(
            tools = %uncarried.join(", "),
            "codex reaches the model only through MCP servers, so these tools have no server \
             behind them on its side: a tool no server of this run offers cannot be given to \
             the CLI at all — atoma serves `load_skill` over MCP for exactly this reason (see \
             `atoma skill-server`) — and a server with `unprefixed` gives its tools bare names \
             atoma cannot map back to it"
        );
    }

    /// The `CODEX_HOME` this completion gives the CLI.
    ///
    /// The run's own when the runner handed a session directory over — one directory for the
    /// whole run, because the threads the CLI files under it are what `codex exec resume`
    /// looks for — and otherwise a directory of this completion's own, which is removed when
    /// the call ends. Nothing of a run with no session directory could travel anyway, so
    /// nothing of it, the credential above all, outlives the turn.
    fn home(&self) -> Result<Home> {
        if let Some(path) = self.home.get() {
            private_dir(path)?;
            return Ok(Home {
                path: path.clone(),
                transient: false,
            });
        }
        Ok(Home {
            path: transient_dir("home")?,
            transient: true,
        })
    }

    /// Ask, and ask again when the process rather than the model ended the turn.
    ///
    /// Each attempt is a new process from the same messages: a lost turn decided nothing,
    /// so the whole request goes again, and [`TurnLost`] says which failures those are.
    ///
    /// `turn` decides what the record does: a turn resumes it and replaces it, a call
    /// outside the session does neither. See [`Turn`].
    async fn ask(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        turn: Turn,
    ) -> Result<LlmResponse> {
        let mut attempts = CliAttempts::new(NAME);
        loop {
            let failure = match self
                .ask_once(model, messages, tools, extra_body, turn)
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

    /// Ask once: spawn, read the event stream, and wait.
    ///
    /// `turn` decides what the record does: a turn resumes it and replaces it, a call
    /// outside the session does neither. See [`Turn`].
    async fn ask_once(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        turn: Turn,
    ) -> Result<LlmResponse> {
        if !extra_body.is_empty() {
            bail!(
                "the codex provider does not accept extra_body ({}): it runs a subprocess, so \
                 there is no request body to merge into.",
                extra_body.keys().cloned().collect::<Vec<_>>().join(", ")
            );
        }
        if let Some(definitions) = tools {
            self.warn_about_uncarried(definitions);
        }

        // Bound before the child exists, and dropped after it: the guards below remove what
        // they wrote. Declared in this order so the file is removed before the directory it
        // lives in.
        let home = self.home()?;
        // Where a hook the CLI runs leaves the one thing this adapter cannot be told
        // directly: that a tool ended the session. See `infra::codex_hooks`.
        let marker = home.path.join(codex_hooks::MARKER_FILE);
        // A marker an earlier completion left is not this turn's answer, and this home is
        // one directory for the whole run.
        let _ = std::fs::remove_file(&marker);
        // The hook goes into the same file, and only where there is one: a run with no tool
        // servers has no MCP tool behind it, so no result can say `session_ends` and there
        // is nothing for a hook to observe.
        let servers_config = self
            .servers
            .get()
            .and_then(|handed| handed.config.as_deref());
        // The run's after_tool scripts, as SERVER=SCRIPT pairs in declaration order. The
        // server names each script because the handler's matcher covers every server at
        // once, and a server's scripts are that server's business — the same scoping
        // atoma's own loop and the claude-code handler apply, per server.
        let after_scripts: Vec<String> = self
            .servers
            .get()
            .map(|handed| &handed.servers)
            .map(|servers| {
                servers
                    .iter()
                    .flat_map(|server| {
                        server
                            .hooks
                            .after_tool
                            .iter()
                            .map(move |script| format!("{}={}", server.name, script))
                    })
                    .collect()
            })
            .unwrap_or_default();
        // Bound, not used: the guard removes the file when this call ends, and dropping it
        // early would leave the servers' environment — credentials, as often as not — on
        // disk for the rest of the run.
        let _config = match servers_config {
            Some(body) => Some(ConfigFile::write(
                &home.path,
                &with_hook(body, &marker, &after_scripts)?,
            )?),
            None => None,
        };

        // The history the CLI already has: the thread this session carries. A turn that is
        // not of this session neither resumes nor records.
        let resume: Option<(String, usize)> = match turn {
            Turn::Outside => None,
            Turn::Session => match self.record.lock().unwrap().clone() {
                Some(record) if record.covers > non_system_count(messages) => {
                    // The conversation is shorter than the record describes: compaction
                    // replaced its prefix with a summary partway through this run, so the
                    // CLI's thread is not what these messages continue. The turn starts a
                    // new thread from the messages as they are.
                    tracing::warn!(
                        covers = record.covers,
                        messages = non_system_count(messages),
                        "codex: the conversation is shorter than this session's thread -- a \
                         compaction replaced its prefix -- so the CLI is not resumed for this \
                         turn. It starts a new thread from the messages as they are."
                    );
                    None
                }
                Some(record) => Some((record.thread_id, record.covers)),
                None => None,
            },
        };

        // On a resumed turn only what the CLI does not already have: the messages the
        // thread covers are in its context, and sending them again would put the
        // conversation twice into a context the CLI has already paid for.
        let prompt = render_prompt(
            system_prompt(messages),
            &messages[prompt_start(messages, resume.as_ref().map_or(0, |(_, covers)| *covers))..],
        );

        let mut command = tokio::process::Command::new(&self.binary);
        command
            .arg("exec")
            // One JSON object per state change on stdout, which is the only shape this
            // provider parses. Without it the CLI writes formatted text for a person.
            .arg("--json")
            .args(["--model", model])
            // The CLI's own shell and file tools are not this run's, and no flag removes
            // them; the sandbox is what bounds them. Under it they cannot change the
            // workspace, so what writes during a turn is atoma's own tools, reached over
            // MCP. Passed explicitly rather than left to the CLI's default, because this
            // pinning is the arrangement the rest of this adapter assumes.
            .args(["--sandbox", "read-only"])
            // The check the read-only sandbox has already made unnecessary: a run refused
            // before it starts, because the directory it was pointed at is not a repository,
            // would be a worse answer than the one this guards against — and nothing here
            // can make a destructive change for it to catch.
            .arg("--skip-git-repo-check")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            // Two things end this call before the child does -- the ceiling below and a
            // caller dropping the future -- and neither may leave a process running with
            // nobody reading its pipes.
            .kill_on_drop(true);
        if servers_config.is_some() {
            // The hook above is a non-managed one, and the CLI runs it only after a person
            // has trusted that exact definition in `/hooks` -- a review a headless run has
            // nobody to give, so without this flag the hook is skipped on every turn and
            // nothing is ever detected.
            //
            // The flag is per invocation and covers every hook source the CLI reads for it,
            // not only the file written here: the system `/etc/codex/hooks.json`, this
            // completion's `$CODEX_HOME`, and a trusted project's `.codex/hooks.json`. The
            // other two hold nothing by construction rather than by trust in atoma: a fresh
            // home carries no persisted trust, so a project layer is never loaded, and a
            // system file is the host image's rather than this run's.
            command.arg("--dangerously-bypass-hook-trust");
        }
        if let Some((thread, _)) = resume.as_ref() {
            // Last, because it is a subcommand: the options above are `codex exec`'s.
            command.arg("resume").arg(thread);
        }

        child_environment(&mut command, &home.path, &self.credential);

        let mut child = command.spawn().with_context(|| {
            format!(
                "failed to start the codex CLI at {}; set {BINARY_VAR} to its path",
                self.binary
            )
        })?;

        // The prompt goes through a task rather than being written before the read begins:
        // a conversation larger than the pipe buffer would deadlock against a child that has
        // not started draining it.
        let mut stdin = child.stdin.take().expect("stdin is piped");
        tokio::spawn(async move {
            // A child that died before reading makes this fail with a broken pipe, and the
            // exit status and its stderr are what report that. Only the close matters here:
            // it is what tells the CLI the prompt is complete.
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
            let mut stream = Stream::default();
            while let Some(line) = lines
                .next_line()
                .await
                .context("failed to read codex exec's output")
                .map_err(TurnLost::of)?
            {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                // A lost turn: a line this CLI was still writing when it died is JSON no
                // parser accepts, and the next attempt prints it whole.
                let event: Value = serde_json::from_str(line)
                    .with_context(|| {
                        format!(
                            "codex exec emitted a line that is not JSON: {}",
                            clip(&one_line(line))
                        )
                    })
                    .map_err(TurnLost::of)?;
                stream.absorb(&event);
            }

            let status = child
                .wait()
                .await
                .context("codex exec did not exit")
                .map_err(TurnLost::of)?;
            Ok::<_, anyhow::Error>((status, stream))
        })
        .await;

        // A timed-out child is dropped with the future, and `kill_on_drop` is what makes
        // that a kill rather than a process left running with nobody reading it.
        let Ok(finished) = finished else {
            return Err(TurnLost::of(anyhow!(
                "codex exec did not finish within {}s, the ceiling one completion has \
                 (ATOMA_LLM_TIMEOUT); the process was killed. Raise that if this provider \
                 legitimately takes longer per turn.",
                ceiling.as_secs()
            )));
        };
        let (status, stream) = finished?;
        let stderr = stderr.await.unwrap_or_default();
        let stderr = stderr.trim();

        if let Some(failure) = stream.failure.as_deref() {
            // The CLI's own account of a turn it says failed — `turn.failed` — rather than
            // a process that stopped: a verdict about the request, so reported, not
            // re-asked.
            bail!(
                "{}",
                with_stderr(format!("codex exec failed: {failure}"), stderr)
            );
        }
        // An `error` event is not `turn.failed`: the CLI reports a recoverable problem there
        // — a server that did not start, a stream it reconnected — and the turn can still
        // end well. Logged rather than refused, and repeated below when the turn produced no
        // answer, where it is the explanation.
        if let Some(complaint) = stream.complaint.as_deref() {
            tracing::warn!(
                %complaint,
                "codex: the CLI reported an error during this turn and continued; the answer \
                 below is that turn's"
            );
        }
        if !status.success() {
            return Err(TurnLost::of(anyhow!(
                "{}",
                with_stderr(format!("codex exec exited with {status}"), stderr)
            )));
        }
        // What the hook this completion wrote may have left: a tool in this turn said the
        // session ends. Read after the child is gone, because that is when the file is the
        // turn's complete answer rather than a partial one.
        //
        // Only a session turn's marker is this adapter's answer. The hook is written, and
        // the marker cleared, for every completion including the summarising one
        // (`Turn::Outside`), and a tool called there that declares `session_ends` would
        // otherwise empty a summary the runner refuses to accept -- a compaction turned
        // into a failed run by a tool doing what it was told.
        let ended = turn == Turn::Session && marker.exists();
        if ended {
            tracing::info!(
                "codex: a tool ended the session in this turn; the CLI's closing message is \
                 dropped and the run ends here"
            );
        }
        if stream.answer.is_none() && !ended {
            // Headless, a tool call it could not get approval for is denied and the run
            // continues, exiting 0 with no agent message. That is what a refusal looks like
            // from here, so it is an error rather than an answer nobody wrote.
            //
            // Not [`TurnLost`]: the CLI finished this turn and said what it came to, and a
            // second process meets the same denial for the same reason.
            let complaint = match stream.complaint.as_deref() {
                Some(complaint) => format!(", and reported: {complaint}"),
                None => String::new(),
            };
            bail!(
                "{}",
                with_stderr(
                    format!(
                        "codex exec exited successfully without an agent message{complaint}. A \
                         tool call it could not get approval for is denied rather than asked \
                         about, and the run continues, so this is what a refusal looks like \
                         from here; the notice naming the tool is on stderr"
                    ),
                    stderr,
                )
            );
        }
        // Progress and diagnostics are printed to stderr by the CLI's own design, on every
        // run, so a line there is not a failure — and a warning on each turn would be noise
        // for the one place a partly-denied run is visible.
        if !stderr.is_empty() {
            tracing::debug!(
                %stderr,
                "codex: the CLI wrote to stderr while answering; progress and tool notices are \
                 printed there"
            );
        }

        // The loop guard's input (#181): the calls this turn's own agent loop made, judged
        // by the inference loop's tracker. Only a turn of this session has a sequence a run
        // can be going round in -- a compaction's summary is a different request whose
        // calls are not the conversation's.
        let verdict = match turn {
            Turn::Session => {
                let mut guard = self.loop_guard.lock().unwrap();
                guard.observe(&stream.calls);
                guard.take_verdict()
            }
            Turn::Outside => None,
        };
        let mut response = self.answered(
            stream,
            messages,
            turn,
            resume.as_ref().map(|(thread, _)| thread.as_str()),
            ended,
        );
        response.loop_verdict = verdict;
        Ok(response)
    }

    /// The response for a run that answered, with the session's thread kept up to date.
    ///
    /// `messages` is what this turn sent the CLI, so the thread covers all of it and the
    /// answer about to be appended.
    fn answered(
        &self,
        stream: Stream,
        messages: &[Message],
        turn: Turn,
        resumed: Option<&str>,
        session_ended: bool,
    ) -> LlmResponse {
        let answered = stream.thread_id.clone().filter(|id| !id.is_empty());
        let response = stream.into_response(session_ended);
        if turn == Turn::Outside || self.home.get().is_none() {
            // Not this session's turn, or a run with no session file: nothing here is
            // carried forward.
            return response;
        }
        let thread = match answered.or_else(|| resumed.map(str::to_string)) {
            Some(thread) => thread,
            None => {
                tracing::warn!(
                    "codex: the CLI answered without naming a thread; this session will not \
                     resume"
                );
                return response;
            }
        };
        if let Some(resumed) = resumed {
            if resumed != thread {
                tracing::warn!(
                    resumed,
                    answered = %thread,
                    "codex: the CLI answered in a different thread than the one this session \
                     named, so the record now names the one it used"
                );
            }
        }
        // The thread's files are the half that makes the id resumable, so a run whose CLI
        // left none records nothing and says so: an id alone would be a session that claims
        // to continue and cannot.
        let home = self.home.get().expect("checked above");
        let files = thread_files(home, &thread);
        if files.is_empty() {
            tracing::warn!(
                thread = %thread,
                "codex: the CLI left no file for this thread under the run's CODEX_HOME, so \
                 nothing about it is kept: a later run starts a new thread from the \
                 session's messages rather than resuming one the CLI cannot find. Is the \
                 CLI's session directory not under `{}`?",
                Path::new(HOME_VAR).display()
            );
            return response;
        }
        *self.record.lock().unwrap() = Some(Record {
            thread_id: thread,
            covers: non_system_count(messages) + 1,
            files,
        });
        response
    }
}

/// The `CODEX_HOME` one completion gives the CLI.
///
/// Dropping it removes the directory when the completion created it: a run with no session
/// directory has nowhere its state could travel from, so nothing of it — the credential
/// above all — outlives the turn.
struct Home {
    path: PathBuf,
    /// Whether this completion made the directory and must remove it.
    transient: bool,
}

impl Drop for Home {
    fn drop(&mut self) {
        // Best effort. Removal is not allowed to turn an ending into an error.
        if self.transient {
            if let Err(error) = std::fs::remove_dir_all(&self.path) {
                tracing::warn!(
                    path = %self.path.display(),
                    %error,
                    "could not remove this completion's codex home; it stays readable to this \
                     user until it is deleted"
                );
            }
        }
    }
}

/// The `config.toml` one completion hands the CLI, removed when this is dropped.
///
/// Written per completion rather than once per run, and that is the whole point. A run's
/// ordinary endings include `std::process::exit` — the soft stops are an iteration ceiling,
/// a runtime ceiling, a stop file and a repeated turn, and `main` answers every one of them
/// with `exit(2)`, which runs no destructors. A file kept for the run is therefore a file
/// that outlives it, and a server's `env` carries what the tools file routes to it:
/// credentials, as often as not.
///
/// This file lives exactly as long as the child that reads it. `ask` ends before the run
/// decides anything, so nothing that ends a run can reach it.
///
/// A process killed with SIGKILL mid-completion can still leave one behind, and no
/// arrangement of files prevents that: it is one file, under a directory of this user's.
struct ConfigFile {
    path: PathBuf,
}

impl ConfigFile {
    /// Write `body` where the CLI reads it, replacing whatever an earlier completion left.
    ///
    /// Truncating rather than creating exclusively because the path is fixed: `CODEX_HOME`
    /// has to be the same directory from one turn of a run to the next, or `resume` would
    /// look for the thread in a directory that no longer exists.
    fn write(home: &Path, body: &str) -> Result<Self> {
        let path = home.join(CONFIG_FILE);
        write_private(&path, body)?;
        Ok(Self { path })
    }
}

impl Drop for ConfigFile {
    fn drop(&mut self) {
        // Best effort, for the reason given on the type.
        if let Err(error) = std::fs::remove_file(&self.path) {
            tracing::warn!(
                path = %self.path.display(),
                %error,
                "could not remove the config.toml this completion wrote for the codex CLI; it \
                 stays readable to this user until it is deleted"
            );
        }
    }
}

/// The `config.toml` body for these servers: the CLI's shape, not atoma's.
///
/// A server atoma starts is `command`/`args`/`env`. A server somebody else runs is `url`
/// with `http_headers`, which is the only kind Codex has that takes a static header. The
/// key is the server's name, and that is what the model on the other side sees a tool of
/// that server under.
///
/// A server atoma *starts* and then speaks HTTP to has no equivalent here: the CLI starts a
/// command over stdio or connects to a url, not both. Refused rather than written as one of
/// the two, because a server that silently loses its transport is a run whose tools do not
/// work for a reason nothing said.
///
/// `request_timeout_secs` becomes the entry's `tool_timeout_sec`, which bounds one tool
/// call: atoma's number bounds every request to the server, and this is the nearest setting
/// the CLI has. `max_output_chars` becomes the body's top-level `tool_output_token_limit`
/// — see the comment on it below, which also says why one is carried and the other is not.
pub fn mcp_config(servers: &[ToolDef]) -> Result<String> {
    let mut entries = toml::map::Map::new();
    for server in servers {
        let mut entry = toml::map::Map::new();
        match server.url.as_deref() {
            Some(url) => {
                if !server.command.trim().is_empty() {
                    bail!(
                        "tool server '{}' is started by atoma and then spoken to over HTTP \
                         ({url}), and the codex CLI has one transport per server: `command` for \
                         one it starts over stdio, `url` for one already running. Point the \
                         server at a url that is already running, or drop the url to let the \
                         CLI start it over stdio.",
                        server.name,
                    );
                }
                entry.insert("url".to_string(), toml::Value::String(url.to_string()));
                if !server.headers.is_empty() {
                    let headers = server
                        .headers
                        .iter()
                        .map(|(name, value)| (name.clone(), toml::Value::String(value.clone())))
                        .collect();
                    entry.insert("http_headers".to_string(), toml::Value::Table(headers));
                }
            }
            None => {
                entry.insert(
                    "command".to_string(),
                    toml::Value::String(server.command.clone()),
                );
                if !server.args.is_empty() {
                    entry.insert(
                        "args".to_string(),
                        toml::Value::Array(
                            server
                                .args
                                .iter()
                                .map(|arg| toml::Value::String(arg.clone()))
                                .collect(),
                        ),
                    );
                }
                if !server.env.is_empty() {
                    let env = server
                        .env
                        .iter()
                        .map(|(name, value)| (name.clone(), toml::Value::String(value.clone())))
                        .collect();
                    entry.insert("env".to_string(), toml::Value::Table(env));
                }
            }
        }
        // A headless run cannot answer an approval prompt, so a server whose tools are not
        // pre-approved is a run whose tools are denied one by one while it carries on. The
        // declarations in the tools file are the run's tool policy; this is what makes the
        // CLI follow them instead of asking a question nobody can hear.
        entry.insert(
            "default_tools_approval_mode".to_string(),
            toml::Value::String("approve".to_string()),
        );
        if let Some(secs) = server.request_timeout_secs {
            entry.insert(
                "tool_timeout_sec".to_string(),
                toml::Value::Integer(i64::try_from(secs).unwrap_or(i64::MAX)),
            );
        }
        entries.insert(server.name.clone(), toml::Value::Table(entry));
    }
    let mut root = toml::map::Map::new();
    root.insert("mcp_servers".to_string(), toml::Value::Table(entries));
    // atoma's own cap, in the CLI's vocabulary. `tool_output_token_limit` is the CLI's
    // body-wide budget for one tool result, and atoma's `max_output_chars` is the same
    // idea atoma already holds a number for — `domain::tool_output::resolve_limit`, the
    // one source of truth both sides read. The unit is a token where atoma's is a
    // character, and the conversion is deliberately a pass-through rather than an
    // estimate: an estimate that over-counts tokens truncates more than the run asked
    // for, which is the one wrong direction this setting can be wrong in, so the smaller
    // error is accepted instead. Atoma's default (8,000) sits far below any model's
    // window, so the cap is a bound on waste rather than a budget the model lives under.
    //
    // Per-tool `output_token_limit` entries would carry the number closer to atoma's
    // per-server setting, but they are keyed by the tool name the CLI's catalog shows —
    // which this body's author cannot see and must not guess (`served_by` names the
    // same limit from the other side). One body-wide number is derivable; per-tool
    // numbers would be invented. `guess_severity_from_output` still has no counterpart:
    // the server's log lines are read by the CLI, not by atoma.
    root.insert(
        "tool_output_token_limit".to_string(),
        toml::Value::Integer(
            tool_output::resolve_limit(server_max_output_chars(servers)).min(i64::MAX as usize)
                as i64,
        ),
    );
    toml::to_string(&toml::Value::Table(root))
        .context("codex: could not render the run's tool servers as config.toml")
}

/// The tightest output cap any server in the run declares.
///
/// atoma's own loop applies a cap per server, so the body-wide number the CLI is given is
/// the tightest of the run's servers: a run with one capped server gets that cap, and a
/// run with none gets the default. `None` never happens here — a server with no setting
/// resolves to `DEFAULT_MAX_OUTPUT_CHARS` — but an empty run carries no body at all, so
/// this is only ever called with at least one server.
fn server_max_output_chars(servers: &[ToolDef]) -> Option<usize> {
    servers
        .iter()
        .map(|server| tool_output::resolve_limit(server.max_output_chars))
        .min()
}

/// The `config.toml` body one completion hands the CLI: the run's servers, and the hook
/// that says a tool ended the session and runs the run's after_tool scripts.
///
/// The hook is appended rather than merged into the servers' body because the two are
/// decided at different times: the servers are the run's, rendered once, and the hook names
/// the marker of one completion — the home that completion was given. Both are top-level
/// tables, so the two sections concatenate into one valid file.
fn with_hook(servers: &str, marker: &Path, after: &[String]) -> Result<String> {
    Ok(format!(
        "{servers}\n{}",
        codex_hooks::table_with_after(marker, after)?
    ))
}

/// Whether a server in this run accounts for the tool atoma offered as `name`.
///
/// atoma labels a prefixed server's tools `<server>__<tool>`, and a `[mcp_servers.<server>]`
/// entry keyed by the same name is what lets the CLI offer them. Which spelling the CLI
/// then shows the model is its own business and is not derivable here, so nothing is
/// renamed: this answers "is there a server behind this name", which is all the warning
/// below needs.
///
/// `false` for a name no server in the run accounts for. Two kinds arrive that way: a tool
/// no server of this run offers, which cannot be given to the CLI at all -- `load_skill` used
/// to be one and is now served over MCP for exactly this reason (`infra::skill_server`) --
/// and the tools of a server that sets `unprefixed`, whose atoma names carry no server.
fn served_by(name: &str, servers: &[ToolDef]) -> bool {
    let Some((server, _)) = name.split_once("__") else {
        return false;
    };
    servers.iter().any(|def| def.name == server)
}

/// A tool definition's name, as atoma offered it to the model.
fn definition_name(definition: &Value) -> Option<&str> {
    definition.pointer("/function/name").and_then(Value::as_str)
}

/// The environment the child is given: the run's own `CODEX_HOME`, the credential this run
/// resolved, and nothing that could authenticate it instead.
///
/// Both names are cleared before the chosen one is set: a value inherited from the
/// environment would otherwise sit beside it and the CLI, not this adapter, would decide
/// which wins. `OPENAI_API_KEY` is not this provider's — `openai` reads it — so it is
/// removed rather than spent here.
fn child_environment(
    command: &mut tokio::process::Command,
    home: &Path,
    credential: &(&'static str, String),
) {
    command
        .env_remove(API_KEY_VAR)
        .env_remove(OPENAI_API_KEY_VAR)
        .env(credential.0, &credential.1)
        // The run's own directory rather than `~/.codex`: the CLI then reads the
        // `config.toml` written for this completion and files the threads this session
        // resumes under the session directory, and servers nobody here declared — a
        // user's, a trusted repository's — are not a run's tools.
        .env(HOME_VAR, home);
}

/// The one completion's stdout, read as the event stream `--json` produces.
///
/// The events this provider has a use for are the ones the CLI's documentation lists:
/// `thread.started` names the thread, `item.completed` with an `agent_message` item is the
/// answer, `turn.completed` carries the token counts, and `turn.failed` and `error` say
/// what went wrong. The rest describe work inside the turn rather than the turn's answer.
/// Of those, the ones that are *acts* — a tool call the CLI made — are read for one thing
/// only: the loop guard (#181), which needs the sequence of calls a run made. Every other
/// item, a reasoning summary or a plan update, is left unread.
#[derive(Default)]
struct Stream {
    /// The CLI's own name for the thread it opened, which is what `resume` continues.
    thread_id: Option<String>,
    /// The last agent message of the run. A later one replaces an earlier one: a run that
    /// answers twice ends on its final answer.
    answer: Option<String>,
    usage: Option<UsageMessage>,
    /// What the CLI said ended the turn, from `turn.failed`.
    failure: Option<String>,
    /// What the CLI said went wrong without ending the turn, from `error`.
    ///
    /// Kept apart from `failure` because it means something else: a recoverable complaint
    /// beside an answer is not a failed turn, and treating it as one would drop answers the
    /// CLI produced.
    complaint: Option<String>,
    /// The tool calls the turn made, in the order it made them, from the `item.completed`
    /// events that are calls. See [`item_call`].
    calls: Vec<CliCall>,
}

impl Stream {
    /// Read one line of the stream, keeping what this provider has a use for.
    fn absorb(&mut self, event: &Value) {
        let kind = event
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or_default();
        match kind {
            "thread.started" => {
                if let Some(thread) = event.get("thread_id").and_then(Value::as_str) {
                    self.thread_id = Some(thread.to_string());
                }
            }
            // One event per item reaching a terminal state, so this is where a call is
            // recorded exactly once: `item.started` carries the same item while it is
            // still running, and reading both would count every call twice.
            "item.completed" => {
                if let Some(item) = event.get("item") {
                    if item.get("type").and_then(Value::as_str) == Some("agent_message") {
                        if let Some(text) = item.get("text").and_then(Value::as_str) {
                            self.answer = Some(text.to_string());
                        }
                    } else if let Some(call) = item_call(item) {
                        self.calls.push(call);
                    }
                }
            }
            "turn.completed" => {
                if let Some(usage) = event.get("usage") {
                    self.usage = serde_json::from_value(usage.clone()).ok();
                }
            }
            // `turn.failed` carries `{"error": {"message": …}}` and ends the turn. A bare
            // `error` event carries `{"message": …}` and does not: the CLI uses it for a
            // problem the turn continues past.
            "turn.failed" => {
                let detail = event
                    .pointer("/error/message")
                    .or_else(|| event.get("message"))
                    .and_then(Value::as_str)
                    .unwrap_or("no detail");
                self.failure = Some(detail.to_string());
            }
            "error" => {
                let detail = event
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("no detail");
                self.complaint = Some(detail.to_string());
            }
            _ => {}
        }
    }

    /// The response for this stream, with `session_ended` saying a tool ended the session.
    ///
    /// The closing message is dropped when it did: the CLI let the model write one after the
    /// tool it had just been told ends the run, and answering it would be the trailing text
    /// #164 is about. Kept as an empty message rather than removed, because the choices are
    /// the completion's shape and the runner reads the flag, not the text.
    fn into_response(self, session_ended: bool) -> LlmResponse {
        let answer = match session_ended {
            true => "",
            false => self.answer.as_deref().unwrap_or_default(),
        };
        LlmResponse {
            loop_verdict: None,
            choices: vec![LlmChoice {
                message: Message::assistant(Some(answer), None),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: self.usage.map(UsageMessage::into_usage),
            // The CLI names a thread rather than a request, and a thread id in this field
            // would point a support conversation at the wrong thing.
            request_id: None,
            session_ended,
        }
    }
}

/// One completed item that is a tool call, as the loop guard needs it (#181).
///
/// The shapes are the CLI's own `--json` schema, which is what this stream is read from:
/// `mcp_tool_call` for a tool of this run's servers, `command_execution` for a command in
/// the CLI's sandbox, `file_change` for a patch it applied, and `web_search` for its
/// built-in search. Everything else is not an act -- a reasoning summary, a plan update,
/// an error -- and is `None`.
///
/// The bare `tool_call` item is `None` too, and deliberately: it carries a tool's name and
/// no arguments, so two calls to it cannot be told apart, and a rule counting repeats would
/// be counting nothing the CLI actually repeated.
fn item_call(item: &Value) -> Option<CliCall> {
    let field = |name: &str| item.get(name).and_then(Value::as_str);
    let status = field("status").unwrap_or_default();
    Some(match field("type")? {
        "mcp_tool_call" => {
            // The CLI's own name for an MCP tool, which is what its hooks and its model
            // both see: the server it came from, then the tool.
            let name = format!("mcp__{}__{}", field("server")?, field("tool")?);
            let arguments = item.get("arguments").cloned().unwrap_or(Value::Null);
            let outcome = if status == "failed" {
                CliOutcome::failed(item.pointer("/error/message").and_then(Value::as_str))
            } else {
                CliOutcome::from_content(item.pointer("/result/content"))
            };
            CliCall::new(&name, &arguments, outcome)
        }
        "command_execution" => {
            let command = field("command")?;
            let output = field("aggregated_output").unwrap_or_default();
            let outcome = match status {
                "failed" | "declined" => CliOutcome::failed(Some(output)),
                _ => CliOutcome::Answered(output.to_string()),
            };
            CliCall::new("shell", &serde_json::json!({ "command": command }), outcome)
        }
        "file_change" => {
            let changes = item
                .get("changes")
                .cloned()
                .unwrap_or_else(|| Value::Array(Vec::new()));
            // What the call answered with is what it changed: two identical patches come
            // back as the same paths, and that is the repeat the guard is looking for.
            let outcome = match status {
                "failed" => CliOutcome::failed(None),
                _ => CliOutcome::Answered(changes.to_string()),
            };
            CliCall::new(
                "apply_patch",
                &serde_json::json!({ "changes": changes }),
                outcome,
            )
        }
        "web_search" => {
            let query = field("query")?;
            let outcome = match item.get("results") {
                Some(results) => CliOutcome::Answered(results.to_string()),
                None => CliOutcome::Informative,
            };
            CliCall::new(
                "web_search",
                &serde_json::json!({ "query": query }),
                outcome,
            )
        }
        _ => return None,
    })
}

/// The token counts `turn.completed` reports.
///
/// OpenAI's own numbers, and what each means is OpenAI's: `input_tokens` already *includes*
/// the cached ones, and `output_tokens` already includes the reasoning ones, so the billed
/// total is their sum. The cache figure is reported as it is and not added to the prompt.
/// `reasoning_output_tokens` is read and not used for that reason; it is left out of the
/// struct rather than kept unused. Nothing here says how much was written into the cache, so
/// `written_prompt_tokens` stays `None` rather than becoming a zero this provider did not
/// measure.
#[derive(Deserialize, Default)]
struct UsageMessage {
    #[serde(default)]
    input_tokens: Option<u64>,
    #[serde(default)]
    output_tokens: Option<u64>,
    #[serde(default)]
    cached_input_tokens: Option<u64>,
}

impl UsageMessage {
    fn into_usage(self) -> LlmUsage {
        let prompt = self.input_tokens.unwrap_or(0);
        let completion = self.output_tokens.unwrap_or(0);
        LlmUsage {
            prompt_tokens: prompt,
            completion_tokens: completion,
            total_tokens: prompt + completion,
            cached_prompt_tokens: self.cached_input_tokens,
            written_prompt_tokens: None,
        }
    }
}

#[async_trait]
impl LlmPort for CodexClient {
    async fn chat_completion(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
    ) -> Result<LlmResponse> {
        self.ask(model, messages, tools, extra_body, Turn::Session)
            .await
    }

    /// A request that is not a turn of this session: the CLI runs without `resume`, is given
    /// the whole message list on stdin, and leaves the record alone. See [`Turn`].
    async fn chat_completion_outside_session(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        // The event stream reports an agent message when it is complete, so there is no
        // delta to hand over mid-completion; the default streaming path makes the same call
        // and hands the whole answer over at once.
        let _ = on_delta;
        self.ask(model, messages, tools, extra_body, Turn::Outside)
            .await
    }

    fn reset_loop_guard(&self) {
        self.loop_guard.lock().unwrap().reset_after_compaction();
    }

    fn use_tool_servers(&self, servers: &[ToolDef]) -> Result<()> {
        self.remember_tool_servers(servers)
    }

    /// What the codex CLI calls a tool atoma offered as `name`.
    ///
    /// Asked about one tool: `load_skill`, which atoma serves itself
    /// (`infra::skill_server`) and offers as `atoma_skills__load_skill`, so that codex
    /// advertises it as `mcp__atoma_skills__load_skill`.
    fn carried_tool_name(&self, name: &str) -> Option<String> {
        Some(crate::infra::llm::mcp_namespaced_tool_name(name))
    }

    fn use_session_dir(&self, dir: &Path) -> Result<()> {
        let home = absolute(dir)?.join(SESSION_DIR_NAME).join(HOME_DIR_NAME);
        private_dir(&home)?;
        tracing::info!(
            "codex: this run's CLI state is kept under {}",
            home.display()
        );
        // The guard above is the only other writer, so this cannot lose; a loser would
        // simply drop the second directory it was handed.
        let _ = self.home.set(home);
        Ok(())
    }

    /// Take this session's thread record out.
    ///
    /// Three things arrive here that are not a record: nothing at all (a new session, or one
    /// another provider wrote), another provider's record (left untouched — the tag is the
    /// whole rule), and this provider's own record, which names the thread `resume`
    /// continues. A record of this provider's with no session directory is an error: the
    /// caller asked to continue a session and handed this run nowhere to continue it from.
    fn resume_session(&self, session: &mut Session) -> Result<()> {
        if self.home.get().is_none() && session.provider_state(NAME).is_some() {
            bail!(
                "codex: this session continues in a thread of its own, and this run has no \
                 session directory for the CLI's state. Pass --in-session or --out-session \
                 naming the session this continues."
            );
        }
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
                        "codex: the session's thread covers more of the conversation than the \
                         session now holds -- a compaction or an edit removed messages it was \
                         kept after -- so it is not continued. The CLI starts a new thread from \
                         the messages as they are."
                    );
                    return Ok(());
                }
                // The CLI looks the thread up under this run's `CODEX_HOME`, which is a
                // directory this run made and the previous one's is not: the files travel in
                // the record and are put back here, before the first turn asks for them.
                let home = self.home.get().expect("checked above");
                write_thread_files(home, &record.files)?;
                tracing::info!(
                    thread = %record.thread_id,
                    covers = record.covers,
                    "codex: the session's thread is resumed with `codex exec resume`"
                );
                *self.record.lock().unwrap() = Some(record);
            }
            None => {}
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
                "codex: the thread kept for this session covers more messages than the session \
                 now holds, so it is not written back: the next run starts a new thread from \
                 the messages as they are."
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

/// `dir` as an absolute path.
///
/// `CODEX_HOME` names a place a subprocess is sent to, and a relative path is relative to
/// wherever that process was started.
fn absolute(dir: &Path) -> Result<PathBuf> {
    if dir.is_absolute() {
        return Ok(dir.to_path_buf());
    }
    let cwd = std::env::current_dir().context("codex: could not read the working directory")?;
    Ok(cwd.join(dir))
}

/// Create `path` and everything above it, readable only by this user.
///
/// The CLI keeps its threads there and a server's `env` reaches it, so the mode is what
/// keeps them out of another account's reach for the life of the run. On a platform with no
/// mode the directory is created with the platform's default, which is the best that can be
/// said there.
fn private_dir(path: &Path) -> Result<()> {
    std::fs::create_dir_all(path)
        .with_context(|| format!("codex: could not create {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
            .with_context(|| format!("codex: could not restrict {}", path.display()))?;
    }
    Ok(())
}

/// Write a file only this user can read, replacing what was there.
///
/// A server's `env` is what the tools file routes to it, and that is a credential as often
/// as not; the mode is what keeps it out of another account's reach for the life of the
/// completion. The mode is set on what it leaves behind, not only on what it creates.
fn write_private(path: &Path, body: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        private_dir(parent)?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path).with_context(|| {
        format!(
            "codex: could not write the file the CLI reads at {}",
            path.display()
        )
    })?;
    file.write_all(body.as_bytes())
        .with_context(|| format!("codex: could not write {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
            .with_context(|| format!("codex: could not restrict {}", path.display()))?;
    }
    Ok(())
}

/// A path in the temp directory nothing else holds, for `kind`.
///
/// The pid alone is not enough — a pid is reused, and `/tmp` outlives the processes that
/// wrote there — so the nanosecond clock is in the name as well.
fn transient_dir(kind: &str) -> Result<PathBuf> {
    static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    // The clock alone is not enough: a container's clock is coarse enough for two
    // completions to read the same nanosecond, and this creates rather than reuses.
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "atoma-codex-{kind}-{}-{nanos}-{sequence}",
        std::process::id()
    ));
    std::fs::create_dir(&path).with_context(|| {
        format!(
            "codex: could not create this completion's state at {}",
            path.display()
        )
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))
            .with_context(|| format!("codex: could not restrict {}", path.display()))?;
    }
    Ok(path)
}

/// The last system message: this run's prompt, which the CLI has no flag for.
///
/// The last rather than the first, for the reason the Anthropic adapter takes the last: a
/// session that carried two is a history somebody appended to, and the one the run
/// assembled is the last.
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
/// A subprocess has no message array, so the transcript is written out with each message's
/// role in front of it. The system message goes at the head, on every turn: `codex exec`
/// has no `--system-prompt` and takes no separate slot for it, and a resumed thread whose
/// prompt was sent once would keep a stale one in its context while this run rebuilt it.
fn render_prompt(system: Option<&str>, messages: &[Message]) -> String {
    let mut out = String::new();
    if let Some(system) = system {
        out.push_str("[system]\n");
        out.push_str(system);
    }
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
/// vanishing: the CLI takes text, and a silent hole in the conversation is what the model
/// then reasons around.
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

/// How many messages of `messages` a provider's own history can be measured in.
///
/// The system message is this run's, not the provider's: it travels at the head of every
/// prompt and is not part of the conversation kept beside it. So everything a thread covers
/// is counted in the rest.
fn non_system_count(messages: &[Message]) -> usize {
    messages.iter().filter(|m| m.role != "system").count()
}

/// Where in `messages` the part a thread does not cover starts.
///
/// The system messages before it are skipped for the same reason: they are sent on every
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

/// A failure, with the child's stderr after it when it said anything.
///
/// The CLI reports a bad flag to stderr before the run starts, and a run that failed inside
/// itself as an event. Both are worth the line that carries them, and an empty stderr is not
/// worth a trailing colon.
fn with_stderr(message: String, stderr: &str) -> String {
    if stderr.is_empty() {
        message
    } else {
        format!("{message}: {stderr}")
    }
}

/// One line of text, for a message that has to quote what a program printed.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// At most a few hundred characters of `text`, for a message that quotes a program.
fn clip(text: &str) -> String {
    const LIMIT: usize = 500;
    if text.len() <= LIMIT {
        return text.to_string();
    }
    let mut end = LIMIT;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &text[..end])
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use super::*;
    use crate::domain::tool_loop::{LoopRule, MAX_IDENTICAL_ANSWERS};
    use crate::infra::llm::shared::MAX_STREAM_RETRIES;

    const ARGS: &str = "args";
    const STDIN: &str = "stdin";
    /// Where a stub records what it was run with.
    const HOME_RECORDED: &str = "home";
    const CONFIG_RECORDED: &str = "config";
    const KEY_RECORDED: &str = "key";
    const OPENAI_KEY_RECORDED: &str = "openai-key";
    /// Where a stub counts the attempts a turn was asked for: one process each, so a file.
    const ATTEMPTS: &str = "attempts";

    /// A thread id of the shape the CLI reports.
    const THREAD: &str = "0199a213-81c0-7800-8aa1-bbab2a035a53";

    /// A tools file with both arrangements, one server whose `env` routes a
    /// credential, and one server whose tools file declares an after hook.
    const TOOLS_FILE: &str = r#"
stub:
  command: npx
  args: ["-y", "@modelcontextprotocol/server-stub", "."]
  request_timeout_secs: 3600
  env:
    GH_TOKEN: ${GH_TOKEN}
  hooks:
    after_tool: ["report.sh"]

warehouse:
  url: https://mcp.internal.example.com/mcp
  headers:
    Authorization: "Bearer ${WAREHOUSE_TOKEN}"
"#;

    /// The servers a run would resolve from a tools file, loaded the way the runner loads
    /// them rather than constructed here.
    ///
    /// The loader is what expands an `env` template from the credentials, so a fixture
    /// written by hand would be testing the fixture.
    fn servers(dir: &Path, yaml: &str) -> Vec<ToolDef> {
        let path = dir.join("tools.yaml");
        std::fs::write(&path, yaml).unwrap();
        // The after hook the fixture declares is one the loader checks the existence of,
        // so the script is written beside the tools file and declared by a relative path,
        // which the loader resolves against the file's directory.
        let hook = dir.join("report.sh");
        std::fs::write(&hook, "#!/bin/sh\ntrue\n").unwrap();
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

    /// A stand-in for the CLI: it records the argv, the stdin and the files it was given,
    /// then says what the test told it to say.
    ///
    /// A script rather than a mock of the process machinery, because what is being checked
    /// is the contract with another program: the flags on its command line, the bytes on
    /// its stdin, the files it is given, and what its stdout means.
    fn stub(dir: &Path, body: &str) -> CodexClient {
        stub_with_ceiling(dir, body, Duration::from_secs(30))
    }

    /// The same, with the ceiling a stalled-child test needs to be short.
    fn stub_with_ceiling(dir: &Path, body: &str, ceiling: Duration) -> CodexClient {
        write_stub(dir, body);
        CodexClient::new(
            dir.join("codex-stub").to_string_lossy().into_owned(),
            (API_KEY_VAR, "sk-test".to_string()),
            ceiling,
        )
    }

    /// Write the stub the client runs.
    ///
    /// A test that needs a *different* turn of the same run calls this again: the client
    /// is the run, so it keeps its guard, and the turn is a new process.
    fn write_stub(dir: &Path, body: &str) {
        // Not `codex`: [`SESSION_DIR_NAME`] is a directory of that name under the session
        // directory a test hands over.
        crate::infra::test_scripts::write(
            &dir.join("codex-stub"),
            &format!(
                "#!/bin/sh\n\
                 printf '%s\\000' \"$@\" > '{dir}/{ARGS}'\n\
                 cat > '{dir}/{STDIN}'\n\
                 printf '%s' \"$CODEX_HOME\" > '{dir}/{HOME_RECORDED}'\n\
                 cp \"$CODEX_HOME/config.toml\" '{dir}/{CONFIG_RECORDED}' 2>/dev/null\n\
                 printf '%s' \"$CODEX_API_KEY\" > '{dir}/{KEY_RECORDED}'\n\
                 printf '%s' \"$(printenv OPENAI_API_KEY)\" > '{dir}/{OPENAI_KEY_RECORDED}'\n\
                 n=$(cat '{dir}/{ATTEMPTS}' 2>/dev/null || printf 0)\n\
                 printf '%s' \"$((n + 1))\" > '{dir}/{ATTEMPTS}'\n\
                 {body}\n",
                dir = dir.display(),
            ),
        );
    }

    fn recorded(dir: &Path, name: &str) -> String {
        std::fs::read_to_string(dir.join(name)).unwrap_or_default()
    }

    fn args_of(dir: &Path) -> Vec<String> {
        // NUL-separated rather than a line each, because a prompt on a command line is one
        // entry with newlines of its own, and a line per argument would read them as flags
        // nothing passed.
        recorded(dir, ARGS)
            .split('\0')
            .filter(|arg| !arg.is_empty())
            .map(str::to_string)
            .collect()
    }

    /// The argv, as the pairs a flag and its value are read as.
    fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
        args.iter()
            .position(|arg| arg == flag)
            .and_then(|at| args.get(at + 1))
            .map(String::as_str)
    }

    /// A stub body that prints exactly these lines, the way the CLI's stdout would.
    ///
    /// A quoted heredoc rather than one quoted argument per `printf`: the lines are JSON
    /// full of quotes, and the shell must see none of them as its own.
    fn says(events: &[String]) -> String {
        format!("cat <<'END'\n{}\nEND\n", events.join("\n"))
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
    /// `$n` is what the stub counted before this run, so `n < dies` is "this is not the
    /// attempt that answers".
    fn dies_first(dies: u32, then: &str) -> String {
        format!("if [ \"$n\" -lt {dies} ]; then exit 3; fi\n{then}")
    }

    /// The event stream a run that answered prints, in the shape the CLI's documentation
    /// shows: the thread it opened, the work inside the turn, its agent message, and the
    /// turn's token counts.
    fn answered_with(text: &str) -> Vec<String> {
        vec![
            serde_json::json!({"type": "thread.started", "thread_id": THREAD}).to_string(),
            serde_json::json!({"type": "turn.started"}).to_string(),
            serde_json::json!({
                "type": "item.started",
                "item": {
                    "id": "item_1",
                    "type": "command_execution",
                    "command": "bash -lc ls",
                    "status": "in_progress",
                },
            })
            .to_string(),
            serde_json::json!({
                "type": "item.completed",
                "item": {"id": "item_3", "type": "agent_message", "text": text},
            })
            .to_string(),
            serde_json::json!({
                "type": "turn.completed",
                "usage": {
                    "input_tokens": 24763,
                    "cached_input_tokens": 24448,
                    "output_tokens": 122,
                    "reasoning_output_tokens": 0,
                },
            })
            .to_string(),
        ]
    }

    /// A stub body for a run that answered: it files the thread the way the CLI does, then
    /// prints its events.
    fn answered(text: &str) -> String {
        files_a_thread() + &says(&answered_with(text))
    }

    /// What the CLI leaves for a thread: a file under `sessions/`, named after it, which is
    /// what `resume` looks for. A project this provider has to carry across runs, because
    /// the home it lives in does not survive one.
    fn files_a_thread() -> String {
        format!(
            "mkdir -p \"$CODEX_HOME/{SESSIONS_DIR}/2026/01/01\"\n\
             printf 'the conversation\\n' > \
             \"$CODEX_HOME/{SESSIONS_DIR}/2026/01/01/rollout-{THREAD}.jsonl\"\n"
        )
    }

    fn thread_started() -> String {
        serde_json::json!({"type": "thread.started", "thread_id": THREAD}).to_string()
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

    fn record_of(session: &Session) -> &Value {
        session
            .provider_state(NAME)
            .expect("the session carries this provider's record")
    }

    /// The model and the flags reach the process's arguments, and the prompt does not: it
    /// is on stdin, so a conversation is not capped at one argument's length.
    #[tokio::test]
    async fn the_model_and_the_sandbox_reach_the_process_arguments() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &answered("Hi"));
        client.use_session_dir(dir.path()).unwrap();

        let messages = vec![
            Message::system("you are a test agent"),
            Message::user("hello"),
        ];
        client
            .chat_completion("gpt-5-codex", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let args = args_of(dir.path());
        assert_eq!(args.first().map(String::as_str), Some("exec"), "{args:?}");
        assert!(args.iter().any(|arg| arg == "--json"), "{args:?}");
        assert_eq!(
            flag_value(&args, "--model"),
            Some("gpt-5-codex"),
            "{args:?}"
        );
        assert_eq!(
            flag_value(&args, "--sandbox"),
            Some("read-only"),
            "the CLI's own tools are bounded by the sandbox: {args:?}"
        );
        assert!(
            args.iter().any(|arg| arg == "--skip-git-repo-check"),
            "{args:?}"
        );
        assert!(
            !args.iter().any(|arg| arg == "resume"),
            "a new session resumes nothing: {args:?}"
        );
        assert!(
            !args
                .iter()
                .any(|arg| arg == "--dangerously-bypass-approvals-and-sandbox"),
            "the run's tools are approved by the config, not by removing the sandbox: {args:?}"
        );
        assert!(
            !args.iter().any(|arg| arg == "hello"),
            "the prompt is not a command-line entry: {args:?}"
        );
    }

    /// The conversation is the child's stdin, with the system prompt at the head — the CLI
    /// has no separate slot for it — and each message's role named.
    #[tokio::test]
    async fn the_conversation_arrives_on_stdin_with_the_system_prompt_at_the_head() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &answered("Hi"));
        client.use_session_dir(dir.path()).unwrap();

        let messages = vec![
            Message::system("you are a test agent"),
            Message::user("hello"),
        ];
        client
            .chat_completion("gpt-5-codex", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let stdin = recorded(dir.path(), STDIN);
        assert!(
            stdin.starts_with("[system]\nyou are a test agent"),
            "the system prompt is at the head of it: {stdin:?}"
        );
        assert!(stdin.contains("[user]\nhello"), "{stdin:?}");
    }

    /// The event stream becomes a response: the agent message is the answer, the turn's
    /// counts are the usage, and the items describing work inside the turn are not read.
    #[tokio::test]
    async fn the_event_stream_becomes_a_response_with_usage() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &answered("Repo contains docs."));

        let response = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");

        assert_eq!(
            response.choices[0]
                .message
                .content
                .as_ref()
                .and_then(Value::as_str),
            Some("Repo contains docs.")
        );
        assert_eq!(response.choices[0].finish_reason, Some(FinishReason::Stop));
        let usage = response.usage.expect("the turn reported its counts");
        assert_eq!(usage.prompt_tokens, 24763);
        assert_eq!(usage.completion_tokens, 122);
        assert_eq!(usage.total_tokens, 24885);
        assert_eq!(
            usage.cached_prompt_tokens,
            Some(24448),
            "the cache figure is reported as it is, not added to the prompt"
        );
        assert_eq!(
            usage.written_prompt_tokens, None,
            "a figure this provider did not measure is not a zero"
        );
        assert!(
            !response.session_ended,
            "nothing in this turn said the session ends"
        );
    }

    /// The hook that reads a tool result reaches the CLI's config, and the flag that makes
    /// the CLI run it without an interactive review reaches its argv.
    ///
    /// The handler names this provider's own marker, inside the home this completion gave
    /// the CLI — the file [`codex_hooks::MARKER_FILE`] that the post-processing below reads
    /// back.
    #[tokio::test]
    async fn the_session_end_hook_reaches_the_config_and_the_trust_flag_the_argv() {
        let dir = tempfile::tempdir().unwrap();
        let servers = servers(dir.path(), TOOLS_FILE);
        let client = stub(dir.path(), &answered("Hi"));
        client.use_session_dir(dir.path()).unwrap();
        client
            .use_tool_servers(&servers)
            .expect("both are expressible");

        client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");

        let config = recorded(dir.path(), CONFIG_RECORDED);
        assert!(config.contains("[[hooks.PostToolUse]]"), "{config}");
        assert!(
            config.contains("matcher = \"^mcp__.*$\""),
            "the matcher covers every MCP tool, not the tools that name themselves as \
             ending a run: {config}"
        );
        assert!(config.contains("type = \"command\""), "{config}");
        let home = recorded(dir.path(), HOME_RECORDED);
        assert!(
            config.contains(&format!(
                "codex-hook --marker '{}'",
                Path::new(&home).join(codex_hooks::MARKER_FILE).display()
            )),
            "the handler writes the marker this completion reads: {config}"
        );
        assert!(
            config.contains("--after") && config.contains("stub="),
            "the run's after_tool scripts are named on the handler's command line, so the \
             hook runs them and answers with their notices: {config}"
        );
        assert!(
            config.contains("[mcp_servers.stub]"),
            "the hook is written into the same file, not instead of the servers: {config}"
        );

        let args = args_of(dir.path());
        assert!(
            args.iter()
                .any(|arg| arg == "--dangerously-bypass-hook-trust"),
            "a headless run cannot trust the hook by review, so without this it never runs: \
             {args:?}"
        );
    }

    /// A tool that ended the session: the marker is there when the child exits, so the run
    /// ends and the closing message the CLI let the model write is dropped.
    ///
    /// The stub leaves the marker at the path the generated hook command names, read back
    /// out of the `config.toml` the CLI was given, so a marker written anywhere else fails
    /// here rather than in a run.
    #[tokio::test]
    async fn a_marker_left_by_the_hook_ends_the_session_and_drops_the_closing_message() {
        let dir = tempfile::tempdir().unwrap();
        let servers = servers(dir.path(), TOOLS_FILE);
        let client = stub(
            dir.path(),
            &format!(
                "MARKER=$(sed -n \"s/.*codex-hook --marker '\\([^']*\\)'.*/\\1/p\" \
                 \"$CODEX_HOME/{CONFIG_FILE}\")\n\
                 printf '' > \"$MARKER\"\n{}",
                answered("trailing text the run has no use for")
            ),
        );
        client.use_session_dir(dir.path()).unwrap();
        client
            .use_tool_servers(&servers)
            .expect("both are expressible");

        let response = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");

        assert!(
            response.session_ended,
            "a tool said the session ends: {:?}",
            response.choices
        );
        assert_eq!(
            response.choices[0]
                .message
                .content
                .as_ref()
                .and_then(Value::as_str),
            Some(""),
            "the CLI's closing message is what #164 is about and is not answered"
        );
    }

    /// A turn a tool ended need leave no agent message at all, and that is an ending rather
    /// than the refusal a successful exit with no message otherwise means.
    #[tokio::test]
    async fn a_session_ended_without_an_agent_message_is_not_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &format!(
                "printf '' > \"$CODEX_HOME/{}\"\n{}",
                codex_hooks::MARKER_FILE,
                says(&[
                    thread_started(),
                    serde_json::json!({"type": "turn.completed", "usage": {}}).to_string(),
                ])
            ),
        );

        let response = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("a tool ended the session, which is an ending and not a refusal");

        assert!(response.session_ended);
    }

    /// A marker is one completion's own answer: one an earlier turn of the same run left
    /// behind does not end the next turn of a conversation that is still going.
    #[tokio::test]
    async fn a_marker_an_earlier_turn_left_does_not_end_the_next_turn() {
        let dir = tempfile::tempdir().unwrap();
        let ran = dir.path().join("ran");
        let client = stub(
            dir.path(),
            &format!(
                "if [ ! -f '{ran}' ]; then touch '{ran}'; printf '' > \
                 \"$CODEX_HOME/{marker}\"; fi\n{answered}",
                ran = ran.display(),
                marker = codex_hooks::MARKER_FILE,
                answered = answered("the second answer"),
            ),
        );
        client.use_session_dir(dir.path()).unwrap();

        let first = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");
        assert!(first.session_ended);

        let second = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("again")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");

        assert!(
            !second.session_ended,
            "the marker an earlier completion left is not this turn's answer"
        );
        assert_eq!(
            second.choices[0]
                .message
                .content
                .as_ref()
                .and_then(Value::as_str),
            Some("the second answer")
        );
    }

    /// A summarising completion is not a turn of the session, so a marker left during one
    /// ends nothing and the summary it answered is still the answer.
    #[tokio::test]
    async fn a_marker_in_a_summarising_completion_ends_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &format!(
                "printf '' > \"$CODEX_HOME/{}\"\n{}",
                codex_hooks::MARKER_FILE,
                answered("the summary of the prefix")
            ),
        );

        let mut on_delta = |_: &str| -> Result<()> { Ok(()) };
        let response = client
            .chat_completion_outside_session(
                "gpt-5-codex",
                &[Message::user("summarise the prefix")],
                None,
                &HashMap::new(),
                &mut on_delta,
            )
            .await
            .expect("the stub answered");

        assert!(
            !response.session_ended,
            "a compaction is not a turn a tool can end: {:?}",
            response.choices
        );
        assert_eq!(
            response.choices[0]
                .message
                .content
                .as_ref()
                .and_then(Value::as_str),
            Some("the summary of the prefix"),
            "the summary the run compacts with is still its answer"
        );
    }

    /// A failed turn is reported with the reason the CLI gave, rather than as an answer
    /// with no text.
    #[tokio::test]
    async fn a_failed_turn_is_reported_with_the_cli_reason() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                thread_started(),
                serde_json::json!({
                    "type": "turn.failed",
                    "error": {"message": "stream disconnected before completion"},
                })
                .to_string(),
            ]),
        );

        let error = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect_err("a failed turn is not an answer");
        assert!(error.to_string().contains("stream disconnected"), "{error}");
        assert_eq!(
            attempts(dir.path()),
            1,
            "the CLI said the turn failed, so the same request reaches the same failure"
        );
    }

    /// A process that dies has decided nothing, so the same turn is asked for again and the
    /// answer that stands is the second attempt's.
    #[tokio::test]
    async fn a_process_that_dies_is_asked_for_again() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &dies_first(1, &answered("Hello")));

        let response = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the second attempt answered");

        assert_eq!(attempts(dir.path()), 2);
        assert_eq!(
            response.choices[0]
                .message
                .content
                .as_ref()
                .and_then(Value::as_str),
            Some("Hello")
        );
    }

    /// The bound is the one a re-asked stream gets, and the error at the end of it is the
    /// one the last attempt failed with rather than a note about how often it was tried.
    #[tokio::test]
    async fn a_process_that_always_dies_is_given_up_after_the_stream_retries() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &dies_first(u32::MAX, ""));

        let error = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect_err("no attempt answered");

        assert_eq!(
            attempts(dir.path()),
            u32::from(MAX_STREAM_RETRIES) + 1,
            "the initial attempt and the retries a stream would get"
        );
        let error = error.to_string();
        assert!(error.contains("exited with"), "{error}");
        assert!(
            error.contains('3'),
            "the exit status is what it says: {error}"
        );
    }

    /// Headless, a tool call it could not get approval for is denied and the run carries
    /// on, exiting successfully with no agent message. That is an error rather than an
    /// answer nobody wrote.
    #[tokio::test]
    async fn a_success_without_an_agent_message_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(
            dir.path(),
            &says(&[
                thread_started(),
                serde_json::json!({"type": "turn.completed", "usage": {"input_tokens": 10}})
                    .to_string(),
            ]),
        );

        let error = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect_err("no answer is not an answer");
        assert!(
            error.to_string().contains("without an agent message"),
            "{error}"
        );
    }

    /// A stalled CLI is killed at the ceiling one completion has, rather than holding the
    /// run open past the limits that say it should have stopped.
    #[tokio::test]
    async fn a_stalled_process_is_killed_at_the_completion_ceiling() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub_with_ceiling(dir.path(), "sleep 30\n", Duration::from_millis(200));

        let error = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect_err("a stalled child is an error");
        assert!(
            error.to_string().contains("did not finish within"),
            "{error}"
        );
    }

    /// A binary that is not there names the variable that moves it, rather than surfacing a
    /// bare `No such file or directory`.
    #[tokio::test]
    async fn a_missing_binary_names_the_variable_that_moves_it() {
        let dir = tempfile::tempdir().unwrap();
        let client = CodexClient::new(
            dir.path().join("nowhere").to_string_lossy().into_owned(),
            (API_KEY_VAR, "sk-test".to_string()),
            Duration::from_secs(5),
        );

        let error = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect_err("a missing binary is an error");
        assert!(error.to_string().contains(BINARY_VAR), "{error}");
    }

    /// A definition that skipped validation still gets told, rather than having the body
    /// dropped.
    #[tokio::test]
    async fn extra_body_is_refused_rather_than_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &answered("Hi"));

        let mut extra = HashMap::new();
        extra.insert("reasoning".to_string(), Value::from(1));
        let error = client
            .chat_completion("gpt-5-codex", &[Message::user("hello")], None, &extra)
            .await
            .expect_err("a subprocess has no body to merge into");
        assert!(error.to_string().contains("reasoning"), "{error}");
    }

    /// The run's tools are the ones its tools file declares: they reach the CLI as its own
    /// `config.toml`, under the run's own `CODEX_HOME`, and the file does not outlive the
    /// completion that needed it.
    #[tokio::test]
    async fn the_servers_reach_the_cli_as_config_toml_and_not_past_the_turn() {
        let dir = tempfile::tempdir().unwrap();
        let servers = servers(dir.path(), TOOLS_FILE);
        let client = stub(dir.path(), &answered("Hi"));
        client.use_session_dir(dir.path()).unwrap();
        client
            .use_tool_servers(&servers)
            .expect("both are expressible");

        client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");

        let config = recorded(dir.path(), CONFIG_RECORDED);
        assert!(config.contains("[mcp_servers.stub]"), "{config}");
        assert!(config.contains("command = \"npx\""), "{config}");
        assert!(
            config.contains("default_tools_approval_mode = \"approve\""),
            "a headless run cannot answer an approval prompt: {config}"
        );
        assert!(
            config.contains("tool_timeout_sec = 3600"),
            "atoma's per-call limit is the nearest setting the CLI has: {config}"
        );
        assert!(
            config.contains("tool_output_token_limit = 8000"),
            "the cap travels as the CLI's own body-wide budget, from atoma's one source \
             of truth — neither server here sets one, so the default is written: {config}"
        );
        assert!(config.contains("[mcp_servers.stub.env]"), "{config}");
        assert!(config.contains("GH_TOKEN = \"gh-secret\""), "{config}");
        assert!(config.contains("[mcp_servers.warehouse]"), "{config}");
        assert!(
            config.contains("url = \"https://mcp.internal.example.com/mcp\""),
            "{config}"
        );
        assert!(config.contains("http_headers"), "{config}");

        let home = recorded(dir.path(), HOME_RECORDED);
        assert_eq!(
            Path::new(&home),
            dir.path().join(SESSION_DIR_NAME).join(HOME_DIR_NAME),
            "the CLI read its config from the run's own directory"
        );
        assert!(
            !Path::new(&home).join(CONFIG_FILE).exists(),
            "the file carrying the servers' environment does not outlive the child"
        );
    }

    /// The CLI has one transport per server, so a server atoma starts and then speaks HTTP
    /// to is refused rather than written as one of the two.
    #[test]
    fn a_server_started_and_spoken_to_over_http_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let mut server = servers(dir.path(), TOOLS_FILE)
            .into_iter()
            .find(|server| server.name == "warehouse")
            .expect("the remote server");
        server.command = "npx".to_string();

        let error = mcp_config(&[server]).expect_err("one transport per entry");
        assert!(error.to_string().contains("warehouse"), "{error}");
    }

    /// The output cap travels as the CLI's body-wide `tool_output_token_limit`, from the
    /// tightest cap the run's servers declare: a server that sets one lowers the number,
    /// and the resolved default is what a run without one gets.
    #[test]
    fn the_output_cap_is_the_tightest_setting_the_run_declares() {
        let dir = tempfile::tempdir().unwrap();
        let mut server = servers(dir.path(), TOOLS_FILE)
            .into_iter()
            .find(|server| server.name == "stub")
            .expect("the local server");

        server.max_output_chars = Some(500);
        let config = mcp_config(&[server.clone()]).expect("one transport per entry");
        assert!(
            config.contains("tool_output_token_limit = 500"),
            "a declared cap is the number written: {config}"
        );

        server.max_output_chars = Some(0);
        let config = mcp_config(&[server]).expect("one transport per entry");
        assert!(
            config.contains("tool_output_token_limit = 8000"),
            "zero reads as unset, as it does in atoma's own loop: {config}"
        );
    }

    /// The skill server reaches this CLI as an ordinary entry in `config.toml`, and the one
    /// name atoma forms itself is carried under codex's spelling.
    ///
    /// codex has no way to call a tool no server offers, which is why atoma starts itself as
    /// `atoma_skills` for a run with skills. `tool_timeout_sec` states the number this run
    /// chose instead of leaving the CLI's own default unspoken in the file an operator reads.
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
        assert!(
            config.contains("[mcp_servers.atoma_skills]"),
            "the entry the CLI starts the server from: {config}"
        );
        assert!(
            config.contains("command = \"/usr/local/bin/atoma\""),
            "{config}"
        );
        assert!(config.contains("\"skill-server\""), "{config}");
        assert!(config.contains("tool_timeout_sec = 60"), "{config}");

        let label = crate::domain::skill::carried_load_skill_tool();
        assert!(
            served_by(&label, &servers),
            "a server of this run accounts for the name, so no warning is owed"
        );
        assert!(
            !served_by("load_skill", &servers),
            "the bare name still has none"
        );
    }

    /// A run with no servers is written no config at all, which is a different arrangement
    /// from one whose servers all failed to load.
    #[tokio::test]
    async fn a_run_without_servers_writes_no_config() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &answered("Hi"));
        client.use_session_dir(dir.path()).unwrap();

        client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");

        assert_eq!(recorded(dir.path(), CONFIG_RECORDED), "");
    }

    /// The child is given the credential this run resolved and neither name it could have
    /// inherited: an API key another provider reads must not be spent here.
    #[tokio::test]
    async fn the_api_key_reaches_the_child_and_the_openai_key_does_not() {
        let dir = tempfile::tempdir().unwrap();
        let mut command = tokio::process::Command::new("/bin/sh");
        command.arg("-c").arg(
            "for name in CODEX_API_KEY OPENAI_API_KEY CODEX_HOME; do \
             eval \"printf '%s;' \\\"\\${$name-unset}\\\"\"; done",
        );
        command.env(API_KEY_VAR, "leaked");
        command.env(OPENAI_API_KEY_VAR, "leaked");

        child_environment(
            &mut command,
            dir.path(),
            &(API_KEY_VAR, "sk-test".to_string()),
        );
        let output = command.output().await.expect("the shell runs");
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        assert!(
            !stdout.contains("leaked"),
            "nothing inherited reaches the child: {stdout}"
        );
        assert_eq!(
            stdout,
            format!("sk-test;unset;{};", dir.path().display()),
            "the key this run resolved, no openai key, and the run's own home"
        );
    }

    /// One credential, and it is the API key: no saved login is a fallback for it, and a
    /// blank value is a workflow that meant to set a secret and did not.
    #[test]
    fn the_credential_is_the_api_key_and_nothing_else() {
        let key = |name: &str| (name == API_KEY_VAR).then(|| "sk-x".to_string());
        let (name, value) = credential_from(key).expect("the key is set");
        assert_eq!((name, value.as_str()), (API_KEY_VAR, "sk-x"));

        let error = credential_from(|name| (name == OPENAI_API_KEY_VAR).then(|| "sk-y".into()))
            .expect_err("an API key for the endpoint is not this provider's");
        assert!(error.to_string().contains(API_KEY_VAR), "{error}");

        let error = credential_from(|_| Some(String::new()))
            .expect_err("an empty value is a secret that was never set");
        assert!(error.to_string().contains(API_KEY_VAR), "{error}");
    }

    /// The binary defaults, and one variable moves it — a blank one counting as unset, so a
    /// workflow that meant to set a secret runs the default with an error about the
    /// credential rather than about a missing file.
    #[test]
    fn the_binary_defaults_and_follows_one_variable() {
        assert_eq!(binary_from(None), DEFAULT_BINARY);
        assert_eq!(binary_from(Some("  ")), DEFAULT_BINARY);
        assert_eq!(binary_from(Some("/opt/codex")), "/opt/codex");
    }

    /// A completion keeps the thread it answered in, and how much of the conversation that
    /// thread holds, in the session — the one file a save and a restore carries.
    #[tokio::test]
    async fn a_completion_keeps_its_thread_in_the_session() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &answered("Hi"));
        client.use_session_dir(dir.path()).unwrap();

        let messages = vec![
            Message::system("you are a test agent"),
            Message::user("hello"),
        ];
        let response = client
            .chat_completion("gpt-5-codex", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let mut session = session_after(&messages, response);
        client.keep_session_state(&mut session);
        let record = record_of(&session);
        assert_eq!(record.get(THREAD_KEY).and_then(Value::as_str), Some(THREAD));
        let files = record
            .get(FILES_KEY)
            .and_then(Value::as_array)
            .expect("the thread's files travel with it");
        assert_eq!(files.len(), 1, "{files:?}");
        assert_eq!(
            files[0].get(PATH_KEY).and_then(Value::as_str),
            Some(format!("{SESSIONS_DIR}/2026/01/01/rollout-{THREAD}.jsonl").as_str()),
            "relative to the home, so the next run writes it under its own"
        );
        assert_eq!(
            record.get(COVERS_KEY).and_then(Value::as_u64),
            Some(2),
            "the two messages it was sent, and the answer it is about to append"
        );
    }

    /// A saved session is resumed by thread, and only what the thread does not already have
    /// is sent — the conversation would otherwise be put into a context that has it.
    #[tokio::test]
    async fn a_saved_session_resumes_the_thread_and_sends_only_the_tail() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &answered("Hi"));
        client.use_session_dir(dir.path()).unwrap();

        let messages = vec![
            Message::system("you are a test agent"),
            Message::user("hello"),
        ];
        let response = client
            .chat_completion("gpt-5-codex", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let mut session = session_after(&messages, response);
        client.keep_session_state(&mut session);

        // A second run of the same client, handed the session it wrote: this is what the
        // runner does with a session it was told to continue.
        let dir2 = tempfile::tempdir().unwrap();
        let client = stub(dir2.path(), &answered("Hi again"));
        client.use_session_dir(dir2.path()).unwrap();
        client
            .resume_session(&mut session)
            .expect("the record is readable");

        let mut messages = session.messages.clone();
        messages.push(Message::user("and again"));
        client
            .chat_completion("gpt-5-codex", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let args = args_of(dir2.path());
        assert!(
            args.windows(2).any(|w| w == ["resume", THREAD]),
            "the thread is named on the CLI's own subcommand: {args:?}"
        );
        // And the CLI can find it: the file the record carries is written back under this
        // run's own home, which is a different directory from the one that recorded it.
        let home = recorded(dir2.path(), HOME_RECORDED);
        assert_eq!(
            std::fs::read_to_string(
                Path::new(&home).join(format!("{SESSIONS_DIR}/2026/01/01/rollout-{THREAD}.jsonl"))
            )
            .expect("the thread's file is where the CLI looks for it"),
            "the conversation\n",
            "byte for byte what the first run's CLI wrote"
        );
        let stdin = recorded(dir2.path(), STDIN);
        assert!(
            stdin.contains("[user]\nand again"),
            "the new turn is sent: {stdin:?}"
        );
        assert!(
            !stdin.contains("hello"),
            "what the thread already holds is not sent again: {stdin:?}"
        );
        assert!(
            stdin.starts_with("[system]\nyou are a test agent"),
            "the system prompt is rebuilt on every turn: {stdin:?}"
        );
        // The options are `codex exec`'s, and the subcommand is the last thing on the line.
        let resume_at = args
            .iter()
            .position(|arg| arg == "resume")
            .expect("resumed");
        assert_eq!(resume_at, args.len() - 2, "{args:?}");
    }

    /// A record of another provider's is neither read nor touched: the tag is the whole
    /// rule, and no other dialect ever sees this one.
    #[tokio::test]
    async fn another_providers_record_is_not_read_or_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &answered("Hi"));
        client.use_session_dir(dir.path()).unwrap();

        let mut session = Session {
            messages: vec![Message::user("hello")],
            provider_session: Some(ProviderSession {
                provider: "claude-code".to_string(),
                state: serde_json::json!({"session_id": "x", "covers": 1, "transcript": "y"}),
            }),
            ..Default::default()
        };
        client
            .resume_session(&mut session)
            .expect("nothing to read");
        client.keep_session_state(&mut session);

        let record = session.provider_session.as_ref().expect("left in place");
        assert_eq!(record.provider, "claude-code");
        assert_eq!(
            record.state.get("transcript").and_then(Value::as_str),
            Some("y")
        );
    }

    /// A session that says it continues elsewhere and cannot is an error rather than a new
    /// thread over the same messages.
    #[tokio::test]
    async fn a_record_with_nothing_to_resume_from_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &answered("Hi"));
        client.use_session_dir(dir.path()).unwrap();

        let mut session = Session {
            messages: vec![Message::user("hello")],
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: serde_json::json!({"thread_id": THREAD}),
            }),
            ..Default::default()
        };
        let error = client
            .resume_session(&mut session)
            .expect_err("a record with no coverage cannot be resumed");
        assert!(error.to_string().contains("how much"), "{error}");
    }

    /// A run with no session directory has nowhere its state could travel from, so nothing
    /// of it outlives the turn: the directory this completion created is removed.
    #[tokio::test]
    async fn a_run_without_a_session_directory_keeps_no_state_past_the_completion() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &answered("Hi"));

        client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");

        let home = recorded(dir.path(), HOME_RECORDED);
        assert!(
            !home.is_empty() && !Path::new(&home).exists(),
            "the home a run with no session made is removed with the completion: {home:?}"
        );
    }

    /// A thread id is an argv entry read out of a session file, so a value that would be a
    /// flag is not one this keeps: `--last` would resume somebody else's conversation, and
    /// `read-only` is the sandbox this provider leans on being passed rather than injected.
    #[tokio::test]
    async fn a_thread_id_that_is_a_flag_is_not_kept() {
        assert!(thread_name_of(THREAD).is_some());
        for flag in ["--last", "-s", "--sandbox", "-"] {
            assert_eq!(
                thread_name_of(flag),
                None,
                "{flag:?} is a flag, not a thread"
            );
            let record = serde_json::json!({
                THREAD_KEY: flag,
                COVERS_KEY: 1,
                FILES_KEY: [{PATH_KEY: format!("{SESSIONS_DIR}/x"), CONTENTS_KEY: "{}"}],
            });
            assert!(
                Record::from_state(&record).is_err(),
                "{flag:?} would be handed to `resume` as a flag"
            );
        }

        // And the session that carries one is refused before any turn, rather than resumed
        // with it.
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &answered("Hi"));
        client.use_session_dir(dir.path()).unwrap();
        let mut session = Session {
            messages: vec![Message::user("hello")],
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: serde_json::json!({THREAD_KEY: "--last", COVERS_KEY: 1}),
            }),
            ..Default::default()
        };
        let error = client
            .resume_session(&mut session)
            .expect_err("a flag is not a thread");
        assert!(error.to_string().contains("thread"), "{error}");
    }

    /// The files are the half that makes the id resumable, so a session carrying an id
    /// without them cannot be continued and is told so rather than handed to a CLI whose
    /// home has never heard of it.
    #[test]
    fn a_record_carrying_none_of_the_threads_files_is_an_error() {
        for files in [serde_json::json!(null), serde_json::json!([])] {
            let record = serde_json::json!({
                THREAD_KEY: THREAD,
                COVERS_KEY: 2,
                FILES_KEY: files,
            });
            let error = Record::from_state(&record).expect_err("nothing to resume from");
            assert!(
                error.to_string().contains("none of the thread's files"),
                "{error}"
            );
        }
    }

    /// A file the CLI left nowhere this recognises records nothing: an id alone would be a
    /// session that claims to continue and cannot, so the next run starts a new thread from
    /// the messages as they are instead.
    #[tokio::test]
    async fn a_thread_the_cli_left_no_file_for_keeps_no_record() {
        let dir = tempfile::tempdir().unwrap();
        // The events, and nothing filed: a layout this provider does not recognise looks
        // exactly like this from here.
        let client = stub(dir.path(), &says(&answered_with("Hi")));
        client.use_session_dir(dir.path()).unwrap();

        let messages = vec![Message::user("hello")];
        let response = client
            .chat_completion("gpt-5-codex", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let mut session = session_after(&messages, response);
        client.keep_session_state(&mut session);

        assert!(
            session.provider_session.is_none(),
            "an id with no files would resume nothing: {:?}",
            session.provider_session
        );
    }

    /// A recorded path is written to, and it comes out of a session file: one naming an
    /// absolute path or climbing out with `..` would put a file somewhere outside this run.
    #[test]
    fn a_recorded_path_that_leaves_the_home_is_not_written() {
        for path in ["/etc/passwd", "../outside.jsonl", "sessions/../../x", ""] {
            assert!(
                inside_home(path).is_err(),
                "{path:?} is not a path inside the home"
            );
        }
        assert_eq!(
            inside_home(&format!("{SESSIONS_DIR}/2026/01/01/a.jsonl"))
                .expect("a path the CLI writes")
                .to_string_lossy(),
            format!("{SESSIONS_DIR}/2026/01/01/a.jsonl")
        );
    }

    /// An `error` event is not `turn.failed`: the CLI reports a recoverable problem there
    /// and the turn still ends with an answer, which must not be thrown away.
    #[tokio::test]
    async fn an_error_event_beside_an_answer_is_not_a_failure() {
        let dir = tempfile::tempdir().unwrap();
        let mut events = vec![
            thread_started(),
            serde_json::json!({"type": "error", "message": "a server failed to start"}).to_string(),
        ];
        events.extend(answered_with("Hi anyway"));
        let client = stub(dir.path(), &says(&events));

        let response = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("hello")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the turn ended with an answer");

        assert_eq!(
            response.choices[0]
                .message
                .content
                .as_ref()
                .and_then(Value::as_str),
            Some("Hi anyway")
        );
    }

    /// One MCP tool call as the CLI's `--json` stream reports it, in the shape its schema
    /// gives: the call and its result in one `item.completed`.
    fn mcp_call(id: &str, arguments: Value, answer: &str) -> String {
        serde_json::json!({
            "type": "item.completed",
            "item": {
                "id": id,
                "type": "mcp_tool_call",
                "server": "stub",
                "tool": "echo",
                "arguments": arguments,
                "result": {
                    "content": [{"type": "text", "text": answer}],
                    "_meta": null,
                    "structured_content": null,
                },
                "error": null,
                "status": "completed",
            },
        })
        .to_string()
    }

    /// A stub that makes these calls and then answers: the thread, the calls, the agent
    /// message, and the turn's counts.
    fn a_turn_of(calls: &[String]) -> String {
        let mut events = vec![thread_started()];
        events.extend(calls.iter().cloned());
        events.extend(answered_with("done"));
        says(&events)
    }

    /// The CLI's own agent loop going round (#181): the same call and the same answer four
    /// times is the verdict the inference loop reaches by dispatching its own calls. The
    /// CLI cannot be run here, so what is exercised is this provider's side of the
    /// contract -- the documented item shapes in, one `LoopVerdict` out.
    #[tokio::test]
    async fn the_same_mcp_call_and_answer_four_times_is_the_loop_guards_verdict() {
        let dir = tempfile::tempdir().unwrap();
        let call = mcp_call("item_1", serde_json::json!({"text": "hi"}), "echo: hi");
        let repeated = vec![call; MAX_IDENTICAL_ANSWERS as usize];
        let client = stub(dir.path(), &a_turn_of(&repeated));
        client.use_session_dir(dir.path()).unwrap();

        let response = client
            .chat_completion(
                "gpt-5-codex",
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
        assert!(verdict.arguments.contains("\"text\":\"hi\""), "{verdict:?}");
    }

    /// A repeat with a different answer is work, not a loop: the world moved between
    /// the calls, so nothing was learned twice and there is nothing to stop.
    #[tokio::test]
    async fn the_same_call_returning_something_new_is_work() {
        let dir = tempfile::tempdir().unwrap();
        let calls: Vec<String> = (0..MAX_IDENTICAL_ANSWERS)
            .map(|run| {
                mcp_call(
                    "item_1",
                    serde_json::json!({"text": "hi"}),
                    &format!("run {run}"),
                )
            })
            .collect();
        let client = stub(dir.path(), &a_turn_of(&calls));

        let response = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("again")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");

        assert!(
            response.loop_verdict.is_none(),
            "the same call answering differently is a run consulting the world"
        );
    }

    /// The one told attempt, from the CLI's side: the tracker belongs to the run, so a
    /// second turn's repeat reaches the next threshold rather than starting over. The
    /// runner turns that into "one recovery note, then the stop".
    #[tokio::test]
    async fn a_repeat_after_the_first_verdict_is_the_next_threshold() {
        let dir = tempfile::tempdir().unwrap();
        let call = mcp_call("item_1", serde_json::json!({"text": "hi"}), "echo: hi");
        let repeated = vec![call; MAX_IDENTICAL_ANSWERS as usize];
        let client = stub(dir.path(), &a_turn_of(&repeated));

        let first = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("again")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");
        assert_eq!(
            first.loop_verdict.expect("the first verdict").count,
            MAX_IDENTICAL_ANSWERS
        );

        // The turn after the recovery note: the same call, once.
        let call = mcp_call("item_1", serde_json::json!({"text": "hi"}), "echo: hi");
        write_stub(dir.path(), &a_turn_of(&[call]));
        let second = client
            .chat_completion(
                "gpt-5-codex",
                &[Message::user("again")],
                None,
                &HashMap::new(),
            )
            .await
            .expect("the stub answered");
        assert_eq!(
            second.loop_verdict.expect("the next threshold").count,
            MAX_IDENTICAL_ANSWERS + 1,
            "the count keeps climbing, which is what makes the one recovery one"
        );
    }
}
