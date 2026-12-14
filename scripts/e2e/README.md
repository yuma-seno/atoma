# Live CLI / API E2E Suite

Cross-platform end-to-end verification suite exercising real `atoma` runs against live CLI ACP adapters (`codex`, `claude-code`, `antigravity`) or API providers using deterministic stdio MCP servers and hook scripts.

## Prerequisites

- Node.js (`node`)
- Configured credentials or local CLI sign-in for the provider(s) you want to test:
  - `codex`: `codex login` or `CODEX_API_KEY`, plus `codex-acp` on `PATH` (or `ATOMA_CODEX_ACP_BIN`)
  - `claude-code`: `claude` login / `CLAUDE_CODE_OAUTH_TOKEN` (or `--claude-openrouter` with `ORCAROUTER_API_KEY`), plus `claude-agent-acp` on `PATH` (or `ATOMA_CLAUDE_ACP_BIN`)
  - `antigravity`: `agy login` or `ANTIGRAVITY_OAUTH_TOKEN_FILE`, plus `agy` on `PATH` (or `ATOMA_ANTIGRAVITY_BIN`)

## Usage

Run all 3 CLI providers:

```bash
node scripts/e2e/run.mjs --claude-openrouter
```

Run a specific provider or scenario:

```bash
node scripts/e2e/run.mjs --providers codex --scenarios tools,resume,session-ends,stop-file
```

Compare directly against an API provider (e.g. `orcarouter`):

```bash
node scripts/e2e/run.mjs --providers orcarouter --model orcarouter=openai/gpt-4o-mini
```

## Scenarios Covered

| Scenario | Verified Specifications |
| --- | --- |
| `tools` | `load_skill` (`/mcp/builtin`), `hooks.tool_denylist`, `hooks.tool_allowlist`, `hooks.before_tool` fail-closed denial, `hooks.after_tool` notice injection, `max_output_chars` truncation, `vision: false` image withholding (+ raw image preserved in `session.json`), `unprefixed: true` routing, MCP `env` / credential confinement |
| `resume` | `--out-session` -> `--in-session` continuation and `provider_session` persistence |
| `session-ends` | `_meta.session_ends: true` stops the turn cleanly (`ended_because: "completed"`, `response: null`) |
| `stop-file` | `--stop-file` created mid-turn triggers ACP `session/cancel` (`ended_because: "stopped"`, exit code `2`) |
