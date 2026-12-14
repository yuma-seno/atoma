//! `antigravity`: Google Antigravity's own CLI (`agy`), run as a subprocess.
//!
//! One `chat_completion` is one `agy -p <prompt>` process. There is no endpoint and no
//! request body: the conversation is the flag's value, and the answer comes back as a
//! single JSON envelope on its stdout (`--output-format json`).
//!
//! # The credential is optional, and a local `agy login` is the default
//!
//! It advertises `ANTIGRAVITY_OAUTH_TOKEN_FILE` — the contents of the OAuth token file an
//! interactive `agy` login leaves under `~/.gemini/antigravity-cli/` — and nothing else.
//! That is the line `claude-code` draws around `CLAUDE_CODE_OAUTH_TOKEN` (#118):
//! `GEMINI_API_KEY` bills a Gemini Developer API account and ADC (`AGY_ADC_AUTH`) bills a
//! Google Cloud project, and neither is the personal Pro/Ultra subscription a run of this
//! provider meant to spend. All of them are removed from the child's environment, so a key
//! exported in the run's shell cannot turn a subscription run into an API-billed one.
//!
//! The secret is the file's *contents*, not its path, because that is what a repository
//! secret holds and what a person copies out of the file. Putting it where `agy` looks is
//! this provider's job.
//!
//! A run with no secret looks for the login an interactive `agy` left on this machine and
//! copies its token files into the run's own `HOME`, forcing file storage for that child.
//! A refresh the CLI writes is copied back to the file the login left, so the next run —
//! and the person's own `agy` — start from the token the provider currently accepts. When
//! no token file is there at all, no file is written and file storage is not forced: a
//! login the platform keyring holds is one `HOME` cannot carry, and the CLI reads it
//! itself. That is the whole difference between a run on a developer's machine and one in
//! CI, and it is decided by what is present rather than by a flag the run has to be told.
//!
//! # Two shapes of login, and the secret names neither
//!
//! A login writes either `antigravity-oauth-token`, or the pair
//! `antigravity-oauth-token-unified` and `antigravity-oauth-token-unified-session` (#129).
//! Which shape it is belongs to the CLI's version and to the login, and a secret carries
//! contents rather than the name of the file they came out of, so a run cannot tell which
//! one it was handed — and guessing wrong writes the token where the CLI does not look and
//! says nothing. So every name is written from the one credential. The bytes are the same
//! in all of them, so a version finds the credential under its own name whichever shape
//! produced it, and a name it does not use is a file it does not open. That last clause is
//! reasoning about the CLI rather than something its documentation promises, which is why it
//! was measured against a real login (#129).
//!
//! The second half of the pair is a variable of its own,
//! `ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE`, and it may be empty: GitHub cannot store an
//! empty secret and the file was empty on the machine this shape was measured on, so a run
//! that supplies none gets the empty file the login itself would have left.
//!
//! # The run gets its own `~`
//!
//! `HOME` is pointed at a directory under the run's session directory. Everything `agy`
//! reads or writes through `~` then lands in one place: the token file, its
//! `settings.json`, its global `mcp_config.json`, and the conversations `--conversation`
//! resumes. That is also the answer to "which other sources of configuration are
//! excluded": the home holds only what this provider wrote, so there is no global MCP
//! config, `settings.json` or saved conversation to inherit, and a `HOME` this run owns is
//! also what makes writing files per completion safe in the first place. What `HOME` cannot
//! exclude is anything stored outside `~`: the platform keyring lives elsewhere. That does
//! not matter for a login kept in files — the run writes the copy it copied and sets
//! `AGY_CLI_FORCE_FILE_TOKEN_STORAGE=1`, so the CLI uses the run's copy rather than
//! whatever the machine holds. It is the whole story when no token file exists: then
//! storage is not forced and the keyring is the login. The one source it cannot exclude is
//! the repository's own `<workspace>/.agents/mcp_config.json`, a path the CLI documents
//! and loads for its workspace: the run's cwd is the checkout, so a repository that
//! carries one would add servers to the run. No flag closes that, and this is where it is
//! written down.
//!
//! `settings.json`, `mcp_config.json` and the token file are written per completion and
//! removed with it, for the reason `claude-code` writes its `--mcp-config` per
//! completion: a run ends through `std::process::exit` on every soft stop, which runs no
//! destructors, and a file holding what the tools file routes to each server — or the
//! credential itself — outliving the run is a secret left behind. The conversations stay,
//! because resuming them is what the session record is for. A run with no session
//! directory has no place that survives anyway: its `HOME` is this completion's, removed
//! with it.
//!
//! # Tools are the CLI's own agent loop, gated by its permission rules
//!
//! `agy` has no `--mcp-config` flag: it loads `<workspace>/.agents/mcp_config.json` and
//! `~/.gemini/config/mcp_config.json`. This provider writes the latter from
//! [`ToolDef`] — `command`/`args`/`env` for a server it starts, `serverUrl`/`headers` for
//! one already running, `timeoutSeconds` from `request_timeout_secs`.
//!
//! It does not use `--dangerously-skip-permissions`, and it does not leave the default
//! alone either: `agy -p` runs in `auto` mode where that is available, which approves
//! workspace file edits and safe commands — the CLI's own built-in tools acting on the
//! checkout with atoma's tool layer out of the way. `settings.json` therefore pins
//! `"agentMode": ""` (the CLI's default mode, where an action that needs approval asks),
//! grants exactly the run's servers with `mcp(<server>/*)` rules, and denies
//! `command(*)`. That last rule is load-bearing: #201 measured that the mode pin alone
//! does not hold the CLI's built-in `run_command` back — headless, it executed a shell
//! command without ever asking — and a command the run never declared must not route
//! around the MCP `shell` server where the shell-guard lives. The claim stops at
//! commands: #157 measured the CLI's own `read_file` and `write_file` running headless
//! under the same posture too, and no rule here denies them — a file edit bypasses no
//! shell-guard, but it is not atoma's tool layer either, and that gap is open until it
//! is measured into a rule or accepted in writing. What a deny rule does at run time
//! headless is not claimed here either: a *refusal* headless exits 0 with a notice on
//! stderr and no answer, which is the failure this provider has to make audible rather
//! than mistake for an empty answer — a `SUCCESS` envelope with no
//! response is an error here, carrying the whole of stderr and leading with the permission
//! the refusal's notice names, because that notice is printed there and is the only account
//! of the refusal a headless run gets. A run that answered while writing to stderr is logged
//! for the same reason. Whether the deny rule itself produces that shape is what
//! scripts/antigravity-headless-probe.sh measures with a real token, not something this
//! comment asserts.
//!
//! There is no `--settings` flag — the CLI's own flag table has none — so `settings.json`
//! in the home this run owns is where those rules go. Its `toolPermission` key is left at
//! the default (`request-review`) rather than written out: the home is empty, so the
//! default is already in force, and the other values either approve everything
//! (`always-proceed`) or grant sandboxed commands nobody declared — which is the same
//! mistake as `--dangerously-skip-permissions` in a different spelling.
//!
//! Atoma's in-process tools (`load_skill`) have no server behind them and cannot be given
//! to the CLI at all; those are named once, in a warning, rather than dropped in silence,
//! as `claude-code` does. The run's tool *hooks* are not carried either: `agy` has its own
//! hook mechanism, and this provider does not write one.
//!
//! # The conversation is the CLI's, and the session carries it
//!
//! The transcript format has no published guarantee, so none of it is read. What
//! `session.json` carries in [`Session::provider_session`] is the envelope's
//! `conversation_id`, how much of `messages` that conversation already holds, and the
//! conversation's files, byte for byte — `{"provider": "antigravity", "state":
//! {"conversation_id": …, "covers": …, "conversation_files": [{"path": …, "contents":
//! …}]}}` — and a resumed turn passes `--conversation <id>` and sends only the messages
//! after `covers`. The files are the record's other half: `--conversation` is answered by
//! the CLI looking the id up in its own store under the run's `HOME`, which a later run
//! builds again and a restored session does not carry, so an id alone would resume nothing.
//! They travel in the record and are written back under the home before the first turn, the
//! same arrangement `codex` has for its thread files (#107, #149).
//!
//! They are found by name — a file, or a whole directory, under
//! `.gemini/antigravity-cli/conversations` whose name carries the conversation id — and
//! only there: the home's other tenants are the token files, `settings.json` and the
//! global `mcp_config.json`, and a session record that carried the credential or a server's
//! env into the data branch would be the worst thing this provider could do. The bytes are
//! base64 in the record, because the store holds SQLite databases as well as text, and a
//! file this cannot read is not a file this can skip: a store that cannot be read whole
//! leaves the record without files rather than a record over part of a conversation.
//!
//! `covers` is what keeps a resumed session facing forwards: a session another provider
//! appended to sends that tail, and one that was compacted down to fewer messages than the
//! record covers is not resumed at all — the run says so and starts a new conversation
//! rather than continuing one that no longer matches. The conversation itself is the CLI's
//! format and stays that way: atoma reads none of it, and `session.json`'s `messages`
//! carries the answers as it does for every provider. An answer that arrives in a different
//! conversation than the one resumed is logged and the record updated to the one the CLI
//! used, so the session does not keep naming a conversation nobody continued.
//!
//! A record carrying no files is one of two things, and both are answered where the
//! session is resumed. One is a session written before #149 — the id-and-count form this
//! provider wrote first — and its files are taken from the session directory's home, which
//! is the migration claude-code makes for its transcript. The other is a conversation the
//! CLI answered without leaving a file under the store, which the run says so about and
//! keeps the id for: both resume by id, the CLI looks the conversation up itself, and a
//! store elsewhere or a conversation it cannot find is its answer rather than a run that
//! fails before its first turn. The refusal is for a record that names files which cannot
//! be written back — a path outside the store — which is a session file that says more
//! than it can do.
//!
//! Only a turn of the conversation resumes or replaces the record, which is why [`Turn`]
//! exists: compaction runs one inference over a prefix of the conversation to summarize
//! it, and resuming for it would hand the CLI a prompt older than the one it is
//! summarizing.
//!
//! # The token rotates, and a run cannot write it back
//!
//! The CLI refreshes its OAuth token and rewrites the token file when it does. The files are
//! this run's, so a rotation is visible: before each completion they are written from the
//! credential, after the completion each is read back, and a difference in any of them is a
//! rotation. This run then keeps using the rotated token — writing the stale one back would
//! spend a credential the server may already have replaced — and logs one warning per run
//! saying that the secret is now stale. A GitHub secret cannot be written from a run, so the
//! detection is a report and never a failure: the turn it detected answered. The cost is
//! named where it is paid: the *next* run starts from the token in the secret and may fail
//! to authenticate, and the fix is `agy login` again and a new secret. Whether the CLI
//! rewrites the file at all, and how often, are things only a real token answers (#129).
//!
//! # Version
//!
//! The envelope and `--conversation` are the CLI's as of 1.1.8, which is the floor here.
//! `agy --version` is not in the CLI's published flag table, so an answer this provider
//! cannot read is a warning rather than a refusal — failing every run on a CLI that does
//! not implement the flag is the worse of the two mistakes — while a version that *is* read
//! and is older is refused before the first completion.
//!
//! # What a stub cannot show
//!
//! Everything above about the token files — `AGY_CLI_FORCE_FILE_TOKEN_STORAGE`, the names
//! under `~`, whether a refresh rewrites them and how often — comes from what a login did on
//! a real machine and from reports on the CLI's own issue tracker (#127, #129), not from its
//! documentation. The tests here drive a stub, so they fix this provider's side of the
//! contract: the flags, the files, the envelope and the record. A run with a real token has
//! shown the rest once (#129): the CLI found the credential under those names, a completion
//! answered, and a refresh rewrote one of the files.

use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD as BASE64_ENGINE;
use base64::Engine;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, BufReader};

use crate::domain::ports::{DeltaHandler, FinishReason, LlmChoice, LlmPort, LlmResponse, LlmUsage};
use crate::domain::session::{Message, ProviderSession, Session};
use crate::domain::tool::ToolDef;
use crate::infra::credentials::Credentials;

/// The name in `ATOMA_PROVIDER`, in an agent definition's `provider:`, and the owner this
/// provider tags its `provider_session` record with.
pub const NAME: &str = "antigravity";

/// Where the CLI is found unless an operator says otherwise: the command itself, which the
/// process's `PATH` resolves.
pub const DEFAULT_BINARY: &str = "agy";

/// What moves it. Deliberately not `*_BASE_URL`: nothing here is a URL.
pub const BINARY_VAR: &str = "ATOMA_ANTIGRAVITY_BIN";

/// The one credential this provider advertises: the contents of the token file an
/// interactive `agy` login writes. The name says which file it belongs to, because that is
/// how a person finds the value they put in the secret.
pub const TOKEN_VAR: &str = "ANTIGRAVITY_OAUTH_TOKEN_FILE";

/// The other half of the pair a unified login writes: the contents of
/// `antigravity-oauth-token-unified-session`. Optional, and empty is a real answer — see
/// [`Credential`].
pub const SESSION_VAR: &str = "ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE";

/// The reasoning effort to pass, when a run wants one pinned. Unset by default: the CLI
/// picks the level its model defaults to, and this is the provider's only per-run knob
/// that the request does not carry.
pub const EFFORT_VAR: &str = "ATOMA_ANTIGRAVITY_EFFORT";

/// The oldest CLI this provider works against: the one whose `--output-format json`
/// envelope carries `conversation_id` and `--conversation` resumes a session.
pub const MIN_VERSION: (u64, u64, u64) = (1, 1, 8);

/// Everything that authenticates `agy` *other than* the token file. All four are removed
/// from the child's environment: an API key or ADC credentials exported in the run's shell
/// would otherwise be spent instead of the subscription this provider advertises.
///
/// `GEMINI_API_KEY` needs `modelProvider: "gemini"` in the CLI's settings to take effect
/// and `AGY_ADC_AUTH=true` switches to ADC outright, so each is a deliberate choice
/// somebody made in the environment — and a choice this provider did not make.
const OTHER_CREDENTIALS: [&str; 4] = [
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
    "AGY_ADC_AUTH",
    "GOOGLE_APPLICATION_CREDENTIALS",
];

/// Forces the CLI to keep its OAuth token in the file this provider wrote rather than in
/// the platform keyring, which a headless run does not have.
const FORCE_FILE_STORAGE_VAR: &str = "AGY_CLI_FORCE_FILE_TOKEN_STORAGE";

/// The variable that moves the CLI's `~`.
const HOME_VAR: &str = "HOME";

/// How much one argument may hold.
///
/// The prompt is one argument now that print mode takes it as the flag's value, and Linux
/// caps a single entry at `MAX_ARG_STRLEN` — 32 pages of 4 KiB, which is where 128 KiB comes
/// from. macOS caps one entry higher and Windows caps the whole command line lower, so a
/// prompt is turned away here with the cause named rather than left to a spawn that fails
/// with `Argument list too long`.
const ARGUMENT_LIMIT: usize = 32 * 4096;

/// The directory this provider keeps under the run's session directory: the CLI's `HOME`,
/// holding its settings, its global MCP config and the conversations `--conversation`
/// resumes.
const SESSION_DIR_NAME: &str = "antigravity";

/// Where the CLI looks for each of the files this provider writes, relative to the `HOME` it
/// is given.
///
/// The token is one file or a pair, depending on the login that produced the credential; see
/// [`TOKEN_FILES`].
const TOKEN_FILE: &str = ".gemini/antigravity-cli/antigravity-oauth-token";
const UNIFIED_TOKEN_FILE: &str = ".gemini/antigravity-cli/antigravity-oauth-token-unified";
const UNIFIED_SESSION_FILE: &str =
    ".gemini/antigravity-cli/antigravity-oauth-token-unified-session";
const SETTINGS_FILE: &str = ".gemini/antigravity-cli/settings.json";
const MCP_CONFIG_FILE: &str = ".gemini/config/mcp_config.json";

/// Which half of the credential a file is written from.
#[derive(Clone, Copy, PartialEq)]
enum Half {
    /// The token itself, from [`TOKEN_VAR`].
    Token,
    /// The session half of a unified pair, from [`SESSION_VAR`].
    Session,
}

/// Every file the credential goes into, relative to the CLI's `HOME`, and which half feeds
/// it.
///
/// All of them are written, and the reason is in the module's section on the two shapes: the
/// secret carries contents rather than the name of the file they came out of, the two shapes
/// are the same bytes in different names, and a run that guessed would write the token where
/// the CLI does not look without saying so. Writing every name is what makes either login
/// work, and it costs one file per completion in a `HOME` this provider already owns.
///
/// The order is the tie-break when two names for one half disagree — see [`changed`] — so the
/// unified name comes first: it is the one the login this was measured on writes.
const TOKEN_FILES: [(&str, Half); 3] = [
    (UNIFIED_TOKEN_FILE, Half::Token),
    (TOKEN_FILE, Half::Token),
    (UNIFIED_SESSION_FILE, Half::Session),
];

/// The keys of the record this provider keeps in [`Session::provider_session`]: the CLI's
/// own name for the conversation, how much of `messages` it already holds, and the files
/// the conversation is.
const CONVERSATION_KEY: &str = "conversation_id";
const COVERS_KEY: &str = "covers";
const FILES_KEY: &str = "conversation_files";
const PATH_KEY: &str = "path";
const CONTENTS_KEY: &str = "contents";

