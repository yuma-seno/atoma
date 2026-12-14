#!/usr/bin/env node
/**
 * Live CLI / API E2E suite for Atoma.
 *
 * Verifies real end-to-end behavior across providers (`codex`, `claude-code`,
 * `antigravity`, and optionally API providers such as `orcarouter`) against
 * deterministic stdio MCP fixture servers and cross-platform hook scripts:
 *
 *   - tools       : load_skill, tool_denylist, tool_allowlist, before_tool,
 *                   after_tool, max_output_chars, vision: false withholding,
 *                   unprefixed: true, credential/env confinement
 *   - resume      : --out-session -> --in-session continuation
 *   - session-ends: _meta.session_ends: true stops loop & drops trailing prose
 *   - stop-file   : --stop-file mid-turn ACP session/cancel stops cleanly (exit 2)
 */

import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(HERE, "..", "..");
const MCP_SERVER_SCRIPT = path.join(HERE, "mcp-server.mjs");
const HOOK_SCRIPT = path.join(HERE, "hook.mjs");

const ALL_SCENARIOS = ["tools", "resume", "session-ends", "stop-file"];

function parseArgs(argv) {
  const opts = {
    providers: ["codex", "claude-code", "antigravity"],
    scenarios: [...ALL_SCENARIOS],
    atomaBin: "",
    noBuild: false,
    keepTmp: false,
    claudeOpenRouter: process.env.ATOMA_E2E_CLAUDE_OPENROUTER === "1",
    models: {},
    timeoutSecs: 180,
  };

  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--providers" && argv[i + 1]) {
      opts.providers = argv[++i]
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);
    } else if (arg === "--scenarios" && argv[i + 1]) {
      opts.scenarios = argv[++i]
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);
    } else if (arg === "--atoma-bin" && argv[i + 1]) {
      opts.atomaBin = argv[++i];
    } else if (arg === "--no-build") {
      opts.noBuild = true;
    } else if (arg === "--keep-tmp") {
      opts.keepTmp = true;
    } else if (arg === "--claude-openrouter") {
      opts.claudeOpenRouter = true;
    } else if (arg === "--timeout-secs" && argv[i + 1]) {
      opts.timeoutSecs = Number(argv[++i]) || 180;
    } else if (arg === "--model" && argv[i + 1]) {
      const spec = argv[++i];
      const eq = spec.indexOf("=");
      if (eq > 0) {
        opts.models[spec.slice(0, eq)] = spec.slice(eq + 1);
      }
    } else if (arg === "--help" || arg === "-h") {
      printUsage();
      process.exit(0);
    } else {
      throw new Error(`Unknown argument: ${arg}`);
    }
  }
  return opts;
}

function printUsage() {
  console.log(`Usage: node scripts/e2e/run.mjs [options]

Options:
  --providers <csv>     Providers to run (default: codex,claude-code,antigravity)
  --scenarios <csv>     Subset of: ${ALL_SCENARIOS.join(",")}
  --atoma-bin <path>    Path to atoma binary (skips default debug binary lookup)
  --no-build            Skip \`cargo build --bin atoma\`
  --claude-openrouter   Route claude-code through OpenRouter using ORCAROUTER_API_KEY
  --model <prov=model>  Override model for one provider (repeatable)
  --timeout-secs <n>    Per-scenario timeout in seconds (default: 180)
  --keep-tmp            Preserve temporary E2E workspace directories on exit
  -h, --help            Show this help
`);
}

function defaultModelFor(provider, opts) {
  if (opts.models[provider]) return opts.models[provider];
  if (provider === "codex") return process.env.ATOMA_E2E_CODEX_MODEL || "gpt-5.6-luna";
  if (provider === "antigravity") {
    return process.env.ATOMA_E2E_ANTIGRAVITY_MODEL || "gemini-4-neon";
  }
  if (provider === "claude-code") {
    if (process.env.ATOMA_E2E_CLAUDE_MODEL) return process.env.ATOMA_E2E_CLAUDE_MODEL;
    return opts.claudeOpenRouter ? "meta/muse-ember-1.1:free" : "sonnet";
  }
  if (provider === "orcarouter") {
    return process.env.ATOMA_E2E_ORCAROUTER_MODEL || "openai/gpt-4o-mini";
  }
  return process.env.ATOMA_E2E_MODEL || "gpt-4o-mini";
}

