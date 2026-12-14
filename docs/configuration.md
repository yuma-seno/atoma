# Configuration

Atoma resolves runtime settings from CLI flags, `atoma.toml`, and hard defaults.

## Generate `atoma.toml`

```bash
atoma init > atoma.toml
```

If you are running from source:

```bash
cargo run -- init > atoma.toml
```

Atoma discovers `atoma.toml` from the current directory upward through ancestor directories.

## Precedence rules

Run settings precedence (high to low):

1. CLI argument
2. selected profile in `atoma.toml`
3. `[defaults]` in `atoma.toml`
4. hard-coded default

Environment variable values loaded from config follow:

1. existing process environment
2. `[profile.<name>.env]`
3. top-level `[env]`

At runtime, config-defined env values are only injected when that key is not already set in the process.

## What a tool server does not inherit

A tool server atoma starts inherits this process's environment **minus the names atoma
treats as credentials**. It is not `env_clear()`: a server needs `PATH` to find its
interpreter and `HOME` for its caches, and an allowlist of what a runtime needs is
wrong the first time somebody adds a server written in another language.

Two things make up that list, and neither is written out by hand:

1. **Every provider credential this build knows** — including the names a provider
   only falls back to, such as `GITHUB_TOKEN` and `GH_TOKEN` for `github-copilot`.
   Adding a provider covers its names automatically, and the list is the whole
   provider table rather than the provider this run resolved to, so a name is
   stripped whichever provider is in use.
2. **Whatever `protect_env` names.** atoma cannot know your secrets — GitLab's
   `CI_JOB_TOKEN`, a Slack bot token, an in-house credential named after an in-house
   system — so it takes them as values instead of guessing:

```toml
protect_env = ["CI_JOB_TOKEN", "SLACK_BOT_TOKEN"]
```

The key is **top-level**, above any `[table]` header. A bare key written below one
belongs to that table and would do nothing. It is deliberately not per-profile: a
name protected under one profile and inherited under another is the kind of
difference nobody notices until it has leaked, so this is a floor for the whole
project rather than a run setting.

The removal happens before a server's own `env` is applied, so a server that
legitimately needs one of them names it in its own `env` in the tools file and gets
it back — for that one server and no other. See
[tools-and-skills.md](tools-and-skills.md).

In `--credentials-file` mode this is mostly moot, because none of these are in
atoma's environment to begin with. It earns its place when atoma is run by hand with
the secrets exported.

## Provider selection

Provider resolution order:

1. `provider:` in agent frontmatter
2. `ATOMA_PROVIDER` environment variable
3. auto-detection

One provider, one credential where it has one, one endpoint or binary, and one variable
that moves it:

| Provider | Credential | Endpoint | Override |
| --- | --- | --- | --- |
| `openai` | `OPENAI_API_KEY` | `https://api.openai.com/v1` | `OPENAI_BASE_URL` |
| `openai-responses` | `OPENAI_API_KEY` | `https://api.openai.com/v1` | `OPENAI_BASE_URL` |
| `openrouter` | `OPENROUTER_API_KEY` | `https://openrouter.ai/api/v1` | `OPENROUTER_BASE_URL` |
| `openrouter-responses` | `OPENROUTER_API_KEY` | `https://openrouter.ai/api/v1` | `OPENROUTER_BASE_URL` |
| `orcarouter` | `ORCAROUTER_API_KEY` | `https://api.orcarouter.ai/v1` | `ORCAROUTER_BASE_URL` |
| `orcarouter-responses` | `ORCAROUTER_API_KEY` | `https://api.orcarouter.ai/v1` | `ORCAROUTER_BASE_URL` |
| `anthropic` | `ANTHROPIC_API_KEY` | `https://api.anthropic.com` | `ANTHROPIC_BASE_URL` |
| `github-copilot` | `ATOMA_COPILOT_TOKEN` | `https://api.githubcopilot.com` | `COPILOT_BASE_URL` |
| `claude-code` | `CLAUDE_CODE_OAUTH_TOKEN` (optional) | `claude-agent-acp` over ACP (a subprocess) | `ATOMA_CLAUDE_ACP_BIN` (`ATOMA_CLAUDE_BIN`) |
| `antigravity` | `ANTIGRAVITY_OAUTH_TOKEN_FILE` (optional) | `agy acp --stdio` over ACP (a subprocess) | `ATOMA_ANTIGRAVITY_BIN` |
| `codex` | `CODEX_API_KEY` (optional) | `codex-acp` over ACP (a subprocess) | `ATOMA_CODEX_ACP_BIN` (`ATOMA_CODEX_BIN`) |