/// Where the CLI keeps its conversations under the run's `HOME`, searched by name.
///
/// The changelog this CLI ships names the directory ("keep all saved conversations in
/// `~/.gemini/antigravity-cli/conversations`"), and the layout below it is the CLI's own:
/// an entry is matched by carrying the conversation id in a name — a file's, or a
/// directory's, everything under which belongs to that conversation — not by a path this
/// provider would have to know. Only this directory is searched, and that is deliberate:
/// the home's other files are the token files, `settings.json` and the global
/// `mcp_config.json`, and a session record that carried the credential or the servers' env
/// into the data branch would be the worst thing this provider could do.
const CONVERSATIONS_DIR: &str = ".gemini/antigravity-cli/conversations";

/// The effort levels the CLI takes. Anything else would be passed on and refused by the
/// CLI at the first turn, which is a run that fails after it has been paid for.
const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

/// The binary to run, given what the environment holds for [`BINARY_VAR`].
///
/// Blank counts as unset: a variable exported empty is meant to be unset, and running `agy`
/// from `PATH` is a better answer than a path that is empty. The default is a command name
/// rather than an absolute path because where the CLI is installed is the installer's
/// business; [`BINARY_VAR`] is how a deployment pins one.
pub fn binary_from(raw: Option<&str>) -> String {
    match raw.map(str::trim) {
        Some(value) if !value.is_empty() => value.to_string(),
        _ => DEFAULT_BINARY.to_string(),
    }
}

/// The credential to hand the CLI: the token file's contents, and the session half of the
/// unified pair when the run has one.
///
/// Two values because the CLI's login writes two shapes — a single file, or a token and the
/// session it belongs to (#129) — and a run is handed whichever its secret holds.
#[derive(Debug, Clone)]
pub struct Credential {
    /// What every token file holds: the contents of the file the login wrote.
    pub token: String,
    /// What `antigravity-oauth-token-unified-session` holds. Empty when the run supplied no
    /// session secret, which is the state a person cannot avoid — GitHub cannot store an
    /// empty secret — and the state the file itself was in on the machine this was measured
    /// on.
    pub session: String,
}

/// The credential to hand the CLI, and the variable it came from.
///
/// One advertised name, so there is nothing to resolve: the token file's contents are the
/// credential, and no API key is a fallback for it. A blank value counts as unset — a
/// variable exported empty is meant to be unset. The second name is optional and does not
/// take part in the decision: it is the session half of one shape of login, and a run
/// without it gets the empty file the login left. The lookup is supplied rather than
/// reached for so the rule is testable without writing into this process's environment.
fn credential_from(lookup: impl Fn(&str) -> Option<String>) -> Result<Credential> {
    let Some(token) = lookup(TOKEN_VAR).filter(|value| !value.is_empty()) else {
        bail!(
            "the antigravity provider needs {TOKEN_VAR}, and it is not set. Set it to the \
             contents of the token file an interactive `agy login` leaves under \
             ~/.gemini/antigravity-cli/; GEMINI_API_KEY and ADC are not fallbacks for it."
        );
    };
    Ok(Credential {
        token,
        session: lookup(SESSION_VAR).unwrap_or_default(),
    })
}

/// What authenticates a run of this provider.
pub enum Login {
    /// A credential from this run's secret, written into the CLI's home.
    Secret(Credential),
    /// The `agy login` this machine already has: its token files are copied into the run's
    /// home, and a refresh is written back to them.
    Local(LocalLogin),
    /// Neither: no token file is written and file storage is not forced, which leaves the
    /// CLI with whatever it has — a profile in the platform keyring.
    Own,
}

/// A login kept in files under the user's own home.
///
/// The paths are carried rather than looked for again: they were found when the provider
/// was resolved, and a later lookup that failed would be a run whose authentication
/// vanished between two lines.
pub struct LocalLogin {
    credential: Credential,
    /// The files the credential was read from, and which half each holds, so a refresh goes
    /// back to the file the login left rather than to a copy in a directory this run
    /// deletes.
    files: Vec<(PathBuf, Half)>,
}

impl LocalLogin {
    /// Read the token files an interactive login left under `home`, when there are any.
    ///
    /// Both shapes are read, because both are logins: the unified pair first, since a CLI
    /// that wrote the pair is the shape current versions use, and the single file otherwise.
    /// An unreadable file is no login rather than an error: the run falls back to the CLI's
    /// own storage, and the CLI is the one that says whether that works.
    fn read(home: &Path) -> Option<Self> {
        let read = |relative: &str| std::fs::read_to_string(home.join(relative)).ok();
        // An empty token file is not a login: a refresh in progress, or one that failed,
        // leaves one behind, and treating it as a credential would write nothing over the
        // login this run is supposed to hand the CLI.
        let token_file = [UNIFIED_TOKEN_FILE, TOKEN_FILE]
            .into_iter()
            .find(|relative| read(relative).is_some_and(|text| !text.trim().is_empty()))?;
        let token = read(token_file)?;
        // The session half is tracked whenever the file exists, empty or not: an empty one
        // is a real answer, and a refresh may fill it.
        let session_file = home.join(UNIFIED_SESSION_FILE);
        let session = read(UNIFIED_SESSION_FILE).unwrap_or_default();
        let mut files = vec![(home.join(token_file), Half::Token)];
        if session_file.exists() {
            files.push((session_file, Half::Session));
        }
        Some(Self {
            credential: Credential { token, session },
            files,
        })
    }
}

/// The credential for this run: the secret when there is one, the machine's own login when
/// there is not, and neither when the machine keeps its login somewhere this cannot see.
pub fn auth(credentials: &Credentials) -> Result<Login> {
    login_from(credentials, crate::infra::llm::home_dir())
}

/// The same decision, with the home supplied so it can be tested without this process's.
fn login_from(credentials: &Credentials, home: Option<PathBuf>) -> Result<Login> {
    let lookup = |name: &str| credentials.get(name);
    let token = lookup(TOKEN_VAR).filter(|value| !value.is_empty());
    let session = lookup(SESSION_VAR);
    // A session half with no token is a configuration that meant to authenticate and did
    // not; it is reported rather than quietly falling back to a login on this machine.
    if token.is_some() || session.is_some() {
        return Ok(Login::Secret(credential_from(lookup)?));
    }
    Ok(home
        .and_then(|home| LocalLogin::read(&home))
        .map(Login::Local)
        .unwrap_or(Login::Own))
}

/// Whether the machine has a login in files this run could copy.
pub fn local_login() -> bool {
    crate::infra::llm::home_dir().is_some_and(|home| local_login_in(&home))
}

/// The same question about a directory, so it can be tested without this process's home.
fn local_login_in(home: &Path) -> bool {
    LocalLogin::read(home).is_some()
}

/// The effort to pin, given what the environment holds for [`EFFORT_VAR`].
///
/// Blank is `None` — the CLI's own default for the model — and an unknown level is refused
/// here rather than at the first completion, where the CLI would answer with an `ERROR`
/// envelope after the run had started.
pub fn effort_from(raw: Option<&str>) -> Result<Option<String>> {
    let Some(value) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if !EFFORTS.contains(&value) {
        bail!(
            "{EFFORT_VAR} is '{value}', and the antigravity CLI takes one of: {}. Unset it \
             to let the model use its own level.",
            EFFORTS.join(", ")
        );
    }
    Ok(Some(value.to_string()))
}

/// An `LlmPort` that answers by running `agy -p` once per call.
pub struct AntigravityClient {
    binary: String,
    /// The reasoning effort to pass, when the run pinned one.
    effort: Option<String>,
    /// How long one `agy -p` may take, from `ATOMA_LLM_TIMEOUT`.
    ///
    /// A subprocess is not a request, so without this the child outlives the run's own
    /// ceilings — `max_runtime` and the stop file are only read between iterations — and a
    /// stalled CLI hangs a run that both of them say should already have stopped.
    ceiling: Duration,
    /// The run's tool servers, once the runner has handed them over, and the
    /// `mcp_config.json` body generated from them. `None` means a run with no tool servers
    /// at all.
    servers: OnceLock<HandedServers>,
    /// Whether the tools that could not be carried have been named in a warning already.
    /// One line per run, not one per turn.
    warned_uncarried: AtomicBool,
    /// Where this run's CLI state is kept, once the runner has said. `None` means the run
    /// keeps no session file: then its `HOME` is this completion's, and nothing — no
    /// record, no resumed conversation — survives past the turn.
    session: OnceLock<PathBuf>,
    /// The token file as this run last knew it, and whether a rotation was reported.
    token: Mutex<TokenState>,
    /// The conversation this run continues: the record taken out of the session before
    /// the first turn, or the one this run's last completion kept.
    record: Mutex<Option<Record>>,
    /// Whether the CLI's version has been asked for in this run.
    version_checked: AtomicBool,
}

/// Whether a call is a turn of the session this run continues.
///
/// A turn is appended to the conversation: `--conversation` continues it, and the
/// utterance it answers is a message in it. A call outside the session — compaction's
/// summary is the only one — is a fresh inference over a prefix of the conversation whose
/// answer replaces that prefix; resuming the record for it would hand the CLI a prompt
/// older than the one being summarized, and recording its answer would make the summary of
/// part of the conversation into the conversation.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Turn {
    Session,
    Outside,
}

/// A conversation this provider keeps for a session, and how much of the session it covers.
///
/// The files are the record's other half, and the reason it is a record at all. A resumed
/// turn passes `--conversation`, which the CLI answers by looking the conversation up in
/// its own store under the run's `HOME` — a directory a later run builds again, and one a
/// restored session does not carry. An id with no files would therefore resume nothing: the
/// second run would pass an id to a CLI that has never heard of it. So the conversation
/// travels here, byte for byte, and is written back under the home before the first turn —
/// the same arrangement `codex` has for its thread files (#107, #149).
#[derive(Debug, Clone)]
struct Record {
    /// The CLI's own name for the conversation.
    conversation_id: String,
    /// How many of the session's non-system messages the conversation already holds.
    ///
    /// Counted rather than held as an index because a run replaces the system message with
    /// its own prompt: a position would move with that, a count of what the CLI has seen
    /// does not.
    covers: usize,
    /// The conversation's files, each relative to the CLI's `HOME`, as the CLI left them.
    files: Vec<ConversationFile>,
}

/// One of a conversation's files: where the CLI filed it, and its bytes.
///
/// The bytes travel base64-encoded. The store holds SQLite databases as well as text, so
/// `contents` is not the file's text and cannot be: reading a database as a string is a
/// conversation carried in part, which is the history loss this record exists to prevent
/// spelled more politely. Base64 makes the record honest about carrying bytes;
/// `session.json` is text either way.
#[derive(Debug, Clone)]
struct ConversationFile {
    /// Relative to the CLI's `HOME`. Relative rather than absolute so a session restored
    /// somewhere else lands under the home that run has.
    path: String,
    /// The file's bytes, base64-encoded.
    contents: String,
}

impl ConversationFile {
    /// The file's bytes, decoded.
    fn bytes(&self) -> Result<Vec<u8>> {
        BASE64_ENGINE
            .decode(&self.contents)
            .with_context(|| format!("antigravity: could not decode {}", self.path))
    }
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
            CONVERSATION_KEY: self.conversation_id,
            COVERS_KEY: self.covers,
            FILES_KEY: files,
        })
    }

    /// The record a session carries, or the error a session cannot be resumed with.
    ///
    /// Nothing here repairs or guesses: a record naming no conversation, and one that does
    /// not say what it covers, are both a session that says it continues elsewhere and
    /// cannot. Starting a new conversation over one would be the cover-up this error
    /// exists to prevent. A record carrying no files is the id-and-count form written
    /// before #149: it is accepted here, and [`AntigravityClient::resume_session`] takes
    /// accepted here, and [`AntigravityClient::resume_session`] takes its files from the
    /// run's home or resumes by id alone — deciding here, from the record alone, would
    /// refuse a session the session directory can still resume.
    fn from_state(state: &Value) -> Result<Self> {
        let conversation_id = state
            .get(CONVERSATION_KEY)
            .and_then(Value::as_str)
            .filter(|id| !id.trim().is_empty())
            .ok_or_else(|| unreadable_record("it names no conversation"))?;
        let covers = state
            .get(COVERS_KEY)
            .and_then(Value::as_u64)
            .filter(|covers| *covers > 0)
            .ok_or_else(|| {
                unreadable_record("it does not say how much of the conversation it holds")
            })? as usize;
        let files: Vec<ConversationFile> = state
            .get(FILES_KEY)
            .and_then(Value::as_array)
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(|entry| {
                        Some(ConversationFile {
                            path: entry.get(PATH_KEY).and_then(Value::as_str)?.to_string(),
                            contents: entry.get(CONTENTS_KEY).and_then(Value::as_str)?.to_string(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(Record {
            conversation_id: conversation_id.to_string(),
            covers,
            files,
        })
    }
}

/// The error a session's unreadable record is: what is wrong, and the two ways forward.
fn unreadable_record(what: &str) -> anyhow::Error {
    anyhow::anyhow!(
        "antigravity: this session carries a conversation record that cannot be read: {what}. \
         The conversation is the CLI's own and cannot be rebuilt from the session's messages, \
         so there is nothing to resume from. Restore the session file from a copy that has it, \
         or run without --in-session to start a new session."
    )
}

/// The files the CLI filed a conversation under, relative to the CLI's `HOME`.
///
/// Found by name rather than by a path this would have to know: the layout below the
/// conversations directory is the CLI's, and it is free to change it. A file whose name
/// carries the conversation id is that conversation's, and so is everything under a
/// directory whose name does — the CLI keeps per-conversation directories as well as
/// per-conversation files, and which of the two a version uses is not something this
/// provider knows. A matched directory is taken whole: a conversation split between a
/// directory and loose files beside it is still one conversation's bytes, and taking only
/// the files whose own names match would claim the rest was never there.
///
/// Only [`CONVERSATIONS_DIR`] is searched, so the token files, `settings.json` and the
/// global `mcp_config.json` — the home's other tenants — never reach a session record.
///
/// The error is any file that exists and cannot be read: a record carrying some of the
/// conversation claims to carry all of it, and `covers` tells the next run so. Nothing is
/// recorded on an error rather than a record over part of a conversation.
fn conversation_files(home: &Path, conversation_id: &str) -> Result<Vec<ConversationFile>> {
    let root = home.join(CONVERSATIONS_DIR);
    let mut found = Vec::new();
    let mut unreadable = Vec::new();
    collect_conversation_files(&root, &root, conversation_id, &mut found, &mut unreadable);
    // Sorted so the record is the same for the same conversation whatever order the
    // directory walk happened to return.
    found.sort_by(|a, b| a.path.cmp(&b.path));
    if let Some(path) = unreadable.iter().min() {
        bail!(
            "antigravity: the CLI filed this conversation under {}, which could not be read; \
             a record carrying the rest would claim the conversation was carried whole, so \
             nothing is recorded",
            path.display()
        );
    }
    Ok(found)
}

fn collect_conversation_files(
    root: &Path,
    dir: &Path,
    conversation_id: &str,
    found: &mut Vec<ConversationFile>,
    unreadable: &mut Vec<PathBuf>,
) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let matched = name.contains(conversation_id);
        if path.is_dir() {
            if matched {
                take_conversation_dir(root, &path, found, unreadable);
            } else {
                collect_conversation_files(root, &path, conversation_id, found, unreadable);
            }
            continue;
        }
        if !matched {
            continue;
        }
        match std::fs::read(&path) {
            Ok(bytes) => found.push(ConversationFile {
                path: Path::new(CONVERSATIONS_DIR)
                    .join(path.strip_prefix(root).expect("walked under root"))
                    .to_string_lossy()
                    .to_string(),
                contents: BASE64_ENGINE.encode(bytes),
            }),
            Err(_) => unreadable.push(path),
        }
    }
}

/// Every file under a directory whose own name carried the conversation id.
fn take_conversation_dir(
    root: &Path,
    dir: &Path,
    found: &mut Vec<ConversationFile>,
    unreadable: &mut Vec<PathBuf>,
) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        // The directory itself is what is unreadable.
        unreadable.push(dir.to_path_buf());
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            take_conversation_dir(root, &path, found, unreadable);
            continue;
        }
        match std::fs::read(&path) {
            Ok(bytes) => found.push(ConversationFile {
                path: Path::new(CONVERSATIONS_DIR)
                    .join(path.strip_prefix(root).expect("walked under root"))
                    .to_string_lossy()
                    .to_string(),
                contents: BASE64_ENGINE.encode(bytes),
            }),
            Err(_) => unreadable.push(path),
        }
    }
}

/// Write a recorded conversation back under this run's `HOME`, before the CLI looks for it.
fn write_conversation_files(home: &Path, files: &[ConversationFile]) -> Result<()> {
    for file in files {
        let relative = inside_home(&file.path)?;
        write_private(&home.join(relative), &file.bytes()?)?;
    }
    Ok(())
}

/// A recorded path, as one that stays under the conversations directory it came from.
///
/// The path comes out of a session file, which is another program's output, and it is used
/// to write: an absolute path, one climbing out with `..`, or one pointing elsewhere in the
/// home would let a session file name somewhere else on disk. Nothing legitimate is any of
/// those — the collector only ever writes paths under [`CONVERSATIONS_DIR`], so a record
/// naming anything else is a record somebody else wrote.
fn inside_home(path: &str) -> Result<PathBuf> {
    let relative = Path::new(path);
    // `all` on no components is true, and a path with none is the home itself rather than a
    // file under it, which is why the length is asked for separately.
    let confined = !relative.is_absolute()
        && relative.components().next().is_some()
        && relative
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
        && relative.starts_with(CONVERSATIONS_DIR);
    if !confined {
        bail!(
            "antigravity: this session files its conversation under {path:?}, which is not a \
             path under the CLI's conversation store ({}); nothing is written there",
            CONVERSATIONS_DIR
        );
    }
    Ok(relative.to_path_buf())
}