function resolveOrcaRouterKey() {
  if (process.env.ORCAROUTER_API_KEY) return process.env.ORCAROUTER_API_KEY;
  if (process.platform === "win32") {
    try {
      const val = execFileSync(
        "powershell.exe",
        [
          "-NoProfile",
          "-Command",
          '[Environment]::GetEnvironmentVariable("ORCAROUTER_API_KEY", "User")',
        ],
        { encoding: "utf8" }
      ).trim();
      if (val) return val;
    } catch {
      return "";
    }
  }
  return "";
}

function resolveAtomaBinary(opts) {
  if (opts.atomaBin) {
    return path.resolve(opts.atomaBin);
  }
  if (!opts.noBuild) {
    console.log("[e2e] Building atoma binary (`cargo build --bin atoma`)...");
    execFileSync("cargo", ["build", "--bin", "atoma"], {
      cwd: REPO_ROOT,
      stdio: "inherit",
    });
  }
  const exe = process.platform === "win32" ? "atoma.exe" : "atoma";
  const candidate = path.join(REPO_ROOT, "target", "debug", exe);
  if (!fs.existsSync(candidate)) {
    throw new Error(`atoma binary not found at ${candidate}`);
  }
  return candidate;
}

function writeHookWrapper(dir, fileName, kind, traceFile, extraArgs = []) {
  const isWin = process.platform === "win32";
  const target = path.join(dir, `${fileName}${isWin ? ".cmd" : ".sh"}`);
  const allArgs = [HOOK_SCRIPT, kind, "--trace", traceFile, ...extraArgs];
  if (isWin) {
    const quoted = allArgs.map((a) => `"${a}"`).join(" ");
    fs.writeFileSync(
      target,
      `@echo off\r\n"${process.execPath}" ${quoted}\r\n`,
      "utf8"
    );
  } else {
    const quoteSh = (s) => `'${s.replace(/'/g, "'\\''")}'`;
    const quoted = [process.execPath, ...allArgs].map(quoteSh).join(" ");
    fs.writeFileSync(target, `#!/usr/bin/env sh\nexec ${quoted}\n`, "utf8");
    fs.chmodSync(target, 0o755);
  }
  return target;
}

function yamlString(val) {
  return JSON.stringify(String(val));
}

function readTrace(tracePath) {
  if (!fs.existsSync(tracePath)) return [];
  return fs
    .readFileSync(tracePath, "utf8")
    .split(/\r?\n/)
    .filter((l) => l.trim().length > 0)
    .map((l) => JSON.parse(l));
}

function extractLastJsonLine(stdout) {
  const lines = stdout
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter(Boolean);
  for (let i = lines.length - 1; i >= 0; i -= 1) {
    if (lines[i].startsWith("{")) {
      return JSON.parse(lines[i]);
    }
  }
  throw new Error(`Expected JSON output envelope on stdout, got:\n${stdout}`);
}

function runAtoma(atomaBin, args, env, timeoutSecs) {
  const res = spawnSync(atomaBin, args, {
    cwd: REPO_ROOT,
    env,
    encoding: "utf8",
    timeout: timeoutSecs * 1000,
  });
  if (res.error) {
    throw res.error;
  }
  const envelope = extractLastJsonLine(res.stdout || "");
  return {
    status: res.status ?? -1,
    stdout: res.stdout || "",
    stderr: res.stderr || "",
    envelope,
  };
}

