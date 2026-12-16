# Configuration

How to set defaults once instead of on every command line: `atoma.toml`, profiles, paths, headers, timeouts, and `atoma validate`. Choosing a provider and supplying its credential is in [providers.md](providers.md).

## Generate `atoma.toml`

```bash
atoma init > atoma.toml
```

`atoma init` prints a commented template to stdout and writes nothing itself. From a source checkout, use `cargo run -- init > atoma.toml`.

Atoma looks for `atoma.toml` in the current directory, then in each ancestor directory, and uses the first one it finds.

## Precedence

For run settings, highest first:

1. the CLI argument
2. the selected profile (`--profile NAME`)
3. `[defaults]`
4. the built-in default

| Setting | CLI flag | `atoma.toml` key (`[defaults]` or `[profile.NAME]`) | Built-in default |
| --- | --- | --- | --- |
| Agent definition | `--agent-def` | `agent_def` | `agent.md` |
| Tools file | `--tools-file` | `tools_file` | none |
| Skills directory | `--skills-dir` | `skills_dir` | none |
| Prompt template | `--template` | `template` | the built-in template |
| Output format | `--output` | `output` (`"text"` or `"json"`) | `text` |
| Turn ceiling | `--max-iterations` | `max_iterations` | none |
| Time ceiling | `--max-runtime-secs` | `max_runtime_secs` | none |

There is no default ceiling on a run; see [runtime.md](runtime.md). A `max_runtime_secs` of `0` means no limit. `--stop-file` and `--loop-retries` have no key: they describe one invocation, not the agent.

Environment variables set in `atoma.toml` follow their own order, highest first:

1. the process environment
2. `[profile.NAME.env]`
3. top-level `[env]`

A value from the file is applied only when the process does not already have that variable.

## Profiles

A profile overrides `[defaults]` for the settings it names and can add its own `env`. Select one per run:

```bash
atoma run --profile review --in-session ./sess.json
```

`--profile` fails if no `atoma.toml` is found, and fails if the profile name is not in it.

```toml
protect_env = ["CI_JOB_TOKEN"]

[defaults]
agent_def = "agents/orchestrator.md"
tools_file = "tools.yaml"
skills_dir = "skills"
template = "prompt-template.md"
output = "text"

[env]
ATOMA_PROVIDER = "openrouter"

[profile.review]
agent_def = "agents/reviewer.md"
output = "json"

[profile.review.env]
ATOMA_PROVIDER = "anthropic"
```

## Paths

Path values (`agent_def`, `tools_file`, `skills_dir`, `template`) are used exactly as written, relative to the directory Atoma is run from, not to the location of `atoma.toml`. Run Atoma from one directory, or use absolute paths, when `atoma.toml` was found in an ancestor.

## `protect_env`

A tool server that Atoma starts inherits Atoma's environment minus the names treated as credentials. It is not a cleared environment: a server still needs `PATH` to find its interpreter and `HOME` for its caches.

Two things make up the removed set:

1. **Every provider credential this build knows**, including fallbacks such as `GITHUB_TOKEN` and `GH_TOKEN`. This holds whichever provider the run uses.
2. **Whatever `protect_env` names.** Atoma cannot know your own secrets (GitLab's `CI_JOB_TOKEN`, a chat bot token), so you list them:

```toml
protect_env = ["CI_JOB_TOKEN", "SLACK_BOT_TOKEN"]
```

The key is **top-level**, above any `[table]` header; written below one it belongs to that table and does nothing. It is not per-profile on purpose: a name protected under one profile and inherited under another is a difference nobody notices until it has leaked.

The removal happens before a server's own `env` is applied, so a server that needs one of these names it in its `env` in the tools file and receives it, and no other server does. See [tools.md](tools.md). With `--credentials-file`, none of these names are in Atoma's environment to begin with, so `protect_env` matters mostly when secrets are exported by hand.

## Headers an agent adds

An agent definition's `extra_headers` are sent with every request that agent makes, for a setting a provider reads from a header rather than the body:

```yaml
extra_headers:
  X-OrcaRouter-Session-Id: review-agent
```

A header Atoma sets itself (authentication, content type, API version and the like) is refused by `atoma validate` instead of being merged. Providers that run a CLI subprocess have no HTTP request to add a header to, so `extra_headers` is refused for them too; see [providers.md](providers.md). The agent fields are in [agents.md](agents.md).

## Timeouts and retries

Each timeout is read from the environment in seconds. A missing, blank, non-numeric or zero value means the default.

| Variable | Bounds | Default |
| --- | --- | --- |
| `ATOMA_LLM_TIMEOUT` | one completion request | `300` |
| `ATOMA_HOOK_TIMEOUT` | one hook script | `30` |
| `ATOMA_MCP_TIMEOUT` | one MCP tool call | `60` |
| `ATOMA_MCP_INIT_TIMEOUT` | one MCP server's start-up | `120` |

These are stall detectors, not budgets. A provider silent for several minutes has usually stopped answering, and a higher limit only delays noticing. Raise `ATOMA_LLM_TIMEOUT` when a model legitimately generates for longer; lower it to give up on a stalled endpoint sooner. To bound a whole run, use `--max-runtime-secs` ([runtime.md](runtime.md)).

A request is attempted up to 3 times. Between attempts Atoma waits for the provider's `Retry-After` (whole seconds, capped at 120), or else 1s and then 4s. Retried:

- connect, timeout, and body/decode errors
- HTTP 429 and 5xx
- a response body cut off mid-payload

Not retried, because the outcome cannot change:

- any other non-success status
- a provider error object returned under HTTP 200
- a body whose JSON structure does not match the expected shape

Worst case for one request is therefore about `3 × ATOMA_LLM_TIMEOUT` plus the waits. Allow for that when raising the timeout under a CI job limit.

## Validation workflow

Check definitions before running them. Nothing is sent to a model:

```bash
atoma validate --agent-def agents/orchestrator.md --tools-file tools.yaml
```

Success prints `Validation passed.` and exits 0; any error exits non-zero. It checks that:

- the agent definition parses
- every `knows_about` file exists, parses, and lists `agent` in its `callable_by`
- `callable_by` holds only `user` or `agent`
- `extra_body` does not set the reserved keys `model` or `messages`, and `extra_body.tools`, if present, is an array ([agents.md](agents.md))
- `extra_headers` sets no header Atoma sets itself
- each `mcp_servers` entry exists in the tools file, when one is given

Options:

| Flag | Adds |
| --- | --- |
| `--tools-file FILE` | checks the tools file and the `mcp_servers` references to it |
| `--template FILE` | checks the prompt template for placeholders nothing substitutes |
| `--credentials-present NAMES` | checks the resolved provider's credential is among the comma-separated variable **names** given (never values). Absent means credentials are not checked. A signed-in CLI provider passes without one. |
| `--with-live-tools` | starts every server in `--tools-file`, asks what it advertises, and fails on a bad guard pattern or a tool name two servers claim. Needs `--tools-file` and installed servers. This is the right check for a pull-request gate; see [tools.md](tools.md). |
| `--strict` | makes every warning an error |

Two findings are warnings by default: a server that sets both `tool_allowlist` and `tool_denylist` (defined, since the denylist is checked first), and `mcp_servers` named with no `--tools-file` to check them against. Both are printed and the command still succeeds, which matches what `atoma run` does with the same files. Whether a pull request may carry a warning is your policy, so `--strict` is opt-in, as `atoma run --fail-on-tool-findings` is.