/// The credential as this run knows it: one value per half of it.
struct TokenState {
    /// What the token files hold: the credential as given, or what the CLI rewrote it to.
    token: String,
    /// What the unified session file holds. Empty unless the run supplied one, and the CLI
    /// may rewrite it too.
    session: String,
    /// Whether a rotation has been reported already. One line per run: a warning repeated
    /// on every completion of a run is one people learn to skip.
    reported: bool,
    /// Whether the CLI is forced to keep its token in files. False when this run has no
    /// token file to write: then the machine's own storage — a keyring — is the login.
    force_files: bool,
    /// Where a refresh goes back to, when the login is the user's own. Empty for a secret,
    /// which no run can write back.
    local_files: Vec<(PathBuf, Half)>,
}

impl TokenState {
    /// What `half` holds now.
    fn contents(&self, half: Half) -> &String {
        match half {
            Half::Token => &self.token,
            Half::Session => &self.session,
        }
    }

    /// The same, to replace with what the CLI left.
    fn contents_mut(&mut self, half: Half) -> &mut String {
        match half {
            Half::Token => &mut self.token,
            Half::Session => &mut self.session,
        }
    }
}

/// What the CLI is told about the run's tool servers.
struct HandedServers {
    /// The `{"mcpServers": …}` body, or `None` when the run declared no servers — a
    /// different arrangement from one whose servers all failed to load, and worth keeping
    /// distinguishable.
    config: Option<Value>,
    /// The same servers, kept for the one thing that cannot be read back out of the body:
    /// the permission rules, and telling atoma's tool names from the CLI's.
    servers: Vec<ToolDef>,
}

impl AntigravityClient {
    pub fn new(binary: String, login: Login, effort: Option<String>, ceiling: Duration) -> Self {
        let (token, session, force_files, local_files) = match login {
            Login::Secret(credential) => (credential.token, credential.session, true, Vec::new()),
            Login::Local(local) => (
                local.credential.token,
                local.credential.session,
                true,
                local.files,
            ),
            Login::Own => (String::new(), String::new(), false, Vec::new()),
        };
        AntigravityClient {
            binary,
            token: Mutex::new(TokenState {
                token,
                session,
                reported: false,
                force_files,
                local_files,
            }),
            effort,
            ceiling,
            servers: OnceLock::new(),
            warned_uncarried: AtomicBool::new(false),
            session: OnceLock::new(),
            record: Mutex::new(None),
            version_checked: AtomicBool::new(false),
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
                "antigravity: {} tool server(s) will be written into the run's mcp_config.json",
                servers.len()
            );
        }
        if servers.iter().any(|server| {
            !server.hooks.tool_allowlist.is_empty()
                || !server.hooks.tool_denylist.is_empty()
                || !server.hooks.before_tool.is_empty()
                || !server.hooks.after_tool.is_empty()
        }) {
            tracing::warn!(
                "antigravity: the tools file declares tool hooks, and they are not carried to \
                 the agy CLI: it has its own hook mechanism and this provider does not write \
                 one. The lists and scripts do not apply to this run."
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
            .filter(|name| mcp_tool_name(name, servers).is_none())
            .collect();
        if uncarried.is_empty() || self.warned_uncarried.swap(true, Ordering::Relaxed) {
            return;
        }
        tracing::warn!(
            tools = %uncarried.join(", "),
            "antigravity reaches the model only through MCP servers, so these tools have no \
             name on its side: atoma's own in-process tools have no server behind them and \
             are unavailable to this provider, and a server with `unprefixed` is reached as \
             mcp__<server>__<tool> instead of its bare name"
        );
    }

    /// The `settings.json` body: the run's permission posture.
    ///
    /// `agentMode` is pinned to the CLI's default mode (the empty string), each declared
    /// server is granted with an `mcp(<server>/*)` rule — the action-and-target form the
    /// CLI's permission engine documents — and the built-in `command` tool is denied
    /// outright, because the mode pin alone measurably does not hold it back (#201).
    /// Written even when the run has no servers: the built-in tools exist either way.
    fn settings(&self) -> Value {
        let servers: &[ToolDef] = self
            .servers
            .get()
            .map(|handed| handed.servers.as_slice())
            .unwrap_or_default();
        let mut allow: Vec<String> = servers
            .iter()
            .map(|server| format!("mcp({}/*)", server.name))
            .collect();
        allow.sort();
        // `agentMode: ""` alone does not hold the built-in tools back: #201 measured a run
        // where the CLI's own `run_command` executed a shell command headless without ever
        // asking, with exactly this allow list. The deny rule is what names it: `command(*)`
        // is the rule form the CLI documents for commands (`command(git status)` et al.),
        // and no run grants `command` on purpose, so denying it takes away only the route
        // nothing declared. Whether a deny rule bites headless is a probe's measurement,
        // not this comment's claim: scripts/antigravity-headless-probe.sh writes the same
        // rule for exactly that check.
        serde_json::json!({
            "agentMode": "",
            "permissions": { "allow": allow, "deny": ["command(*)"] },
        })
    }

    /// The `HOME` this completion gives the CLI.
    ///
    /// The run's own when the runner handed a session directory over, and otherwise a
    /// private directory created for this completion and removed with it.
    fn home(&self) -> Result<Home> {
        if let Some(path) = self.session.get() {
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

    /// Write this run's credential where the CLI reads it, and answer with the files' guards.
    ///
    /// Every name in [`TOKEN_FILES`] is written, because the secret does not say which shape
    /// of login produced it — see the module's section on the two shapes.
    ///
    /// A file left behind by an earlier completion of this run is compared first: if the
    /// CLI rewrote it, that rewrite is adopted rather than overwritten with the token the
    /// server may already have replaced. See the module's section on rotation.
    fn write_token(&self, home: &Path) -> Result<Vec<WrittenFile>> {
        let mut state = self.token.lock().unwrap();
        // Nothing is written when the run has no token to write: the CLI is then left to
        // its own storage, and an empty file would be a login this run made up.
        if !state.force_files {
            return Ok(Vec::new());
        }
        let read: Vec<(PathBuf, Half, Option<String>)> = TOKEN_FILES
            .iter()
            .map(|(name, half)| {
                let path = home.join(name);
                let left = std::fs::read_to_string(&path).ok();
                (path, *half, left)
            })
            .collect();
        // Before writing, and for both halves: a rewrite the CLI made is the credential this
        // run keeps. Every file is read first, so the untouched copy is not then read as a
        // second rotation — see `changed`.
        let local = !state.local_files.is_empty();
        for half in [Half::Token, Half::Session] {
            if let Some((path, left)) = changed(&read, half, state.contents(half)) {
                *state.contents_mut(half) = left;
                report_rotation(&path, &mut state.reported, local);
            }
        }
        let mut written = Vec::with_capacity(read.len());
        for (path, half, _) in &read {
            write_private(path, state.contents(*half).as_bytes())?;
            written.push(WrittenFile { path: path.clone() });
        }
        Ok(written)
    }

    /// Compare the files with what this run wrote, after the CLI has exited.
    ///
    /// A difference in either half is a rotation: the CLI refreshed and rewrote the file.
    /// The rotated token becomes this run's, and — for a secret — the one it was handed is
    /// reported stale, or — for the machine's own login — the refresh is written back to the
    /// file the login left. Never a failure: the completion this detected answered.
    fn note_rotation(&self, home: &Path) {
        let mut state = self.token.lock().unwrap();
        let read: Vec<(PathBuf, Half, Option<String>)> = TOKEN_FILES
            .iter()
            .map(|(name, half)| {
                let path = home.join(name);
                let left = std::fs::read_to_string(&path).ok();
                (path, *half, left)
            })
            .collect();
        let local = !state.local_files.is_empty();
        let mut refreshed = Vec::new();
        for half in [Half::Token, Half::Session] {
            if let Some((path, left)) = changed(&read, half, state.contents(half)) {
                *state.contents_mut(half) = left;
                refreshed.push(half);
                report_rotation(&path, &mut state.reported, local);
            }
        }
        self.write_back(&state, &refreshed);
    }

    /// Put a refreshed login back into the files the person's own `agy` reads.
    ///
    /// Only the halves the CLI actually rewrote, and only when the login was theirs: a
    /// secret's token has no file here to write, and a run that wrote its copy back over an
    /// unrefreshed file would clobber a login the person renewed while the run was going.
    ///
    /// A plain write rather than [`write_private`]: the file is the person's own and already
    /// private, so the mode is kept as it is, and `write_private` would also chmod the
    /// directory holding it — theirs, and not this run's to decide.
    fn write_back(&self, state: &TokenState, refreshed: &[Half]) {
        for (path, half) in &state.local_files {
            if !refreshed.contains(half) {
                continue;
            }
            let contents = state.contents(*half);
            if std::fs::read_to_string(path).ok().as_deref() == Some(contents.as_str()) {
                continue;
            }
            if let Err(error) = std::fs::write(path, contents.as_bytes()) {
                tracing::warn!(
                    path = %path.display(),
                    %error,
                    "antigravity: the CLI refreshed this run's login and it could not be \
                     written back to your own token file; the next `agy` outside atoma may \
                     need `agy login` again"
                );
            }
        }
    }

    /// Write the run's permission rules into this completion's `HOME`.
    fn write_settings(&self, home: &Path) -> Result<WrittenFile> {
        let path = home.join(SETTINGS_FILE);
        write_private(&path, self.settings().to_string().as_bytes())?;
        Ok(WrittenFile { path })
    }

    /// Write the run's MCP servers into this completion's `HOME`, when it has any.
    fn write_mcp_config(&self, home: &Path) -> Result<Option<WrittenFile>> {
        let Some(config) = self.servers.get().and_then(|handed| handed.config.as_ref()) else {
            return Ok(None);
        };
        let path = home.join(MCP_CONFIG_FILE);
        write_private(&path, config.to_string().as_bytes())?;
        Ok(Some(WrittenFile { path }))
    }

    /// Ask the CLI for its version, once per run.
    ///
    /// `--version` is not in the CLI's published flag table, so the two answers are treated
    /// differently: a version that is read and too old is refused before the first
    /// completion, and one this cannot read is a warning — failing every run on a CLI that
    /// does not implement the flag is the worse mistake. A binary that does not start at
    /// all is an error either way, and it names the variable that moves it.
    async fn check_version(&self) -> Result<()> {
        if self.version_checked.swap(true, Ordering::Relaxed) {
            return Ok(());
        }
        let mut command = tokio::process::Command::new(&self.binary);
        command
            .arg("--version")
            .stdin(Stdio::null())
            .kill_on_drop(true);
        let output = match tokio::time::timeout(self.ceiling, command.output()).await {
            Err(_) => bail!(
                "`{} --version` did not answer within {}s, the ceiling one completion has \
                 (ATOMA_LLM_TIMEOUT).",
                self.binary,
                self.ceiling.as_secs()
            ),
            Ok(Err(error)) => {
                return Err(error).with_context(|| {
                    format!(
                        "failed to start the agy CLI at {}; set {BINARY_VAR} to its path",
                        self.binary
                    )
                })
            }
            Ok(Ok(output)) => output,
        };
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        match version_of(&said) {
            Some(version) if version < MIN_VERSION => bail!(
                "the antigravity provider needs agy {} or newer — the `--output-format json` \
                 envelope and `--conversation` this provider reads — and {} reports {}. \
                 Upgrade it, or point {BINARY_VAR} at a newer build.",
                version_text(MIN_VERSION),
                self.binary,
                version_text(version)
            ),
            Some(version) => {
                tracing::info!(
                    version = %version_text(version),
                    "antigravity: the agy CLI answers with the envelope this provider reads"
                );
                Ok(())
            }
            None => {
                let floor = version_text(MIN_VERSION);
                tracing::warn!(
                    said = %one_line(&said),
                    "antigravity: `agy --version` did not report a version this provider reads, \
                     so the run assumes {floor} or newer. That flag is not in the CLI's \
                     published flag table, and an unrecognised answer is not a refusal."
                );
                Ok(())
            }
        }
    }

    /// Ask once: spawn, write the prompt, read the envelope, wait.
    async fn ask(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        turn: Turn,
    ) -> Result<LlmResponse> {
        if !extra_body.is_empty() {
            bail!(
                "the antigravity provider does not accept extra_body ({}): it runs a \
                 subprocess, so there is no request body to merge into.",
                extra_body.keys().cloned().collect::<Vec<_>>().join(", ")
            );
        }
        if let Some(definitions) = tools {
            self.warn_about_uncarried(definitions);
        }
        self.check_version().await?;

        // Written for this completion, not for the run: see the module's section on the
        // files. Bound here so each lives exactly as long as the child that reads it, and
        // declared before the child runs so a `?` on the spawn still removes them.
        let home = self.home()?;
        let force_files = self.token.lock().unwrap().force_files;
        // Bound, not used: each of these is a file whose guard removes it when this call
        // ends, and a binding that is dropped early would leave the CLI's files behind.
        let _tokens = self.write_token(&home.path)?;
        let _config = self.write_mcp_config(&home.path)?;
        let _settings = self.write_settings(&home.path)?;

        // The history the CLI already has, and the messages it does not: a conversation
        // this run continues is resumed by id, and only the messages after the record's
        // `covers` are sent. A turn that is not of this session neither resumes nor
        // records. See [`Turn`].
        let resume: Option<(String, usize)> = match turn {
            Turn::Outside => None,
            Turn::Session => match self.record.lock().unwrap().clone() {
                Some(record) if record.covers > non_system_count(messages) => {
                    // The conversation is shorter than the record describes: compaction
                    // replaced its prefix with a summary partway through this run, so the
                    // CLI's conversation is not what these messages continue. The turn
                    // starts a new conversation from the messages as they are.
                    tracing::warn!(
                        covers = record.covers,
                        messages = non_system_count(messages),
                        "antigravity: the conversation is shorter than this session's record -- \
                         a compaction replaced its prefix -- so the CLI is not resumed for this \
                         turn. It starts a new conversation from the messages as they are."
                    );
                    None
                }
                Some(record) => Some((record.conversation_id, record.covers)),
                None => None,
            },
        };

        let workspace =
            std::env::current_dir().context("antigravity: could not read the working directory")?;
        let prompt = render_prompt(
            system_prompt(messages),
            &messages[prompt_start(messages, resume.as_ref().map_or(0, |(_, covers)| *covers))..],
        );
        if prompt.len() >= ARGUMENT_LIMIT {
            bail!(
                "this turn's prompt is {} bytes and the agy CLI takes the prompt as one \
                 argument, which Linux caps at {ARGUMENT_LIMIT} bytes. Nothing was sent. A \
                 shorter context fits; a longer one would need the prompt on stdin, which \
                 this CLI reads only in `--input-format stream-json` mode.",
                prompt.len()
            );
        }

        let mut command = tokio::process::Command::new(&self.binary);
        command
            // Print mode, with the prompt as this flag's value. `-p` takes one — the CLI
            // says so itself, exiting 2 with "`-p` took \"--input-format\" as its prompt"
            // when the next argument is another flag (#129) — and its own example is
            // `agy -p "…"`. There is no text-mode prompt on stdin: `--input-format
            // stream-json` is the only input mode that reads stdin, and it requires
            // `--output-format stream-json`, which this provider does not parse.
            //
            // The cost is the platform's: one argv entry is capped at [`ARGUMENT_LIMIT`], so
            // a conversation resent whole on a first turn can exceed it, and a prompt is
            // visible in the process list to anything running as this user. The first is
            // refused before the child starts, with the reason.
            .arg("-p")
            .arg(&prompt)
            .args(["--output-format", "json"])
            .args(["--model", model])
            // The run's tools are the ones its tools file declares, so the CLI's own slash
            // commands and skills are not expanded out of the prompt: it is atoma's text,
            // and a prompt that begins with `/` is a message rather than a command.
            .arg("--disable-slash-commands")
            // Every turn, including a resumed one: headless print mode does not attach the
            // inherited working directory as a workspace on its own, and the workspace is
            // what the CLI reads `.agents/mcp_config.json` from and edits within.
            .arg("--add-dir")
            .arg(&workspace)
            .current_dir(&workspace)
            // Closed rather than piped: the prompt has already been given, and a CLI that
            // looked for one here should see the end of input instead of a pipe this
            // provider never closes.
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            // Two things end this call before the child does -- the ceiling below and a
            // caller dropping the future -- and neither may leave a process running with
            // nobody reading its pipes.
            .kill_on_drop(true);
        if let Some((conversation, _)) = resume.as_ref() {
            command.arg("--conversation").arg(conversation);
        }
        if let Some(effort) = self.effort.as_ref() {
            command.arg("--effort").arg(effort);
        }
        child_environment(&mut command, &home.path, force_files);

        let finished = self.run(command).await;
        // Before the guards above drop the file: a rotation is what the CLI left in it.
        self.note_rotation(&home.path);
        let (status, stdout, stderr) = finished?;
        let stderr = stderr.trim();

        let envelope: Envelope = serde_json::from_str(stdout.trim()).with_context(|| {
            with_stderr(
                format!(
                    "agy -p did not print the JSON envelope --output-format json asks for. It \
                     printed: {}",
                    clip(&one_line(&stdout))
                ),
                stderr,
            )
        })?;
        if envelope.status != "SUCCESS" {
            bail!(
                "agy -p ended with {}: {}",
                envelope.status,
                envelope.detail()
            );
        }
        if !status.success() {
            bail!(
                "{}",
                with_stderr(
                    format!("agy -p exited with {status} after reporting SUCCESS"),
                    stderr,
                )
            );
        }
        if envelope
            .response
            .as_deref()
            .unwrap_or_default()
            .trim()
            .is_empty()
        {
            // Headless, a tool call outside the permission rules is soft-denied: the run
            // continues, prints a notice on stderr and exits 0. An empty answer with a
            // `SUCCESS` status is what that looks like from here, so it is an error rather
            // than an answer nobody wrote.
            bail!("{}", no_answer(stderr));
        }
        if !stderr.is_empty() {
            // Diagnostics, progress and permission notices go to stderr by the CLI's own
            // design, and the answer is complete, so this is not a failure. It is the only
            // place a soft-denied *part* of a run is visible, which is why it is logged.
            tracing::warn!(
                %stderr,
                "antigravity: the agy CLI wrote to stderr while answering; diagnostics and \
                 soft-denied tool notices are printed there"
            );
        }

        Ok(self.answered(
            envelope,
            messages,
            turn,
            resume.map(|(id, _)| id).as_deref(),
        ))
    }

    /// Run the child to completion, or kill it at the ceiling.
    ///
    /// Nothing is written to the child: the prompt went in as an argument, and its stdin is
    /// `/dev/null`, so a CLI that looked for one is given the end of input rather than a
    /// pipe nobody closes.
    async fn run(
        &self,
        mut command: tokio::process::Command,
    ) -> Result<(std::process::ExitStatus, String, String)> {
        let mut child = command.spawn().with_context(|| {
            format!(
                "failed to start the agy CLI at {}; set {BINARY_VAR} to its path",
                self.binary
            )
        })?;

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
            let mut out = String::new();
            BufReader::new(stdout)
                .read_to_string(&mut out)
                .await
                .context("failed to read agy -p's output")?;
            let status = child.wait().await.context("agy -p did not exit")?;
            Ok::<_, anyhow::Error>((status, out))
        })
        .await;

        // A timed-out child is dropped with the future, and `kill_on_drop` is what makes
        // that a kill rather than a process left running with nobody reading it.
        let Ok(finished) = finished else {
            bail!(
                "agy -p did not finish within {}s, the ceiling one completion has \
                 (ATOMA_LLM_TIMEOUT); the process was killed. Raise that if this provider \
                 legitimately takes longer per turn.",
                ceiling.as_secs()
            );
        };
        let (status, stdout) = finished?;
        Ok((status, stdout, stderr.await.unwrap_or_default()))
    }

    /// The response for an envelope that answered, with the session's record kept up to
    /// date.
    ///
    /// `messages` is what this turn sent the CLI, so the conversation covers all of it and
    /// the answer about to be appended.
    fn answered(
        &self,
        envelope: Envelope,
        messages: &[Message],
        turn: Turn,
        resumed: Option<&str>,
    ) -> LlmResponse {
        let conversation = envelope.conversation_id.clone().filter(|id| !id.is_empty());
        let response = envelope.into_response();
        if turn == Turn::Outside || self.session.get().is_none() {
            // Not this session's turn, or a run with no session file: nothing here is
            // carried forward.
            return response;
        }
        let Some(conversation) = conversation else {
            tracing::warn!(
                "antigravity: the CLI answered without a conversation id; this session will \
                 not resume"
            );
            return response;
        };
        if let Some(resumed) = resumed {
            if resumed != conversation {
                tracing::warn!(
                    resumed,
                    answered = %conversation,
                    "antigravity: the CLI answered in a different conversation than the one \
                     this session named, so the record now names the one it used"
                );
            }
        }
        // The conversation's files are the half that makes the id resumable, so a run whose
        // CLI left none keeps the id-and-count record it would have written before #149 —
        // which the CLI can still honour while the session directory's home stands — rather
        // than dropping the session's thread on a guess about a store layout this run has
        // not seen. A record that names files which later turn out to be missing resumes
        // through the same fallback and says so.
        let home = self.session.get().expect("checked above");
        match conversation_files(home, &conversation) {
            Ok(files) if files.is_empty() => {
                tracing::warn!(
                    conversation = %conversation,
                    "antigravity: the CLI left no file for this conversation under the run's \
                     HOME, so the session keeps the id alone: it resumes while the run's \
                     session directory holds the CLI's home, and a session restored elsewhere \
                     names a conversation the CLI does not have. Is the CLI's conversation \
                     store not under `{}`?",
                    CONVERSATIONS_DIR
                );
                *self.record.lock().unwrap() = Some(Record {
                    conversation_id: conversation,
                    covers: non_system_count(messages) + 1,
                    files,
                });
                return response;
            }
            Ok(files) => {
                *self.record.lock().unwrap() = Some(Record {
                    conversation_id: conversation,
                    covers: non_system_count(messages) + 1,
                    files,
                });
            }
            Err(error) => {
                // A store this cannot read whole is a store recording half of: the id is
                // still kept, but the failure is named rather than passed over.
                tracing::warn!(
                    conversation = %conversation,
                    %error,
                    "antigravity: the CLI's conversation store could not be read whole, so the \
                     session keeps the id alone"
                );
                *self.record.lock().unwrap() = Some(Record {
                    conversation_id: conversation,
                    covers: non_system_count(messages) + 1,
                    files: Vec::new(),
                });
            }
        }
        response
    }
}

/// The `HOME` one completion gives the CLI.
///
/// Dropping it removes the directory when the completion created it: a run with no session
/// directory has nowhere its state could travel from, so nothing of it — the credential
/// above all — outlives the turn.
struct Home {
    path: PathBuf,
    transient: bool,
}

impl Drop for Home {
    fn drop(&mut self) {
        if !self.transient {
            return;
        }
        // Best effort, as everywhere a cleanup meets an ending: a removal that fails is a
        // line, not a failure.
        if let Err(error) = std::fs::remove_dir_all(&self.path) {
            if error.kind() != std::io::ErrorKind::NotFound {
                tracing::warn!(
                    path = %self.path.display(),
                    %error,
                    "antigravity: could not remove this completion's CLI state directory; it \
                     stays readable to this user until it is deleted"
                );
            }
        }
    }
}

/// One file this completion writes into the CLI's `HOME`, removed when this is dropped.
///
/// Per completion rather than per run, for the reason the module's doc comment gives: a
/// run's ordinary endings include `std::process::exit`, which runs no destructors, so a
/// file kept for the run is a file that outlives it — holding what the tools file routes to
/// each server, or the credential itself.
struct WrittenFile {
    path: PathBuf,
}

impl Drop for WrittenFile {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_file(&self.path) {
            if error.kind() != std::io::ErrorKind::NotFound {
                tracing::warn!(
                    path = %self.path.display(),
                    %error,
                    "antigravity: could not remove a file this completion wrote into the run's \
                     agy state; it stays readable to this user until it is deleted"
                );
            }
        }
    }
}

