pub mod anthropic;
pub mod antigravity;
pub mod claude_code;
pub mod codex;
pub mod copilot;
pub mod openai;
pub mod openai_responses;
pub(crate) mod shared;

use anyhow::{Context, Result};
use async_trait::async_trait;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use crate::domain::ports::LlmPort;
use crate::infra::credentials::Credentials;

pub use anthropic::AnthropicClient;
pub use antigravity::AntigravityClient;
pub use claude_code::ClaudeCodeClient;
pub use codex::CodexClient;
pub use copilot::CopilotClient;
pub use openai::OpenAIClient;
pub use openai_responses::OpenAIResponsesClient;

/// Ceiling on a single completion request, end to end.
///
/// This is a stall detector, not a generation budget: a provider that has not
/// finished in this long has almost always stopped responding altogether rather
/// than fallen behind. Raising it delays detection of exactly that case, so
/// prefer tuning `ATOMA_LLM_TIMEOUT` per model over changing this default.
const DEFAULT_LLM_TIMEOUT_SECS: u64 = 300;

/// Resolve the request timeout from a raw `ATOMA_LLM_TIMEOUT` value.
///
/// The rule lives in `infra::timeouts` now, because three other places read a timeout
/// from the environment and only this one trimmed its input or refused zero.
fn resolve_timeout_secs(raw: Option<&str>) -> u64 {
    crate::infra::timeouts::seconds_from(raw, DEFAULT_LLM_TIMEOUT_SECS)
}

/// The ceiling on one completion, resolved once for every kind of provider.
///
/// Read from the environment rather than passed down, because two providers need it at
/// two moments: an HTTP client is built with it, and a subprocess is bounded by it. A
/// second copy of `std::env::var` at either place would be a second rule about what a
/// blank or zero value means, and the two would eventually disagree about a ceiling
/// that is documented as one setting.
fn completion_ceiling() -> Duration {
    Duration::from_secs(resolve_timeout_secs(
        std::env::var("ATOMA_LLM_TIMEOUT").ok().as_deref(),
    ))
}

/// The user's own home, where a CLI the person signed in with keeps its login.
///
/// `HOME`, or `USERPROFILE` where Windows sets that instead. `None` when neither names a
/// directory: a run with no home has nowhere a CLI's login could be, and nothing is
/// looked for.
pub(crate) fn home_dir() -> Option<PathBuf> {
    ["HOME", "USERPROFILE"]
        .iter()
        .find_map(|name| {
            std::env::var(name)
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
        .map(PathBuf::from)
}

/// Everything Atoma knows about one provider.
///
/// One interface, one instance per provider, the instances in `PROVIDERS`. A provider
/// is added by adding a line there and removed by deleting one; nothing else in this
/// file names any provider in particular.
///
/// Two arrangements preceded this. Four constructors that each read their own
/// environment variable with their own default — which is how `github-copilot` came to
/// have no configurable endpoint with nothing saying whether that was deliberate, and
/// how one router's attribution headers came to be sent to every provider. Then a data
/// table with an enum that `build_llm_client` matched on, which put "which client does
/// this one build" back into shared control flow.
///
/// The defaults below are the whole of what is common: an endpoint is a default plus
/// the variable that moves it, and a credential is a name looked up with an error that
/// says which provider wanted it. Anything a provider does differently, it does in its
/// own implementation.
#[async_trait]
pub trait Provider: Sync + std::fmt::Debug {
    /// The name in `ATOMA_PROVIDER`, and in an agent definition's `provider:`.
    fn name(&self) -> &'static str;

    /// The credential this provider authenticates with.
    ///
    /// One provider, one name, which is what makes auto-detection an answer rather
    /// than a guess. `OPENAI_API_KEY` used to authenticate anything speaking OpenAI's
    /// dialect, OpenRouter included, so the name said nothing about where the key
    /// would be sent.
    fn credential(&self) -> &'static str;

    /// Where its requests go, unless an operator says otherwise.
    fn default_base_url(&self) -> &'static str;

    /// What says otherwise. Every provider has one; none is a special case.
    fn base_url_var(&self) -> &'static str;

    /// Headers this provider wants that no other should receive.
    ///
    /// On the trait rather than on one dialect's struct. It was a field on
    /// `ChatCompletions` alone, so `openrouter` was attributed and
    /// `openrouter-responses` was not -- picking the newer dialect dropped the run's
    /// identity, OpenRouter's dashboard stopped naming the app, and nothing failed or
    /// said so. Attribution is a property of who is being asked, not of which of two
    /// wire formats the asking uses.
    ///
    /// Empty for most, which is an answer rather than an omission: the generic client
    /// used to attach OpenRouter's headers unconditionally, so real OpenAI received
    /// `X-OpenRouter-Title` too.
    fn headers(&self) -> Vec<(String, String)> {
        Vec::new()
    }

    /// The wire format, for the log line and for tests.
    ///
    /// An endpoint alone leaves "is this host being asked for `/chat/completions` or
    /// `/responses`" unanswered, which is what an operator pointing a base URL at
    /// their own gateway needs to know.
    fn dialect(&self) -> &'static str;

    /// Whether requests reach this provider over HTTP.
    ///
    /// Every provider here does but the CLI ones — `claude-code`, `antigravity` and
    /// `codex` — which run a subprocess: for them `default_base_url` is the binary and `base_url_var` the
    /// variable that moves it. That is the same question the others answer — where does
    /// this go, and what moves it — but the answers are not both URLs, so the checks that
    /// hold HTTP providers to an `https://` default and a `*_BASE_URL` ask this first
    /// rather than interpreting the value.
    fn over_http(&self) -> bool {
        true
    }

    /// Whether a definition may hand this provider `extra_body` and `extra_headers`.
    ///
    /// Every provider here reads both. The CLI providers read neither —
    /// their request is an argv and a pipe — so a definition that set one would be
    /// silently ignored, and `validate` refuses it. On the trait rather than as a provider name in the
    /// validator, which is where the reserved keys and headers already live and for the
    /// same reason: a rule about one provider belongs to that provider.
    fn accepts_extra(&self) -> bool {
        true
    }

    /// Build the client. How this provider is reached is entirely in here.
    async fn connect(
        &self,
        http: reqwest::Client,
        credentials: &Credentials,
        agent_headers: &HashMap<String, String>,
    ) -> Result<Box<dyn LlmPort + Send + Sync>>;

    /// Every credential name this provider might read, not only the one it advertises.
    ///
    /// The two differ for exactly one reason and it matters: `credential` is what
    /// auto-detection keys on, and this is what has to be kept out of a tool server's
    /// environment. Copilot reads three names and advertises one, so a list built from
    /// `credential` alone would leave the other two inheritable — the failure just fixed
    /// for the router keys, one level down.
    ///
    /// Being read is not the same as being enough, which is what
    /// [`authenticating_credentials`](Self::authenticating_credentials) answers.
    fn credential_names(&self) -> Vec<&'static str> {
        vec![self.credential()]
    }

    /// The names any one of which means a run of this provider can authenticate.
    ///
    /// `credential_names` answers "what must not leak", and that is not the same list: a
    /// name a provider reads may be a second half of one login rather than a way in, and
    /// calling that one a credential turns `check_credentials` inside out — it would pass a
    /// run whose only name is the half that authenticates nothing. The default is every name
    /// the provider reads, which is right wherever the names are alternatives to each other
    /// rather than parts of one thing.
    fn authenticating_credentials(&self) -> Vec<&'static str> {
        self.credential_names()
    }

    /// The names whose presence selects this provider during credential auto-detection.
    ///
    /// Defaults to `[self.credential()]`. Providers with a second dedicated credential
    /// (such as `codex`'s `CODEX_AUTH_JSON`) override this so auto-detection finds them
    /// without opening up shared tokens like `GH_TOKEN` on `github-copilot`.
    fn detect_credentials(&self) -> Vec<&'static str> {
        vec![self.credential()]
    }

    /// Whether the CLI behind this provider has a login of its own that a run can use.
    ///
    /// False for every provider reached over HTTP: its credential is the only way in.
    /// True for a CLI provider whose login is a file this can see — the early check's
    /// answer, not a gate on a run. The CLI itself decides whether it is signed in, and a
    /// login the platform keeps outside the filesystem (a macOS keychain, say) is
    /// invisible here, so this may answer false for an environment a run would work in.
    fn local_login(&self) -> bool {
        false
    }

    /// The endpoint in effect: the default, or what the environment replaced it with.
    fn base_url(&self) -> String {
        std::env::var(self.base_url_var()).unwrap_or_else(|_| self.default_base_url().to_string())
    }

    /// The credential's value, or an error naming what to set and for whom.
    fn api_key(&self, credentials: &Credentials) -> Result<String> {
        credentials
            .get(self.credential())
            .with_context(|| missing_credential(self.credential(), self.name(), self.over_http()))
    }
}

/// A provider reached over OpenAI's chat-completions dialect.
///
/// Three providers are this and differ only in a name, a credential, a host and which
/// headers they read — so they are three instances rather than three implementations.
/// One that needed to do something differently would be its own type, the way
/// `Anthropic` and `GitHubCopilot` are.
#[derive(Debug)]
struct ChatCompletions {
    name: &'static str,
    credential: &'static str,
    default_base_url: &'static str,
    base_url_var: &'static str,
    /// Headers this provider wants that no other should receive.
    ///
    /// `no_headers` for most, which is an answer rather than an omission. The generic
    /// client used to attach OpenRouter's attribution headers unconditionally, so real
    /// OpenAI received `X-OpenRouter-Title` too.
    headers: fn() -> Vec<(String, String)>,
}

