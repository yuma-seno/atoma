# Contributing

## Setup

`rust-toolchain.toml` pins Rust 1.95.0 with `rustfmt` and `clippy`; `rustup` installs it on the first `cargo` call.

```bash
git clone https://github.com/yuma-seno/atoma
cd atoma
cargo build
```

## Validation commands

CI runs these three commands, in this order. Run the same ones before you push:

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test --locked
```

### Tests against the real CLIs

CI also runs a `real-cli` job: it installs pinned versions of `claude`, `claude-agent-acp`, `codex-acp` and `agy` (see `checks` in `.github/atomaton/config.yaml`), then runs `ATOMA_REAL_CLI_TESTS=1 cargo test --locked real_cli`. A test that needs those CLIs follows two rules:

- Its name contains `real_cli`.
- It does nothing when `ATOMA_REAL_CLI_TESTS` is unset, so `cargo test` passes on a machine without the CLIs.

The job has no secrets, so point each CLI at a stand-in server. `claude-agent-acp` runs the Claude Code bundled with it, not the installed `claude`, unless `ATOMA_CLAUDE_BIN` names another binary.

Focused validation while you iterate:

```bash
cargo test --test integration_test
cargo test --test context_budget_test
```

If you changed CLI behavior, run at least one manual smoke check:

```bash
cargo run -- --help
cargo run -- validate --agent-def <path-to-agent.md>
```

The subcommands are `run`, `validate` and `init`. `scripts/e2e/` holds an end-to-end harness (see `scripts/e2e/README.md`); `scripts/antigravity-hook-meta-probe.py` is a probe for the Antigravity provider.

## Where things go

- `src/`: code (the layer map is the Architecture map below)
- `tests/`: integration tests (`tests/common` holds the mocks)
- `docs/`: user-facing documents (images in `docs/assets/`)
- `scripts/`: tools run by hand (`e2e/` is the E2E harness; the rest investigate providers)
- `.github/atomaton/`: Atomaton configuration
- `.github/atomaton-runtime/` and `.github/workflows/`: generated, do not edit

## Architecture map

- `src/main.rs`, `src/cli.rs`: CLI wiring, argument definitions, config resolution, process exit behavior
- `src/application`: use-case orchestration
  - `runner/`: the `run` flow (`execution.rs`, `acp.rs`, `report.rs`)
  - `validator.rs`: the `validate` flow
  - `tools.rs`: runtime tool composition
- `src/domain`: core contracts with no infra details
  - `agent.rs`, `session.rs`, `skill.rs`, `tool.rs`, `ports.rs`: the entities and the ports the other layers implement
  - `tool_loop.rs`, `tool_output.rs`, `tool_health.rs`, `repetition.rs`, `context_budget.rs`: inference-loop rules
- `src/infra`: adapters
  - `llm/`: providers (`openai`, `openai_responses`, `anthropic`, `copilot`, `codex`, `claude_code`, `antigravity`)
  - `acp.rs`: ACP client for external CLI agents
  - `mcp.rs`, `mcp_bridge.rs`: MCP transport
  - `persistence/`: agent definitions, tool definitions, skills, session records
  - `config.rs`, `template.rs`, `credentials.rs`, `timeouts.rs`, `hooks.rs`: configuration, templating, credentials, timeouts, hooks
  - `process_protection.rs`, `cli_env.rs`, `machine_line.rs`: process confinement, child-CLI environment, machine-readable output
- `tests`: integration tests; `tests/common` holds the mock LLM and mock MCP server

## Change checklist

- Keep changes aligned with layer boundaries (`domain` stays free of infra details).
- Add or update tests for behavioral changes.
- Verify docs and examples against the actual command and flag names.
- Confirm error and exit behavior for changed runtime paths.
- Keep generated files and unrelated formatting churn out of the PR.
- Update the matching page when behavior it describes changes:

  | Change | Page |
  | --- | --- |
  | Install, first run, CLI usage | `docs/getting-started.md` |
  | LLM providers and their credentials | `docs/providers.md` |
  | `atoma.toml` keys, environment variables | `docs/configuration.md` |
  | Agent definition format | `docs/agents.md` |
  | MCP tool definitions | `docs/tools.md` |
  | Skills | `docs/skills.md` |
  | Error messages, exit statuses | `docs/troubleshooting.md` |
  | Run loop, session records, exit behavior | `docs/runtime.md` |

  Also update `README.md` if the change affects its overview.

## Pull request expectations

- Explain user-visible behavior changes first.
- Include the exact reproduction and verification commands you ran, with results.
- Mention config and environment prerequisites for reviewers.
- Keep scope tight; split unrelated refactors.
