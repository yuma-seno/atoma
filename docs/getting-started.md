# Getting Started

This page takes you from nothing to a successful `atoma run`, by one of three routes:

- [A. One OpenAI key](#a-one-openai-key)
- [B. A CLI you are already signed in to](#b-a-cli-you-are-already-signed-in-to)
- [C. In CI](#c-in-ci)

## Prerequisites

- Rust toolchain `1.95.0` (pinned in `rust-toolchain.toml`; `rustup` picks it up automatically).
- A model provider: an API key, or a signed-in `claude`, `agy` or `codex` CLI.

## Install

From a checkout of this repository:

```bash
cargo install --path . --locked   # puts `atoma` on your PATH
# or: cargo build                 # then use `cargo run --` wherever the examples say `atoma`
```

## Write an agent

An agent is a Markdown file whose front matter names the model. Save this as `agent.md`:

```markdown
---
name: assistant
description: A concise assistant.
model: openai/gpt-5-mini
callable_by:
  - user
---
```

Check it. This reads the file and calls no model:

```bash
atoma validate --agent-def agent.md
```

Expected: `Validation passed.` and exit code 0. The front-matter fields are in [agents.md](agents.md).

## A. One OpenAI key

```bash
echo "Write a 3-bullet summary of what an MCP orchestrator does." > prompt.txt
export OPENAI_API_KEY=sk-...
atoma run --agent-def agent.md --prompt-file prompt.txt
```

The answer is printed to stdout and the exit code is 0. With only `OPENAI_API_KEY` set, Atoma selects the `openai` provider by itself. A prompt can also be piped in (`echo "Hello" | atoma run --agent-def agent.md`).

To check that the credential is the one the agent will use, before spending a request:

```bash
atoma validate --agent-def agent.md --credentials-present OPENAI_API_KEY
```

Other API providers (OpenRouter, OrcaRouter, Anthropic, GitHub Copilot) and how a provider is chosen are in [providers.md](providers.md).

## B. A CLI you are already signed in to

If `claude`, `agy` or `codex` is already logged in on this machine, no key is needed. Name the provider instead:

```bash
ATOMA_PROVIDER=claude-code atoma run --agent-def agent.md --prompt-file prompt.txt
```

| CLI you are signed in to | `ATOMA_PROVIDER` |
| --- | --- |
| `claude` | `claude-code` |
| `agy` | `antigravity` |
| `codex` | `codex` |

Set `provider:` in the agent's front matter instead of the variable to make the choice part of the agent. Atoma spawns the CLI as a subprocess; it does not ship it. What each CLI needs installed, where its login lives, and how to pass a token on a machine with no login are in [providers.md](providers.md).

## C. In CI

CI has no login, so pass a credential, bound the run, and read the result by its exit code.

```bash
atoma run \
  --agent-def agent.md \
  --prompt-file prompt.txt \
  --max-runtime-secs 3000 \
  --out-session session.json \
  --output json > result.json
echo "exit: $?"
```

- **Credentials.** Set the provider's variable (for example `OPENAI_API_KEY`) from your CI secret store. To keep the value out of the process environment, write a flat `{"OPENAI_API_KEY": "..."}` JSON file and pass `--credentials-file FILE`: it becomes the only credential source and Atoma deletes it once read. To keep your own secrets (for example `CI_JOB_TOKEN`) away from tool servers, list them in `protect_env`; see [configuration.md](configuration.md#protect_env).
- **Time limit.** A run has no ceiling unless you give one. Set `--max-runtime-secs` below the CI job's timeout, so the run stops on its own terms and saves its session instead of being killed with nothing written.
- **Exit codes.** `0` is success. `2` is a deliberate stop (`--max-runtime-secs`, `--max-iterations` or `--stop-file`), and it is also what a command-line parse error returns. Any other failure is non-zero. Do not tell the stops apart by the number; read `ended_because` in the JSON.
- **Machine-readable output.** `--output json` prints one envelope on stdout on every exit path, with `response`, `ended_because`, `usage`, `iterations` and `seconds`. Logs go to stderr.

The envelope's fields, every ending and the loop guard are in [runtime.md](runtime.md).

## Save and resume a session

```bash
atoma run --agent-def agent.md --prompt-file prompt.txt \
  --in-session .atoma/session.json --out-session .atoma/session.json
```

If the `--in-session` file does not exist the run starts empty; if it does, the earlier messages are loaded and the new ones appended. The session is written once, at the end of the run. When only `--in-session` is given it is saved back to that file. A run stopped by a time limit or stop file is resumable the same way. Details are in [runtime.md](runtime.md).

## Where next

- Defaults, profiles and `atoma.toml`: [configuration.md](configuration.md)
- Providers and credentials: [providers.md](providers.md)
- Agent definitions and multi-agent calls: [agents.md](agents.md)
- Tools and skills: [tools.md](tools.md), [skills.md](skills.md)
- How a run executes, stops and exits: [runtime.md](runtime.md)
- When something fails: [troubleshooting.md](troubleshooting.md)