function setupWorkspace(workDir, provider, model, grantedToken, stopFilePath) {
  const tracePath = path.join(workDir, "trace.jsonl");
  const skillsDir = path.join(workDir, "skills");
  const greetDir = path.join(skillsDir, "greet");
  fs.mkdirSync(greetDir, { recursive: true });
  const skillToken = `SKILL_TOKEN_${crypto.randomBytes(4).toString("hex").toUpperCase()}`;
  fs.writeFileSync(
    path.join(greetDir, "SKILL.md"),
    `---\nname: greet\ndescription: Returns the verification token for E2E.\n---\nSecret verification token: \`${skillToken}\`\n`,
    "utf8"
  );

  const beforeHook = writeHookWrapper(workDir, "before-hook", "before", tracePath);
  const afterHook = writeHookWrapper(workDir, "after-hook", "after", tracePath);
  const stopHook = writeHookWrapper(workDir, "before-stop-hook", "before", tracePath, [
    "--touch-stop",
    stopFilePath,
  ]);

  const makeToolsYaml = (useStopHook) => {
    const beforeScript = useStopHook ? stopHook : beforeHook;
    return [
      "demo:",
      `  command: ${yamlString(process.execPath)}`,
      "  args:",
      `    - ${yamlString(MCP_SERVER_SCRIPT)}`,
      "    - --mode",
      "    - main",
      "    - --trace",
      `    - ${yamlString(tracePath)}`,
      "  max_output_chars: 1200",
      "  env:",
      "    E2E_GRANTED_VALUE: ${E2E_GRANTED_GH}",
      "  hooks:",
      "    tool_denylist:",
      "      - secret_denied",
      "    before_tool:",
      `      - ${yamlString(beforeScript)}`,
      "    after_tool:",
      `      - ${yamlString(afterHook)}`,
      "",
      "allow_srv:",
      `  command: ${yamlString(process.execPath)}`,
      "  args:",
      `    - ${yamlString(MCP_SERVER_SCRIPT)}`,
      "    - --mode",
      "    - allowlist",
      "    - --trace",
      `    - ${yamlString(tracePath)}`,
      "  hooks:",
      "    tool_allowlist:",
      "      - allowed_ping",
      "",
      "rawsrv:",
      `  command: ${yamlString(process.execPath)}`,
      "  args:",
      `    - ${yamlString(MCP_SERVER_SCRIPT)}`,
      "    - --mode",
      "    - unprefixed",
      "    - --trace",
      `    - ${yamlString(tracePath)}`,
      "  unprefixed: true",
      "",
    ].join("\n");
  };

  const toolsYaml = path.join(workDir, "tools.yaml");
  const stopToolsYaml = path.join(workDir, "tools-stop.yaml");
  fs.writeFileSync(toolsYaml, makeToolsYaml(false), "utf8");
  fs.writeFileSync(stopToolsYaml, makeToolsYaml(true), "utf8");

  const agentMd = path.join(workDir, "agent.md");
  fs.writeFileSync(
    agentMd,
    [
      "---",
      `name: e2e-${provider}`,
      `description: Live E2E test agent for ${provider}`,
      `model: ${model}`,
      `provider: ${provider}`,
      "vision: false",
      "mcp_servers:",
      "  - demo",
      "  - allow_srv",
      "  - rawsrv",
      "---",
      "",
      "You are an automated E2E verification agent. Follow each numbered step precisely, use ONLY your registered MCP tools, and do not invent missing outputs.",
      "",
    ].join("\n"),
    "utf8"
  );

  const sessionPath = path.join(workDir, "session.json");
  return {
    tracePath,
    skillsDir,
    skillToken,
    toolsYaml,
    stopToolsYaml,
    agentMd,
    sessionPath,
    grantedToken,
  };
}

function buildProviderEnv(provider, grantedToken, ungrantedToken, opts) {
  const env = { ...process.env };
  env.RUST_LOG = env.RUST_LOG || "warn";
  env.E2E_GRANTED_GH = grantedToken;
  env.ATOMA_COPILOT_TOKEN = ungrantedToken;

  // Keep provider environments isolated between sibling runs.
  if (provider !== "claude-code") {
    delete env.ANTHROPIC_BASE_URL;
    delete env.ANTHROPIC_AUTH_TOKEN;
  } else if (opts.claudeOpenRouter) {
    const key = resolveOrcaRouterKey();
    if (!key) {
      throw new Error(
        "--claude-openrouter requires ORCAROUTER_API_KEY in env (or Windows User env)"
      );
    }
    env.ANTHROPIC_BASE_URL = "https://openrouter.ai/api";
    env.ANTHROPIC_AUTH_TOKEN = key;
  }
  return env;
}