#[async_trait]
impl Provider for ChatCompletions {
    fn name(&self) -> &'static str {
        self.name
    }
    fn credential(&self) -> &'static str {
        self.credential
    }
    fn default_base_url(&self) -> &'static str {
        self.default_base_url
    }
    fn base_url_var(&self) -> &'static str {
        self.base_url_var
    }
    fn headers(&self) -> Vec<(String, String)> {
        (self.headers)()
    }
    fn dialect(&self) -> &'static str {
        "chat-completions"
    }

    async fn connect(
        &self,
        http: reqwest::Client,
        credentials: &Credentials,
        agent_headers: &HashMap<String, String>,
    ) -> Result<Box<dyn LlmPort + Send + Sync>> {
        Ok(Box::new(OpenAIClient::new(
            http,
            self.base_url(),
            self.api_key(credentials)?,
            merged_headers(self, agent_headers),
        )))
    }
}

/// A provider reached over OpenAI's Responses API.
///
/// Its own type rather than a flag on the one above, because what differs is a URL
/// path, a request shape and a response shape — code, not data.
#[derive(Debug)]
struct Responses {
    name: &'static str,
    credential: &'static str,
    default_base_url: &'static str,
    base_url_var: &'static str,
    /// See `Provider::headers`. Present here for the same reason it is present on
    /// `ChatCompletions`: the router behind this dialect still wants to be told who
    /// is asking.
    headers: fn() -> Vec<(String, String)>,
}

#[async_trait]
impl Provider for Responses {
    fn name(&self) -> &'static str {
        self.name
    }
    fn credential(&self) -> &'static str {
        self.credential
    }
    fn default_base_url(&self) -> &'static str {
        self.default_base_url
    }
    fn base_url_var(&self) -> &'static str {
        self.base_url_var
    }
    fn headers(&self) -> Vec<(String, String)> {
        (self.headers)()
    }
    fn dialect(&self) -> &'static str {
        "responses"
    }

    async fn connect(
        &self,
        http: reqwest::Client,
        credentials: &Credentials,
        agent_headers: &HashMap<String, String>,
    ) -> Result<Box<dyn LlmPort + Send + Sync>> {
        Ok(Box::new(OpenAIResponsesClient::new(
            http,
            self.base_url(),
            self.api_key(credentials)?,
            merged_headers(self, agent_headers),
        )))
    }
}

/// Anthropic, over its own Messages format.
#[derive(Debug)]
struct Anthropic;

#[async_trait]
impl Provider for Anthropic {
    fn name(&self) -> &'static str {
        "anthropic"
    }
    fn credential(&self) -> &'static str {
        "ANTHROPIC_API_KEY"
    }
    fn default_base_url(&self) -> &'static str {
        "https://api.anthropic.com"
    }
    fn base_url_var(&self) -> &'static str {
        "ANTHROPIC_BASE_URL"
    }
    fn dialect(&self) -> &'static str {
        "anthropic-messages"
    }

    async fn connect(
        &self,
        http: reqwest::Client,
        credentials: &Credentials,
        agent_headers: &HashMap<String, String>,
    ) -> Result<Box<dyn LlmPort + Send + Sync>> {
        Ok(Box::new(AnthropicClient::new(
            http,
            self.base_url(),
            self.api_key(credentials)?,
            merged_headers(self, agent_headers),
        )))
    }
}

/// Claude Code's CLI, run as a subprocess rather than reached over HTTP.
///
/// Its own type because almost everything about it is its own: there is no endpoint,
/// no request body and no header set. The adapter that runs the process is
/// [`claude_code::ClaudeCodeClient`].
///
/// It advertises `CLAUDE_CODE_OAUTH_TOKEN`, the subscription token the CLI reads, and
/// that is the one credential auto-detection can answer with here. `ANTHROPIC_API_KEY`
/// is `anthropic`'s and this provider never reads it: a subscription and an API account
/// are two ways to pay, and one credential name must not stand for both.
///
/// The token is optional. Without it the run hands the CLI no credential at all and the
/// CLI uses the login it already has on this machine — the same account a person signed
/// in with interactively — which is what makes this provider usable outside a CI job.
#[derive(Debug)]
struct ClaudeCode;

#[async_trait]
impl Provider for ClaudeCode {
    fn name(&self) -> &'static str {
        claude_code::NAME
    }

    /// The subscription token, and the only credential this provider reads.
    fn credential(&self) -> &'static str {
        claude_code::OAUTH_VAR
    }

    /// The binary, because a subprocess is where this provider's requests go.
    fn default_base_url(&self) -> &'static str {
        claude_code::DEFAULT_BINARY
    }

    fn base_url_var(&self) -> &'static str {
        claude_code::BINARY_VAR
    }

    fn dialect(&self) -> &'static str {
        "acp"
    }

    fn over_http(&self) -> bool {
        false
    }

    /// Neither, which `validate` refuses a definition for naming.
    fn accepts_extra(&self) -> bool {
        false
    }

    /// A blank `ATOMA_CLAUDE_BIN` is no override, which `base_url`'s default does not
    /// say on its own.
    fn base_url(&self) -> String {
        claude_code::binary_from(std::env::var(claude_code::BINARY_VAR).ok().as_deref())
    }

    /// Whether the CLI has a login under its own config directory that a run could use.
    fn local_login(&self) -> bool {
        claude_code::local_login()
    }

    async fn connect(
        &self,
        _http: reqwest::Client,
        credentials: &Credentials,
        agent_headers: &HashMap<String, String>,
    ) -> Result<Box<dyn LlmPort + Send + Sync>> {
        // `validate` refuses this too. Refused here as well, because `validate` is a
        // command somebody runs and a run is not a place it happened: a header that
        // reached no request would be the silently-dropped setting this provider's
        // two refusals exist to prevent.
        if !agent_headers.is_empty() {
            anyhow::bail!(
                "the claude-code provider does not accept extra_headers ({}): it runs a \
                 subprocess, so there is no request to put a header on.",
                agent_headers.keys().cloned().collect::<Vec<_>>().join(", ")
            );
        }
        Ok(Box::new(ClaudeCodeClient::new(
            self.base_url(),
            claude_code::auth(credentials),
            completion_ceiling(),
        )))
    }
}

/// Google Antigravity's CLI, run as a subprocess rather than reached over HTTP.
///
/// Its own type for the same reason as [`ClaudeCode`]: there is no endpoint, no request
/// body and no header set. The adapter that runs the process is
/// [`antigravity::AntigravityClient`].
///
/// It advertises `ANTIGRAVITY_OAUTH_TOKEN_FILE` — the contents of the OAuth token file an
/// interactive `agy` login writes — and that is the one credential auto-detection can
/// answer with here. `GEMINI_API_KEY` and ADC are another account's, and this provider
/// removes them from the child's environment rather than spending them. The session half of
/// a unified login is `ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE`: optional, empty when the run
/// has none, and kept out of tool servers like the token.
///
/// The token is optional. Without it the run looks for the login an interactive `agy`
/// left on this machine and copies it into the run's own home, so a person who has
/// signed in can select this provider with no secret at all.
#[derive(Debug)]
struct Antigravity;

#[async_trait]
impl Provider for Antigravity {
    fn name(&self) -> &'static str {
        antigravity::NAME
    }

    /// The subscription's token file, and the only credential this provider reads.
    fn credential(&self) -> &'static str {
        antigravity::TOKEN_VAR
    }

    /// Both halves of the login, so neither reaches a tool server's environment.
    ///
    /// The session file is not a credential auto-detection keys on — it is optional and may
    /// be empty — but it holds the same login's secrets, and a name left out of this list is
    /// a name a `shell` server can read out of its own environment.
    fn credential_names(&self) -> Vec<&'static str> {
        vec![antigravity::TOKEN_VAR, antigravity::SESSION_VAR]
    }

    /// The token alone: a session file with no token is a login with its other half missing,
    /// and a run holding only that one fails at the first completion rather than authenticating
    /// with it. `credential_from` refuses exactly this, and `check_credentials` has to agree
    /// with it.
    fn authenticating_credentials(&self) -> Vec<&'static str> {
        vec![antigravity::TOKEN_VAR]
    }

    /// The binary, because a subprocess is where this provider's requests go.
    fn default_base_url(&self) -> &'static str {
        antigravity::DEFAULT_BINARY
    }

    fn base_url_var(&self) -> &'static str {
        antigravity::BINARY_VAR
    }

    fn dialect(&self) -> &'static str {
        "acp"
    }

    fn over_http(&self) -> bool {
        false
    }

    /// Neither, which `validate` refuses a definition for naming.
    fn accepts_extra(&self) -> bool {
        false
    }

    /// A blank `ATOMA_ANTIGRAVITY_BIN` is no override, which `base_url`'s default does not
    /// say on its own.
    fn base_url(&self) -> String {
        antigravity::binary_from(std::env::var(antigravity::BINARY_VAR).ok().as_deref())
    }

    /// Whether the CLI has a login under the user's own home that a run could copy.
    fn local_login(&self) -> bool {
        antigravity::local_login()
    }

    async fn connect(
        &self,
        _http: reqwest::Client,
        credentials: &Credentials,
        agent_headers: &HashMap<String, String>,
    ) -> Result<Box<dyn LlmPort + Send + Sync>> {
        // Refused here as well as in `validate`, for the reason given on `ClaudeCode`:
        // reaching this with a header means a definition that skipped validation, and a
        // header that reaches no request is the silently-dropped setting this provider's
        // refusals exist to prevent.
        if !agent_headers.is_empty() {
            anyhow::bail!(
                "the antigravity provider does not accept extra_headers ({}): it runs a \
                 subprocess, so there is no request to put a header on.",
                agent_headers.keys().cloned().collect::<Vec<_>>().join(", ")
            );
        }
        Ok(Box::new(AntigravityClient::new(
            self.base_url(),
            antigravity::auth(credentials)?,
            antigravity::effort_from(std::env::var(antigravity::EFFORT_VAR).ok().as_deref())?,
            completion_ceiling(),
        )))
    }
}

