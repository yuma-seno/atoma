#!/usr/bin/env bun
// @bun

// src/entrypoints/machinery/decide-turn-ending.ts
import { parseArgs } from "util";

// src/domain/work/addressee.ts
var resolvedAgainstRoster = Symbol("atomaton.addressee");
function resolver(roster) {
  let snapshot;
  return (name) => {
    const trimmed = name.trim();
    if (trimmed === "")
      return { kind: "nobody" };
    const known = snapshot ??= roster();
    if (known.length === 0)
      return { kind: "unverified", addressee: { [resolvedAgainstRoster]: trimmed } };
    if (!known.includes(trimmed))
      return { kind: "unknown", name: trimmed, known };
    return { kind: "resolved", addressee: { [resolvedAgainstRoster]: trimmed } };
  };
}
function addresseeName(addressee) {
  return addressee[resolvedAgainstRoster];
}
function addresseeOf(resolution) {
  return resolution.kind === "resolved" ? resolution.addressee : undefined;
}

// src/domain/work/turn.ts
function endingOf(signals) {
  const next = signals.directive === undefined ? undefined : { agent: signals.directive };
  const held = workOpenUnder(signals) ? { openUnder: true } : {};
  const stillComing = signals.chainContinues || signals.chainContinuesUnread === true;
  if (!signals.succeeded || signals.endedBecause === "failed")
    return { ended: "failed", ...held };
  if (signals.endedBecause === "loop")
    return { ended: "looped", ...held };
  if (signals.endedBecause === "stopped")
    return { ended: "stopped", ...held };
  if (signals.endedBecause === "iterations" || signals.endedBecause === "runtime" || signals.endedBecause === "context_limit")
    return { ended: "spent", ...held };
  if (signals.loopLimitReached)
    return { ended: "chain-over", ...next ? { next } : {}, ...held };
  if (next)
    return { ended: "handed-off", next, ...stillComing ? { continues: true } : {} };
  if (workOpenUnder(signals))
    return { ended: "parked" };
  const continues = stillComing ? { continues: true } : {};
  if (!signals.merged && (signals.readinessUnread === true || waitingOnChecks(signals.readinessBlockers)))
    return { ended: "awaiting-checks", ...continues };
  if (!signals.reported)
    return { ended: "no-report", ...continues };
  return { ended: "finished", ...continues };
}
var CHECKS_NOT_YET_LANDED = ["checks-missing", "checks-pending", "checks-stale"];
function waitingOnChecks(blockers) {
  if (blockers === undefined || blockers.length === 0)
    return false;
  return blockers.every((kind) => CHECKS_NOT_YET_LANDED.includes(kind));
}
function shouldReleaseGuard(ending) {
  if (ending.openUnder === true)
    return false;
  if (ending.continues === true)
    return false;
  return ending.ended !== "handed-off" && ending.ended !== "parked" && ending.ended !== "awaiting-checks";
}
function workOpenUnder(signals) {
  return signals.openUnderUnread === true || (signals.openUnder ?? 0) > 0;
}
function armsChecksWait(ending) {
  return ending.ended === "awaiting-checks";
}
function nextToDispatch(ending) {
  return ending.ended === "handed-off" ? ending.next : undefined;
}
function refusedByChainLimit(ending) {
  return ending.ended === "chain-over" ? ending.next : undefined;
}

// src/adapters/runner/agent-definitions.ts
import { readdirSync } from "fs";

// src/domain/machinery/machinery-layout.ts
var USER_ROOT = ".github/atomaton";
var RUNTIME_ROOT = ".github/atomaton-runtime";
var CONFIG_FILE = `${USER_ROOT}/config.yaml`;
var AGENT_DEFINITIONS_DIR = `${USER_ROOT}/agent-definitions`;
var PROMPT_TEMPLATE = `${USER_ROOT}/prompt-template.md`;
var SKILLS_DIR = `${USER_ROOT}/skills`;
var TOOLS_DIR = `${RUNTIME_ROOT}/tools`;
var TOOL_DEFAULTS_FILE = `${TOOLS_DIR}/defaults.yaml`;
var DELEGATES_DIR = `${USER_ROOT}/delegates`;
var DELEGATES_FILE = `${DELEGATES_DIR}/delegates.yaml`;
var TOOL_HOOKS_DIR = `${TOOLS_DIR}/hooks`;
var TOOL_PACKAGES_FILE = `${TOOLS_DIR}/packages.json`;
var RULESETS_DIR = `${USER_ROOT}/rulesets`;
var SCRIPTS_DIR = `${RUNTIME_ROOT}/scripts`;
var CONFIG_DECLARATION = `${RUNTIME_ROOT}/config-declaration.json`;
var MACHINERY_ROOT_VAR = "ATOMATON_MACHINERY_ROOT";