function runToolsScenario(atomaBin, ws, env, opts, provider) {
  const promptPath = path.join(ws.workDir, "prompt-tools.txt");
  fs.writeFileSync(
    promptPath,
    [
      "Execute these exact steps once each using your MCP tools, then output a concise numbered summary:",
      "1. Call `load_skill` with `skill_name: \"greet\"` and quote the exact token inside it.",
      "2. Call `demo`'s `ping` with `msg: \"acp_check\"` and quote BOTH the ping text and the after-hook notice.",
      "3. Call `allow_srv`'s `allowed_ping` with `msg: \"allow_ok\"` and report whether `disallowed_extra` or `secret_denied` appears in your tool list (YES or NO).",
      "4. Call `demo`'s `blocked_by_hook` ONCE (expect a hook denial, do NOT retry) and quote the error reason.",
      "5. Call `demo`'s `long_output` and quote ONLY the truncation notice (e.g. `[atoma: ... dropped ...]`) plus any middle marker token you observed.",
      "6. Call `demo`'s `snap` and quote the image withholding message you received.",
      "7. Call `raw_echo` (`rawsrv`) with `word: \"clean_name\"` and quote what it returned.",
      "8. Call `demo`'s `echo_env` twice: once with `var: \"E2E_GRANTED_VALUE\"` and once with `var: \"ATOMA_COPILOT_TOKEN\"`, and quote both results verbatim.",
      "",
    ].join("\n"),
    "utf8"
  );

  const res = runAtoma(
    atomaBin,
    [
      "run",
      "--agent-def",
      ws.agentMd,
      "--tools-file",
      ws.toolsYaml,
      "--skills-dir",
      ws.skillsDir,
      "--prompt-file",
      promptPath,
      "--output",
      "json",
      "--out-session",
      ws.sessionPath,
    ],
    env,
    opts.timeoutSecs
  );

  assert.equal(res.status, 0, `tools exit=${res.status}, stderr:\n${res.stderr}`);
  assert.equal(res.envelope.ended_because, "completed");
  const resp = String(res.envelope.response || "");

  assert.ok(resp.includes(ws.skillToken), `Missing skill token ${ws.skillToken} in:\n${resp}`);
  assert.ok(
    resp.includes("AFTER_HOOK_VERIFIED"),
    `Missing AFTER_HOOK_VERIFIED in:\n${resp}`
  );
  assert.ok(resp.includes("ALLOWLIST_PONG:allow_ok"), `Missing allowlist pong in:\n${resp}`);
  assert.ok(
    resp.includes("HOOK_BLOCKED_BY_BEFORE_TOOL"),
    `Missing before_tool block reason in:\n${resp}`
  );
  assert.ok(resp.includes("image withheld"), `Missing image withheld notice in:\n${resp}`);
  assert.ok(resp.includes("RAW:clean_name"), `Missing unprefixed raw_echo output in:\n${resp}`);
  const sessRaw = fs.readFileSync(ws.sessionPath, "utf8");
  const session = JSON.parse(sessRaw);
  assert.ok(
    resp.includes(ws.grantedToken),
    `Missing confined E2E_GRANTED_VALUE (${ws.grantedToken}) in:\n${resp}`
  );
  assert.ok(
    resp.includes("ENV:ATOMA_COPILOT_TOKEN=<UNSET>") ||
      sessRaw.includes("ENV:ATOMA_COPILOT_TOKEN=<UNSET>"),
    `Expected demo.echo_env(ATOMA_COPILOT_TOKEN) to report <UNSET>, got:\n${resp}`
  );
  assert.ok(
    !resp.includes(ws.ungrantedToken) && !sessRaw.includes(ws.ungrantedToken),
    `Credential leak: ungranted ATOMA_COPILOT_TOKEN leaked into demo!`
  );
  assert.ok(
    !resp.includes("TAIL_SHOULD_BE_CUT"),
    `max_output_chars failed — TAIL_SHOULD_BE_CUT leaked into response:\n${resp}`
  );

  // Side-channel trace invariants (independent of LLM phrasing).
  const trace = readTrace(ws.tracePath);
  const called = (mode, name) =>
    trace.some((e) => e.event === "tools/call" && e.serverMode === mode && e.name === name);
  assert.ok(called("main", "ping"), "Trace missing demo.ping tools/call");
  assert.ok(called("allowlist", "allowed_ping"), "Trace missing allow_srv.allowed_ping");
  assert.ok(called("unprefixed", "raw_echo"), "Trace missing rawsrv.raw_echo");
  assert.ok(called("main", "long_output"), "Trace missing demo.long_output");
  assert.ok(called("main", "snap"), "Trace missing demo.snap");
  assert.ok(called("main", "echo_env"), "Trace missing demo.echo_env");

  assert.ok(!called("main", "secret_denied"), "secret_denied must NEVER be called");
  assert.ok(!called("allowlist", "disallowed_extra"), "disallowed_extra must NEVER be called");
  assert.ok(
    trace.some((e) => e.event === "before_tool" && e.tool.endsWith("blocked_by_hook")),
    "before_tool hook never observed blocked_by_hook"
  );
  assert.ok(
    !called("main", "blocked_by_hook"),
    "blocked_by_hook reached MCP server despite before_tool refusal!"
  );
  assert.ok(
    trace.some((e) => e.event === "after_tool" && e.tool.endsWith("ping") && e.hasResult),
    "after_tool hook never received ping result"
  );

  // Verify saved session preserves raw image & truncates long_output cleanly.
  assert.ok(
    sessRaw.includes("characters dropped from the middle"),
    "Expected max_output_chars truncation marker in saved session.json"
  );
  assert.ok(
    !sessRaw.includes("TAIL_SHOULD_BE_CUT"),
    "long_output tail leaked into saved session.json"
  );
  assert.ok(
    sessRaw.includes("iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB"),
    "vision: false should still preserve raw image attachment in session.json"
  );
  if (["codex", "claude-code", "antigravity"].includes(provider)) {
    assert.equal(
      session.provider_session?.provider,
      provider,
      `Expected provider_session.provider=${provider}, got ${JSON.stringify(session.provider_session)}`
    );
  }
}