/// OpenAI Codex's CLI, run as a subprocess rather than reached over HTTP.
///
/// Its own type for the same reason as [`ClaudeCode`]: there is no endpoint, no request body
/// and no header set. The adapter that runs the process is [`codex::CodexClient`].
///
/// It advertises `CODEX_API_KEY` — the key the CLI's non-interactive documentation gives for
/// CI — and that is the one credential auto-detection can answer with here.
/// `OPENAI_API_KEY` is `openai`'s and this provider removes it from the child's environment
/// rather than spending it, the way `claude-code` treats `ANTHROPIC_API_KEY`: an API account
/// reached over HTTP and a Codex CLI run are two accounts, and one name must not stand for
/// both.
///
/// The key is optional. Without it the run looks for the `codex login` session on this
/// machine and copies it into the run's own home, so a person signed in with the CLI can
/// select this provider and spend that account.
#[derive(Debug)]
struct Codex;

#[async_trait]
impl Provider for Codex {
    fn name(&self) -> &'static str {
        codex::NAME
    }

    /// The API key, advertised as the primary credential.
    fn credential(&self) -> &'static str {
        codex::API_KEY_VAR
    }

    /// Both the API key and the subscription `auth.json` secret: either authenticates a run
    /// and both must be kept out of tool server environments.
    fn credential_names(&self) -> Vec<&'static str> {
        vec![codex::API_KEY_VAR, codex::AUTH_JSON_VAR]
    }

    /// Both are dedicated to Codex, so either selects `codex` during auto-detection.
    fn detect_credentials(&self) -> Vec<&'static str> {
        vec![codex::API_KEY_VAR, codex::AUTH_JSON_VAR]
    }

    /// The binary, because a subprocess is where this provider's requests go.
    fn default_base_url(&self) -> &'static str {
        codex::DEFAULT_BINARY
    }

    fn base_url_var(&self) -> &'static str {
        codex::BINARY_VAR
    }

    fn dialect(&self) -> &'static str {
        "acp"
    }

    fn over_http(&self) -> bool {
        false
    }

    /// Neither, which `validate` refuses a definition for naming.
    fn accepts_extra(&self) -> bool {
        false
    }

    /// A blank `ATOMA_CODEX_BIN` is no override, which `base_url`'s default does not say on
    /// its own.
    fn base_url(&self) -> String {
        codex::binary_from(std::env::var(codex::BINARY_VAR).ok().as_deref())
    }

    /// Whether the user has a `codex login` session a run could copy.
    fn local_login(&self) -> bool {
        codex::local_login()
    }

    async fn connect(
        &self,
        _http: reqwest::Client,
        credentials: &Credentials,
        agent_headers: &HashMap<String, String>,
    ) -> Result<Box<dyn LlmPort + Send + Sync>> {
        // Refused here as well as in `validate`, for the reason given on `ClaudeCode`:
        // reaching this with a header means a definition that skipped validation, and a
        // header that reaches no request is the silently-dropped setting this provider's
        // refusals exist to prevent.
        if !agent_headers.is_empty() {
            anyhow::bail!(
                "the codex provider does not accept extra_headers ({}): it runs a subprocess, \
                 so there is no request to put a header on.",
                agent_headers.keys().cloned().collect::<Vec<_>>().join(", ")
            );
        }
        Ok(Box::new(CodexClient::new(
            self.base_url(),
            codex::auth(credentials)?,
            completion_ceiling(),
        )))
    }
}

/// GitHub Copilot: chat completions, reached with a token exchanged from a GitHub
/// credential.
///
/// Its own type because three of its rules are its own — the exchange, the four
/// headers its endpoint requires, and accepting a GitHub token under three names. All
/// three used to sit inside its client and its constructor, where they read as
/// exceptions to something rather than as this provider's own behaviour.
#[derive(Debug)]
struct GitHubCopilot;

/// What GitHub Copilot is told about the client asking.
///
/// A function rather than a literal inside `connect`, because one of these is a
/// contract and a test is the only thing that can watch it.
fn copilot_headers() -> Vec<(String, String)> {
    let pkg_id = format!("{}/{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    vec![
        // The executable, which is this one. These are a version statement and
        // nothing is gated on them.
        ("Editor-Version".to_string(), pkg_id.clone()),
        ("Editor-Plugin-Version".to_string(), pkg_id),
        // NOT a name for this application: `Copilot-Integration-Id` selects an API
        // contract, and with it which models the account may reach. It was
        // `atoma-cli`, which is not registered with GitHub, and an unregistered id
        // is not a smaller entitlement but an unknown one -- the failure it produces
        // is `The requested model is not supported`, on models that work elsewhere.
        //
        // `copilot-developer-cli` is the documented default for a client that has
        // not registered a branded id, which is this one. Measured by somebody with
        // a real token: 44 models under this id, 39 with `vscode-chat` and 39 with
        // the header absent. So it is also the widest catalogue available without
        // claiming to be a product we are not.
        //
        // Register `atoma` with GitHub and this becomes that instead. Until then,
        // naming ourselves here buys nothing and costs models.
        (
            "Copilot-Integration-Id".to_string(),
            "copilot-developer-cli".to_string(),
        ),
        (
            "Openai-Intent".to_string(),
            "conversation-panel".to_string(),
        ),
    ]
}
#[async_trait]
impl Provider for GitHubCopilot {
    fn name(&self) -> &'static str {
        "github-copilot"
    }

    /// The one name auto-detection may read.
    ///
    /// It accepts two more in `api_key`, and deliberately does not advertise them
    /// here: a run that talks to GitHub holds `GH_TOKEN` anyway, so detecting Copilot
    /// from that would make every such run ambiguous.
    fn credential(&self) -> &'static str {
        "ATOMA_COPILOT_TOKEN"
    }
    fn default_base_url(&self) -> &'static str {
        "https://api.githubcopilot.com"
    }
    fn base_url_var(&self) -> &'static str {
        "COPILOT_BASE_URL"
    }
    fn dialect(&self) -> &'static str {
        "copilot-chat"
    }

    /// All three, so the union that keeps credentials out of tool servers covers them.
    fn credential_names(&self) -> Vec<&'static str> {
        vec![self.credential(), "GITHUB_TOKEN", "GH_TOKEN"]
    }

    fn api_key(&self, credentials: &Credentials) -> Result<String> {
        credentials
            .get(self.credential())
            .or_else(|| credentials.get("GITHUB_TOKEN"))
            .or_else(|| credentials.get("GH_TOKEN"))
            .context(
                "ATOMA_COPILOT_TOKEN, GITHUB_TOKEN, or GH_TOKEN is required for the \
                 github-copilot provider",
            )
    }

    /// On the trait, so the reserved list can see them. They were built inside
    /// `connect`, where nothing could enumerate them -- and one of them decides
    /// which models the account may reach.
    fn headers(&self) -> Vec<(String, String)> {
        copilot_headers()
    }

    async fn connect(
        &self,
        http: reqwest::Client,
        credentials: &Credentials,
        agent_headers: &HashMap<String, String>,
    ) -> Result<Box<dyn LlmPort + Send + Sync>> {
        Ok(Box::new(
            CopilotClient::connect(
                http,
                self.base_url(),
                merged_headers(self, agent_headers),
                self.api_key(credentials)?,
            )
            .await?,
        ))
    }
}

/// A provider that asks for nothing beyond the credential.
fn no_headers() -> Vec<(String, String)> {
    Vec::new()
}

/// What this application calls itself, for a router that attributes requests.
///
/// From the package rather than from the environment. `ATOMA_APP_NAME` and
/// `ATOMA_APP_URL` used to override it -- the last of the settings that were all
/// read as environment variables in the first version, and the one the refactor that
/// moved endpoint and credential into the provider table left behind. Nothing set
/// them: the delivery template that runs this has no such configuration anywhere.
///
/// Fixed is also the more meaningful answer. The question is which application is
/// asking, and that is this one whoever deploys it; who is paying is the API key.
/// An override only let one application arrive under several names.
fn app_identity() -> (String, String) {
    (
        env!("CARGO_PKG_NAME").to_string(),
        env!("CARGO_PKG_REPOSITORY").to_string(),
    )
}

/// The two headers a router reads to attribute a request to an application.
///
/// Both routers in this table read exactly these, and they are the whole of what a
/// router needs: a name to show and a URL to link. Anything beyond them is one
/// vendor's own, and belongs to that vendor's function rather than to this one --
/// which is the shape the table already wanted, since sending a vendor's header to
/// somebody else is the mistake it was built to stop.
fn router_attribution() -> Vec<(String, String)> {
    let (name, url) = app_identity();
    vec![
        ("X-Title".to_string(), name),
        ("HTTP-Referer".to_string(), url),
    ]
}

/// OpenRouter's: the two above, and one of its own.
fn openrouter_attribution() -> Vec<(String, String)> {
    let (name, _) = app_identity();
    let mut headers = router_attribution();
    headers.push(("X-OpenRouter-Title".to_string(), name));
    headers
}

/// A provider's own headers, with the agent's added after them.
///
/// The agent's cannot displace a provider's: `validate` refuses a definition that
/// names one, so anything left here is a name Atoma does not set.
fn merged_headers(
    provider: &dyn Provider,
    agent_headers: &HashMap<String, String>,
) -> Vec<(String, String)> {
    let mut headers = provider.headers();
    headers.extend(
        agent_headers
            .iter()
            .map(|(name, value)| (name.clone(), value.clone())),
    );
    headers
}

/// The headers Atoma sets on a completion request itself, whatever the provider.
///
/// Authentication, the shape of the body, and the version of the API being spoken.
/// Each adapter writes these inline at the call, which is where they belong and also
/// where nothing can enumerate them -- so they are named once here, for the check
/// that keeps an agent from setting one.
const ALWAYS_SET_HEADERS: [&str; 4] = [
    "authorization",
    "content-type",
    "x-api-key",
    "anthropic-version",
];

