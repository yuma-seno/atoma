# Providers and credentials

A provider is where a completion goes and how that request authenticates. This page covers
choosing one, handing it a credential, and telling why a run could not. The rest of the
configuration (`atoma.toml`, precedence, timeouts) is in [configuration.md](configuration.md).

## Two ways in

| | OpenAI-compatible API key | CLI provider login |
| --- | --- | --- |
| Providers | `openai`, `openai-responses`, `openrouter`, `openrouter-responses`, `orcarouter`, `orcarouter-responses`, `anthropic`, `github-copilot` | `claude-code`, `antigravity`, `codex` |
| What runs | atoma calls an HTTP endpoint | atoma spawns the vendor's CLI (over ACP), one process per completion |
| Authenticates with | an API key in the environment | the login the CLI already has on this machine, or a secret you pass |
| Billed to | the API account, per token | the subscription behind the login (`codex` with `CODEX_API_KEY`: the OpenAI API account) |
| Pick it when | you have a key, or you run in CI and want the shortest setup | you have used `claude`, `agy` or `codex` yourself and want that subscription spent |

atoma does not ship the CLIs or their ACP adapters; install them by the vendor's instructions.
Getting a first run going is in [getting-started.md](getting-started.md).

## How a provider is chosen

```mermaid
flowchart TD
    A([run starts]) --> B{"agent definition<br/>has provider: ?"}
    B -- yes --> P([that provider])
    B -- no --> C{"ATOMA_PROVIDER<br/>set and non-empty?"}
    C -- yes --> P
    C -- no --> D{"how many provider<br/>credentials are set?"}
    D -- one --> Q([the provider that credential belongs to])
    D -- several --> E([error: names them all, choose with ATOMA_PROVIDER or provider:])
    D -- none --> F([error: set a credential or name a provider])
    P --> G{"unknown name?"}
    G -- yes --> H([error: lists valid names])
    G -- no --> I{"HTTP provider?"}
    I -- yes --> J{"credential set?"}
    J -- no --> K([error: names the variable to set])
    J -- yes --> L([run])
    I -- no, CLI --> M{"token passed?"}
    M -- yes --> L
    M -- no --> N["use the CLI's own login<br/>(the CLI decides if it is signed in)"]
    N --> L
```

Three things the diagram is easy to misread as:

- **Auto-detection never falls through to a CLI login.** It keys only on a credential in the
  environment. A run meant to use a login names the provider: `ATOMA_PROVIDER=codex`, or
  `provider: codex` in the agent definition. With no credential and no name, the run stops
  with an error that says so.
- **Ambiguity is an error, not a precedence.** Two credentials set means the run is refused
  with both names listed. Name the provider, or remove the credential the run should not use.
  The one exception is a vendor reached by two dialects: `openai` and `openai-responses` share
  `OPENAI_API_KEY` (as do the `openrouter` and `orcarouter` pairs), and auto-detection picks the
  chat-completions one. The Responses one has to be named.
- **Names are checked.** `ATOMA_PROVIDER` and `provider:` must be one of the provider names
  below; anything else fails listing the valid ones.

## The API providers

One credential, one endpoint, one variable that moves the endpoint:

| Provider | Credential | Default endpoint | Endpoint override |
| --- | --- | --- | --- |
| `openai` | `OPENAI_API_KEY` | `https://api.openai.com/v1` | `OPENAI_BASE_URL` |
| `openai-responses` | `OPENAI_API_KEY` | `https://api.openai.com/v1` | `OPENAI_BASE_URL` |
| `openrouter` | `OPENROUTER_API_KEY` | `https://openrouter.ai/api/v1` | `OPENROUTER_BASE_URL` |
| `openrouter-responses` | `OPENROUTER_API_KEY` | `https://openrouter.ai/api/v1` | `OPENROUTER_BASE_URL` |
| `orcarouter` | `ORCAROUTER_API_KEY` | `https://api.orcarouter.ai/v1` | `ORCAROUTER_BASE_URL` |
| `orcarouter-responses` | `ORCAROUTER_API_KEY` | `https://api.orcarouter.ai/v1` | `ORCAROUTER_BASE_URL` |
| `anthropic` | `ANTHROPIC_API_KEY` | `https://api.anthropic.com` | `ANTHROPIC_BASE_URL` |
| `github-copilot` | `ATOMA_COPILOT_TOKEN` | `https://api.githubcopilot.com` | `COPILOT_BASE_URL` |

- **Two dialects.** `openai` is chat completions; `openai-responses` is the Responses API.
  Each router serves both, so each has both names. The name is what appears in the run's log
  (`LLM provider: <name> (…) at <endpoint>`).
- **A provider with no row of its own.** Point `OPENAI_BASE_URL` at anything that speaks either
  dialect. The cost is that the log says `openai`, so where the run went is only visible in the
  environment.
- **`github-copilot`** also accepts `GITHUB_TOKEN` or `GH_TOKEN`. They take no part in
  auto-detection, because a run that talks to GitHub has one anyway and detecting Copilot from
  them would make every such run ambiguous. Select `github-copilot` by name to use them.