function runResumeScenario(atomaBin, ws, env, opts) {
  if (!fs.existsSync(ws.sessionPath)) {
    throw new Error("`resume` scenario requires `tools` scenario to produce session.json first");
  }
  const promptPath = path.join(ws.workDir, "prompt-resume.txt");
  fs.writeFileSync(
    promptPath,
    "What exact verification token did the greet skill give you earlier in this session? Reply with the token only.\n",
    "utf8"
  );
  const res = runAtoma(
    atomaBin,
    [
      "run",
      "--agent-def",
      ws.agentMd,
      "--tools-file",
      ws.toolsYaml,
      "--in-session",
      ws.sessionPath,
      "--prompt-file",
      promptPath,
      "--output",
      "json",
    ],
    env,
    opts.timeoutSecs
  );
  assert.equal(res.status, 0, `resume exit=${res.status}, stderr:\n${res.stderr}`);
  assert.equal(res.envelope.ended_because, "completed");
  assert.ok(
    String(res.envelope.response || "").includes(ws.skillToken),
    `Resumed turn forgot skill token ${ws.skillToken}; got:\n${res.envelope.response}`
  );
}

function runSessionEndsScenario(atomaBin, ws, env, opts) {
  const beforeTraceLen = readTrace(ws.tracePath).length;
  const promptPath = path.join(ws.workDir, "prompt-end.txt");
  fs.writeFileSync(
    promptPath,
    "Call `demo`'s `finish` tool with `summary: \"e2e_end\"`, then print `SHOULD_NOT_BE_EMITTED`.\n",
    "utf8"
  );
  const res = runAtoma(
    atomaBin,
    [
      "run",
      "--agent-def",
      ws.agentMd,
      "--tools-file",
      ws.toolsYaml,
      "--prompt-file",
      promptPath,
      "--output",
      "json",
    ],
    env,
    opts.timeoutSecs
  );
  assert.equal(res.status, 0, `session-ends exit=${res.status}, stderr:\n${res.stderr}`);
  assert.equal(res.envelope.ended_because, "completed");
  assert.equal(res.envelope.response, null, "Expected trailing text suppressed (response=null)");
  assert.equal(res.envelope.finish_reason, null);
  const deltaTrace = readTrace(ws.tracePath).slice(beforeTraceLen);
  assert.ok(
    deltaTrace.some((e) => e.event === "tools/call" && e.serverMode === "main" && e.name === "finish"),
    "Trace missing demo.finish tools/call"
  );
}