// src/adapters/runner/machinery.ts
function machineryRoot() {
  return process.env[MACHINERY_ROOT_VAR]?.trim() || undefined;
}
function machineryPath(relative) {
  const root = machineryRoot();
  return root ? `${root}/${relative}` : relative;
}

// src/adapters/runner/agent-definitions.ts
function agentDefinitionsDir() {
  return machineryPath(AGENT_DEFINITIONS_DIR);
}
function agentResolver(defDir = agentDefinitionsDir()) {
  return resolver(() => definedAgents(defDir));
}
function definedAgents(defDir = agentDefinitionsDir()) {
  try {
    return readdirSync(defDir, { withFileTypes: true }).filter((entry) => entry.isFile() && entry.name.endsWith(".md")).map((entry) => entry.name.slice(0, -".md".length)).sort();
  } catch {
    return [];
  }
}

// src/entrypoints/machinery/lib/flags.ts
function isTrue(value) {
  return value === "true";
}

// src/entrypoints/machinery/lib/script-ref.ts
import { basename } from "path";
import { fileURLToPath } from "url";
function defineScript(importMetaUrl) {
  return { runtimePath: `${SCRIPTS_DIR}/${basename(fileURLToPath(importMetaUrl))}` };
}

// src/entrypoints/machinery/lib/step-output.ts
import { appendFileSync } from "fs";
function stepOutputPath() {
  return process.env.GITHUB_OUTPUT;
}
function writeStepOutput(outputs, options = {}) {
  let text = "";
  for (const [name, value] of Object.entries(outputs)) {
    text += typeof value === "object" ? block(name, value.multiline) : `${name}=${value}
`;
  }
  const path = stepOutputPath();
  if (path)
    appendFileSync(path, text);
  else if (options.stdout)
    process.stdout.write(text);
}
function block(name, value) {
  const delimiter = Array.from(crypto.getRandomValues(new Uint8Array(15))).map((b) => b.toString(16).padStart(2, "0")).join("");
  const body = value === "" || value.endsWith(`
`) ? value : `${value}
`;
  return `${name}<<${delimiter}
${body}${delimiter}
`;
}

// src/entrypoints/machinery/decide-turn-ending.ts
var ref = defineScript(import.meta.url);
function main() {
  const { values } = parseArgs({
    args: Bun.argv.slice(2),
    options: {
      outcome: { type: "string" },
      "ended-because": { type: "string" },
      "loop-limit-reached": { type: "string" },
      "chain-continues": { type: "string" },
      "chain-continues-unread": { type: "string" },
      "open-under": { type: "string" },
      "open-under-unread": { type: "string" },
      "readiness-blockers": { type: "string" },
      "readiness-unread": { type: "string" },
      merged: { type: "string" },
      directive: { type: "string" },
      reported: { type: "string" }
    }
  });
  if (!values.outcome) {
    console.error("decide-turn-ending: --outcome missing/empty -- treating as a failed turn (releases the guard)");
  }
  const directive = addresseeOf(agentResolver()(values.directive ?? ""));
  const parsedOpenUnder = Number.parseInt(values["open-under"] ?? "", 10);
  const openUnder = Number.isFinite(parsedOpenUnder) ? parsedOpenUnder : undefined;
  const openUnderUnread = isTrue(values["open-under-unread"]);
  const ending = endingOf({
    succeeded: values.outcome === "success",
    endedBecause: values["ended-because"] ?? "",
    loopLimitReached: isTrue(values["loop-limit-reached"]),
    chainContinues: isTrue(values["chain-continues"]),
    chainContinuesUnread: isTrue(values["chain-continues-unread"]),
    openUnder,
    openUnderUnread,
    directive,
    reported: isTrue(values.reported),
    readinessBlockers: (values["readiness-blockers"] ?? "").split(",").map((kind) => kind.trim()).filter(Boolean),
    readinessUnread: isTrue(values["readiness-unread"]),
    merged: isTrue(values.merged)
  });
  const dispatched = nextToDispatch(ending);
  const refused = refusedByChainLimit(ending);
  const published = {
    ended: ending.ended,
    should_release: String(shouldReleaseGuard(ending)),
    dispatch_to: dispatched === undefined ? "" : addresseeName(dispatched.agent),
    chain_over_to: refused === undefined ? "" : addresseeName(refused.agent),
    arm_checks: String(armsChecksWait(ending)),
    held_by_open_work: String(workOpenUnder({ openUnder, openUnderUnread }))
  };
  writeStepOutput(published);
  console.error(`decide-turn-ending: outcome=${values.outcome ?? "(missing)"} -> ` + Object.entries(published).map(([key, value]) => `${key}=${value || "(none)"}`).join(" "));
}
if (import.meta.main)
  main();
export {
  ref
};
