<p align="center">
  <img src="docs/assets/hero.svg" alt="Atoma: stateless MCP orchestrator CLI — run agent definitions against LLM providers and tool servers" width="900">
</p>

# Atoma

Atoma is a stateless command-line orchestrator. You describe an agent in a Markdown file, point it at a model and any MCP tool servers, and `atoma run` drives the loop until the agent answers. It is one Rust binary, with no daemon and no state kept between runs unless you ask for a session file.

This repository's name is `atoma`.

- **Two ways to get a model.** One API key (`OPENAI_API_KEY`, OpenRouter, Anthropic, GitHub Copilot), or a CLI you are already signed in to (`claude`, `agy`, `codex`).
- **Tools over MCP.** Connect stdio or HTTP MCP servers from a `tools.yaml`, and load skills on demand.
- **Built for CI.** Bounded runs, stable exit codes, one JSON envelope on stdout, resumable sessions.

## Run it in a minute

```bash
# 1) Build and install the CLI (Rust 1.95.0 is picked up from rust-toolchain.toml)
cargo install --path . --locked

# 2) Write an agent: the front matter is the whole definition
cat > agent.md <<'MD'
---
name: assistant
description: A concise assistant.
model: openai/gpt-5-mini
---
MD

# 3) Check it. This reads the file and calls no model.
atoma validate --agent-def agent.md

# 4) Run it
echo "Summarize what an MCP orchestrator does in 3 bullets." > prompt.txt
OPENAI_API_KEY=sk-... atoma run --agent-def agent.md --prompt-file prompt.txt
```

<p align="center">
  <img src="docs/assets/terminal-validate.svg" alt="atoma validate succeeding" width="900">
</p>
<p align="center">
  <img src="docs/assets/terminal-run.svg" alt="atoma run printing the assistant's answer" width="900">
</p>

The answer goes to stdout and the exit code is 0. No API key? If `claude`, `agy` or `codex` is already logged in on this machine:

```bash
ATOMA_PROVIDER=claude-code atoma run --agent-def agent.md --prompt-file prompt.txt
```

| CLI you are signed in to | `ATOMA_PROVIDER` |
| --- | --- |
| `claude` | `claude-code` |
| `agy` | `antigravity` |
| `codex` | `codex` |

How a provider is chosen, and how to pass a token on a machine with no login, are in [docs/providers.md](docs/providers.md).

## Running in CI

```bash
atoma run --agent-def agent.md --prompt-file prompt.txt \
  --max-runtime-secs 3000 --out-session session.json --output json > result.json
```

- `0` is success. `2` is a deliberate stop (`--max-runtime-secs`, `--max-iterations`, `--stop-file`) and the session is saved when possible. Any other failure exits non-zero.
- `--output json` prints one envelope on stdout on every exit path; read `ended_because` rather than the number to tell endings apart.

Details: [docs/getting-started.md](docs/getting-started.md#c-in-ci) and [docs/runtime.md](docs/runtime.md).

## How it fits together

```mermaid
flowchart LR
    A[Agent definition<br/>Markdown] --> B[System prompt]
    P[Provider<br/>API key or CLI login] --> F
    C[tools.yaml<br/>MCP servers] --> D[Runtime tools]
    E[Skills directory] --> D
    B --> F[Inference loop]
    D --> F
    S[(session.json<br/>optional)] <--> F
    F -->|tool calls| D
    D -->|results| F
    F -->|final response| H[stdout<br/>text or JSON]
    F -->|exit 0 / 2 / 1| X[exit code]
```

## Where to go next

| I want to... | Go to |
| --- | --- |
| Run my first agent, by key, by CLI login, or in CI | [docs/getting-started.md](docs/getting-started.md) |
| Choose a provider and hand it credentials | [docs/providers.md](docs/providers.md) |
| Set `atoma.toml`, profiles, timeouts and retries | [docs/configuration.md](docs/configuration.md) |
| Write an agent definition | [docs/agents.md](docs/agents.md) |
| Connect MCP tools | [docs/tools.md](docs/tools.md) |
| Add skills | [docs/skills.md](docs/skills.md) |
| Understand the loop, sessions and exit codes | [docs/runtime.md](docs/runtime.md) |
| Fix an error | [docs/troubleshooting.md](docs/troubleshooting.md) |
| Contribute to Atoma | [CONTRIBUTING.md](CONTRIBUTING.md) |

## Related

Agent templates, skills and GitHub delivery automation built on Atoma live in [yuma-seno/atomaton](https://github.com/yuma-seno/atomaton).

## License

MIT. See [LICENSE](LICENSE).