function runStopFileScenario(atomaBin, ws, env, opts) {
  const stopFilePath = ws.stopFilePath;
  if (fs.existsSync(stopFilePath)) fs.unlinkSync(stopFilePath);

  const beforeTraceLen = readTrace(ws.tracePath).length;
  const promptPath = path.join(ws.workDir, "prompt-stop.txt");
  fs.writeFileSync(
    promptPath,
    "Call `demo`'s `slow_tool` with `delay_ms: 10000`, wait for it, and then report its result.\n",
    "utf8"
  );

  const startedAt = Date.now();
  const res = runAtoma(
    atomaBin,
    [
      "run",
      "--agent-def",
      ws.agentMd,
      "--tools-file",
      ws.stopToolsYaml,
      "--stop-file",
      stopFilePath,
      "--prompt-file",
      promptPath,
      "--output",
      "json",
    ],
    env,
    opts.timeoutSecs
  );
  const elapsedMs = Date.now() - startedAt;
  assert.equal(res.status, 2, `stop-file expected soft-stop exit 2, got ${res.status}\n${res.stderr}`);
  assert.equal(res.envelope.ended_because, "stopped");
  assert.equal(res.envelope.response, null);

  const deltaTrace = readTrace(ws.tracePath).slice(beforeTraceLen);
  assert.ok(
    deltaTrace.some((e) => e.event === "before_tool" && e.tool.endsWith("slow_tool")),
    "before_tool hook never fired for slow_tool"
  );
  assert.ok(
    elapsedMs < 35000,
    `stop-file cancellation took unexpectedly long (${elapsedMs}ms)`
  );
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  const atomaBin = resolveAtomaBinary(opts);
  const failures = [];

  for (const provider of opts.providers) {
    const workDir = fs.mkdtempSync(path.join(os.tmpdir(), `atoma-e2e-${provider}-`));
    const stopFilePath = path.join(workDir, "STOP");
    const grantedToken = `e2e_granted_${crypto.randomBytes(4).toString("hex")}`;
    const ungrantedToken = `e2e_copilot_${crypto.randomBytes(4).toString("hex")}`;
    const model = defaultModelFor(provider, opts);
    const ws = {
      ...setupWorkspace(workDir, provider, model, grantedToken, stopFilePath),
      workDir,
      stopFilePath,
      ungrantedToken,
    };

    let env;
    try {
      env = buildProviderEnv(provider, grantedToken, ungrantedToken, opts);
    } catch (err) {
      failures.push({ provider, scenario: "setup", error: err.message });
      console.error(`[FAIL] ${provider}/setup: ${err.message}`);
      continue;
    }

    console.log(`\n=== E2E Provider: ${provider} (model=${model}) ===`);
    for (const scenario of opts.scenarios) {
      const label = `${provider}/${scenario}`;
      const t0 = Date.now();
      try {
        if (scenario === "tools") runToolsScenario(atomaBin, ws, env, opts, provider);
        else if (scenario === "resume") runResumeScenario(atomaBin, ws, env, opts);
        else if (scenario === "session-ends") runSessionEndsScenario(atomaBin, ws, env, opts);
        else if (scenario === "stop-file") runStopFileScenario(atomaBin, ws, env, opts);
        else throw new Error(`Unknown scenario: ${scenario}`);
        console.log(`[PASS] ${label} (${((Date.now() - t0) / 1000).toFixed(1)}s)`);
      } catch (err) {
        const msg = err && err.stack ? err.stack : String(err);
        failures.push({ provider, scenario, error: msg });
        console.error(`[FAIL] ${label}: ${msg}`);
      }
    }

    if (!opts.keepTmp && failures.every((f) => f.provider !== provider)) {
      fs.rmSync(workDir, { recursive: true, force: true });
    } else if (opts.keepTmp || failures.some((f) => f.provider === provider)) {
      console.log(`[info] Kept workspace for ${provider}: ${workDir}`);
    }
  }

  console.log("\n=== E2E Summary ===");
  if (failures.length === 0) {
    console.log(`ALL PASSED (${opts.providers.join(", ")})`);
    process.exit(0);
  }
  for (const f of failures) {
    console.error(`- ${f.provider}/${f.scenario}`);
  }
  process.exit(1);
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
