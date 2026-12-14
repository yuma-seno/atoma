#!/usr/bin/env node
/**
 * Cross-platform Atoma hook handler for E2E verification.
 *
 * Subcommands (`node hook.mjs <before|after|compaction>`):
 *   - before    : blocks `blocked_by_hook`, writes E2E_TOUCH_STOP_FILE on `slow_tool`, allows all else
 *   - after     : returns `{ notice: "AFTER_HOOK_VERIFIED" }` for `ping` calls
 *   - compaction: returns `{ archived: true }`
 */

import fs from "node:fs";

let kind = "";
let traceFile = process.env.E2E_TRACE_FILE || "";
let touchStopFile = process.env.E2E_TOUCH_STOP_FILE || "";
const argv = process.argv.slice(2);
for (let i = 0; i < argv.length; i += 1) {
  if (argv[i] === "--trace" && argv[i + 1]) {
    traceFile = argv[++i];
  } else if (argv[i] === "--touch-stop" && argv[i + 1]) {
    touchStopFile = argv[++i];
  } else if (!kind) {
    kind = argv[i];
  }
}

function appendTrace(entry) {
  if (!traceFile) return;
  fs.appendFileSync(traceFile, JSON.stringify({ ts: Date.now(), ...entry }) + "\n", "utf8");
}

let raw = "";
for await (const chunk of process.stdin) {
  raw += chunk.toString("utf8");
}

let payload = {};
try {
  payload = JSON.parse(raw || "{}");
} catch {
  payload = { raw };
}

if (kind === "before") {
  const tool = String(payload.tool || "");
  appendTrace({ event: "before_tool", tool, agent: payload.agent || "" });

  if (tool === "demo__blocked_by_hook" || tool === "blocked_by_hook") {
    process.stdout.write(
      JSON.stringify({ allow: false, reason: "HOOK_BLOCKED_BY_BEFORE_TOOL" })
    );
    process.exit(0);
  }

  if (
    (tool === "demo__slow_tool" || tool === "slow_tool") &&
    touchStopFile
  ) {
    fs.writeFileSync(touchStopFile, "stop\n", "utf8");
  }

  process.stdout.write(JSON.stringify({ allow: true }));
  process.exit(0);
}

if (kind === "after") {
  const tool = String(payload.tool || "");
  appendTrace({
    event: "after_tool",
    tool,
    agent: payload.agent || "",
    hasResult: typeof payload.result === "string",
  });
  if (tool === "demo__ping" || tool === "ping") {
    process.stdout.write(JSON.stringify({ notice: "AFTER_HOOK_VERIFIED" }));
  } else {
    process.stdout.write(JSON.stringify({}));
  }
  process.exit(0);
}

if (kind === "compaction") {
  appendTrace({
    event: "before_compaction",
    agent: payload.agent || "",
    prompt_tokens: payload.prompt_tokens,
    context_limit: payload.context_limit,
  });
  process.stdout.write(JSON.stringify({ archived: true }));
  process.exit(0);
}

process.stderr.write(`Unknown hook kind: ${kind}\n`);
process.exit(1);
