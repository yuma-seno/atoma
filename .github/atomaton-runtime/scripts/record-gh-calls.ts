// @bun
// src/entrypoints/machinery/record-gh-calls.ts
import { writeFileSync } from "fs";
import { join } from "path";
import { parseArgs } from "util";

// src/adapters/github/gh-call-file.ts
import { appendFileSync, existsSync, readFileSync } from "fs";

// src/domain/delivery/api-usage.ts
var VALUE_FLAGS = new Set([
  "-X",
  "--method",
  "-f",
  "--raw-field",
  "-F",
  "--field",
  "-H",
  "--header",
  "-q",
  "--jq",
  "-t",
  "--template",
  "--input",
  "-R",
  "--repo",
  "--cache",
  "--hostname"
]);
var GH_CALLS_FILE_ENV = "ATOMATON_GH_CALLS_FILE";
function buildGhCallRecord(lines, env, at) {
  const counts = {};
  const coreUsed = {};
  for (const text of lines) {
    if (text.trim() === "")
      continue;
    let line;
    try {
      line = JSON.parse(text);
    } catch {
      continue;
    }
    for (const [key, n] of Object.entries(line.counts ?? {}))
      counts[key] = (counts[key] ?? 0) + n;
    if (line.coreUsed?.start !== undefined)
      coreUsed.start = line.coreUsed.start;
    if (line.coreUsed?.end !== undefined)
      coreUsed.end = line.coreUsed.end;
  }
  return {
    runId: env.GITHUB_RUN_ID ?? "",
    attempt: env.GITHUB_RUN_ATTEMPT ?? "",
    workflow: env.GITHUB_WORKFLOW ?? "",
    job: env.GITHUB_JOB ?? "",
    at,
    counts,
    ...Object.keys(coreUsed).length > 0 ? { coreUsed } : {}
  };
}
function ghCallTotal(record) {
  return Object.values(record.counts).reduce((a, b) => a + b, 0);
}
function ghCallRecordLine(record) {
  return `[gh-calls] workflow=${record.workflow} job=${record.job} total=${ghCallTotal(record)}`;
}

// src/adapters/github/gh-call-file.ts
function readGhCallLines(file) {
  return existsSync(file) ? readFileSync(file, "utf8").split(`
`) : [];
}

// src/entrypoints/machinery/lib/script-ref.ts
import { basename } from "path";
import { fileURLToPath } from "url";

// src/domain/machinery/machinery-layout.ts
var USER_ROOT = ".github/atomaton";
var RUNTIME_ROOT = ".github/atomaton-runtime";
var CONFIG_FILE = `${USER_ROOT}/config.yaml`;
var MODELS_FILE = `${USER_ROOT}/models.yaml`;
var AGENT_DEFINITIONS_DIR = `${USER_ROOT}/agent-definitions`;
var PROMPT_TEMPLATE = `${USER_ROOT}/prompt-template.md`;
var SKILLS_DIR = `${USER_ROOT}/skills`;
var USER_README = `${USER_ROOT}/README.md`;
var TOOLS_DIR = `${RUNTIME_ROOT}/tools`;
var DEFAULTS_FILE = `${RUNTIME_ROOT}/defaults.yaml`;
var DELEGATES_DIR = `${USER_ROOT}/delegates`;
var DELEGATES_FILE = `${DELEGATES_DIR}/delegates.yaml`;
var TOOL_HOOKS_DIR = `${TOOLS_DIR}/hooks`;
var TOOL_PACKAGES_FILE = `${TOOLS_DIR}/packages.json`;
var RULESETS_DIR = `${USER_ROOT}/rulesets`;
var SCRIPTS_DIR = `${RUNTIME_ROOT}/scripts`;
var LOCAL_SCRIPTS_DIR = `${RUNTIME_ROOT}/local-scripts`;
var RELEASE_VERIFY_ENTRY = `${SCRIPTS_DIR}/validate-deliverable.ts`;
var CONFIG_DECLARATION = `${RUNTIME_ROOT}/config-declaration.json`;

// src/entrypoints/machinery/lib/script-ref.ts
function defineScript(importMetaUrl) {
  return { runtimePath: `${SCRIPTS_DIR}/${basename(fileURLToPath(importMetaUrl))}` };
}

// src/entrypoints/machinery/record-gh-calls.ts
var ref = defineScript(import.meta.url);
function recordFileName(record) {
  return `gh-calls-${record.job}.json`;
}
function main() {
  const { values } = parseArgs({ args: Bun.argv.slice(2), options: { "out-dir": { type: "string" } } });
  try {
    const lines = readGhCallLines(process.env[GH_CALLS_FILE_ENV] ?? "");
    const record = buildGhCallRecord(lines, process.env, new Date().toISOString());
    console.log(ghCallRecordLine(record));
    writeFileSync(join(values["out-dir"] ?? ".", recordFileName(record)), `${JSON.stringify(record)}
`);
  } catch (error) {
    console.log(`[gh-calls] could not be recorded: ${error.message.split(`
`)[0]}`);
  }
}
if (import.meta.main)
  main();
export {
  recordFileName,
  ref
};