- **Attribution headers.** OpenRouter and OrcaRouter receive atoma's own application name and
  repository as attribution headers. They are fixed; who pays is the API key. Per-agent headers
  are `extra_headers` ([agents.md](agents.md)).

## The CLI providers

`claude-code`, `antigravity` and `codex` each run the vendor's CLI as a subprocess. If you have
signed in to one of them, that login is what a run uses: name the provider and nothing else is
needed. Passing a credential is for a run somewhere that login is not (CI, a container, a fresh
machine).

| Provider | Binary atoma runs | Binary override | Login it uses by default |
| --- | --- | --- | --- |
| `claude-code` | `claude-agent-acp` | `ATOMA_CLAUDE_ACP_BIN` (`ATOMA_CLAUDE_BIN` sets the `claude` executable, default `claude`) | `.credentials.json` in `$CLAUDE_CONFIG_DIR`, else `~/.claude/` |
| `antigravity` | `agy acp --stdio` | `ATOMA_ANTIGRAVITY_BIN` (default `agy`) | token files under `~/.gemini/antigravity-cli/` |
| `codex` | `codex-acp` | `ATOMA_CODEX_ACP_BIN` (`ATOMA_CODEX_BIN` sets the `codex` executable, default `codex`) | `auth.json` under `$CODEX_HOME`, else `~/.codex/` |

Every run gets an isolated home or config directory, so your personal `CLAUDE.md`, hooks,
plugins, `config.toml` and MCP servers do not leak into it. Only the credential file is copied
in, and a token the CLI refreshes is written back to the file it came from.

The working directory may be an untrusted checkout. `claude-code` asks its adapter to load no
filesystem settings, so the repository's `.claude/settings.json`, `.claude/settings.local.json`
and `CLAUDE.md` are not handed to the Claude Code session; the adapter itself still reads the two
settings files. `codex` records the working directory as untrusted, so a repository's own
`.codex/config.toml` is not loaded: the MCP servers it declares would run outside Atoma's bridge.
`antigravity` runs `agy` in an empty directory of its own, both as its process and as its
session, because `agy` otherwise runs the hooks in `.agents/hooks.json`, starts the MCP
servers in `.agents/mcp_config.json` and reads the `AGENTS.md` and `GEMINI.md` of the directory
it works in. Atoma's tools still work in the run's directory, and the model is told to use that
one rather than the empty directory `agy` names.

`agy` 1.6.7 counts every eager MCP tool definition against its customization token budget
(`customization-token-budget = 20000`, 3 bytes/token) and drops the largest tools without warning
when the total exceeds it. When serialized tool definitions exceed Atoma's conservative eager
budget (45,000 bytes), Atoma keeps the smallest tools eager across servers, omits servers with
zero eager tools, and exposes the remaining tools behind a small collision-free proxy endpoint
(`deferred`, or `deferred_2`, etc.) with `tool_search` and `tool_call`. `tool_call` takes a JSON
object string (`arguments_json`) instead of an untyped object schema so nested arguments pass
through `agy` intact, and routes execution through the same tool host, permission checks, hooks,
and image handling as eager tools. Overflow emits a `WARN` log with estimated size, budget,
eager/deferred counts, and deferred canonical names; an extra `WARN` is logged if even the proxy
alone exceeds the budget. Within budget, no proxy or `WARN` is added.

`codex` offers the model Atoma's tools and nothing of Codex's own. Codex grants most of its
built-in tools (`apply_patch`, sub-agents, a clock, and a JavaScript `exec` that the other tools
are nested inside) from its model catalog rather than from its settings, so each run first reads
the catalog Codex ships with, rewrites it to grant none of them, and hands it to the session. The
catalog is read with `codex-acp cli debug models --bundled`, or `codex debug models --bundled`
when `ATOMA_CODEX_BIN` is set; an adapter without that `cli` command stops the run with an error
naming the command. Codex still lists three tools that read MCP resources, and they reach only
Atoma's MCP servers.

A saved `claude-code` session resumes the CLI's own conversation only while the tool
definitions match the ones it was created with. When they differ, or the saved session does not
record them, the run starts a new CLI session from the session's messages.

`atoma validate --credentials-present <NAME>…` is the early check, and it counts these logins:
a login that is a file on this machine satisfies it. A login the platform keeps outside the
filesystem (the macOS Keychain, a keyring entry) is invisible to the check, which does not stop
the run itself.

### Passing a credential instead

| Provider | Variable | The value is | Produced by |
| --- | --- | --- | --- |
| `claude-code` | `CLAUDE_CODE_OAUTH_TOKEN` | a long-lived OAuth token for a Claude subscription | `claude setup-token` |
| `antigravity` | `ANTIGRAVITY_OAUTH_TOKEN_FILE` | the *contents* of the token file `agy` wrote | `AGY_CLI_FORCE_FILE_TOKEN_STORAGE=1 agy login` |
| `antigravity` | `ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE` | the *contents* of the session file beside it, when the login wrote a pair | the same login |
| `codex` | `CODEX_API_KEY` | an OpenAI API key | the OpenAI platform's API keys page |