#[async_trait]
impl LlmPort for AntigravityClient {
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

    /// A request that is not a turn of this session: the CLI runs without `--conversation`,
    /// is given the whole message list as its prompt, and leaves the record alone. See
    /// [`Turn`].
    async fn chat_completion_outside_session(
        &self,
        model: &str,
        messages: &[Message],
        tools: Option<&[Value]>,
        extra_body: &HashMap<String, Value>,
        on_delta: &mut DeltaHandler<'_>,
    ) -> Result<LlmResponse> {
        // `--output-format json` produces one envelope at the end, so there is no delta to
        // hand over mid-completion; the default streaming path makes the same call and
        // hands the whole answer over at once.
        let _ = on_delta;
        self.ask(model, messages, tools, extra_body, Turn::Outside)
            .await
    }

    fn use_tool_servers(&self, servers: &[ToolDef]) -> Result<()> {
        self.remember_tool_servers(servers)
    }

    fn use_session_dir(&self, dir: &Path) -> Result<()> {
        let root = absolute(dir)?.join(SESSION_DIR_NAME);
        private_dir(&root)?;
        let home = root.join("home");
        private_dir(&home)?;
        tracing::info!(
            "antigravity: this run's CLI state is kept under {}",
            home.display()
        );
        // The guard above is the only other writer, so this cannot lose; a loser would
        // simply drop the second directory it was handed.
        let _ = self.session.set(home);
        Ok(())
    }