/// Every header name an agent may not set, lowercased.
///
/// Built from the providers rather than written out a second time. `extra_body`'s
/// check reads `RESERVED_KEYS` from the adapters for the same reason: the copy that
/// was written by hand fell behind, and `validate` passed a definition two of the
/// three dialects quietly ignored.
///
/// What a provider sets is as load-bearing as authentication even where it looks
/// decorative. Copilot's `Copilot-Integration-Id` selects an API contract and with
/// it which models the account may reach -- an agent overriding it would not see a
/// rejected setting, it would see models disappear.
pub fn reserved_header_names() -> Vec<String> {
    let mut names: Vec<String> = ALWAYS_SET_HEADERS.iter().map(|n| n.to_string()).collect();
    for provider in PROVIDERS {
        for (name, _) in provider.headers() {
            names.push(name.to_lowercase());
        }
    }
    names.sort();
    names.dedup();
    names
}

/// Every provider Atoma speaks to. One line each.
///
/// `openai` means OpenAI. It used to default to `https://openrouter.ai/api/v1`, so the
/// name pointed somewhere other than it said, and the Responses client carried a
/// comment explaining that it had to keep the same wrong default or an OpenRouter key
/// would reach OpenAI and come back `401 invalid_api_key`. The routers have their own
/// names now, and each dialect they serve has one, so a run's log states where the
/// request went rather than leaving it to be inferred from a variable.
///
/// The `openai` pair is also how to reach a provider with no line of its own: point
/// `OPENAI_BASE_URL` at anything speaking either dialect.
static PROVIDERS: &[&dyn Provider] = &[
    &ChatCompletions {
        name: "openai",
        credential: "OPENAI_API_KEY",
        default_base_url: "https://api.openai.com/v1",
        base_url_var: "OPENAI_BASE_URL",
        headers: no_headers,
    },
    &Responses {
        name: "openai-responses",
        credential: "OPENAI_API_KEY",
        default_base_url: "https://api.openai.com/v1",
        base_url_var: "OPENAI_BASE_URL",
        headers: no_headers,
    },
    &ChatCompletions {
        name: "openrouter",
        credential: "OPENROUTER_API_KEY",
        default_base_url: "https://openrouter.ai/api/v1",
        base_url_var: "OPENROUTER_BASE_URL",
        headers: openrouter_attribution,
    },
    &Responses {
        name: "openrouter-responses",
        credential: "OPENROUTER_API_KEY",
        default_base_url: "https://openrouter.ai/api/v1",
        base_url_var: "OPENROUTER_BASE_URL",
        headers: openrouter_attribution,
    },
    &ChatCompletions {
        name: "orcarouter",
        credential: "ORCAROUTER_API_KEY",
        default_base_url: "https://api.orcarouter.ai/v1",
        base_url_var: "ORCAROUTER_BASE_URL",
        headers: router_attribution,
    },
    &Responses {
        name: "orcarouter-responses",
        credential: "ORCAROUTER_API_KEY",
        default_base_url: "https://api.orcarouter.ai/v1",
        base_url_var: "ORCAROUTER_BASE_URL",
        headers: router_attribution,
    },
    &Anthropic,
    &ClaudeCode,
    &Antigravity,
    &Codex,
    &GitHubCopilot,
];

/// The providers, as the CLI's help text describes them.
///
/// Rendered from the list rather than written a second time. `cli.rs` used to carry
/// its own copy of every provider's name, credential and endpoint variable — the same
/// facts, in the same crate, with nothing keeping them in step. A provider added here
/// silently went undocumented, and one renamed left the help naming something that no
/// longer existed.
pub fn describe_providers() -> String {
    let mut out = String::new();
    for provider in PROVIDERS {
        // A sentence either way, and no empty field: a subprocess has no endpoint, and
        // printing one would read as an unset default rather than as a different kind
        // of provider.
        let reached = if provider.over_http() {
            format!(
                "at {} unless {} says otherwise",
                provider.default_base_url(),
                provider.base_url_var()
            )
        } else {
            format!(
                "by running {} ({} overrides)",
                provider.base_url(),
                provider.base_url_var()
            )
        };
        // Wide enough for the longest credential name, so the name and the provider it
        // selects do not run together.
        out.push_str(&format!(
            "  {:<24} {} ({}) {}\n",
            provider.credential(),
            provider.name(),
            provider.dialect(),
            reached,
        ));
    }
    out
}

/// Every name a provider authenticates with.
///
/// Published because something else has to know it: the names a tool server must not
/// inherit are these plus the GitHub tokens, and that union used to be a second
/// hand-written list. It was already wrong -- `OPENROUTER_API_KEY` and
/// `ORCAROUTER_API_KEY` were added here and not there, so in environment mode a tool
/// server inherited them and could read a provider key straight out of its own
/// environment.
/// Whether a name is a provider this build knows.
///
/// For `atoma validate`, and deliberately nothing more than the name. A definition
/// naming a provider that does not exist and a credential that is not set are
/// different facts: only the first is a defect in the definition, and a check that
/// conflated them would fail every validation run, which have no credentials.
///
/// Goes through `by_name` rather than comparing against a list of its own, so the
/// error a pull request sees is the error the run would have produced -- including
/// the candidates, which is the part that makes it actionable.
pub fn check_provider_name(name: &str) -> Result<()> {
    by_name(PROVIDERS, name).map(|_| ())
}

/// Whether the named provider reads `extra_body` and `extra_headers`.
///
/// Goes through `by_name` for the same reason `check_provider_name` does: an unknown
/// name gets the error that lists the candidates rather than a second opinion.
pub fn provider_accepts_extra(name: &str) -> Result<bool> {
    by_name(PROVIDERS, name).map(|provider| provider.accepts_extra())
}

pub fn provider_credential_names() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = PROVIDERS
        .iter()
        .flat_map(|p| p.credential_names())
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// The provider names, for a message that has to list them.
fn provider_names() -> String {
    PROVIDERS
        .iter()
        .map(|p| p.name())
        .collect::<Vec<_>>()
        .join(", ")
}

/// What to say when the provider a run resolved to has no credential.
///
/// One place, because two callers need the same sentence: `api_key`, reached once a
/// run has already started, and `check_credentials`, whose whole purpose is to say it
/// before one does. Two copies would drift, and the copy a person reads is whichever
/// one they happened to hit.
fn credential_missing(provider: &dyn Provider) -> String {
    missing_credential(provider.credential(), provider.name(), provider.over_http())
}

/// The sentence itself, from the parts a caller already has.
///
/// A CLI provider gets one more way out than an endpoint: signing in with the CLI is a
/// login a run can use, so the message names it rather than sending that person to a
/// secret they may have no reason to hold.
fn missing_credential(credential: &str, provider: &str, over_http: bool) -> String {
    let way_in = if over_http {
        " Set it."
    } else {
        " Set it, or sign in with the CLI itself so the run uses that login."
    };
    format!(
        "{credential} is not set, and the {provider} provider authenticates with it.{way_in} \
         Or choose another provider with ATOMA_PROVIDER (one of: {}).",
        provider_names(),
    )
}

/// Whether `present` holds one of the names this provider authenticates with.
fn authenticated_by(provider: &dyn Provider, present: &[String]) -> bool {
    provider
        .authenticating_credentials()
        .iter()
        .any(|name| present.iter().any(|set| set.as_str() == *name))
}

/// Whether the credential this run needs is among the ones that are set.
///
/// Names, never values. `resolve_provider` already takes presence as a function
/// because that is all the decision needs, and this is the same decision asked one
/// step earlier -- before a runner has checked out, installed and started tool
/// servers, rather than after. So a caller can answer it holding no secret: a
/// workflow step can test whether a secret is empty without materialising it, and a
/// check that demanded the values would put them in the one step with no use for them.
///
/// Deliberately not part of `validate`. That command asks whether a definition is
/// correct and runs where no credential exists -- a pull request checking a file --
/// and `a_known_provider_passes_without_its_credential` fixes that judgement. This is
/// a different question, asked by whoever is about to run the definition.
///
/// `local_login` is that same "supply the answer" rule for the other half of the question:
/// whether a CLI provider is signed in on the machine this check is about. It comes in as
/// an argument rather than being read here, so this never consults the filesystem of
/// whatever host it happens to run on -- which is what makes the answer the caller's and
/// the tests independent of where they run.
pub fn check_credentials(
    provider_hint: Option<&str>,
    present: &[String],
    local_login: LocalLogins<'_>,
) -> Result<String> {
    let provider = credentials_checked(PROVIDERS, provider_hint, present, local_login)?;
    if let Some(matched) = provider
        .authenticating_credentials()
        .into_iter()
        .find(|name| present.iter().any(|set| set.as_str() == *name))
    {
        Ok(format!(
            "{} is set, and the {} provider authenticates with it",
            matched,
            provider.name()
        ))
    } else {
        Ok(format!(
            "no credential is set, and the {} provider will use the login its CLI already has",
            provider.name()
        ))
    }
}

/// Whether a provider's CLI is signed in on the machine this check is about.
///
/// Supplied rather than reached for, like `present` and for the same reason: the answer
/// belongs to the machine, and a check that looked it up itself could only be tested where
/// the test happens to run — passing on a developer's laptop and failing, or the reverse,
/// on a fresh runner. [`Provider::local_login`] is the answer for this process's machine.
pub type LocalLogins<'a> = &'a dyn Fn(&dyn Provider) -> bool;