Each variable is also what selects its provider when nothing names one.

**`claude-code`.** On a machine signed in with a Claude subscription, run `claude setup-token`,
and set `CLAUDE_CODE_OAUTH_TOKEN` to what it prints. The run points `CLAUDE_CONFIG_DIR` at a
directory of its own, so that token is what authenticates it and nothing on the machine is
spent by accident. `ANTHROPIC_API_KEY` is not a second way to do this: it belongs to
`anthropic`, and it is removed from the CLI's environment. A run holding both it and
`CLAUDE_CODE_OAUTH_TOKEN` is refused by auto-detection; name the provider if both must be
present.

**`antigravity`.** The token travels as a file's *contents*, not a path.

1. On the machine that has the login, run it with file storage forced:
   `AGY_CLI_FORCE_FILE_TOKEN_STORAGE=1 agy login` (add `--no-browser` on a machine with no
   browser).
2. Look at `~/.gemini/antigravity-cli/`. The login leaves either `antigravity-oauth-token`, or
   the pair `antigravity-oauth-token-unified` and `antigravity-oauth-token-unified-session`.
3. Put the token file's contents in `ANTIGRAVITY_OAUTH_TOKEN_FILE`. Which shape it was does not
   have to be recorded; the run writes the credential under every name a login uses.
4. For the pair, put the session file's contents in `ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE`. If
   that file is empty, leave the variable unset. Setting the session variable without
   `ANTIGRAVITY_OAUTH_TOKEN_FILE` is an error.

`GEMINI_API_KEY`, `GOOGLE_API_KEY`, `AGY_ADC_AUTH` and `GOOGLE_APPLICATION_CREDENTIALS` are not
substitutes; they bill a different account and are removed from the CLI's environment.
`ATOMA_ANTIGRAVITY_EFFORT` (`low`, `medium`, `high`, `xhigh` or `max`) pins a reasoning effort.

*Rotation.* `agy` rewrites the token file when it refreshes. A run given a secret cannot write
the secret back, so the next run starts from a token that no longer authenticates; repeat the
login and replace the secret. A run using the machine's own login has no such problem.

**`codex`.** `CODEX_API_KEY` holds an OpenAI API key, billed per token to that account. With a
key, nothing of a `codex login` is read: `CODEX_HOME` is a directory of the run's own. A
`codex login` session is a different account (a ChatGPT subscription) and is what the run uses
when no key is given. `OPENAI_API_KEY` is `openai`'s, not a second name for this: it is removed
from the CLI's environment, and a run holding both it and `CODEX_API_KEY` is ambiguous to
auto-detection.

### What a subprocess does not take

A CLI provider makes no HTTP completion request of its own, so `extra_body` and `extra_headers`
are refused by `atoma validate` on all three. atoma exposes its tool servers and `load_skill`
to the CLI through a loopback MCP bridge, and the CLI's own shell, file and web tools are
disabled, so [tools.md](tools.md) policy applies to a CLI provider as it does to an API one.

## Handing credentials to a run

By default credentials are read from the environment. `--credentials-file FILE` (global flag)
replaces that: the file, a flat `{"NAME": "value"}` JSON object, becomes the only source, the
environment is not consulted for credentials, and the file is removed as soon as it has been
read, before any tool server starts. The reason is that a value placed in a process's
environment stays readable through `/proc/<pid>/environ` for that process's lifetime, while a
file's exposure can be ended.

## When it fails

| What you see | Cause | Fix |
| --- | --- | --- |
| `No provider credential is set. Set one of …, or name a provider with ATOMA_PROVIDER` | no credential, no `ATOMA_PROVIDER`, no `provider:` | set the credential, or name the provider (required for a login-only CLI run) |
| `More than one provider credential is set (…)` | two or more credentials present | set `ATOMA_PROVIDER` or `provider:`, or remove the extra credential |
| `Unknown provider '…'. Valid values: …` | typo in `ATOMA_PROVIDER` or `provider:` | use a name from the lists above |
| `<VAR> is not set, and the <provider> provider authenticates with it` | the named provider has no credential | set `<VAR>`; for a CLI provider the message adds that signing in with the CLI works too |
| `ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE is set without ANTIGRAVITY_OAUTH_TOKEN_FILE` | only the session half was passed | set the token file as well |
| `the claude-code provider does not accept extra_headers` | `extra_headers` on a CLI provider | remove it |
| a CLI provider fails after starting | the CLI is not signed in, or the binary is missing | sign in with the CLI, or fix the `ATOMA_*_BIN` override; the CLI, not atoma, decides whether it is signed in |

More failures and their causes are in [troubleshooting.md](troubleshooting.md); the request
timeout and retries are in [configuration.md](configuration.md).