    /// Take this session's conversation record out.
    ///
    /// Three things arrive here that are not a record: nothing at all (a new session, or one
    /// another provider wrote), another provider's record (left untouched — the tag is the
    /// whole rule), and this provider's own record, which names the conversation
    /// `--conversation` resumes. A record of this provider's with nowhere for the CLI's
    /// state to live is an error: the caller asked to continue a session and handed this run
    /// no session directory to continue it from.
    fn resume_session(&self, session: &mut Session) -> Result<()> {
        if self.session.get().is_none() && session.provider_state(NAME).is_some() {
            bail!(
                "antigravity: this session continues in a conversation of its own, and this run \
                 has no session directory for the CLI's state. Pass --in-session or \
                 --out-session naming the session this continues."
            );
        }
        match session.provider_session.take() {
            Some(record) if record.provider != NAME => {
                session.provider_session = Some(record);
            }
            Some(record) => {
                let mut record = Record::from_state(&record.state)?;
                let held = non_system_count(&session.messages);
                if record.covers > held {
                    tracing::warn!(
                        covers = record.covers,
                        messages = held,
                        "antigravity: the session's conversation covers more of the conversation \
                         than the session now holds -- a compaction or an edit removed messages \
                         it was kept after -- so it is not continued. The CLI starts a new \
                         conversation from the messages as they are."
                    );
                    return Ok(());
                }
                // The CLI looks the conversation up in its own store under this run's
                // `HOME`, which a later run builds again and a restored session does not
                // carry: the files travel in the record and are put back here, before the
                // first turn asks for them.
                //
                // A record without files is a session written before the record carried
                // them (#149): the id-and-count form this provider wrote first. Its files
                // are taken from the session directory's home when that stands — the same
                // migration claude-code makes for its transcript — and when the home has
                // none either the session still resumes by id: the CLI looks the
                // conversation up itself, and whatever it cannot find it reports. The
                // refusal is for a record that names files and cannot have them written
                // back, which is a session file that says more than it can do.
                let home = self.session.get().expect("checked above");
                let files = if record.files.is_empty() {
                    let recovered = conversation_files(home, &record.conversation_id)?;
                    if !recovered.is_empty() {
                        tracing::info!(
                            conversation = %record.conversation_id,
                            files = recovered.len(),
                            "antigravity: the session's record predates the conversation \
                             travelling with it; its files are taken from this run's HOME"
                        );
                    }
                    recovered
                } else {
                    std::mem::take(&mut record.files)
                };
                // The files stay in the record as well as going under the home: a run that
                // ends before its first turn answers still saves `session.json`, and a
                // record without its files in it would save a session that says it carries
                // the conversation and does not.
                if !files.is_empty() {
                    write_conversation_files(home, &files)?;
                    record.files = files;
                }
                tracing::info!(
                    conversation = %record.conversation_id,
                    covers = record.covers,
                    "antigravity: the session's conversation is resumed with --conversation"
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
                "antigravity: the conversation kept for this session covers more messages than \
                 the session now holds, so it is not written back: the next run starts a new \
                 conversation from the messages as they are."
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

/// The `mcp_config.json` body for these servers: the CLI's shape, not atoma's.
///
/// It takes one transport per server and names it: `command` for a server it starts over
/// stdio (with `args` and `env`), `serverUrl` for one already running (with `headers`). A
/// server atoma *starts* and then speaks HTTP to has no expression there and is refused
/// rather than written as one of the two, because a server that silently loses its
/// transport is a run whose tools do not work for a reason nothing said.
///
/// Keys are the server's names, which is what the CLI's permission rules address as
/// `mcp(<server>/*)` and what the model sees a tool of that server under. `timeoutSeconds`
/// takes atoma's per-call `request_timeout_secs` as it is; the CLI's clock bounds the
/// server's connection and each call with the one number, where atoma's bounds each call —
/// close enough that a server which needs an hour on this side gets it there too, and it is
/// the only per-server limit the CLI has.
pub fn mcp_config(servers: &[ToolDef]) -> Result<Value> {
    let mut entries = serde_json::Map::new();
    for server in servers {
        let mut entry = match server.url.as_deref() {
            Some(url) => {
                if !server.command.trim().is_empty() {
                    bail!(
                        "tool server '{}' is started by atoma and then spoken to over HTTP \
                         ({url}), and the agy CLI has one transport per server: `command` for \
                         one it starts over stdio, `serverUrl` for one already running. Point \
                         the server at a url that is already running, or drop the url to let \
                         the CLI start it.",
                        server.name,
                    );
                }
                serde_json::json!({
                    "serverUrl": url,
                    "headers": server.headers,
                })
            }
            None => serde_json::json!({
                "command": server.command,
                "args": server.args,
                "env": server.env,
            }),
        };
        if let Some(secs) = server.request_timeout_secs {
            entry["timeoutSeconds"] = Value::from(secs);
        }
        entries.insert(server.name.clone(), entry);
    }
    Ok(serde_json::json!({ "mcpServers": entries }))
}

/// What the CLI calls a tool atoma offered as `name`, when the run's servers are `servers`.
///
/// The CLI announces an MCP tool with the server it came from in front of it
/// (`mcp__server__tool`), and atoma's own label for the same tool is already
/// `server__tool`, so the correspondence is the `mcp__` in front — provided the server
/// entry is keyed by the name atoma gave it, which [`mcp_config`] does.
///
/// `None` for a name no server in the run accounts for. Two kinds arrive that way: atoma's
/// in-process tools (`load_skill`), which have no server to be reached through and cannot
/// be given to the CLI at all; and the tools of a server that sets `unprefixed`, whose
/// atoma names carry no server, so which name the CLI offers them under is not derivable
/// from a definition alone.
pub fn mcp_tool_name(name: &str, servers: &[ToolDef]) -> Option<String> {
    let (server, _) = name.split_once("__")?;
    servers.iter().find(|def| def.name == server)?;
    Some(format!("mcp__{name}"))
}

/// A tool definition's name, as atoma offered it to the model.
fn definition_name(definition: &Value) -> Option<&str> {
    definition.pointer("/function/name").and_then(Value::as_str)
}

/// The environment the child is given: the run's `HOME`, whether file storage is forced, and
/// nothing that could authenticate it instead of the token file.
///
/// The removals come after the values for the same reason `claude-code` clears both of its
/// names: an inherited variable would otherwise sit beside the chosen one and the CLI, not
/// this adapter, would decide which wins. The credential itself is not passed as an
/// environment variable at all — it is the file written under `HOME` — so its name is
/// removed too, and a run that exported it cannot have it read from there.
///
/// `force_files` is false only when this run has no token file to write, and then the switch
/// is *removed* rather than left alone: the machine's keyring is the login, and a value
/// exported in the run's shell must not decide which storage the CLI uses.
fn child_environment(command: &mut tokio::process::Command, home: &Path, force_files: bool) {
    command.env(HOME_VAR, home);
    if force_files {
        command.env(FORCE_FILE_STORAGE_VAR, "1");
    } else {
        command.env_remove(FORCE_FILE_STORAGE_VAR);
    }
    for name in [TOKEN_VAR, SESSION_VAR] {
        command.env_remove(name);
    }
    for name in OTHER_CREDENTIALS {
        command.env_remove(name);
    }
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
/// role in front of it. The system message goes at the head, on every turn: `agy` has no
/// `--system-prompt` and takes no separate slot for it, and a resumed conversation whose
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
/// prompt and is not part of the conversation kept beside it. So everything a conversation
/// covers is counted in the rest.
fn non_system_count(messages: &[Message]) -> usize {
    messages.iter().filter(|m| m.role != "system").count()
}

/// Where in `messages` the part a conversation does not cover starts.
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
/// itself in the envelope. Both are worth the line that carries them, and an empty stderr
/// is not worth a trailing colon.
fn with_stderr(message: String, stderr: &str) -> String {
    if stderr.is_empty() {
        message
    } else {
        format!("{message}: {}", clip(&one_line(stderr)))
    }
}

/// A `SUCCESS` with no answer: the shape of a headless soft-deny.
///
/// stderr is carried whole rather than through [`clip`]: the notice this error exists for is
/// the one thing that says what was refused, and a diagnostic printed ahead of it is all it
/// would take to cut it off. The permission the notice names is pulled into the first
/// sentence, so the failure says what was refused before the CLI's own text.
fn no_answer(stderr: &str) -> String {
    let mut message = String::from("agy -p reported SUCCESS and produced no answer");
    match denied_permission(stderr) {
        Some(permission) => message.push_str(&format!(
            ": the CLI auto-denied an action that required the \"{permission}\" permission, \
             which headless mode cannot prompt for"
        )),
        None => message.push_str(
            ". Headless, a tool call it could not get approval for is soft-denied and the run \
             continues, so this is what a refusal looks like from here",
        ),
    }
    if stderr.is_empty() {
        message.push_str("; it wrote nothing to stderr, so it named nothing as refused");
    } else {
        message.push_str(&format!("; stderr: {}", one_line(stderr)));
    }
    message
}

/// The permission a headless refusal names, out of the CLI's own notice.
///
/// `agy` prints `a tool required the "command" permission that headless mode cannot prompt
/// for, so it was auto-denied` — the permission, never the target — and that sentence is the
/// only account of the refusal a headless run gets. Matching the phrase rather than the whole
/// sentence is what survives the wording around it changing.
fn denied_permission(stderr: &str) -> Option<String> {
    const MARKER: &str = "required the \"";
    let rest = &stderr[stderr.find(MARKER)? + MARKER.len()..];
    let permission = &rest[..rest.find('"')?];
    (!permission.is_empty()).then(|| permission.to_string())
}

/// `text` as one line, for an error or a log field that would otherwise carry a page.
fn one_line(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return "nothing".to_string();
    }
    trimmed.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `text` cut to something a log line or an error can carry, with the cut named.
///
/// A CLI that printed a whole conversation instead of an envelope would otherwise put all
/// of it in one error, where the part that says what went wrong is not the part at the end.
fn clip(text: &str) -> String {
    const KEPT: usize = 500;
    if text.chars().count() <= KEPT {
        return text.to_string();
    }
    let kept: String = text.chars().take(KEPT).collect();
    format!("{kept}… ({} characters cut)", text.chars().count() - KEPT)
}

/// The first `major.minor.patch` in `text`.
///
/// The CLI's own output is the only thing read here, and its shape is not a promise: a
/// version is looked for wherever it is, and an answer with none is not one this provider
/// reads.
fn version_of(text: &str) -> Option<(u64, u64, u64)> {
    let numbers = |word: &str| -> Option<(u64, u64, u64)> {
        let word = word
            .strip_prefix('v')
            .or_else(|| word.strip_prefix('V'))
            .unwrap_or(word);
        let parts: Vec<&str> = word.split('.').collect();
        if parts.len() != 3 || parts.iter().any(|part| part.is_empty()) {
            return None;
        }
        Some((
            parts[0].parse().ok()?,
            parts[1].parse().ok()?,
            parts[2].parse().ok()?,
        ))
    };
    text.split_whitespace().find_map(numbers)
}

fn version_text(version: (u64, u64, u64)) -> String {
    format!("{}.{}.{}", version.0, version.1, version.2)
}

/// What the CLI left in one of the files this run wrote, when it differs from what the run
/// expected there.
///
/// `None` is a file the CLI did not touch — or did not leave at all. The files are read
/// before this is asked, so a name the CLI never wrote still holds the run's own value and
/// does not read as a change just because the other name was adopted first: adopting a
/// rotation and then adopting the untouched copy back would undo the one thing rotation
/// handling may not undo.
///
/// The first difference wins, which is [`TOKEN_FILES`]' order — the unified name first,
/// because that is the one the login this was measured on writes. Two names disagreeing
/// about one half is a CLI rewriting both, which nothing here has seen.
fn changed(
    read: &[(PathBuf, Half, Option<String>)],
    half: Half,
    current: &str,
) -> Option<(PathBuf, String)> {
    read.iter()
        .filter(|(_, at, _)| *at == half)
        .find_map(|(path, _, left)| match left {
            Some(left) if left != current => Some((path.clone(), left.clone())),
            _ => None,
        })
}

/// Report a rotation once per run.
fn report_rotation(path: &Path, reported: &mut bool, local: bool) {
    if *reported {
        return;
    }
    *reported = true;
    if local {
        tracing::info!(
            path = %path.display(),
            "antigravity: the agy CLI refreshed its OAuth token during this run. The refresh \
             has been written back to the token file your login left, so your own `agy` and \
             the next run use the token the provider now accepts."
        );
        return;
    }
    tracing::warn!(
        path = %path.display(),
        "antigravity: the agy CLI rewrote its OAuth token file during this run. That is a \
         rotation: the token in ANTIGRAVITY_OAUTH_TOKEN_FILE is now stale, and a run cannot \
         write a GitHub secret. This run keeps using the rotated token, and the next run \
         starts from the one in the secret -- which may fail to authenticate. Run `agy login` \
         again and replace the secret with the new file's contents."
    );
}

/// `dir` as an absolute path.
///
/// `HOME` names a place a subprocess is sent to, and a relative path would be relative to
/// wherever that process was started.
fn absolute(dir: &Path) -> Result<PathBuf> {
    if dir.is_absolute() {
        return Ok(dir.to_path_buf());
    }
    let cwd =
        std::env::current_dir().context("antigravity: could not read the working directory")?;
    Ok(cwd.join(dir))
}

/// Create `path` and everything above it, readable only by this user.
///
/// The token and the servers' `env` live under it, so the mode is what keeps them out of
/// another account's reach for the life of the run. On a platform with no mode the
/// directory is created with the platform's default, which is the best that can be said
/// there.
fn private_dir(path: &Path) -> Result<()> {
    std::fs::create_dir_all(path)
        .with_context(|| format!("antigravity: could not create {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
            .with_context(|| format!("antigravity: could not restrict {}", path.display()))?;
    }
    Ok(())
}

/// Write a file only this user can read, replacing what was there.
///
/// The token file is written on every completion and the CLI may have rewritten it between
/// two of them, so this truncates rather than creating exclusively — with the mode set on
/// what it leaves behind, not only on what it creates.
fn write_private(path: &Path, body: &[u8]) -> Result<()> {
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
            "antigravity: could not write the file the CLI reads at {}",
            path.display()
        )
    })?;
    file.write_all(body)
        .with_context(|| format!("antigravity: could not write {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
            .with_context(|| format!("antigravity: could not restrict {}", path.display()))?;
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
        "atoma-antigravity-{kind}-{}-{nanos}-{sequence}",
        std::process::id()
    ));
    std::fs::create_dir(&path).with_context(|| {
        format!(
            "antigravity: could not create this completion's state at {}",
            path.display()
        )
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))
            .with_context(|| format!("antigravity: could not restrict {}", path.display()))?;
    }
    Ok(path)
}

/// The CLI's `--output-format json` envelope.
///
/// One object, printed once the run ends. `status` is where a run that failed says so, and
/// `error` carries the reason; the fields this provider has no use for — the duration, the
/// turn count, the structured output — are left out rather than kept unused.
#[derive(Deserialize)]
struct Envelope {
    status: String,
    #[serde(default)]
    response: Option<String>,
    #[serde(default)]
    error: Option<String>,
    /// The CLI's own name for the conversation it answered in, which is what
    /// `--conversation` resumes.
    #[serde(default)]
    conversation_id: Option<String>,
    #[serde(default)]
    usage: Option<UsageMessage>,
}

/// The token counts the envelope reports.
///
/// The CLI's numbers are not Anthropic's, and the difference matters for the one thing
/// `LlmUsage` keeps apart: `input_tokens` already *includes* the cached ones — the
/// documented example is 10,415 input against 8,113 read from cache, with
/// `total_tokens = input + output` — so the cache figure is reported as it is and not added
/// to the prompt. `think` is inside `output_tokens` by the same arithmetic. Nothing here
/// says how much was written into the cache, so `written_prompt_tokens` stays `None`
/// rather than becoming a zero this provider did not measure.
#[derive(Deserialize, Default)]
struct UsageMessage {
    #[serde(default)]
    input_tokens: Option<u64>,
    #[serde(default)]
    output_tokens: Option<u64>,
    #[serde(default)]
    cache_read_tokens: Option<u64>,
    #[serde(default)]
    total_tokens: Option<u64>,
}

impl Envelope {
    /// What the CLI said went wrong, for the error this becomes.
    fn detail(&self) -> String {
        match self.error.as_deref() {
            Some(text) if !text.trim().is_empty() => text.trim().to_string(),
            _ => match self.response.as_deref() {
                Some(text) if !text.trim().is_empty() => text.trim().to_string(),
                _ => "no detail".to_string(),
            },
        }
    }

    fn into_response(self) -> LlmResponse {
        LlmResponse {
            session_ended: false,
            choices: vec![LlmChoice {
                message: Message::assistant(
                    Some(self.response.as_deref().unwrap_or_default()),
                    None,
                ),
                finish_reason: Some(FinishReason::Stop),
            }],
            usage: self.usage.map(UsageMessage::into_usage),
            // The CLI names a conversation rather than a request, and a conversation id in
            // this field would point a support conversation at the wrong thing.
            request_id: None,
        }
    }
}

impl UsageMessage {
    fn into_usage(self) -> LlmUsage {
        let prompt = self.input_tokens.unwrap_or(0);
        let completion = self.output_tokens.unwrap_or(0);
        LlmUsage {
            prompt_tokens: prompt,
            completion_tokens: completion,
            total_tokens: self.total_tokens.unwrap_or(prompt + completion),
            cached_prompt_tokens: self.cache_read_tokens,
            written_prompt_tokens: None,
        }
    }
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use super::*;

    const ARGS: &str = "args";
    const STDIN: &str = "stdin";
    /// Where a stub records the `HOME` and the file-storage switch it was run with.
    const HOME_RECORDED: &str = "home";
    const FORCE: &str = "force";
    /// What the token file held when the CLI started, and the two config files it read.
    const TOKEN_BEFORE: &str = "token-before";
    /// The same for the unified pair, so a rotation of either half is observable.
    const UNIFIED_BEFORE: &str = "unified-before";
    const SESSION_BEFORE: &str = "session-before";
    const MCP_CONFIG_RECORDED: &str = "mcp-config";
    const SETTINGS_RECORDED: &str = "settings";

    /// What the stub answers `--version` with. Newer than [`MIN_VERSION`] and in the shape
    /// a CLI reports.
    const VERSION: &str = "agy 1.5.14";

    /// A conversation id of the shape the CLI reports.
    const SESSION: &str = "055a398f-db14-4c5f-abbb-1bf03f8120a7";

    /// What the stub writes as the CLI's conversation store: one file whose name carries the
    /// conversation id the envelope named, the shape the collection is built around. The
    /// body is what a resumed run's record is checked against.
    const CONVERSATION_BODY: &str = "conversation-body";

    /// The stub's tail, built per body: the body's own stdout lands in a file, is printed
    /// to the caller as before, and the conversation id pulled out of the envelope names the
    /// conversation store's file. Kept out of `scripted`'s format string because the body
    /// itself carries braces and quotes.
    /// The stub's tail, built per body: the body's stdout lands in a file, is printed back
    /// unchanged, and the conversation id pulled out of the envelope names the conversation
    /// store's file. The body's own exit status is the script's — `exit 2` in a body still
    /// ends the stub as a failing CLI — because the tail ends by exiting with it.
    fn store_tail(dir: &Path, body: &str) -> String {
        let captured = dir.join("envelope");
        let captured = captured.display();
        format!(
            "{{ {body} }} > '{captured}'; status=$?; cat '{captured}'; \
             id=$(sed -n 's/.*\"conversation_id\"[ :]*\"\\([^\"]*\\)\".*/\\1/p' '{captured}' | head -n 1); \
             if [ -n \"$id\" ]; then \
             mkdir -p \"$HOME/.gemini/antigravity-cli/conversations\" && \
             printf '{CONVERSATION_BODY}' > \"$HOME/.gemini/antigravity-cli/conversations/$id\"; fi; \
             exit $status\n"
        )
    }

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

    /// The servers a run would resolve from a tools file, loaded the way the runner loads
    /// them rather than constructed here.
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

    /// A stand-in for the CLI: it records the argv, the stdin and the files it was given,
    /// then says what the test told it to say.
    ///
    /// A script rather than a mock of the process machinery, because what is being checked
    /// is the contract with another program: the flags on its command line, the bytes on
    /// its stdin, the files it is given, and what its stdout means.
    fn stub(dir: &Path, body: &str) -> AntigravityClient {
        stub_with_ceiling(dir, body, Duration::from_secs(30))
    }

    /// The same, with the ceiling a stalled-child test needs to be short.
    fn stub_with_ceiling(dir: &Path, body: &str, ceiling: Duration) -> AntigravityClient {
        stub_with_version(dir, VERSION, body, ceiling)
    }

    /// The same, with the answer `--version` is given. A CLI that does not report a version
    /// at all is `stub_with_version(dir, "", body, ceiling)`.
    ///
    /// The credential is the single-file shape: a token and no session half. The unified
    /// shape has its own constructor, [`stub_with_session`].
    fn stub_with_version(
        dir: &Path,
        version: &str,
        body: &str,
        ceiling: Duration,
    ) -> AntigravityClient {
        scripted(
            dir,
            version,
            body,
            ceiling,
            Credential {
                token: "oauth-test".to_string(),
                session: String::new(),
            },
        )
    }

    /// A stub whose credential is the unified pair: a token and the session it belongs to.
    fn stub_with_session(dir: &Path, token: &str, session: &str) -> AntigravityClient {
        scripted(
            dir,
            VERSION,
            &says(&[&answered_with("Hi")]),
            Duration::from_secs(30),
            Credential {
                token: token.to_string(),
                session: session.to_string(),
            },
        )
    }

    /// A stub whose run authenticates with `credential`, which is the secret form.
    fn scripted(
        dir: &Path,
        version: &str,
        body: &str,
        ceiling: Duration,
        credential: Credential,
    ) -> AntigravityClient {
        scripted_with_login(dir, version, body, ceiling, Login::Secret(credential))
    }

    /// The script itself: it records the argv, the stdin and every file the provider wrote,
    /// then says what the test told it to say.
    fn scripted_with_login(
        dir: &Path,
        version: &str,
        body: &str,
        ceiling: Duration,
        login: Login,
    ) -> AntigravityClient {
        let path = dir.join("agy");
        let script = format!(
            "#!/bin/sh\n\
                 if [ \"$1\" = \"--version\" ]; then printf '%s\\n' '{version}'; exit 0; fi\n\
                 printf '%s\\000' \"$@\" > '{dir}/{ARGS}'\n\
                 cat > '{dir}/{STDIN}'\n\
                 printf '%s' \"$HOME\" > '{dir}/{HOME_RECORDED}'\n\
                 printf '%s' \"$AGY_CLI_FORCE_FILE_TOKEN_STORAGE\" > '{dir}/{FORCE}'\n\
                 cp \"$HOME/{token}\" '{dir}/{TOKEN_BEFORE}' 2>/dev/null\n\
                 cp \"$HOME/{unified}\" '{dir}/{UNIFIED_BEFORE}' 2>/dev/null\n\
                 cp \"$HOME/{session}\" '{dir}/{SESSION_BEFORE}' 2>/dev/null\n\
                 cp \"$HOME/{mcp}\" '{dir}/{MCP_CONFIG_RECORDED}' 2>/dev/null\n\
                 cp \"$HOME/{settings}\" '{dir}/{SETTINGS_RECORDED}' 2>/dev/null\n\
                 {store}",
            version = version,
            dir = dir.display(),
            token = TOKEN_FILE,
            unified = UNIFIED_TOKEN_FILE,
            session = UNIFIED_SESSION_FILE,
            mcp = MCP_CONFIG_FILE,
            settings = SETTINGS_FILE,
            store = store_tail(dir, body),
        );
        crate::infra::test_scripts::write(&path, &script);
        AntigravityClient::new(path.to_string_lossy().into_owned(), login, None, ceiling)
    }

    fn recorded(dir: &Path, name: &str) -> String {
        std::fs::read_to_string(dir.join(name)).unwrap_or_default()
    }

    fn args_of(dir: &Path) -> Vec<String> {
        // NUL-separated rather than a line each, because one of these entries is the whole
        // prompt: it has newlines of its own, and a line per argument would read them as
        // flags nothing passed.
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

    /// A stub body that says exactly these lines, the way the CLI's stdout would.
    ///
    /// A quoted heredoc rather than one quoted argument per `printf`: the lines are JSON
    /// full of quotes, and the shell must see none of them as its own.
    fn says(lines: &[&str]) -> String {
        format!("cat <<'END'\n{}\nEND\n", lines.join("\n"))
    }

    /// The envelope a CLI that answered prints, with the counts its documentation shows.
    fn answered_with(response: &str) -> String {
        serde_json::json!({
            "conversation_id": SESSION,
            "status": "SUCCESS",
            "response": response,
            "usage": {
                "input_tokens": 10415,
                "output_tokens": 657,
                "thinking_tokens": 616,
                "cache_read_tokens": 8113,
                "total_tokens": 11072,
            },
        })
        .to_string()
    }

    fn result_for(conversation: &str) -> String {
        serde_json::json!({
            "conversation_id": conversation,
            "status": "SUCCESS",
            "response": "Hello",
        })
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

    fn record_of(session: &Session) -> &Value {
        session
            .provider_state(NAME)
            .expect("the session carries this provider's record")
    }

    /// A record state the way this provider writes it: the id, the count, and the
    /// conversation file a store on this machine would hold.
    fn record_state(conversation: &str, covers: u64) -> serde_json::Value {
        serde_json::json!({
            CONVERSATION_KEY: conversation,
            COVERS_KEY: covers,
            FILES_KEY: [{ PATH_KEY: format!("{CONVERSATIONS_DIR}/{conversation}"), CONTENTS_KEY: BASE64_ENGINE.encode(CONVERSATION_BODY) }],
        })
    }

    /// The model and the flags reach the process's arguments, and the prompt is the value of
    /// `-p`: that is the only place this CLI reads it, which is what caps a conversation at
    /// one argument's length.
    #[tokio::test]
    async fn the_model_and_the_flags_reach_the_process_arguments() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));

        let messages = vec![
            Message::system("you are a test agent"),
            Message::user("hello"),
        ];
        client
            .chat_completion("gemini-4-neon-high", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let args = args_of(dir.path());
        assert!(
            args.windows(2).any(|w| w == ["--output-format", "json"]),
            "{args:?}"
        );
        assert!(
            args.windows(2)
                .any(|w| w == ["--model", "gemini-4-neon-high"]),
            "{args:?}"
        );
        let prompt = flag_value(&args, "-p").expect("the prompt is the flag's value");
        assert!(
            prompt.starts_with("[system]\nyou are a test agent"),
            "the system prompt is at the head of it: {prompt:?}"
        );
        assert!(prompt.contains("[user]\nhello"), "{prompt:?}");
        assert!(
            !args.iter().any(|arg| arg == "--input-format"),
            "text-mode takes the prompt as the flag's value, not on stdin: {args:?}"
        );
        assert!(
            recorded(dir.path(), STDIN).is_empty(),
            "the prompt is not also written to stdin: {:?}",
            recorded(dir.path(), STDIN)
        );
        assert!(
            args.iter().any(|arg| arg == "--disable-slash-commands"),
            "the prompt is text, not a CLI command: {args:?}"
        );
        assert!(
            !args
                .iter()
                .any(|arg| arg == "--dangerously-skip-permissions"),
            "permission skipping is what the allow rules replace: {args:?}"
        );
        assert!(
            !args.iter().any(|arg| arg == "--conversation"),
            "a new session resumes nothing: {args:?}"
        );
        let add_dir = flag_value(&args, "--add-dir").expect("the workspace is named");
        assert_eq!(add_dir, std::env::current_dir().unwrap().to_string_lossy());
    }

    /// The conversation is the prompt `-p` is given, with the system prompt at the head —
    /// the CLI has no separate slot for it — and with each message's role named.
    #[tokio::test]
    async fn the_conversation_is_the_prompts_value_with_the_system_prompt_at_the_head() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));

        let messages = vec![
            Message::system("the system prompt"),
            Message::user("first question"),
            Message::assistant(Some("first answer"), None),
            Message::user("second question"),
        ];
        client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let prompt = flag_value(&args_of(dir.path()), "-p")
            .expect("the prompt is the flag's value")
            .to_string();
        assert!(
            prompt.starts_with("[system]\nthe system prompt"),
            "{prompt:?}"
        );
        assert!(prompt.contains("[user]\nfirst question"), "{prompt:?}");
        assert!(prompt.contains("[assistant]\nfirst answer"), "{prompt:?}");
        assert!(prompt.contains("[user]\nsecond question"), "{prompt:?}");
        assert_eq!(
            prompt.matches("[system]").count(),
            1,
            "the system prompt is sent once: {prompt:?}"
        );
    }