/// The list is supplied rather than reached for, as everywhere else in this file.
fn credentials_checked<'a>(
    providers: &'a [&'a dyn Provider],
    provider_hint: Option<&str>,
    present: &[String],
    local_login: LocalLogins<'_>,
) -> Result<&'a dyn Provider> {
    // Resolution keys on the advertised name, which is what `detect` does and what the
    // auto-detection rule is written in terms of.
    let provider = resolve_provider(providers, provider_hint, |name| {
        present.iter().any(|set| set.as_str() == name)
    })?;

    // Satisfaction does not. `api_key` is what this is predicting, and for GitHub
    // Copilot that accepts `GITHUB_TOKEN` and `GH_TOKEN` as well as the name it
    // advertises -- so keying this on `credential()` alone refused a run that would
    // have authenticated perfectly well. Refusing a healthy run is the worse direction
    // for this check to be wrong in: the cost of not catching a missing credential is
    // one wasted runner, and the cost of this is a run that never starts.
    //
    // Found by reading what `api_key` accepts rather than what this function assumed it
    // accepted.
    //
    // `authenticating_credentials` rather than `credential_names`, because the other
    // direction of the same mistake is passing a run that cannot work: antigravity reads
    // the session half of its login, which cannot authenticate on its own.
    let matched_dedicated: Vec<&str> = provider
        .detect_credentials()
        .into_iter()
        .filter(|name| present.iter().any(|set| set.as_str() == *name))
        .collect();
    if matched_dedicated.len() > 1 {
        anyhow::bail!(
            "More than one credential is set for the {} provider ({}); remove one so which \
             account to bill is unambiguous.",
            provider.name(),
            matched_dedicated.join(", "),
        );
    }

    if authenticated_by(provider, present) {
        return Ok(provider);
    }
    // A CLI provider whose login is a file: no credential is needed at all, and the run
    // hands the CLI its own login instead. Refusing here would refuse exactly the run
    // this check exists to let through — one on a machine signed in with the CLI.
    if local_login(provider) {
        return Ok(provider);
    }
    // Named as the one to set, not as the list that would work: an adopter setting the
    // provider's own credential is right every time, and offering three names invites
    // the question of which.
    anyhow::bail!("{}", credential_missing(provider))
}

/// Which provider this run is for.
///
/// Takes the list, so a caller supplies it rather than this function reaching for a
/// global — and takes "is this credential present" as a function, because that is all
/// the decision needs.
///
/// Priority: the agent definition's `provider:`, then `ATOMA_PROVIDER`, then the
/// credential that is present.
fn resolve_provider<'a>(
    providers: &'a [&'a dyn Provider],
    provider_hint: Option<&str>,
    present: impl Fn(&str) -> bool,
) -> Result<&'a dyn Provider> {
    if let Some(name) = provider_hint {
        return by_name(providers, name);
    }
    if let Ok(name) = std::env::var("ATOMA_PROVIDER") {
        let name = name.trim();
        if !name.is_empty() {
            return by_name(providers, name);
        }
    }
    detect(providers, present)
}