The last three rows are a CLI subprocess rather than an endpoint, and their credential is
optional: with none set, a run of that provider uses the login the CLI already has on this
machine. That is the ordinary case for someone who has used the CLI, and passing a secret is
what a machine without a login needs. [provider-credentials.md](provider-credentials.md) has
both procedures — what to run, what it leaves on disk, and which secret takes which part of
it. The rest of this section is what atoma does with the credential once it has one.

`openai` and `openai-responses` are one vendor reached two ways — chat completions
and the Responses API — so they share a credential and an endpoint. That pair is also
how to reach a provider with no row of its own: point `OPENAI_BASE_URL` at anything
that speaks either dialect. What you give up by doing that instead of using a named
provider is that the run's log says `openai`, so where it went is only visible in the
environment.

Each router serves both dialects, so each combination has a name. That is what puts
the destination in a run's log: `openai-responses` with `OPENAI_BASE_URL` pointed at a
router logs `openai-responses`, and only the environment says where it went.

**Auto-detection is by credential.** Exactly one present selects that provider; two
present is an error naming both, because which to use is not something the
credentials decide — name it with `ATOMA_PROVIDER` or the agent's `provider:`, or
remove the one this run should not use. When a credential serves more than one row — a
vendor reached by two dialects — the chat-completions one wins, and the Responses one
has to be asked for by name.

`github-copilot` also accepts `GITHUB_TOKEN` or `GH_TOKEN`, and those deliberately
take no part in auto-detection: a run that talks to GitHub has one anyway, so
detecting Copilot from them would make every such run ambiguous. Select
`github-copilot` explicitly to use them.

`claude-code`, `antigravity`, and `codex` all speak the Agent Client Protocol (**ACP**) to
local subprocesses (`claude-agent-acp`, `agy acp --stdio`, and `codex-acp`). Because Atoma
acts as the ACP client and exposes every tool server — plus built-in `load_skill` — through
Atoma's own loopback HTTP MCP bridge (`http://127.0.0.1:<port>` protected by a per-run
Bearer token), all three providers share **full rule parity** with the API providers:

- **Built-in & external tools:** `load_skill` runs through `/mcp/builtin`, and every external
  server runs as `/mcp/s/<server>` (preserving clean tool names without synthetic double
  prefixes inside Atoma's policy host). Built-in CLI tools (shell/file/web tools) are disabled
  by session configuration and fail-closed rejected by Atoma's `session/request_permission`
  handler.
- **Process confinement & credentials:** Atoma spawns every MCP server itself, stripping
  unrelated environment variables and injecting only each server's declared `credentials`.
- **Hooks & output limits:** `tool_denylist`, `tool_allowlist`, `before_tool`, `after_tool`,
  `max_output_chars`, `request_timeout_secs`, `guess_severity_from_output`, `vision: false`
  image withholding, and `_meta.session_ends` execute identically inside Atoma's runner host.
- **Context budget & compaction:** When `context_limit` is configured, ACP context usage is
  monitored per turn, `before_compaction` hooks run, and Atoma summarizes & opens a fresh
  session cleanly without delegating compaction to the CLI.
- **No `extra_body` or `extra_headers`:** A subprocess does not call an HTTP completion API
  directly, so `atoma validate` refuses both fields on `claude-code`, `antigravity`, and
  `codex`.

### `claude-code`

`claude-code` spawns `claude-agent-acp` (`ATOMA_CLAUDE_ACP_BIN`, with `ATOMA_CLAUDE_BIN`
setting `CLAUDE_CODE_EXECUTABLE`) in an isolated temporary home and `CLAUDE_CONFIG_DIR`. Its
credential is `CLAUDE_CODE_OAUTH_TOKEN` (the subscription token `claude setup-token` produces;
auto-detection never reads `ANTHROPIC_API_KEY`). With no token set, Atoma copies only your
local `.credentials.json` (if present) into the isolated `CLAUDE_CONFIG_DIR` so personal
`CLAUDE.md`, hooks, plugins, and user MCP servers stay isolated. Auto-compaction is disabled
(`DISABLE_COMPACT=1`, `DISABLE_AUTO_COMPACT=1`) so Atoma manages `context_limit` and
`before_compaction`.

**Session continuation.** Each turn persists the ACP session state in `session.json` under
`provider_session`:

```json
"provider_session": {
  "provider": "claude-code",
  "state": {
    "session_id": "3f6b1a3e-…",
    "covers": 42,
    "transcript_path": ".claude-config/projects/…/3f6b1a3e-….jsonl",
    "transcript": "{\"type\":\"user\",…}\n{…}\n"
  }
}
```

On `--in-session`, Atoma restores the transcript into the isolated home, calls ACP
`session/load` / `session/resume`, and sends only messages appended after `covers` (falling
back with a warning to a fresh session over the full history if compacted or if resume is
rejected by the adapter).

### `antigravity`

`antigravity` spawns `agy acp --stdio` (`ATOMA_ANTIGRAVITY_BIN`) in an isolated temporary
`HOME`. Its credential is `ANTIGRAVITY_OAUTH_TOKEN_FILE` (plus optional
`ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE`), or a copy of your local files under
`~/.gemini/antigravity-cli/` with rotated tokens written back on shutdown. Set
`ATOMA_ANTIGRAVITY_EFFORT` (`low`, `medium`, `high`, `xhigh`, or `max`) to pin a reasoning
effort via ACP `session/set_config_option`. Atoma clears `GEMINI_API_KEY`, `GOOGLE_API_KEY`,
`AGY_ADC_AUTH`, and `GOOGLE_APPLICATION_CREDENTIALS` from the subprocess environment unless
explicitly passed as allowed credentials.

```json
"provider_session": {
  "provider": "antigravity",
  "state": {
    "conversation_id": "055a398f-…",
    "covers": 42,
    "conversation_files": [
      { "path": ".gemini/antigravity-cli/conversations/055a398f-…", "contents": "…" }
    ]
  }
}
```

`conversation_files` travel base64-encoded inside `session.json` so resumed runs on any
machine recreate `~/.gemini/antigravity-cli/conversations` and restore the ACP session cleanly.

### `codex`

`codex` spawns `codex-acp` (`ATOMA_CODEX_ACP_BIN`) in an isolated `CODEX_HOME`, pinning
`read-only` mode and disabling Codex built-in tools and auto-compaction via `CODEX_CONFIG`. Its
credential is `CODEX_API_KEY` (OpenAI platform billing), or your local `$CODEX_HOME/auth.json`
with token refreshes written back. Atoma strips `OPENAI_API_KEY` from the child environment so a
shell key cannot bill the wrong account.

```json
"provider_session": {
  "provider": "codex",
  "state": {
    "thread_id": "0199a213-…",
    "covers": 42,
    "thread_files": [
      { "path": "sessions/2026/01/01/rollout-0199a213-….jsonl", "contents": "{…}\n" }
    ]
  }
}
```

`thread_files` are collected from the isolated `CODEX_HOME/sessions` tree (never including
`auth.json`) so resumed runs restore the ACP session cleanly and send only the messages appended
after `covers`.

Routers that attribute requests to an application receive Atoma's own name and
repository (OpenRouter reads them as `X-Title` and `HTTP-Referer`). They are fixed:
the question they answer is which application is asking, and that is this one
whoever deploys it. Who is paying is the API key. Only the providers that read them
receive them.

## Headers an agent adds

An agent definition's `extra_headers` are sent with every request that agent makes,
for a setting a provider reads from a header rather than from the body.

```yaml
extra_headers:
  X-OrcaRouter-Session-Id: review-agent
```

A header Atoma sets itself is refused by `atoma validate` rather than merged, since
those carry authentication, the shape of the body, the API version, and which model
catalogue the account may reach.

## Request timeout and retries

`ATOMA_LLM_TIMEOUT` bounds a single completion request, in seconds (default `300`). Absent, non-numeric, and zero values fall back to the default.

Treat this as a stall detector rather than a generation budget. A provider that has returned nothing for several minutes has usually stopped responding altogether, and raising the ceiling only delays detecting that. Raise it when a model legitimately generates for longer than the default; lower it to abandon a stalling endpoint sooner.

Each request is attempted up to 3 times, with a 1s then 4s pause between attempts. Retried:

- connect, timeout, and body/decode errors
- HTTP 429 and 5xx
- a response body that was cut off mid-payload

Not retried, because the outcome cannot change:

- any other non-success status
- a provider error object returned under HTTP 200
- a body whose JSON structure does not match the expected response shape

Worst-case wall clock for one request is therefore roughly `3 × ATOMA_LLM_TIMEOUT`. Account for that when raising the timeout under a CI job limit.

## Representative config

```toml
protect_env = ["CI_JOB_TOKEN"]

[defaults]
agent_def = "agents/orchestrator.md"
tools_file = "tools.yaml"
skills_dir = "skills"
template = "prompt-template.md"
output = "text"

[profile.review]
agent_def = "agents/reviewer.md"
output = "json"

[env]
ATOMA_PROVIDER = "openrouter"

[profile.review.env]
ATOMA_PROVIDER = "anthropic"
```

## Paths and profile notes

- Path fields in config (`agent_def`, `tools_file`, `skills_dir`, `template`) are consumed as provided.
- `--profile` requires a discovered `atoma.toml`.
- Unknown profile names fail fast.
- Default `agent_def` is `agent.md` when none is supplied.
- Default `output` is `text`.
- There is no default ceiling on a run. See [runtime.md](runtime.md).

## Validation workflow

Validate definitions before run:

```bash
atoma validate --agent-def agents/orchestrator.md --tools-file tools.yaml
```

Validation checks:

- Agent definition parses.
- `knows_about` files exist and are parseable.
- Each `knows_about` target includes `agent` in `callable_by`.
- `callable_by` values are limited to `user` or `agent`.
- `extra_body` does not include reserved keys `model` or `messages`.
- `extra_body.tools`, when present, is an array so it can be merged with the runtime tool definitions. See [agents.md](agents.md).
- `mcp_servers` entries exist in `tools.yaml` when a tools file is given.

Two findings are warnings rather than errors: a server that sets both
`tool_allowlist` and `tool_denylist` — defined, since the denylist is checked first,
and allowed at run time — and `mcp_servers` named with no `--tools-file` to check
them against, which is a check that did not happen. Both are printed and the command
still succeeds, which is the answer `atoma run` gives for the same configuration.

`--strict` makes every warning an error. Whether a pull request may carry one is the
caller's policy, not something atoma can know, so it is asked for rather than
assumed — the counterpart of `atoma run --fail-on-tool-findings`.

`--with-live-tools` adds one more check that a file alone cannot answer: it starts
every declared server, asks what it advertises, and fails on anything wrong with the
configuration — a guard pattern matching nothing, a tool name two servers claim. That
is the strict check, and the right one for a pull-request gate. See
[tools-and-skills.md](tools-and-skills.md#what-atoma-finds-wrong-with-a-tools-file).