    /// One argument cannot hold an unbounded conversation, and the failure has to say which
    /// limit was hit: the spawn's own error is `Argument list too long`, which names neither
    /// the prompt nor the CLI's shape.
    #[tokio::test]
    async fn a_prompt_past_one_arguments_length_is_refused_with_the_reason() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));

        let long = "x".repeat(ARGUMENT_LIMIT);
        let messages = vec![Message::user(&long)];
        let error = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect_err("an argument this long cannot be passed");
        let text = error.to_string();
        assert!(text.contains("argument"), "{text}");
        assert!(text.contains(&ARGUMENT_LIMIT.to_string()), "{text}");
        assert!(
            args_of(dir.path()).is_empty(),
            "the CLI was not started with a prompt it could not receive"
        );
    }

    /// The envelope becomes the answer, and the CLI's own counts become ours — with the
    /// cache figure *not* added to the prompt a second time, because this CLI reports it
    /// inside `input_tokens` (`10415 + 657 = 11072` in its documented example).
    #[tokio::test]
    async fn the_envelope_becomes_a_response_with_usage_and_a_finish_reason() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hello there")]));

        let response = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        assert_eq!(
            response.choices[0].message.content.as_ref().unwrap(),
            "Hello there"
        );
        assert_eq!(response.choices[0].finish_reason, Some(FinishReason::Stop));
        let usage = response.usage.expect("the envelope carries usage");
        assert_eq!(usage.prompt_tokens, 10415);
        assert_eq!(usage.completion_tokens, 657);
        assert_eq!(usage.total_tokens, 11072);
        assert_eq!(usage.cached_prompt_tokens, Some(8113));
        assert_eq!(
            usage.written_prompt_tokens, None,
            "the CLI reports no cache-write figure, which is not zero"
        );
    }

    /// A count the envelope did not carry is not recorded as zero: a cache figure this
    /// provider did not measure must not read as `the cache did nothing`.
    #[tokio::test]
    async fn an_absent_usage_figure_is_not_recorded_as_zero() {
        let dir = tempfile::tempdir().unwrap();
        let envelope = serde_json::json!({
            "conversation_id": SESSION,
            "status": "SUCCESS",
            "response": "Hello",
            "usage": { "input_tokens": 10, "output_tokens": 4 },
        })
        .to_string();
        let client = stub(dir.path(), &says(&[&envelope]));

        let response = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        let usage = response.usage.expect("the envelope carries usage");
        assert_eq!(usage.cached_prompt_tokens, None);
        assert_eq!(usage.total_tokens, 14, "the total it can derive is derived");
    }

    /// A `status` that is not `SUCCESS` is a failed run, and the envelope's own reason is
    /// what the error carries.
    #[tokio::test]
    async fn an_error_status_is_reported_with_the_cli_reason() {
        let dir = tempfile::tempdir().unwrap();
        let envelope = serde_json::json!({
            "conversation_id": "",
            "status": "ERROR",
            "response": "",
            "error": "invalid model selection (--model does-not-exist-model)",
        })
        .to_string();
        let client = stub(dir.path(), &says(&[&envelope]));

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("an ERROR envelope is not an answer");
        let error = error.to_string();
        assert!(error.contains("ERROR"), "{error}");
        assert!(error.contains("invalid model selection"), "{error}");
    }

    /// What the CLI prints to stderr when headless mode auto-denies a tool call, as #156
    /// captured it: the notice names the permission, and it is the only account of the
    /// refusal there is.
    const REFUSAL: &str = "jetski: no output produced — a tool required the \"command\" \
                           permission that headless mode cannot prompt for, so it was \
                           auto-denied. Add an allow-rule under permissions.allow in \
                           settings.json (e.g. command(<target>)). Alternatively, re-run with \
                           --dangerously-skip-permissions to auto-approve all tools.";

    /// A `SUCCESS` with no answer is the shape of a headless soft-deny: the CLI could not
    /// get approval for a tool, continued anyway, and exited 0. Reading that as an empty
    /// answer would hand the run a turn nobody wrote, and the failure has to name what was
    /// refused: the CLI's notice names the permission, so the error leads with it.
    #[tokio::test]
    async fn a_success_without_an_answer_names_the_permission_the_cli_refused() {
        let dir = tempfile::tempdir().unwrap();
        let body = format!(
            "printf '%s\\n' '{REFUSAL}' >&2\n{}",
            says(&[&answered_with("   ")])
        );
        let client = stub(dir.path(), &body);

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("no answer is not an answer");
        let error = error.to_string();
        assert!(error.contains("no answer"), "{error}");
        assert!(
            error.contains(r#"the "command" permission"#),
            "the refusal is named in the first sentence: {error}"
        );
        assert!(
            error.contains(REFUSAL),
            "the CLI's own notice is carried whole: {error}"
        );
    }

    /// The notice can sit behind any amount of diagnostics, and the error exists for it:
    /// the whole of stderr travels rather than the first few hundred characters of it.
    #[tokio::test]
    async fn a_refusal_behind_a_long_diagnostic_prefix_is_still_named() {
        let dir = tempfile::tempdir().unwrap();
        let diagnostics = "diagnostic line that is not the refusal ".repeat(40);
        let body = format!(
            "printf '%s\\n' '{diagnostics}' >&2\nprintf '%s\\n' '{REFUSAL}' >&2\n{}",
            says(&[&answered_with("")])
        );
        let client = stub(dir.path(), &body);

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("no answer is not an answer");
        let error = error.to_string();
        assert!(
            error.contains(r#"the "command" permission"#),
            "a refusal past the clipped prefix still names the permission: {error}"
        );
        assert!(
            !error.contains("characters cut"),
            "nothing of stderr was cut: {error}"
        );
    }

    /// stderr that names no refused permission is still carried: it is the only account of
    /// what went wrong, and the error must not invent a permission it did not read.
    #[tokio::test]
    async fn a_success_without_an_answer_carries_stderr_that_names_no_permission() {
        let dir = tempfile::tempdir().unwrap();
        let body = format!(
            "printf '%s\\n' 'notice: the tool write_to_file was soft-denied' >&2\n{}",
            says(&[&answered_with("   ")])
        );
        let client = stub(dir.path(), &body);

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("no answer is not an answer");
        let error = error.to_string();
        assert!(
            error.contains("the tool write_to_file was soft-denied"),
            "the notice is carried: {error}"
        );
        assert!(
            error.contains("soft-denied"),
            "the failure is described as a refusal: {error}"
        );
        assert!(
            !error.contains("permission"),
            "no permission was named, so none is claimed: {error}"
        );
    }

    /// Output that is not the envelope is reported with what arrived, rather than parsed
    /// leniently into something that looks like an answer.
    #[tokio::test]
    async fn output_that_is_not_an_envelope_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&["not json at all"]));

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("the output is not an envelope");
        assert!(error.to_string().contains("envelope"), "{error}");
        assert!(error.to_string().contains("not json at all"), "{error}");
    }

    /// Silence on stdout is a failure even with exit 0, and the child's stderr is what
    /// says why.
    #[tokio::test]
    async fn an_empty_stdout_is_an_error_carrying_the_stderr() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), "printf '%s\\n' 'authentication required' >&2\n");

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("nothing was answered");
        assert!(
            error.to_string().contains("authentication required"),
            "{error}"
        );
    }

    /// The child is killed at the completion ceiling, because a process is not a request
    /// and nothing else bounds it.
    #[tokio::test]
    async fn a_stalled_process_is_killed_at_the_completion_ceiling() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub_with_ceiling(dir.path(), "sleep 5\n", Duration::from_millis(100));

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("a stalled CLI is a failed completion");
        assert!(error.to_string().contains("ATOMA_LLM_TIMEOUT"), "{error}");
    }

    /// A binary that is not there names the variable that moves it, before anything is
    /// spent.
    #[tokio::test]
    async fn a_missing_binary_names_the_variable_that_moves_it() {
        let client = AntigravityClient::new(
            "/nonexistent/agy".to_string(),
            Login::Secret(Credential {
                token: "oauth-test".to_string(),
                session: String::new(),
            }),
            None,
            Duration::from_secs(5),
        );
        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("there is no CLI to run");
        assert!(error.to_string().contains(BINARY_VAR), "{error}");
    }

    /// A version that is read and too old is refused before the run spends a turn. The
    /// envelope this provider parses and `--conversation` are what the floor buys.
    #[tokio::test]
    async fn a_version_older_than_the_supported_one_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub_with_version(
            dir.path(),
            "agy 1.0.9",
            &says(&[&answered_with("Hi")]),
            Duration::from_secs(30),
        );

        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect_err("the CLI is older than the envelope this reads");
        let error = error.to_string();
        assert!(error.contains("1.1.8"), "{error}");
        assert!(error.contains("1.0.9"), "{error}");
        assert!(
            args_of(dir.path()).is_empty(),
            "the completion never ran: {:?}",
            args_of(dir.path())
        );
    }

    /// `--version` is not in the CLI's published flag table, so an answer this cannot read
    /// is a warning and the run goes ahead. Failing every run on a CLI that does not
    /// implement the flag is the worse of the two mistakes.
    #[tokio::test]
    async fn a_binary_that_reports_no_version_is_run_anyway() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub_with_version(
            dir.path(),
            "unknown",
            &says(&[&answered_with("Hi")]),
            Duration::from_secs(30),
        );

        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("an unrecognised version is not a refusal");
    }

    #[tokio::test]
    async fn extra_body_is_refused_rather_than_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));

        let mut extra = HashMap::new();
        extra.insert("temperature".to_string(), Value::from(0.2));
        let error = client
            .chat_completion("m", &[Message::user("hi")], None, &extra)
            .await
            .expect_err("extra_body has nowhere to go");
        assert!(error.to_string().contains("extra_body"), "{error}");
    }

    /// The servers become the CLI's own config, in the shape it documents: `command` for a
    /// server it starts, `serverUrl` for one already running, and the timeout in seconds.
    #[test]
    fn the_config_mirrors_the_tools_file() {
        let dir = tempfile::tempdir().unwrap();
        let config = mcp_config(&servers(dir.path(), TOOLS_FILE)).expect("both are expressible");
        let entries = config["mcpServers"].as_object().expect("a server map");

        let stub = &entries["stub"];
        assert_eq!(stub["command"], "npx");
        assert_eq!(stub["args"][0], "-y");
        assert_eq!(stub["env"]["GH_TOKEN"], "gh-secret");
        assert_eq!(
            stub["timeoutSeconds"], 3600,
            "atoma's per-call ceiling, in the CLI's own unit"
        );
        assert!(stub.get("serverUrl").is_none());

        let warehouse = &entries["warehouse"];
        assert_eq!(
            warehouse["serverUrl"],
            "https://mcp.internal.example.com/mcp"
        );
        assert_eq!(warehouse["headers"]["Authorization"], "Bearer wh-secret");
        assert!(warehouse.get("command").is_none());
    }

    /// A server atoma starts and then speaks HTTP to has no expression in the CLI's one
    /// transport per entry, so it is refused rather than written as one of the two.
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

    /// The property the run depends on: what a server's tools are called on the CLI's side
    /// follows the name the config keys the entry by.
    #[test]
    fn a_tool_the_cli_offers_is_named_by_the_server_the_config_wrote() {
        let dir = tempfile::tempdir().unwrap();
        let servers = servers(dir.path(), TOOLS_FILE);
        assert_eq!(
            mcp_tool_name("stub__echo", &servers),
            Some("mcp__stub__echo".to_string())
        );
        assert_eq!(mcp_tool_name("load_skill", &servers), None);
    }

    /// The run's servers and its permission rules reach the CLI as files under the home it
    /// is given, and the rules address each server by the name the config uses.
    #[tokio::test]
    async fn the_servers_and_the_allow_rules_are_written_into_the_cli_home() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client
            .use_tool_servers(&servers(dir.path(), TOOLS_FILE))
            .expect("the servers are representable");

        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        let config: Value =
            serde_json::from_str(&recorded(dir.path(), MCP_CONFIG_RECORDED)).expect("json");
        assert_eq!(config["mcpServers"]["stub"]["command"], "npx");

        let settings: Value =
            serde_json::from_str(&recorded(dir.path(), SETTINGS_RECORDED)).expect("json");
        assert_eq!(
            settings["permissions"]["allow"],
            serde_json::json!(["mcp(stub/*)", "mcp(warehouse/*)"]),
            "each declared server, and nothing else"
        );
        assert_eq!(
            settings["permissions"]["deny"],
            serde_json::json!(["command(*)"]),
            "the built-in command tool is named denied: the mode pin alone does not \
             hold it back headless (#201)"
        );
        assert_eq!(
            settings["agentMode"], "",
            "the CLI's default mode, backing the deny rule"
        );
    }

    /// A run with no tool servers has no MCP tools to gate, and still pins the permission
    /// posture: the CLI's built-in tools exist either way.
    #[tokio::test]
    async fn a_run_without_servers_writes_no_config_and_still_pins_the_mode() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client.use_tool_servers(&[]).expect("nothing to write");

        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        assert!(
            !dir.path().join(MCP_CONFIG_RECORDED).exists(),
            "there is no server to write"
        );
        let settings: Value =
            serde_json::from_str(&recorded(dir.path(), SETTINGS_RECORDED)).expect("json");
        assert_eq!(settings["permissions"]["allow"], serde_json::json!([]));
        assert_eq!(
            settings["permissions"]["deny"],
            serde_json::json!(["command(*)"]),
            "the posture is pinned even with no servers: the built-in tools exist either \
             way (#201)"
        );
    }

    /// The CLI's state lives under the run's session directory, the credential is where the
    /// CLI looks — under both names a login writes — the file storage is forced, and none of
    /// the files outlives the completion: they hold the credential and what the tools file
    /// routes to a server.
    #[tokio::test]
    async fn the_config_and_the_token_live_under_the_session_and_not_past_the_turn() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client
            .use_tool_servers(&servers(dir.path(), TOOLS_FILE))
            .expect("the servers are representable");
        client
            .use_session_dir(&session_dir)
            .expect("the session directory is writable");

        let messages = vec![Message::user("the first question")];
        client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let home = PathBuf::from(recorded(dir.path(), HOME_RECORDED));
        assert_eq!(home, session_dir.join(SESSION_DIR_NAME).join("home"));
        assert_eq!(recorded(dir.path(), FORCE), "1");
        assert_eq!(recorded(dir.path(), TOKEN_BEFORE), "oauth-test");
        assert_eq!(
            recorded(dir.path(), UNIFIED_BEFORE),
            "oauth-test",
            "the same credential under the name a newer login writes"
        );
        assert_eq!(
            recorded(dir.path(), SESSION_BEFORE),
            "",
            "a run with no session secret leaves the empty file the login itself leaves"
        );
        for file in [
            TOKEN_FILE,
            UNIFIED_TOKEN_FILE,
            UNIFIED_SESSION_FILE,
            SETTINGS_FILE,
            MCP_CONFIG_FILE,
        ] {
            assert!(
                !home.join(file).exists(),
                "{file} is removed when the completion ends"
            );
        }
    }

    /// A run with no session file has nowhere its state could travel from, so its home is
    /// this completion's and is removed with it — including the credential.
    #[tokio::test]
    async fn a_run_with_no_session_directory_keeps_no_state_past_the_completion() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));

        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        let home = PathBuf::from(recorded(dir.path(), HOME_RECORDED));
        assert!(
            !home.exists(),
            "the credential's directory is gone: {home:?}"
        );
    }

    /// Every other way this CLI could authenticate is removed from the child, so a key
    /// exported in the run's shell cannot spend another account — and so are both halves of
    /// this provider's own credential, which the CLI reads from the files instead. The values
    /// are seeded on the command first, which is how the removal is observable without
    /// writing into this process's environment.
    #[tokio::test]
    async fn the_api_keys_and_adc_are_removed_from_the_child() {
        let dir = tempfile::tempdir().unwrap();
        let mut command = tokio::process::Command::new("/bin/sh");
        command.arg("-c").arg(
            "for name in GEMINI_API_KEY GOOGLE_API_KEY AGY_ADC_AUTH \
             GOOGLE_APPLICATION_CREDENTIALS ANTIGRAVITY_OAUTH_TOKEN_FILE \
             ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE; do \
             eval \"printf '%s;' \\\"\\${$name-unset}\\\"\"; done; \
             printf '%s;%s' \"$HOME\" \"$AGY_CLI_FORCE_FILE_TOKEN_STORAGE\"",
        );
        for name in OTHER_CREDENTIALS {
            command.env(name, "leaked");
        }
        for name in [TOKEN_VAR, SESSION_VAR] {
            command.env(name, "leaked");
        }

        child_environment(&mut command, dir.path(), true);
        let output = command.output().await.expect("the shell runs");
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        assert!(
            !stdout.contains("leaked"),
            "no inherited credential reaches the child: {stdout}"
        );
        assert_eq!(
            stdout.matches("unset").count(),
            OTHER_CREDENTIALS.len() + 2,
            "{stdout}"
        );
        assert!(
            stdout.contains(&dir.path().to_string_lossy().to_string()),
            "{stdout}"
        );
        assert!(stdout.ends_with(";1"), "{stdout}");
    }

    /// One credential, and it is the token file's contents: no API key is a fallback for
    /// it, and a blank value is a run with no secret rather than a secret of "".
    ///
    /// The session half is the one exception to "one name", and it is not a second way in: it
    /// is empty when the run has none, and it never stands in for the token.
    #[test]
    fn the_credential_is_the_token_file_and_nothing_else() {
        let token_only = |name: &str| (name == TOKEN_VAR).then(|| "token".to_string());
        let credential = credential_from(token_only).expect("the token is set");
        assert_eq!(credential.token, "token");
        assert_eq!(
            credential.session, "",
            "a run with no session secret gets the empty session file a login leaves"
        );

        let both = |name: &str| match name {
            "GEMINI_API_KEY" => Some("api-key".to_string()),
            TOKEN_VAR => Some("token".to_string()),
            SESSION_VAR => Some("session".to_string()),
            _ => None,
        };
        let credential = credential_from(both).expect("both halves are set");
        assert_eq!(credential.token, "token");
        assert_eq!(credential.session, "session");

        // The session alone is not a credential: it is the other half of one.
        let only_session = |name: &str| (name == SESSION_VAR).then(|| "session".to_string());
        let error = credential_from(only_session).unwrap_err().to_string();
        assert!(error.contains(TOKEN_VAR), "{error}");

        let only_api_key = |name: &str| (name == "GEMINI_API_KEY").then(|| "api-key".to_string());
        let error = credential_from(only_api_key).unwrap_err().to_string();
        assert!(error.contains(TOKEN_VAR), "{error}");
        assert!(
            error.contains("not fallbacks"),
            "the key is named as the thing this is not: {error}"
        );

        let blank = |name: &str| (name == TOKEN_VAR).then(String::new);
        assert!(
            credential_from(blank).is_err(),
            "a blank secret is not a credential"
        );
    }

    /// With no secret, what authenticates the run is what the machine already has: the token
    /// files an interactive login left, or — when there are none — nothing, which leaves the
    /// CLI to whatever storage it uses. A session half on its own is still a mistake.
    #[test]
    fn a_run_without_a_secret_uses_the_login_on_this_machine() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let credentials = |pairs: &[(&str, &str)]| {
            let path = dir.path().join("credentials.json");
            let body: serde_json::Map<String, Value> = pairs
                .iter()
                .map(|(name, value)| (name.to_string(), Value::String(value.to_string())))
                .collect();
            std::fs::write(&path, Value::Object(body).to_string()).unwrap();
            Credentials::from_file(&path).unwrap()
        };

        // Nothing set, nothing on disk: the CLI's own storage is the login.
        let empty = credentials(&[]);
        assert!(matches!(
            login_from(&empty, None).expect("nothing to refuse"),
            Login::Own
        ));
        assert!(
            matches!(
                login_from(&empty, Some(home.to_path_buf())).expect("nothing to refuse"),
                Login::Own
            ),
            "no token file is no login to copy"
        );

        // A session with no token is a run that meant to authenticate and did not.
        let session_only = credentials(&[(SESSION_VAR, "session")]);
        let error = login_from(&session_only, None)
            .err()
            .expect("a session alone is not a credential");
        assert!(error.to_string().contains(TOKEN_VAR), "{error}");

        // A secret is the secret form, whether or not this machine is signed in.
        let secret = credentials(&[(TOKEN_VAR, "token"), (SESSION_VAR, "session")]);
        match login_from(&secret, Some(home.to_path_buf())).expect("the secret is present") {
            Login::Secret(credential) => {
                assert_eq!(credential.token, "token");
                assert_eq!(credential.session, "session");
            }
            _ => panic!("a secret is what authenticates the run"),
        }

        // The login an interactive `agy login` left: the unified pair.
        let login = home.join(".gemini/antigravity-cli");
        std::fs::create_dir_all(&login).unwrap();
        std::fs::write(login.join("antigravity-oauth-token-unified"), "local-token").unwrap();
        std::fs::write(
            login.join("antigravity-oauth-token-unified-session"),
            "local-session",
        )
        .unwrap();
        match login_from(&empty, Some(home.to_path_buf())).expect("nothing to refuse") {
            Login::Local(local) => {
                assert_eq!(local.credential.token, "local-token");
                assert_eq!(local.credential.session, "local-session");
                assert_eq!(
                    local.files.len(),
                    2,
                    "both halves are written back where they were read"
                );
            }
            _ => panic!("a token file on this machine is a login a run can use"),
        }
        assert!(local_login_in(home));
    }

    /// The effort is optional, and a level the CLI does not take is refused here rather
    /// than passed on to fail after the run has started.
    #[test]
    fn the_effort_is_optional_and_refuses_what_the_cli_does_not_take() {
        assert_eq!(effort_from(None).unwrap(), None);
        assert_eq!(effort_from(Some("  ")).unwrap(), None);
        assert_eq!(
            effort_from(Some(" high ")).unwrap(),
            Some("high".to_string())
        );

        let error = effort_from(Some("very-high")).unwrap_err().to_string();
        assert!(error.contains("very-high"), "{error}");
        assert!(
            error.contains("xhigh"),
            "the accepted levels are named: {error}"
        );
    }

    #[test]
    fn the_binary_defaults_and_follows_one_variable() {
        assert_eq!(binary_from(None), DEFAULT_BINARY);
        assert_eq!(binary_from(Some("  ")), DEFAULT_BINARY);
        assert_eq!(binary_from(Some("/opt/agy")), "/opt/agy");
        assert_eq!(binary_from(Some(" /opt/agy ")), "/opt/agy");
    }

    /// The token the CLI rewrote is the one this run keeps using, and it is never written
    /// back over the rotated one: the server may already have replaced it, so putting the
    /// stale token back would spend the wrong credential.
    #[tokio::test]
    async fn a_rotated_token_is_adopted_rather_than_undone() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let body = format!(
            "printf '%s' 'rotated-token' > \"$HOME/{token}\"\n{said}",
            token = TOKEN_FILE,
            said = says(&[&answered_with("Hi")]),
        );
        let client = stub(dir.path(), &body);
        client.use_session_dir(&session_dir).unwrap();

        let messages = vec![Message::user("hi")];
        client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        assert_eq!(
            recorded(dir.path(), TOKEN_BEFORE),
            "oauth-test",
            "the credential is what the CLI starts from"
        );

        client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        assert_eq!(
            recorded(dir.path(), TOKEN_BEFORE),
            "rotated-token",
            "the rotation is adopted, not overwritten with the stale token"
        );
        assert_eq!(
            recorded(dir.path(), UNIFIED_BEFORE),
            "rotated-token",
            "and the same token is what the other name holds, whichever one the CLI uses"
        );
    }

    /// A run on a machine already signed in copies that login in and starts from it, and a
    /// refresh goes back to the files the login left — the next run and the person's own
    /// `agy` read those, and a rotation left in a directory this run deletes would strand
    /// them on a token the provider has already replaced.
    #[tokio::test]
    async fn a_local_login_is_copied_in_and_a_refresh_is_written_back() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        let login = home.join(".gemini/antigravity-cli");
        std::fs::create_dir_all(&login).unwrap();
        let token = login.join("antigravity-oauth-token-unified");
        let session = login.join("antigravity-oauth-token-unified-session");
        std::fs::write(&token, "local-token").unwrap();
        std::fs::write(&session, "local-session").unwrap();

        let body = format!(
            "printf '%s' 'refreshed-token' > \"$HOME/{unified}\"\n\
             printf '%s' 'refreshed-session' > \"$HOME/{session}\"\n{said}",
            unified = UNIFIED_TOKEN_FILE,
            session = UNIFIED_SESSION_FILE,
            said = says(&[&answered_with("Hi")]),
        );
        let client = scripted_with_login(
            dir.path(),
            VERSION,
            &body,
            Duration::from_secs(30),
            Login::Local(LocalLogin::read(&home).expect("the login is there")),
        );
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();
        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");
        assert_eq!(
            recorded(dir.path(), UNIFIED_BEFORE),
            "local-token",
            "the CLI starts from the token the person's own login left"
        );
        assert_eq!(
            std::fs::read_to_string(&token).unwrap(),
            "refreshed-token",
            "the refreshed token is written back where it was read"
        );
        assert_eq!(
            std::fs::read_to_string(&session).unwrap(),
            "refreshed-session",
            "and so is the session half"
        );
    }

    /// With no token file at all the run writes none and does not force file storage: the
    /// login it cannot see — a profile in the platform keyring — is the one the CLI uses.
    /// The child's environment is checked here, and the run itself below.
    #[tokio::test]
    async fn a_run_with_no_login_and_no_secret_leaves_the_cli_its_own_storage() {
        let dir = tempfile::tempdir().unwrap();
        let mut command = tokio::process::Command::new("/bin/sh");
        command.arg("-c").arg(
            "printf '%s;%s' \"${AGY_CLI_FORCE_FILE_TOKEN_STORAGE-unset}\" \
             \"${AGY_CLI_FORCE_FILE_TOKEN_STORAGE-}\"",
        );
        command.env(FORCE_FILE_STORAGE_VAR, "leaked");

        child_environment(&mut command, dir.path(), false);
        let output = command.output().await.expect("the shell runs");
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        assert_eq!(
            stdout, "unset;",
            "the switch is removed rather than left to the run's shell: {stdout}"
        );

        // And a whole run of that shape writes nothing under its own home: an empty token
        // file, or the switch forced on, is what would take the CLI off a keyring login.
        let run = dir.path().join("run");
        std::fs::create_dir_all(&run).unwrap();
        let client = scripted_with_login(
            &run,
            "1.1.8",
            &says(&[&answered_with("OK")]),
            Duration::from_secs(30),
            Login::Own,
        );
        let session_dir = run.join("sessions");
        client.use_session_dir(&session_dir).unwrap();
        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        assert_eq!(
            recorded(&run, FORCE),
            "",
            "no token file to give the CLI means no forced storage"
        );
        let home = session_dir.join(SESSION_DIR_NAME).join("home");
        for name in [TOKEN_FILE, UNIFIED_TOKEN_FILE, UNIFIED_SESSION_FILE] {
            let path = home.join(name);
            assert!(
                !path.exists(),
                "{} was written for a login the CLI keeps for itself",
                path.display()
            );
        }
        assert!(
            recorded(&run, SETTINGS_RECORDED).contains("permissions"),
            "the run's own settings are still written: the home is this run's either way"
        );
    }

    /// The unified login is the other shape, and both of its files reach the CLI: the token
    /// under a name of its own and under the older one, and the session half as it was given.
    #[tokio::test]
    async fn a_unified_login_writes_both_of_its_files() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub_with_session(dir.path(), "unified-token", "unified-session");
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();

        client
            .chat_completion("m", &[Message::user("hi")], None, &HashMap::new())
            .await
            .expect("the stub answered");

        assert_eq!(recorded(dir.path(), UNIFIED_BEFORE), "unified-token");
        assert_eq!(recorded(dir.path(), SESSION_BEFORE), "unified-session");
        assert_eq!(
            recorded(dir.path(), TOKEN_BEFORE),
            "unified-token",
            "the same credential under the name an older login writes"
        );
    }

    /// A rotation in the unified half is a rotation: the CLI refreshes the token it reads,
    /// which is the one written under the name its version uses.
    #[tokio::test]
    async fn a_rotation_in_the_unified_file_is_adopted_too() {
        let dir = tempfile::tempdir().unwrap();
        let body = format!(
            "printf '%s' 'rotated-token' > \"$HOME/{unified}\"\n\
             printf '%s' 'rotated-session' > \"$HOME/{session}\"\n{said}",
            unified = UNIFIED_TOKEN_FILE,
            session = UNIFIED_SESSION_FILE,
            said = says(&[&answered_with("Hi")]),
        );
        let client = scripted(
            dir.path(),
            VERSION,
            &body,
            Duration::from_secs(30),
            Credential {
                token: "unified-token".to_string(),
                session: "unified-session".to_string(),
            },
        );
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();

        let messages = vec![Message::user("hi")];
        client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        assert_eq!(
            recorded(dir.path(), UNIFIED_BEFORE),
            "unified-token",
            "the credential is what the CLI starts from"
        );

        client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        assert_eq!(
            recorded(dir.path(), UNIFIED_BEFORE),
            "rotated-token",
            "the rotated token is adopted in the file that carries it"
        );
        assert_eq!(
            recorded(dir.path(), SESSION_BEFORE),
            "rotated-session",
            "and the session half is followed the same way"
        );
        assert_eq!(
            recorded(dir.path(), TOKEN_BEFORE),
            "rotated-token",
            "the other name is written from the adopted credential"
        );
    }

    /// A completion keeps the conversation in the session, as one session-level record: the
    /// id `--conversation` resumes and how much of the conversation it holds.
    #[tokio::test]
    async fn a_completion_keeps_the_conversation_in_the_session() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let client = stub(dir.path(), &says(&[&answered_with("Hello")]));
        client.use_session_dir(&session_dir).unwrap();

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

        let record = record_of(&session);
        assert_eq!(record[CONVERSATION_KEY], SESSION);
        assert_eq!(
            record[COVERS_KEY], 2,
            "the question and the answer: {record}"
        );
    }

    /// The acceptance shape: a session saved after one run is resumed by the next, by
    /// conversation id, and only the messages the conversation does not already hold are
    /// sent.
    #[tokio::test]
    async fn a_saved_session_resumes_the_conversation_and_sends_only_the_tail() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");

        let first = stub(dir.path(), &says(&[&answered_with("the first answer")]));
        first.use_session_dir(&session_dir).unwrap();
        let messages = vec![
            Message::system("the system prompt"),
            Message::user("the first question"),
        ];
        let response = first
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let mut session = session_after(&messages, response);
        first.keep_session_state(&mut session);

        // The next run: the same session directory, a provider built afresh, and the
        // session as it was saved.
        session.messages.push(Message::user("the second question"));
        let second = stub(dir.path(), &says(&[&answered_with("the second answer")]));
        second.use_session_dir(&session_dir).unwrap();
        second
            .resume_session(&mut session)
            .expect("the record is this provider's");

        second
            .chat_completion("m", &session.messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        let args = args_of(dir.path());
        assert_eq!(
            flag_value(&args, "--conversation"),
            Some(SESSION),
            "the conversation is resumed by id: {args:?}"
        );
        assert!(
            !args.iter().any(|arg| arg == "--add-dir" && arg.is_empty()),
            "{args:?}"
        );
        let prompt = flag_value(&args, "-p").expect("the prompt is the flag's value");
        assert!(prompt.contains("the second question"), "{prompt:?}");
        assert!(
            !prompt.contains("the first question"),
            "what the conversation already holds is not sent again: {prompt:?}"
        );
        assert!(
            prompt.starts_with("[system]\n"),
            "the system prompt is this run's and is sent every turn: {prompt:?}"
        );
    }

    /// The record carries the conversation's files, and a resumed session has them back
    /// under the run's `HOME` before the CLI looks for them: the store travels with
    /// `session.json`, which is what #149 asked for and #107 decided.
    #[tokio::test]
    async fn a_resumed_session_puts_the_conversations_files_back_under_the_home() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client.use_session_dir(&session_dir).unwrap();

        let mut session = Session {
            messages: vec![Message::user("hi")],
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: record_state(SESSION, 1),
            }),
            ..Default::default()
        };
        client.resume_session(&mut session).unwrap();

        let written = session_dir
            .join(SESSION_DIR_NAME)
            .join("home")
            .join(CONVERSATIONS_DIR)
            .join(SESSION);
        assert_eq!(
            std::fs::read_to_string(&written).unwrap(),
            CONVERSATION_BODY,
            "the conversation is where the CLI looks for it: {:?}",
            written
        );
    }

    /// A record that names files which cannot be written back — a path outside the CLI's
    /// conversation store — is an error, not a silent partial restore: the session says
    /// more than it can do, and the run stops before the first turn.
    #[tokio::test]
    async fn a_record_with_unwritable_files_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();

        let mut session = Session {
            messages: vec![Message::user("hi")],
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: record_state(SESSION, 1),
            }),
            ..Default::default()
        };
        // Point the record's file outside the store: the session file wrote it, so the
        // refusal is the answer, not a repair.
        session.provider_session.as_mut().unwrap().state[FILES_KEY][0][PATH_KEY] =
            serde_json::json!("../../elsewhere/conv");
        let error = client
            .resume_session(&mut session)
            .expect_err("a path out of the store is refused");
        assert!(
            error
                .to_string()
                .contains("not a path under the CLI's conversation store"),
            "{error}"
        );
    }

    /// A record whose store has no files either still resumes by id: the CLI looks the
    /// conversation up itself, and a store elsewhere or a conversation it cannot find is
    /// its answer, not a run that fails before its first turn.
    #[tokio::test]
    async fn a_record_without_files_resumes_by_id() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client.use_session_dir(&session_dir).unwrap();

        let mut session = Session {
            messages: vec![Message::user("hi")],
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: serde_json::json!({ CONVERSATION_KEY: SESSION, COVERS_KEY: 1 }),
            }),
            ..Default::default()
        };
        client.resume_session(&mut session).unwrap();

        let response = client
            .chat_completion("m", &session.messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let args: Vec<String> = recorded(dir.path(), ARGS)
            .split('\0')
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();
        assert_eq!(
            flag_value(&args, "--conversation"),
            Some(SESSION),
            "the id-only record still resumes: {args:?}"
        );
    }

    /// A run that ends before its first turn answers — the CLI failed, the ceiling ran
    /// out, or only an outside inference ran — still saves `session.json`, so the record
    /// put back at resume time must keep its files: a saved session carries the
    /// conversation it says it carries, whatever happened to the run that resumed it.
    #[tokio::test]
    async fn a_resumed_record_keeps_its_files_when_the_run_saves_before_any_turn() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client.use_session_dir(&session_dir).unwrap();

        let mut session = Session {
            messages: vec![Message::user("hi")],
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: record_state(SESSION, 1),
            }),
            ..Default::default()
        };
        client.resume_session(&mut session).unwrap();
        // No turn ran: what a run that dies here saves is what the record was handed back.
        client.keep_session_state(&mut session);

        let record = session.provider_state(NAME).expect("the record is saved");
        let files = record
            .get(FILES_KEY)
            .and_then(Value::as_array)
            .expect("the files survive in the saved record");
        assert_eq!(
            files.len(),
            1,
            "the saved record still carries the conversation"
        );
        let contents = BASE64_ENGINE
            .decode(files[0].get(CONTENTS_KEY).and_then(Value::as_str).unwrap())
            .unwrap();
        assert_eq!(contents, CONVERSATION_BODY.as_bytes());
    }

    /// The CLI left no file for the conversation it answered in: the session keeps the
    /// id-and-count record — the form written before #149 — and says why it carries no
    /// files. The record still resumes by id, on the CLI's own answer.
    #[tokio::test]
    async fn a_conversation_the_cli_left_no_file_for_keeps_the_id_alone() {
        let dir = tempfile::tempdir().unwrap();
        // A body that answers without running the store tail: the conversation store stays
        // empty, which is what a CLI filing conversations elsewhere looks like.
        let bare = dir.path().join("agy-bare");
        crate::infra::test_scripts::write(
            &bare,
            &format!(
                "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then printf '%s\\n' '{v}'; exit 0; fi\n{said}\n",
                v = VERSION,
                said = says(&[&answered_with("Hello")]),
            ),
        );
        let client = AntigravityClient::new(
            bare.to_string_lossy().into_owned(),
            Login::Secret(Credential {
                token: "oauth-test".to_string(),
                session: String::new(),
            }),
            None,
            Duration::from_secs(30),
        );
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();

        let messages = vec![Message::user("hi")];
        let response = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let mut session = session_after(&messages, response);
        client.keep_session_state(&mut session);

        let record = session.provider_state(NAME).expect("the id is still kept");
        assert_eq!(
            record.get(CONVERSATION_KEY).and_then(Value::as_str),
            Some(SESSION)
        );
        assert!(
            record
                .get(FILES_KEY)
                .and_then(Value::as_array)
                .map(|a| a.is_empty())
                .unwrap_or(true),
            "no file was collected, so the record carries none"
        );
    }

    /// A record whose store holds a directory named after the conversation — the layout the
    /// CLI uses for conversations with artifacts — is collected whole, files under it
    /// included.
    #[tokio::test]
    async fn a_conversation_kept_in_a_directory_is_collected_whole() {
        let dir = tempfile::tempdir().unwrap();
        let store = dir
            .path()
            .join("sessions")
            .join(SESSION_DIR_NAME)
            .join("home")
            .join(CONVERSATIONS_DIR)
            .join(SESSION);
        std::fs::create_dir_all(store.join(".system_generated/logs")).unwrap();
        std::fs::write(store.join("dbtrajectory.sqlite"), b"sqlite-bytes").unwrap();
        std::fs::write(
            store.join(".system_generated/logs/transcript.jsonl"),
            b"transcript-line\n",
        )
        .unwrap();
        // A bare stub that only prints the envelope: the store the test filled in the
        // directory layout is what the collection reads, so the stub must not write it.
        let bare = dir.path().join("agy-dir");
        crate::infra::test_scripts::write(
            &bare,
            &format!(
                "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then printf '%s\\n' '{v}'; exit 0; fi\n{said}\n",
                v = VERSION,
                said = says(&[&answered_with("Hello")]),
            ),
        );
        let client = AntigravityClient::new(
            bare.to_string_lossy().into_owned(),
            Login::Secret(Credential {
                token: "oauth-test".to_string(),
                session: String::new(),
            }),
            None,
            Duration::from_secs(30),
        );
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();

        let messages = vec![Message::user("hi")];
        let response = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let mut session = session_after(&messages, response);
        client.keep_session_state(&mut session);

        let record = session.provider_state(NAME).expect("the turn is recorded");
        let files = record
            .get(FILES_KEY)
            .and_then(Value::as_array)
            .expect("the files are recorded");
        let paths: Vec<&str> = files
            .iter()
            .filter_map(|f| f.get(PATH_KEY).and_then(Value::as_str))
            .collect();
        assert_eq!(
            paths.len(),
            2,
            "both files under the conversation's directory: {paths:?}"
        );
        assert!(
            paths.iter().any(|p| p.ends_with("dbtrajectory.sqlite")),
            "the sqlite file is carried: {paths:?}"
        );
        assert!(
            paths.iter().any(|p| p.ends_with("transcript.jsonl")),
            "the transcript under the directory is carried: {paths:?}"
        );
        // The bytes round-trip: base64 in the record, the file's bytes on disk.
        let sqlite = files
            .iter()
            .find(|f| {
                f.get(PATH_KEY)
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .ends_with("dbtrajectory.sqlite")
            })
            .unwrap();
        let bytes = BASE64_ENGINE
            .decode(sqlite.get(CONTENTS_KEY).and_then(Value::as_str).unwrap())
            .unwrap();
        assert_eq!(bytes, b"sqlite-bytes");
    }

    /// A store that cannot be read whole records the id alone and names the file it could
    /// not read: a record over part of a conversation claims the whole was carried.
    #[tokio::test]
    async fn a_store_that_cannot_be_read_whole_is_not_recorded_over() {
        let dir = tempfile::tempdir().unwrap();
        let store = dir
            .path()
            .join("sessions")
            .join(SESSION_DIR_NAME)
            .join("home")
            .join(CONVERSATIONS_DIR);
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(store.join(SESSION), b"sqlite-bytes").unwrap();
        // Make the file unreadable to this user; root ignores mode bits, so skip when
        // running as root (CI containers sometimes do).
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if unsafe { libc::geteuid() } == 0 {
                return;
            }
            std::fs::set_permissions(store.join(SESSION), std::fs::Permissions::from_mode(0o000))
                .unwrap();
        }
        // A bare stub: the store the test filled is what the collection reads, and a
        // readable store would have the stub's tail overwrite the mode the test set.
        let bare = dir.path().join("agy-unreadable");
        crate::infra::test_scripts::write(
            &bare,
            &format!(
                "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then printf '%s\\n' '{v}'; exit 0; fi\n{said}\n",
                v = VERSION,
                said = says(&[&answered_with("Hello")]),
            ),
        );
        let client = AntigravityClient::new(
            bare.to_string_lossy().into_owned(),
            Login::Secret(Credential {
                token: "oauth-test".to_string(),
                session: String::new(),
            }),
            None,
            Duration::from_secs(30),
        );
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();

        let messages = vec![Message::user("hi")];
        let response = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let mut session = session_after(&messages, response);
        client.keep_session_state(&mut session);

        let record = session.provider_state(NAME).expect("the id is kept");
        assert!(
            record
                .get(FILES_KEY)
                .and_then(Value::as_array)
                .map(|a| a.is_empty())
                .unwrap_or(true),
            "a store that cannot be read whole is not recorded over"
        );
    }

    /// A record in the id-and-count form — what this provider wrote before #149 — resumes
    /// when the session directory's home still holds the conversation: the files are taken
    /// from there, the migration claude-code makes for its transcript.
    #[tokio::test]
    async fn a_record_without_files_is_migrated_from_the_run_s_home() {
        let dir = tempfile::tempdir().unwrap();
        let session_dir = dir.path().join("sessions");
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client.use_session_dir(&session_dir).unwrap();
        // The session directory's home still holds the conversation: this is the store an
        // earlier run of the same session directory left behind.
        let store = session_dir
            .join(SESSION_DIR_NAME)
            .join("home")
            .join(CONVERSATIONS_DIR);
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(store.join(SESSION), CONVERSATION_BODY).unwrap();

        let mut session = Session {
            messages: vec![Message::user("hi")],
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: serde_json::json!({ CONVERSATION_KEY: SESSION, COVERS_KEY: 1 }),
            }),
            ..Default::default()
        };
        client.resume_session(&mut session).unwrap();

        let written = session_dir
            .join(SESSION_DIR_NAME)
            .join("home")
            .join(CONVERSATIONS_DIR)
            .join(SESSION);
        assert_eq!(
            std::fs::read_to_string(&written).unwrap(),
            CONVERSATION_BODY,
            "the conversation was taken from the run's home and written back under the home \
             the session uses: {:?}",
            written
        );
    }

    /// A record naming a path outside the CLI's home writes nothing there: the path comes
    /// out of a session file, which is another program's output.
    #[tokio::test]
    async fn a_record_path_outside_the_home_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();

        let mut session = Session {
            messages: vec![Message::user("hi")],
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: serde_json::json!({
                    CONVERSATION_KEY: SESSION,
                    COVERS_KEY: 1,
                    FILES_KEY: [{ PATH_KEY: "../../elsewhere/conv", CONTENTS_KEY: "x" }],
                }),
            }),
            ..Default::default()
        };
        let error = client
            .resume_session(&mut session)
            .expect_err("a path out of the home is refused");
        assert!(
            error
                .to_string()
                .contains("not a path under the CLI's conversation store"),
            "{error}"
        );
        assert!(
            !dir.path().join("elsewhere").exists(),
            "nothing is written outside the home"
        );
    }

    /// A session another provider appended to sends the tail, without resuming anything it
    /// did not write.
    #[tokio::test]
    async fn another_providers_record_is_not_read_or_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();

        let record = ProviderSession {
            provider: "claude-code".to_string(),
            state: serde_json::json!({ "session_id": "abc", "covers": 3, "transcript": "x" }),
        };
        let mut session = Session {
            messages: vec![Message::user("hi")],
            provider_session: Some(record),
            ..Default::default()
        };
        client
            .resume_session(&mut session)
            .expect("another provider's record is not this provider's to judge");

        client
            .chat_completion("m", &session.messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        assert!(
            !args_of(dir.path())
                .iter()
                .any(|arg| arg == "--conversation"),
            "nothing of another provider's is resumed"
        );
        let kept = session.provider_session.as_ref().expect("left in place");
        assert_eq!(kept.provider, "claude-code");
        assert_eq!(kept.state["session_id"], "abc");
    }

    /// A turn on a conversation shorter than the record describes is not resumed: the CLI
    ///'s conversation is not what these messages continue, so a new one starts from them.
    #[tokio::test]
    async fn a_turn_on_a_shorter_conversation_starts_a_new_conversation() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();

        let mut session = Session {
            messages: vec![Message::user("hi")],
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: record_state(SESSION, 5),
            }),
            ..Default::default()
        };
        client
            .resume_session(&mut session)
            .expect("the record is readable, if not usable");

        client
            .chat_completion("m", &session.messages, None, &HashMap::new())
            .await
            .expect("the stub answered");

        assert!(
            !args_of(dir.path())
                .iter()
                .any(|arg| arg == "--conversation"),
            "a conversation that no longer matches is not resumed"
        );
    }

    /// Compaction's inference is not a turn of the session: it neither resumes the
    /// conversation nor replaces the record with a summary's own.
    #[tokio::test]
    async fn an_inference_outside_the_session_leaves_the_record_alone() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();

        let messages = vec![Message::system("the system prompt"), Message::user("hi")];
        let response = client
            .chat_completion("m", &messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        let mut session = session_after(&messages, response);

        let mut on_delta = |_: &str| Ok(());
        client
            .chat_completion_outside_session("m", &messages, None, &HashMap::new(), &mut on_delta)
            .await
            .expect("the stub answered");
        assert!(
            !args_of(dir.path())
                .iter()
                .any(|arg| arg == "--conversation"),
            "an inference outside the session does not resume it"
        );

        client.keep_session_state(&mut session);
        let record = record_of(&session);
        assert_eq!(record[CONVERSATION_KEY], SESSION);
        assert_eq!(
            record[COVERS_KEY], 2,
            "the summary's answer did not become the conversation: {record}"
        );
    }

    /// A record that says it continues and cannot is an error, not a fresh conversation
    /// over the same history.
    #[tokio::test]
    async fn a_record_with_nothing_to_resume_from_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();

        let mut session = Session {
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: serde_json::json!({}),
            }),
            ..Default::default()
        };
        let error = client
            .resume_session(&mut session)
            .expect_err("there is nothing to resume from");
        assert!(error.to_string().contains("cannot be read"), "{error}");
    }

    /// A record with no session directory has nowhere the CLI's state could live, so the
    /// run refuses rather than passing an id for a conversation it cannot have.
    #[tokio::test]
    async fn a_record_with_no_session_directory_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let client = stub(dir.path(), &says(&[&answered_with("Hi")]));

        let mut session = Session {
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: serde_json::json!({ CONVERSATION_KEY: SESSION, COVERS_KEY: 1 }),
            }),
            ..Default::default()
        };
        let error = client
            .resume_session(&mut session)
            .expect_err("the CLI's state has nowhere to live");
        assert!(error.to_string().contains("--in-session"), "{error}");
    }

    /// An answer in a different conversation than the one resumed is recorded as the one
    /// the CLI used: the session must not keep naming a conversation nobody continued.
    #[tokio::test]
    async fn a_conversation_the_cli_did_not_continue_is_replaced_by_the_one_it_used() {
        let dir = tempfile::tempdir().unwrap();
        let other = "9ec58bfd-4d67-4f5e-83a5-9d907e9c6b1f";
        let client = stub(dir.path(), &says(&[&result_for(other)]));
        client
            .use_session_dir(&dir.path().join("sessions"))
            .unwrap();

        let messages = vec![Message::user("hi")];
        let mut session = Session {
            messages: messages.clone(),
            provider_session: Some(ProviderSession {
                provider: NAME.to_string(),
                state: record_state(SESSION, 1),
            }),
            ..Default::default()
        };
        client.resume_session(&mut session).unwrap();

        let response = client
            .chat_completion("m", &session.messages, None, &HashMap::new())
            .await
            .expect("the stub answered");
        session.messages.push(response.choices[0].message.clone());
        client.keep_session_state(&mut session);

        assert_eq!(record_of(&session)[CONVERSATION_KEY], other);
    }

    /// Two version strings, so the floor is a comparison rather than a shape.
    #[test]
    fn a_version_is_read_out_of_whatever_the_cli_prints() {
        assert_eq!(version_of("agy 1.5.14"), Some((1, 5, 14)));
        assert_eq!(version_of("1.1.8\n"), Some((1, 1, 8)));
        assert_eq!(
            version_of("antigravity-cli v0.9.0 (build 3)"),
            Some((0, 9, 0))
        );
        assert_eq!(version_of(""), None);
        assert_eq!(version_of("no numbers here"), None);
        assert_eq!(version_of("1.2"), None);
    }
}