fn by_name<'a>(providers: &'a [&'a dyn Provider], name: &str) -> Result<&'a dyn Provider> {
    providers
        .iter()
        .copied()
        .find(|p| p.name() == name)
        .with_context(|| {
            format!(
                "Unknown provider '{name}'. Valid values: {}",
                providers
                    .iter()
                    .map(|p| p.name())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
}

/// The provider whose credential is present.
///
/// Ambiguity is an error rather than a precedence, deliberately. The cascade this
/// replaces answered "openai" whenever `OPENAI_API_KEY` was set, no matter what else
/// was, so a repository that added a second provider's key got the first one silently
/// and found out from a 401 or a bill.
///
/// Two providers can share a credential — one vendor reached by two dialects — and
/// then the earlier line wins: the Responses one has to be asked for by name.
fn detect<'a>(
    providers: &'a [&'a dyn Provider],
    present: impl Fn(&str) -> bool,
) -> Result<&'a dyn Provider> {
    let mut found: Vec<(&'a dyn Provider, &'static str)> = Vec::new();
    for provider in providers.iter().copied() {
        for matched in provider
            .detect_credentials()
            .into_iter()
            .filter(|name| present(name))
        {
            if !found.iter().any(|(_, cred)| *cred == matched) {
                found.push((provider, matched));
            }
        }
    }

    match found.as_slice() {
        [] => {
            let cli: Vec<&str> = providers
                .iter()
                .filter(|p| !p.over_http())
                .map(|p| p.name())
                .collect();
            // A CLI provider needs no credential when the machine is signed in with it, so
            // the sentence has to say that rather than reading as "a secret or nothing".
            let local = if cli.is_empty() {
                String::new()
            } else {
                format!(
                    " A CLI provider ({}) needs no credential at all when its CLI is signed \
                     in: name it and the run uses that login.",
                    cli.join(", ")
                )
            };
            anyhow::bail!(
                "No provider credential is set. Set one of {}, or name a provider with \
                 ATOMA_PROVIDER (one of: {}).{local}",
                providers
                    .iter()
                    .flat_map(|p| p.detect_credentials())
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>()
                    .join(", "),
                providers
                    .iter()
                    .map(|p| p.name())
                    .collect::<Vec<_>>()
                    .join(", "),
            )
        }
        [(only, _)] => Ok(*only),
        several => anyhow::bail!(
            "More than one provider credential is set ({}), so which one to use is not decided by \
             the credentials. Name the provider with ATOMA_PROVIDER or the agent definition's \
             `provider:` field, or remove the credentials this run should not use.",
            several
                .iter()
                .map(|(_, cred)| *cred)
                .collect::<Vec<_>>()
                .join(", "),
        ),
    }
}

/// Build an `LlmPort` implementation for this run.
pub async fn build_llm_client(
    provider_hint: Option<&str>,
    credentials: &Credentials,
    agent_headers: &HashMap<String, String>,
) -> Result<Box<dyn LlmPort + Send + Sync>> {
    let ceiling = completion_ceiling();
    tracing::debug!("LLM request timeout: {}s", ceiling.as_secs());

    let http = reqwest::Client::builder()
        .timeout(ceiling)
        .user_agent(format!(
            "{}/{}",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION")
        ))
        .build()
        .context("Failed to create HTTP client")?;

    let provider = resolve_provider(PROVIDERS, provider_hint, |name| credentials.has(name))?;

    // All three together, because any one of them alone leaves the question the old
    // default made unanswerable. The name without the host is what hid an `openai`
    // that meant OpenRouter. The host without the dialect leaves "does this endpoint
    // serve /responses" to be guessed at.
    tracing::info!(
        "LLM provider: {} ({}) at {}",
        provider.name(),
        provider.dialect(),
        provider.base_url()
    );

    provider.connect(http, credentials, agent_headers).await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The list is built from the providers, so a provider that gains a header is
    /// covered without anyone remembering. These four are the fixed ones no provider
    /// declares, and Copilot's is the one that used to be invisible to this because
    /// it was assembled inside `connect`.
    #[test]
    fn every_header_atoma_sets_is_reserved() {
        let reserved = reserved_header_names();
        for name in [
            "authorization",
            "content-type",
            "x-api-key",
            "anthropic-version",
            "x-title",
            "http-referer",
            "x-openrouter-title",
            "copilot-integration-id",
        ] {
            assert!(reserved.iter().any(|r| r == name), "{name} is not reserved");
        }
    }

    /// Lowercased, because a header's name is not case-sensitive and the check that
    /// reads this compares against a lowercased name.
    #[test]
    fn the_reserved_names_are_lowercase_and_unique() {
        let reserved = reserved_header_names();
        for name in &reserved {
            assert_eq!(name, &name.to_lowercase(), "{name} is not lowercased");
        }
        let mut sorted = reserved.clone();
        sorted.dedup();
        assert_eq!(sorted.len(), reserved.len(), "a name is listed twice");
    }

    #[test]
    fn timeout_defaults_when_unset() {
        assert_eq!(resolve_timeout_secs(None), DEFAULT_LLM_TIMEOUT_SECS);
    }

    #[test]
    fn timeout_reads_an_explicit_value() {
        assert_eq!(resolve_timeout_secs(Some("900")), 900);
        assert_eq!(resolve_timeout_secs(Some("  120 ")), 120);
    }

    #[test]
    fn timeout_rejects_zero_and_garbage() {
        for raw in ["0", "", "abc", "-5", "12.5"] {
            assert_eq!(
                resolve_timeout_secs(Some(raw)),
                DEFAULT_LLM_TIMEOUT_SECS,
                "{raw:?} should fall back to the default"
            );
        }
    }

    /// A line per provider is only an improvement if the lines cannot contradict each
    /// other, so what every provider must answer the same way is checked here.
    ///
    /// Two answers are not the same question for a provider that is not reached over
    /// HTTP: the CLI providers run a binary, so what they answer is where that binary is —
    /// a command name `PATH` resolves, or an absolute path a deployment pinned — and what
    /// moves it is not a `*_BASE_URL`. Each kind is held to its own shape rather than both
    /// to one, and neither branch is skipped.
    #[test]
    fn every_provider_answers_the_same_questions() {
        for provider in PROVIDERS {
            assert!(!provider.name().is_empty());
            assert!(!provider.credential().is_empty());
            assert!(!provider.dialect().is_empty());
            if provider.over_http() {
                assert!(
                    provider.default_base_url().starts_with("https://"),
                    "{} points at {}",
                    provider.name(),
                    provider.default_base_url()
                );
                assert!(
                    provider.base_url_var().ends_with("_BASE_URL"),
                    "{} moves its endpoint with {}",
                    provider.name(),
                    provider.base_url_var()
                );
            } else {
                assert!(
                    !provider.base_url().is_empty() && !provider.base_url().starts_with("http"),
                    "{} is not reached over HTTP and its binary is not named either: {}",
                    provider.name(),
                    provider.base_url()
                );
                assert!(
                    !provider.base_url_var().is_empty(),
                    "{} can be moved by nothing",
                    provider.name()
                );
            }
        }

        let names: std::collections::BTreeSet<_> = PROVIDERS.iter().map(|p| p.name()).collect();
        assert_eq!(names.len(), PROVIDERS.len(), "two lines share a name");
    }

    /// One vendor reached two ways has to be reached at one place. When the two
    /// clients' defaults drifted apart, an OpenRouter key went to OpenAI and came back
    /// `401 invalid_api_key` — which reads like a bad secret and was a bad default.
    ///
    /// Among the providers reached over HTTP: the CLI providers are the ones that are not,
    /// and each advertises its own credential rather than an endpoint's API key.
    #[test]
    fn providers_sharing_a_credential_agree_on_where_it_is_sent() {
        for a in PROVIDERS.iter().filter(|p| p.over_http()) {
            for b in PROVIDERS.iter().filter(|p| p.over_http()) {
                if a.credential() == b.credential() {
                    assert_eq!(
                        a.default_base_url(),
                        b.default_base_url(),
                        "{} and {} share {} but not an endpoint",
                        a.name(),
                        b.name(),
                        a.credential()
                    );
                    assert_eq!(
                        a.base_url_var(),
                        b.base_url_var(),
                        "{} and {} share {} but not the variable that moves it",
                        a.name(),
                        b.name(),
                        a.credential()
                    );
                }
            }
        }
    }

    /// The bug this whole arrangement is about: `openai` pointed at OpenRouter.
    #[test]
    fn openai_means_openai_and_the_routers_have_their_own_names() {
        assert_eq!(
            by_name(PROVIDERS, "openai").unwrap().default_base_url(),
            "https://api.openai.com/v1"
        );
        assert_eq!(
            by_name(PROVIDERS, "openrouter").unwrap().default_base_url(),
            "https://openrouter.ai/api/v1"
        );
        assert_eq!(
            by_name(PROVIDERS, "orcarouter").unwrap().default_base_url(),
            "https://api.orcarouter.ai/v1"
        );
    }

    /// Both routers serve both dialects, and each combination is its own line rather
    /// than a base URL somebody has to know about.
    #[test]
    fn each_router_offers_both_dialects_under_its_own_name() {
        for (chat, responses) in [
            ("openrouter", "openrouter-responses"),
            ("orcarouter", "orcarouter-responses"),
        ] {
            let a = by_name(PROVIDERS, chat).unwrap();
            let b = by_name(PROVIDERS, responses).unwrap();
            assert_eq!(a.dialect(), "chat-completions");
            assert_eq!(b.dialect(), "responses");
            assert_eq!(a.credential(), b.credential());
            assert_eq!(a.default_base_url(), b.default_base_url());
        }
    }

    #[test]
    fn an_unknown_name_lists_the_known_ones() {
        let error = by_name(PROVIDERS, "openai-compatible")
            .unwrap_err()
            .to_string();
        assert!(error.contains("openrouter"), "{error}");
        assert!(error.contains("orcarouter"), "{error}");
    }

    #[test]
    fn one_credential_decides() {
        let provider = detect(PROVIDERS, |name| name == "ORCAROUTER_API_KEY").unwrap();
        assert_eq!(provider.name(), "orcarouter");
    }

    /// Two providers share `OPENAI_API_KEY`; the chat dialect is the one you get
    /// without asking, and `openai-responses` has to be named.
    #[test]
    fn the_shared_credential_resolves_to_the_chat_dialect() {
        let provider = detect(PROVIDERS, |name| name == "OPENAI_API_KEY").unwrap();
        assert_eq!(provider.name(), "openai");
        assert_eq!(provider.dialect(), "chat-completions");
    }

    #[test]
    fn two_credentials_are_an_error_rather_than_a_precedence() {
        let error = detect(PROVIDERS, |name| {
            matches!(name, "OPENAI_API_KEY" | "ANTHROPIC_API_KEY")
        })
        .unwrap_err()
        .to_string();
        assert!(error.contains("OPENAI_API_KEY"), "{error}");
        assert!(error.contains("ANTHROPIC_API_KEY"), "{error}");
        assert!(error.contains("ATOMA_PROVIDER"), "{error}");
    }

    #[test]
    fn no_credential_says_what_to_set() {
        let error = detect(PROVIDERS, |_| false).unwrap_err().to_string();
        assert!(error.contains("OPENROUTER_API_KEY"), "{error}");
        assert!(error.contains("ANTHROPIC_API_KEY"), "{error}");
    }

    /// A hint beats both the environment and the credentials, because it comes from
    /// the agent definition: an agent that names its provider means it.
    #[test]
    fn a_hint_wins() {
        let provider = resolve_provider(PROVIDERS, Some("anthropic"), |_| true).unwrap();
        assert_eq!(provider.name(), "anthropic");
    }

    /// The list is a parameter, so a caller can supply its own. Nothing in the
    /// resolution logic knows which providers exist.
    #[test]
    fn the_provider_list_is_supplied_not_reached_for() {
        static ONLY_ONE: &[&dyn Provider] = &[&Anthropic];

        assert_eq!(
            detect(ONLY_ONE, |name| name == "ANTHROPIC_API_KEY")
                .unwrap()
                .name(),
            "anthropic"
        );
        let error = by_name(ONLY_ONE, "openrouter").unwrap_err().to_string();
        assert!(error.contains("Valid values: anthropic"), "{error}");
    }

    /// The help text is generated, so this checks the rendering rather than a second
    /// copy of the facts: every provider has to appear in it, with the two names an
    /// operator has to type.
    #[test]
    fn the_help_text_describes_every_provider() {
        let help = describe_providers();
        for provider in PROVIDERS {
            assert!(
                help.contains(provider.name()),
                "{} is missing from the help",
                provider.name()
            );
            assert!(help.contains(provider.credential()), "{}", provider.name());
            assert!(
                help.contains(provider.base_url_var()),
                "{}",
                provider.name()
            );
        }
    }

    /// `claude-code` and `anthropic` are two accounts with two names: the OAuth token
    /// resolves to the CLI, the API key to the API, and a run holding both is the
    /// ambiguity that has to be named rather than guessed.
    #[test]
    fn claude_code_is_a_provider_the_oauth_token_selects() {
        assert!(describe_providers().contains("claude-code"));
        assert!(check_provider_name("claude-code").is_ok());

        let detected = detect(PROVIDERS, |name| name == "CLAUDE_CODE_OAUTH_TOKEN").expect("one");
        assert_eq!(detected.name(), "claude-code");

        let api_key = detect(PROVIDERS, |name| name == "ANTHROPIC_API_KEY").expect("one");
        assert_eq!(api_key.name(), "anthropic");

        let error = detect(PROVIDERS, |name| {
            matches!(name, "CLAUDE_CODE_OAUTH_TOKEN" | "ANTHROPIC_API_KEY")
        })
        .unwrap_err()
        .to_string();
        assert!(error.contains("CLAUDE_CODE_OAUTH_TOKEN"), "{error}");
        assert!(error.contains("ANTHROPIC_API_KEY"), "{error}");

        // One credential, and it is still stripped from tool servers like every other.
        let provider = by_name(PROVIDERS, "claude-code").expect("claude-code");
        assert_eq!(provider.credential_names(), vec!["CLAUDE_CODE_OAUTH_TOKEN"]);
        assert!(provider_credential_names().contains(&"CLAUDE_CODE_OAUTH_TOKEN"));
    }

    /// The early check asks the same question of the same one credential: a run whose
    /// only secret is the OAuth token passes, and one holding just the API key is told
    /// which name to set rather than offered the key as an alternative.
    #[test]
    fn claude_code_is_checked_against_the_oauth_token() {
        let oauth = vec!["CLAUDE_CODE_OAUTH_TOKEN".to_string()];
        let message =
            check_credentials(Some("claude-code"), &oauth, &no_login).expect("the one it reads");
        assert!(message.contains("CLAUDE_CODE_OAUTH_TOKEN"), "{message}");

        let api_key = vec!["ANTHROPIC_API_KEY".to_string()];
        let error = check_credentials(Some("claude-code"), &api_key, &no_login)
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            missing_credential("CLAUDE_CODE_OAUTH_TOKEN", "claude-code", false)
        );
    }

    /// `antigravity` is `claude-code`'s shape with its own credential: the token file's
    /// name selects it, no API key is a second name for the same provider, and it is a
    /// subprocess rather than an endpoint.
    #[test]
    fn antigravity_is_a_provider_the_token_file_selects() {
        assert!(describe_providers().contains("antigravity"));
        assert!(check_provider_name("antigravity").is_ok());

        let detected =
            detect(PROVIDERS, |name| name == "ANTIGRAVITY_OAUTH_TOKEN_FILE").expect("one provider");
        assert_eq!(detected.name(), "antigravity");

        // Holding the API key as well does not make it ambiguous: this provider does not
        // read that name, so only one provider is selected.
        let detected = detect(PROVIDERS, |name| {
            matches!(name, "ANTIGRAVITY_OAUTH_TOKEN_FILE" | "GEMINI_API_KEY")
        })
        .expect("one provider");
        assert_eq!(detected.name(), "antigravity");

        let provider = by_name(PROVIDERS, "antigravity").expect("antigravity");
        assert_eq!(
            provider.credential_names(),
            vec![
                "ANTIGRAVITY_OAUTH_TOKEN_FILE",
                "ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE"
            ],
            "the advertised name, and the optional session half of the same login kept out of \
             every tool server"
        );
        assert!(!provider.over_http());
        assert!(!provider.accepts_extra());
        assert_eq!(provider.base_url_var(), "ATOMA_ANTIGRAVITY_BIN");
        assert!(provider_credential_names().contains(&"ANTIGRAVITY_OAUTH_TOKEN_FILE"));
    }

    /// The session half is stripped like the token and authenticates like nothing: a run
    /// holding only it is a login with a file missing, which `credential_from` refuses at
    /// connect and `check_credentials` refuses before the runner starts. The two lists answer
    /// different questions — what must not leak, and what makes a run possible — and neither
    /// one implies the other.
    #[test]
    fn the_antigravity_session_half_is_not_a_credential_on_its_own() {
        let provider = by_name(PROVIDERS, "antigravity").expect("antigravity");
        assert_eq!(
            provider.authenticating_credentials(),
            vec!["ANTIGRAVITY_OAUTH_TOKEN_FILE"],
            "the session file is half of a login, not a way in"
        );
        assert!(
            provider
                .credential_names()
                .contains(&"ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE"),
            "and it is still stripped from every tool server"
        );

        let session_only = vec!["ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE".to_string()];
        let error = check_credentials(Some("antigravity"), &session_only, &no_login)
            .expect_err("the session half alone authenticates nothing");
        assert!(
            error.to_string().contains("ANTIGRAVITY_OAUTH_TOKEN_FILE"),
            "the name to set is the token's, not the one that was present: {error}"
        );

        let token = vec!["ANTIGRAVITY_OAUTH_TOKEN_FILE".to_string()];
        let message =
            check_credentials(Some("antigravity"), &token, &no_login).expect("the token is one");
        assert!(
            message.contains("ANTIGRAVITY_OAUTH_TOKEN_FILE"),
            "{message}"
        );
    }

    /// The connect-time half of the `extra_headers` refusal: a definition that skipped
    /// validation still gets told, rather than having the header dropped.
    #[tokio::test]
    async fn antigravity_refuses_extra_headers_at_connect() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("credentials.json");
        std::fs::write(&path, r#"{"ANTIGRAVITY_OAUTH_TOKEN_FILE": "token"}"#).unwrap();
        let credentials = Credentials::from_file(&path).unwrap();

        let mut headers = HashMap::new();
        headers.insert("X-Test".to_string(), "something".to_string());
        let refused = Antigravity
            .connect(reqwest::Client::new(), &credentials, &headers)
            .await;
        let Err(error) = refused else {
            panic!("a subprocess has no request to put a header on")
        };
        assert!(error.to_string().contains("extra_headers"), "{error}");

        // And with no header it connects, taking the token the definition's provider reads.
        Antigravity
            .connect(reqwest::Client::new(), &credentials, &HashMap::new())
            .await
            .expect("the token is present");
    }

    /// `codex` is `claude-code`'s shape again with its own credential: the CLI's API key
    /// selects it, `OPENAI_API_KEY` is `openai`'s rather than a second name for this
    /// provider, and it is a subprocess rather than an endpoint.
    #[test]
    fn codex_is_a_provider_the_api_key_selects() {
        assert!(describe_providers().contains("codex"));
        assert!(check_provider_name("codex").is_ok());

        let detected = detect(PROVIDERS, |name| name == "CODEX_API_KEY").expect("one provider");
        assert_eq!(detected.name(), "codex");

        let detected = detect(PROVIDERS, |name| name == "OPENAI_API_KEY").expect("one provider");
        assert_eq!(
            detected.name(),
            "openai",
            "the endpoint's key is the endpoint's provider, not the CLI's"
        );

        // Two accounts, two names: a run holding both is the ambiguity that has to be named
        // rather than guessed, exactly as it is for `claude-code` and `anthropic`.
        let error = detect(PROVIDERS, |name| {
            matches!(name, "CODEX_API_KEY" | "OPENAI_API_KEY")
        })
        .unwrap_err()
        .to_string();
        assert!(error.contains("CODEX_API_KEY"), "{error}");
        assert!(error.contains("OPENAI_API_KEY"), "{error}");

        let provider = by_name(PROVIDERS, "codex").expect("codex");
        assert_eq!(provider.credential(), "CODEX_API_KEY");
        assert_eq!(
            provider.credential_names(),
            vec!["CODEX_API_KEY", "CODEX_AUTH_JSON"],
            "both Codex credentials are stripped from every tool server"
        );
        assert!(!provider.over_http());
        assert!(!provider.accepts_extra());
        assert_eq!(provider.base_url_var(), "ATOMA_CODEX_BIN");
        assert_eq!(provider.dialect(), "acp");
        assert!(provider_credential_names().contains(&"CODEX_API_KEY"));
        assert!(provider_credential_names().contains(&"CODEX_AUTH_JSON"));

        let detected = detect(PROVIDERS, |name| name == "CODEX_AUTH_JSON").expect("one provider");
        assert_eq!(detected.name(), "codex");

        // Holding both Codex credentials is an ambiguity error so billing mode is never silent.
        let error = detect(PROVIDERS, |name| {
            matches!(name, "CODEX_API_KEY" | "CODEX_AUTH_JSON")
        })
        .unwrap_err()
        .to_string();
        assert!(error.contains("CODEX_API_KEY"), "{error}");
        assert!(error.contains("CODEX_AUTH_JSON"), "{error}");

        let error = detect(PROVIDERS, |name| {
            matches!(name, "CODEX_AUTH_JSON" | "OPENAI_API_KEY")
        })
        .unwrap_err()
        .to_string();
        assert!(error.contains("CODEX_AUTH_JSON"), "{error}");
        assert!(error.contains("OPENAI_API_KEY"), "{error}");
    }

    /// The early check asks the same question of the same one credential: a run whose only
    /// secret is the Codex key or auth.json passes, both together are rejected as ambiguous,
    /// and one holding just the endpoint's key is told which name to set.
    #[test]
    fn codex_is_checked_against_its_own_key() {
        let key = vec!["CODEX_API_KEY".to_string()];
        let message = check_credentials(Some("codex"), &key, &no_login).expect("the one it reads");
        assert!(message.contains("CODEX_API_KEY"), "{message}");

        let auth_json = vec!["CODEX_AUTH_JSON".to_string()];
        let message = check_credentials(Some("codex"), &auth_json, &no_login)
            .expect("subscription auth.json satisfies codex");
        assert!(message.contains("CODEX_AUTH_JSON"), "{message}");

        let both = vec!["CODEX_API_KEY".to_string(), "CODEX_AUTH_JSON".to_string()];
        let error = check_credentials(Some("codex"), &both, &no_login)
            .unwrap_err()
            .to_string();
        assert!(error.contains("CODEX_API_KEY"), "{error}");
        assert!(error.contains("CODEX_AUTH_JSON"), "{error}");

        let endpoint = vec!["OPENAI_API_KEY".to_string()];
        let error = check_credentials(Some("codex"), &endpoint, &no_login)
            .unwrap_err()
            .to_string();
        assert_eq!(error, missing_credential("CODEX_API_KEY", "codex", false));
    }

    /// The connect-time half of the `extra_headers` refusal: a definition that skipped
    /// validation still gets told, rather than having the header dropped.
    #[tokio::test]
    async fn codex_refuses_extra_headers_at_connect() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("credentials.json");
        std::fs::write(&path, r#"{"CODEX_API_KEY": "sk-test"}"#).unwrap();
        let credentials = Credentials::from_file(&path).unwrap();

        let mut headers = HashMap::new();
        headers.insert("X-Test".to_string(), "something".to_string());
        let refused = Codex
            .connect(reqwest::Client::new(), &credentials, &headers)
            .await;
        let Err(error) = refused else {
            panic!("a subprocess has no request to put a header on")
        };
        assert!(error.to_string().contains("extra_headers"), "{error}");

        // And with no header it connects, taking the key the definition's provider reads.
        Codex
            .connect(reqwest::Client::new(), &credentials, &HashMap::new())
            .await
            .expect("the key is present");
    }

    /// The union that keeps provider keys out of tool servers is built from this, so
    /// a provider added above is covered without anyone remembering a second list.
    /// The check a runner makes before it installs anything.
    ///
    /// Names go in and a provider comes out; no value is passed and none is returned.
    /// The caller is a workflow step that can say whether a secret is empty without
    /// materialising it, and it would have no other use for the value.
    #[test]
    fn a_present_credential_passes_the_early_check() {
        let present = vec!["ORCAROUTER_API_KEY".to_string()];
        let provider =
            credentials_checked(PROVIDERS, Some("orcarouter-responses"), &present, &no_login)
                .expect("the credential it names is present");
        assert_eq!(provider.name(), "orcarouter-responses");
        assert_eq!(provider.credential(), "ORCAROUTER_API_KEY");
    }

    /// A provider that takes more than one name is satisfied by any of them.
    ///
    /// Copilot advertises `ATOMA_COPILOT_TOKEN` and `api_key` also accepts
    /// `GITHUB_TOKEN` and `GH_TOKEN`. Keying this check on the advertised name alone
    /// refused a run that would have authenticated -- the wrong direction to be wrong
    /// in, since the cost of missing a real absence is one wasted runner and the cost
    /// of this is a run that never starts.
    #[test]
    fn a_provider_that_takes_several_names_is_satisfied_by_any_of_them() {
        let provider = by_name(PROVIDERS, "github-copilot").expect("github-copilot");
        // The premise: it accepts more than it advertises.
        assert!(provider.credential_names().len() > 1);

        for name in provider.credential_names() {
            let present = vec![name.to_string()];
            credentials_checked(PROVIDERS, Some("github-copilot"), &present, &no_login)
                .unwrap_or_else(|e| panic!("{name} should satisfy github-copilot: {e}"));
        }
    }

    /// And is still refused by none of them, naming the one to set rather than the
    /// three that would work.
    #[test]
    fn a_provider_with_none_of_its_names_is_refused_by_the_one_it_advertises() {
        let present = vec!["OPENAI_API_KEY".to_string()];
        let error = credentials_checked(PROVIDERS, Some("github-copilot"), &present, &no_login)
            .unwrap_err()
            .to_string();
        let provider = by_name(PROVIDERS, "github-copilot").expect("github-copilot");
        assert!(error.contains(provider.credential()), "{error}");
    }

    /// The whole point: the name to add, before a runner is spent finding out.
    ///
    /// Asserted against `credential_missing` rather than against a quoted sentence,
    /// because the property that matters is that this is the SAME sentence a run
    /// produces. A person who has seen one has to recognise the other, and a copy here
    /// would pass this test while drifting from what the run says.
    #[test]
    fn a_missing_credential_names_the_secret_to_add() {
        let present = vec!["OPENAI_API_KEY".to_string()];
        let error =
            credentials_checked(PROVIDERS, Some("orcarouter-responses"), &present, &no_login)
                .unwrap_err()
                .to_string();
        assert_eq!(
            error,
            missing_credential("ORCAROUTER_API_KEY", "orcarouter-responses", true)
        );
        assert!(error.contains("ORCAROUTER_API_KEY"), "{error}");
    }

    /// Detection is not re-tested here: the early check reaches it through
    /// `resolve_provider`, which is the run's own function, and the tests above cover
    /// what it answers for none and for several. Re-testing it through this door would
    /// read `ATOMA_PROVIDER` from the environment, which is what those tests avoid by
    /// calling `detect` directly.
    #[test]
    fn the_early_check_carries_no_credential_value_in_its_answer() {
        let present = vec!["ANTHROPIC_API_KEY".to_string()];
        let message = check_credentials(Some("anthropic"), &present, &no_login).expect("present");
        assert!(message.contains("ANTHROPIC_API_KEY"), "{message}");
        // The name, and nothing that could be a value: this string is printed.
        assert!(!message.contains("sk-"), "{message}");
    }
    /// A CLI provider with no credential is still equipped when the CLI itself is signed in:
    /// the early check passes it, because the run it is about to start works. A provider
    /// reached over HTTP has no login of its own, and its sentence never suggests one.
    #[test]
    fn a_local_login_satisfies_the_early_check() {
        let signed_in = LocalCli {
            logged_in: true,
            over_http: false,
        };
        let signed_out = LocalCli {
            logged_in: false,
            over_http: false,
        };
        let endpoint = LocalCli {
            logged_in: false,
            over_http: true,
        };
        let none: &[String] = &[];

        credentials_checked(&[&signed_in], Some("local-cli"), none, &|p| p.local_login())
            .expect("a machine signed in with the CLI is equipped");

        let error = credentials_checked(&[&signed_out], Some("local-cli"), none, &|p| {
            p.local_login()
        })
        .unwrap_err()
        .to_string();
        assert!(error.contains("LOCAL_CLI_TOKEN"), "{error}");
        assert!(
            error.contains("sign in with the CLI itself"),
            "a CLI provider is told the other way in: {error}"
        );

        let error =
            credentials_checked(&[&endpoint], Some("local-cli"), none, &|p| p.local_login())
                .unwrap_err()
                .to_string();
        assert!(
            !error.contains("sign in with the CLI itself"),
            "an endpoint has no login to suggest: {error}"
        );
    }

    /// A provider that is not in the registry, for the two properties only a real provider
    /// can have and which no shipped provider should acquire just to be tested.
    /// The answer for a machine where no CLI is signed in: what these tests are, since a
    /// developer's laptop or a runner may be either.
    fn no_login(_provider: &dyn Provider) -> bool {
        false
    }

    #[derive(Debug)]
    struct LocalCli {
        logged_in: bool,
        over_http: bool,
    }

    #[async_trait]
    impl Provider for LocalCli {
        fn name(&self) -> &'static str {
            "local-cli"
        }

        fn credential(&self) -> &'static str {
            "LOCAL_CLI_TOKEN"
        }

        fn default_base_url(&self) -> &'static str {
            if self.over_http {
                "https://local.example.com/v1"
            } else {
                "local-cli"
            }
        }

        fn base_url_var(&self) -> &'static str {
            "ATOMA_LOCAL_CLI_BIN"
        }

        fn dialect(&self) -> &'static str {
            "local-cli"
        }

        fn over_http(&self) -> bool {
            self.over_http
        }

        fn local_login(&self) -> bool {
            self.logged_in
        }

        async fn connect(
            &self,
            _http: reqwest::Client,
            _credentials: &Credentials,
            _agent_headers: &HashMap<String, String>,
        ) -> Result<Box<dyn LlmPort + Send + Sync>> {
            unreachable!("a fixture no run reaches")
        }
    }

    #[test]
    fn every_provider_credential_is_published() {
        let names = provider_credential_names();
        for provider in PROVIDERS {
            assert!(
                names.contains(&provider.credential()),
                "{} authenticates with {}, which nothing would strip",
                provider.name(),
                provider.credential()
            );
        }
        assert!(names.contains(&"OPENROUTER_API_KEY"), "{names:?}");
        assert!(names.contains(&"ORCAROUTER_API_KEY"), "{names:?}");
    }

    /// A provider that READS a name it does not advertise has to publish it anyway, or
    /// the union that strips credentials from tool servers leaves it inheritable.
    /// Copilot is the one that does this, and it did.
    #[test]
    fn a_credential_a_provider_only_falls_back_to_is_still_published() {
        let names = provider_credential_names();
        for name in ["ATOMA_COPILOT_TOKEN", "GITHUB_TOKEN", "GH_TOKEN"] {
            assert!(names.contains(&name), "{name} is missing from {names:?}");
        }
    }

    /// Extra headers belong to the provider that reads them, not to the dialect it
    /// shares with everyone else. The generic client used to send
    /// `X-OpenRouter-Title` to real OpenAI for exactly that reason.
    #[test]
    fn attribution_headers_reach_only_the_providers_that_asked() {
        assert!(no_headers().is_empty());

        for name in ["openai", "openai-responses", "anthropic"] {
            let provider = by_name(PROVIDERS, name).expect(name);
            assert!(provider.headers().is_empty(), "{name}");
        }

        // Copilot declares three of its own. They are not attribution -- one of them
        // selects which models the account may reach -- and they are on the trait so
        // that the reserved list can see them. Before that they were assembled inside
        // its `connect`, where this assertion read as "it sends none".
        let copilot = by_name(PROVIDERS, "github-copilot").expect("github-copilot");
        let copilot_names: Vec<String> = copilot.headers().into_iter().map(|(n, _)| n).collect();
        assert!(
            copilot_names.contains(&"Copilot-Integration-Id".to_string()),
            "{copilot_names:?}"
        );
        for attribution in ["X-Title", "HTTP-Referer", "X-OpenRouter-Title"] {
            assert!(
                !copilot_names.iter().any(|n| n == attribution),
                "{attribution} reached a provider that did not ask for it"
            );
        }

        let names: Vec<String> = openrouter_attribution()
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert!(
            names.contains(&"X-OpenRouter-Title".to_string()),
            "{names:?}"
        );
        assert!(names.contains(&"HTTP-Referer".to_string()), "{names:?}");
    }

    /// The Copilot integration id is a contract, and a test is the only thing watching it.
    ///
    /// Nothing fails when this value is wrong. The account reaches fewer models, or one,
    /// with `The requested model is not supported` on the rest -- an error that reads as
    /// the model being unavailable rather than as the request being routed somewhere
    /// narrower. It was `atoma-cli`, which nothing had registered, for however long.
    ///
    /// The assertion is the reasoning rather than the string: this client has no
    /// registered branded id, so it sends the documented default for clients that have
    /// none. Registering one makes this test the place that says so.
    #[test]
    fn copilot_sends_the_documented_default_integration_id() {
        let headers = copilot_headers();
        let integration = headers
            .iter()
            .find(|(name, _)| name == "Copilot-Integration-Id")
            .expect("Copilot-Integration-Id is sent");
        assert_eq!(integration.1, "copilot-developer-cli");

        // The version headers state the executable and are not the contract.
        for name in ["Editor-Version", "Editor-Plugin-Version"] {
            let value = headers
                .iter()
                .find(|(header, _)| header == name)
                .map(|(_, value)| value.as_str())
                .unwrap_or_default();
            assert!(value.starts_with(env!("CARGO_PKG_NAME")), "{name}: {value}");
        }
    }
    /// What every router reads, and what only one of them does.
    ///
    /// `X-Title` and `HTTP-Referer` are the convention; `X-OpenRouter-Title` is
    /// OpenRouter's own. Giving the second router all three would repeat, one table row
    /// over, the mistake of sending a vendor's header to somebody who never asked.
    #[test]
    fn a_vendors_own_header_goes_only_to_that_vendor() {
        let shared: Vec<String> = router_attribution()
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert_eq!(shared, vec!["X-Title", "HTTP-Referer"]);

        for name in ["orcarouter", "orcarouter-responses"] {
            let sent: Vec<String> = by_name(PROVIDERS, name)
                .expect(name)
                .headers()
                .into_iter()
                .map(|(header, _)| header)
                .collect();
            assert_eq!(sent, shared, "{name}");
        }
    }

    /// The two dialects of one provider are attributed the same.
    ///
    /// `headers` was a field on the chat-completions struct alone, so `openrouter`
    /// was attributed and `openrouter-responses` was not. Choosing the newer dialect
    /// dropped the run's identity -- no error, no log line, just an empty App column
    /// on the router's dashboard, which is the kind of thing found weeks later by
    /// somebody wondering where their requests went.
    #[test]
    fn a_dialect_pair_is_attributed_the_same() {
        let (chat, responses) = ("openrouter", "openrouter-responses");
        let one = by_name(PROVIDERS, chat).expect(chat);
        let other = by_name(PROVIDERS, responses).expect(responses);
        assert_eq!(one.headers(), other.headers(), "{chat} vs {responses}");
        assert!(!one.headers().is_empty(), "{chat}");
    }
}
