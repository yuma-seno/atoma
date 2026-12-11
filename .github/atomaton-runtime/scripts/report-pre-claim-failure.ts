#!/usr/bin/env bun
// @bun

// src/entrypoints/machinery/report-pre-claim-failure.ts
import { parseArgs } from "util";

// src/adapters/github/gh.ts
function run(cmd, env) {
  const proc = Bun.spawnSync({
    cmd,
    stdout: "pipe",
    stderr: "pipe",
    ...env === undefined ? {} : { env }
  });
  return {
    code: proc.exitCode ?? 1,
    stdout: proc.stdout ? proc.stdout.toString("utf8").trim() : "",
    stderr: proc.stderr ? proc.stderr.toString("utf8").trim() : ""
  };
}
function ghCommand() {
  const fake = (process.env.ATOMATON_FAKE_GH ?? "").trim();
  return fake ? [process.execPath, fake] : ["gh"];
}
function gh(...args) {
  return runGh(args);
}
var REST_DISPATCH = /(?:^|\/)actions\/workflows\/[^/]+\/dispatches(?:[?#]|$)/;
function refuseDispatch(args) {
  const runs = args.some((arg, index) => arg === "workflow" && args[index + 1] === "run");
  const rest = args.find((arg) => REST_DISPATCH.test(arg));
  if (!runs && rest === undefined)
    return;
  const shape = runs ? "`gh workflow run`" : `\`gh api ${rest}\``;
  throw new Error(`${shape} would start a workflow run behind dispatchWorkflow's back. Dispatch through ` + "`dispatchWorkflow` (adapters/github/gh.ts). Its callers are the stand-ins in " + "`adapters/actions/dispatch-targets.ts`, `dispatch.ts` for an agent hand-off and " + "`entrypoints/machinery/validate-pull-request.ts` for CI, and they are what refuse a " + "closed target, write the ops-log entry and stand in for the event GitHub did not deliver. " + "An argv built here does none of that.");
}
function runGh(args, env) {
  refuseDispatch(args);
  return run([...ghCommand(), ...args], env);
}
function ghRead(...args) {
  return retryRead(args, () => gh(...args));
}
var READ_RETRY_DELAY_MS = [2000, 6000];
function retryRead(argv, attempt) {
  let result = attempt();
  for (const delay of READ_RETRY_DELAY_MS) {
    if (result.code === 0 || !looksTransient(result))
      return result;
    console.error(`::warning::gh ${argv.slice(0, 2).join(" ")} failed transiently, retrying: ${result.stderr || result.stdout}`);
    Bun.sleepSync(delay);
    result = attempt();
  }
  return result;
}
function looksTransient(result) {
  const text = `${result.stderr} ${result.stdout}`;
  if (/HTTP (429|5[0-9][0-9])(?![0-9])/.test(text))
    return true;
  return /(timeout|timed out|connection reset|unexpected EOF|TLS handshake|temporary failure)/i.test(text);
}
function graphqlArgs(query, variables) {
  const args = ["api", "graphql", "-f", `query=${query}`];
  for (const [key, value] of Object.entries(variables)) {
    args.push("-F", `${key}=${value}`);
  }
  return args;
}
function graphqlResult({ code, stdout, stderr }) {
  if (code !== 0) {
    throw new Error(`GraphQL query failed: ${stderr || stdout.slice(0, 200)}`);
  }
  const result = JSON.parse(stdout);
  if (result.errors) {
    throw new Error(`GraphQL errors: ${JSON.stringify(result.errors)}`);
  }
  return result.data;
}
function ghGraphqlRead(query, variables = {}) {
  return graphqlResult(ghRead(...graphqlArgs(query, variables)));
}
function mustSucceed(result, what) {
  if (result.code !== 0)
    throw new Error(`could not ${what}: ${result.stderr || result.stdout}`);
}
function splitConcatenatedJson(text) {
  const results = [];
  let depth = 0;
  let start = -1;
  let inString = false;
  let escaped = false;
  for (let i = 0;i < text.length; i++) {
    const c = text[i];
    if (inString) {
      if (escaped)
        escaped = false;
      else if (c === "\\")
        escaped = true;
      else if (c === '"')
        inString = false;
      continue;
    }
    if (c === '"') {
      inString = true;
      continue;
    }
    if (c === "{" || c === "[") {
      if (depth === 0)
        start = i;
      depth++;
    } else if (c === "}" || c === "]") {
      depth--;
      if (depth === 0 && start !== -1) {
        results.push(JSON.parse(text.slice(start, i + 1)));
        start = -1;
      }
    }
  }
  return results;
}

// src/adapters/github/comments.ts
function commentOnDetailed(repo, number, body) {
  const result = gh("issue", "comment", String(number), "--repo", repo, "--body", body);
  return { ...result, ok: result.code === 0 };
}

// src/domain/work/agent-name.ts
var AGENT_NAME_PATTERN = "[a-z][a-z0-9-]*";
var AGENT_NAME_RE = new RegExp(`^${AGENT_NAME_PATTERN}$`);

// src/shared/fence.ts
function fenceSegments(text) {
  const lines = text.match(/[^\n]*\n|[^\n]+$/g) ?? [];
  const segments = [];
  let open = null;
  let current = { text: "", code: false };
  let startsBlock = true;
  let previousDepth = 0;
  const flush = () => {
    if (current.text)
      segments.push(current);
    current = { text: "", code: false };
  };
  for (let index = 0;index < lines.length; index += 1) {
    const line = lines[index];
    const bare = line.replace(/\r?\n$/, "");
    const { depth, rest } = stripQuotes(bare, Number.POSITIVE_INFINITY);
    if (depth > previousDepth)
      startsBlock = true;
    previousDepth = depth;
    if (open !== null && depth < open.depth) {
      flush();
      open = null;
      startsBlock = true;
    }
    if (open === null) {
      const fence = FENCE.exec(rest);
      if (fence !== null && (fence[1][0] !== "`" || !fence[2].includes("`"))) {
        flush();
        open = { char: fence[1][0], length: fence[1].length, depth, indent: null };
        current = { text: line, code: true };
        startsBlock = false;
        continue;
      }
      const indented = INDENTED_FENCE.exec(rest);
      const opensIndented = indented !== null && startsBlock && (indented[2][0] !== "`" || !indented[3].includes("`")) && hasIndentedCloser(lines, index, depth, indented[1].length, indented[2]);
      if (opensIndented) {
        flush();
        open = {
          char: indented[2][0],
          length: indented[2].length,
          depth,
          indent: indented[1].length
        };
        current = { text: line, code: true };
        startsBlock = false;
        continue;
      }
      current.text += line;
      startsBlock = indented !== null && !startsBlock ? false : endsBlock(rest);
      continue;
    }
    current.text += line;
    if (closesFence(stripQuotes(bare, open.depth).rest, open)) {
      flush();
      open = null;
      startsBlock = true;
    }
  }
  flush();
  return segments;
}
var FENCE = /^ {0,3}(`{3,}|~{3,})(.*)$/;
var INDENTED_FENCE = /^( {4,})(`{3,}|~{3,})(.*)$/;
var ATX_HEADING = /^ {0,3}#{1,6}(?:[ \t]|$)/;
var THEMATIC_BREAK = /^ {0,3}(?:(?:\*[ \t]*){3,}|(?:-[ \t]*){3,}|(?:_[ \t]*){3,})$/;
var LIST_ITEM = /^ {0,3}(?:[-+*]|\d{1,9}[.)])(?:[ \t]+|$)/;
function endsBlock(rest) {
  if (rest.trim() === "")
    return true;
  return ATX_HEADING.test(rest) || THEMATIC_BREAK.test(rest) || LIST_ITEM.test(rest) || FENCE.test(rest) || INDENTED_FENCE.test(rest);
}
function closesFence(rest, open) {
  if (open.indent === null) {
    const normal = FENCE.exec(rest);
    return normal !== null && normal[1][0] === open.char && normal[1].length >= open.length && normal[2].trim() === "";
  }
  const indented = INDENTED_FENCE.exec(rest);
  if (indented === null)
    return false;
  const indent = indented[1].length;
  return indent >= 4 && indent <= open.indent + 3 && indented[2][0] === open.char && indented[2].length >= open.length && indented[3].trim() === "";
}
function hasIndentedCloser(lines, opener, depth, indent, marker) {
  for (let index = opener + 1;index < lines.length; index += 1) {
    const bare = lines[index].replace(/\r?\n$/, "");
    const { depth: lineDepth, rest } = stripQuotes(bare, depth);
    if (lineDepth < depth)
      return false;
    if (rest.trim() !== "" && rest.length - rest.trimStart().length < indent)
      return false;
    if (closesFence(rest, { char: marker[0], length: marker.length, depth, indent }))
      return true;
  }
  return false;
}
function stripQuotes(line, limit) {
  let rest = line;
  let depth = 0;
  while (depth < limit) {
    const marker = /^ {0,3}> ?/.exec(rest);
    if (marker === null)
      break;
    rest = rest.slice(marker[0].length);
    depth += 1;
  }
  return { depth, rest };
}

// src/domain/work/mention.ts
var LOGIN_PATTERN = "[A-Za-z0-9](?:[A-Za-z0-9]|-(?=[A-Za-z0-9])){0,38}";
var MENTION = new RegExp(`(^|[^\\w@/-])@(${LOGIN_PATTERN})\\b(?!\\/)`, "g");
function mentionPrefix(login) {
  const name = (login ?? "").trim();
  return name ? `@${name} ` : "";
}

// src/adapters/github/tags.ts
var TAG_PREFIX = `atomaton:`;
var EVERY_TAG_PATTERN = [];
function makeTag(key, valuePattern, parse, render) {
  const pattern = `<!--\\s*${TAG_PREFIX}${key}=(?:${valuePattern})\\s*-->`;
  EVERY_TAG_PATTERN.push(pattern);
  const re = new RegExp(`<!--\\s*${TAG_PREFIX}${key}=(${valuePattern})\\s*-->`);
  const read = (text) => {
    const m = re.exec(text);
    return m ? parse(m[1]) : undefined;
  };
  return {
    marker: `${TAG_PREFIX}${key}`,
    write: (value) => `<!-- ${TAG_PREFIX}${key}=${render(value)} -->`,
    read,
    readProse: (text) => read(proseOnly(text)),
    has: (text) => re.test(text),
    hasProse: (text) => re.test(proseOnly(text)),
    search: (value) => `${TAG_PREFIX}${key}=${render(value)}`
  };
}
function numericTag(key) {
  return makeTag(key, "\\d+", Number, String);
}
function stringTag(key, valuePattern) {
  return makeTag(key, valuePattern, (raw) => raw, (value) => value);
}
function makeCompoundTag(key, valuePattern, parse, render, searchValue) {
  const pattern = `<!--\\s*${TAG_PREFIX}${key}=(?:${valuePattern})\\s*-->`;
  EVERY_TAG_PATTERN.push(pattern);
  const re = new RegExp(`<!--\\s*${TAG_PREFIX}${key}=(?:${valuePattern})\\s*-->`);
  const read = (text) => {
    const m = re.exec(text);
    return m ? parse(m) : undefined;
  };
  return {
    marker: `${TAG_PREFIX}${key}`,
    write: (value) => `<!-- ${TAG_PREFIX}${key}=${render(value)} -->`,
    read,
    readProse: (text) => read(proseOnly(text)),
    has: (text) => re.test(text),
    hasProse: (text) => re.test(proseOnly(text)),
    search: searchValue
  };
}
var STOP_TAG = stringTag("stop", "requested");
var ENDED_TAG = makeCompoundTag("ended", String.raw`(stopped|limit|done|handoff|waiting|refused) answers=(\d+) run=(\d+)`, (match) => {
  const verb = match[1];
  const answers = match[2];
  const run = match[3];
  if (verb === undefined || answers === undefined || run === undefined)
    return;
  return { verb, answers: Number(answers), run: Number(run) };
}, ({ verb, answers, run }) => `${verb} answers=${answers} run=${run}`, ({ verb }) => `atomaton:ended=${verb}`);
var TOOK_TAG = makeCompoundTag("took", String.raw`(\d+) run=(\d+)`, (match) => {
  const ask = match[1];
  const run = match[2];
  if (ask === undefined || run === undefined)
    return;
  return { ask: Number(ask), run: Number(run) };
}, ({ ask, run }) => `${ask} run=${run}`, ({ ask }) => `atomaton:took=${ask}`);
var HANDOVER_TAG = makeCompoundTag("handover", String.raw`(wrapped-up) ask=(\d+) run=(\d+)`, (match) => {
  const state = match[1];
  const ask = match[2];
  const run = match[3];
  if (state !== "wrapped-up" || ask === undefined || run === undefined)
    return;
  return { state, ask: Number(ask), run: Number(run) };
}, ({ state, ask, run }) => `${state} ask=${ask} run=${run}`, ({ state }) => `atomaton:handover=${state}`);
var SUPERSEDE_TAG = makeCompoundTag("supersede", String.raw`(\d+) by=(\d+) run=(\d+)`, (match) => {
  const supersede = match[1];
  const by = match[2];
  const run = match[3];
  if (supersede === undefined || by === undefined || run === undefined)
    return;
  return { supersede: Number(supersede), by: Number(by), run: Number(run) };
}, ({ supersede, by, run }) => `${supersede} by=${by} run=${run}`, ({ supersede }) => `atomaton:supersede=${supersede}`);
var PARENT_ISSUE_TAG = numericTag("parent-issue");
var NOTIFY_TAG = stringTag("notify", LOGIN_PATTERN);
var ORIGIN_AGENT_TAG = stringTag("origin-agent", AGENT_NAME_PATTERN);
var DISPATCH_TAG = stringTag("dispatch", AGENT_NAME_PATTERN);
var AGENT_TAG = stringTag("agent", AGENT_NAME_PATTERN);
var EXPIRY_HEAD_TAG = stringTag("expiry-head", "[0-9a-f]{7,40}");
var REPORT_HEAD_TAG = stringTag("report-head", "[0-9a-f]{7,40}");
var CHANGED_TAG = stringTag("changed", "yes|no");
var LLM_CONTEXT_TAG = stringTag("llm-context", "include|exclude");
var AGGREGATED_TAG = numericTag("aggregated");
var SUB_RESULT_TAG = numericTag("sub-result");
var HOLD_TAG = stringTag("hold", "validation");
var WORKFLOW_NOTICE_TAG = stringTag("workflow-notice", "posted");
var SESSION_UNSAVED_TAG = stringTag("session", "unsaved");
var PATROL_TAG = stringTag("patrol", "redispatched|escalated");
var QUOTES_TAG = numericTag("quotes");
function isQuotation(body) {
  return QUOTES_TAG.has(body);
}
function isResultComment(body) {
  if (isQuotation(body))
    return false;
  if (!AGENT_TAG.hasProse(body))
    return false;
  const verb = ENDED_TAG.readProse(body)?.verb;
  return verb !== "waiting" || CHANGED_TAG.hasProse(body);
}
function withoutTags(text) {
  return fenceSegments(text).map((segment) => segment.code ? segment.text : stripTags(segment.text)).join("");
}
function stripTags(text) {
  const tags = EVERY_TAG_PATTERN.join("|");
  const lineEnd = String.raw`(?:\r?\n|(?:\\r)?\\n)?`;
  return text.replace(new RegExp(String.raw`(?:^[ \t]*)?(?:${tags})[ \t]*${lineEnd}`, "gm"), "");
}
function proseOnly(text) {
  return fenceSegments(text).map((segment) => segment.code ? `
` : segment.text).join("");
}

// src/adapters/github/handover-record.ts
function handoverRecordBody(record, body) {
  return [LLM_CONTEXT_TAG.write("exclude"), HANDOVER_TAG.write(record), body].join(`
`);
}

// src/adapters/github/parent-issue.ts
function log(message) {
  console.error(`[atomaton-parent] ${message}`);
}
function parentIssueOf(repo, issue) {
  const [owner, name] = repo.split("/", 2);
  if (!owner || !name) {
    const why = `'${repo}' is not an owner/name repository, so #${issue}'s parent could not be asked for`;
    log(`WARN ${why}`);
    return { known: false, why };
  }
  try {
    const data = ghGraphqlRead("query($owner:String!,$repo:String!,$num:Int!){repository(owner:$owner,name:$repo){issue(number:$num){parent{number}}}}", { owner, repo: name, num: issue });
    return { known: true, parent: data.repository.issue.parent?.number ?? 0 };
  } catch (error) {
    const why = `could not read the parent of #${issue}: ${error.message}`;
    log(`WARN ${why}`);
    return { known: false, why };
  }
}
var MAX_PARENT_HOPS = 6;
function* parentChain(start, read, maxHops = MAX_PARENT_HOPS) {
  const visited = new Set;
  let current = start;
  for (let hop = 0;hop < maxHops; hop++) {
    if (visited.has(current))
      return;
    visited.add(current);
    const { data, parent } = read(current);
    yield { number: current, data, parent };
    if (!parent.known || parent.parent === 0)
      return;
    current = parent.parent;
  }
}

// src/domain/work/actor.ts
function actorFrom(declaresMachinery) {
  return declaresMachinery ? "machinery" : "person";
}

// src/adapters/github/actor.ts
function actorOfUserType(type) {
  return actorFrom((type ?? "").trim().toLowerCase() === "bot");
}

// src/adapters/github/notify.ts
function log2(message) {
  console.error(`[atomaton-notify] ${message}`);
}
function repositoryOwner(repo) {
  const owner = repo.split("/")[0]?.trim() ?? "";
  if (!owner)
    log2(`WARN could not read an owner out of ${JSON.stringify(repo)}; nobody will be mentioned`);
  return owner;
}
function fetchIssueLookup(repo, number) {
  const { code, stderr, stdout } = gh("api", `repos/${repo}/issues/${number}`, "--jq", "{body: .body, login: .user.login, type: .user.type, is_pr: (.pull_request != null)}");
  if (code !== 0 || !stdout.trim()) {
    log2(`WARN could not read issue #${number} to resolve a mention: ${stderr.trim() || `gh exited ${code}`}`);
    return {};
  }
  try {
    return JSON.parse(stdout);
  } catch {
    log2(`WARN issue #${number} lookup was not valid JSON; no mention will be resolved from it`);
    return {};
  }
}
function nativeParentOf(repo, issue) {
  const found = parentIssueOf(repo, issue);
  return found.known && found.parent ? found.parent : undefined;
}
function resolveNotify(repo, number) {
  const read = (current) => {
    const d = fetchIssueLookup(repo, current);
    const body = d.body ?? "";
    const parent = d.is_pr ? PARENT_ISSUE_TAG.readProse(body) : nativeParentOf(repo, current);
    return { data: d, parent: parent === undefined ? { known: false, why: "no parent" } : { known: true, parent } };
  };
  for (const hop of parentChain(number, read)) {
    const body = hop.data.body ?? "";
    const tagged = NOTIFY_TAG.readProse(body);
    if (tagged)
      return tagged;
    if (actorOfUserType(hop.data.type) === "person" && hop.data.login)
      return hop.data.login;
  }
  const owner = repositoryOwner(repo);
  if (owner)
    log2(`no requester found for #${number}; falling back to the repository owner @${owner}`);
  return owner;
}

// src/adapters/github/outcome.ts
function issueOutcome(reason) {
  const said = (reason ?? "").toLowerCase();
  return said === "not_planned" || said === "duplicate" ? "abandoned" : "done";
}
function pullRequestOutcome(merged) {
  return merged ? "done" : "abandoned";
}

// src/adapters/github/target-state.ts
function readTargetState(number, repo) {
  const path = repo ? `repos/${repo}/issues/${number}` : `repos/{owner}/{repo}/issues/${number}`;
  const { code, stdout, stderr } = ghRead("api", path);
  if (code !== 0) {
    return { known: false, why: (stderr || stdout || `gh exited ${code}`).trim().split(`
`)[0] ?? "" };
  }
  let parsed;
  try {
    parsed = JSON.parse(stdout);
  } catch {
    return { known: false, why: "the response was not JSON" };
  }
  const isPr = parsed.pull_request !== undefined;
  const kind = isPr ? "pr" : "issue";
  const labels = (parsed.labels ?? []).map((label) => label.name ?? "").filter((name) => name !== "");
  if (parsed.state === "open")
    return { known: true, kind, state: "open", labels };
  if (parsed.state === "closed") {
    return {
      known: true,
      kind,
      state: isPr ? pullRequestOutcome(Boolean(parsed.pull_request?.merged_at)) : issueOutcome(parsed.state_reason),
      labels
    };
  }
  return { known: false, why: `unrecognised state ${JSON.stringify(parsed.state ?? null)}` };
}

// src/domain/work/addressee.ts
var resolvedAgainstRoster = Symbol("atomaton.addressee");

// src/domain/work/control-commands.ts
var CONTROL_COMMAND_NAMES = ["stop", "resume", "upgrade"];
function isControlCommand(name) {
  return CONTROL_COMMAND_NAMES.includes(name);
}
function controlLabel(name) {
  return name ? `!${name}` : "";
}

// src/domain/work/comment-command.ts
var COMMAND_RE = new RegExp(`^\\/(${AGENT_NAME_PATTERN})(?:\\s+(.*))?$`);
var CONTROL_RE = /^!([a-z][a-z0-9-]*)(?:\s+(.*))?$/;
var DISPATCH_RE = new RegExp(`^<!--\\s*atomaton:dispatch\\s*=\\s*(${AGENT_NAME_PATTERN})\\s*-->`);
function recoveryLines(agent) {
  return [
    `- Continue: comment \`/${agent}\` and put what to do next on the following lines.`,
    `- Start clean: comment \`/${agent} recover\`, which archives this session and rebuilds`,
    "  it from the issue."
  ];
}
var NOTHING = { agent: "", control: "", sessionMode: "continue", error: "" };
function parseCommentCommand(body) {
  if (!body)
    return NOTHING;
  for (const rawLine of body.split(`
`)) {
    const parsed = parseCommandLine(rawLine);
    if (parsed !== undefined)
      return parsed;
  }
  return NOTHING;
}
function parseCommandLine(rawLine) {
  const line = rawLine.trim();
  const bangMatch = CONTROL_RE.exec(line);
  if (bangMatch && isControlCommand(bangMatch[1])) {
    return readControl(bangMatch[1], bangMatch[2]);
  }
  const commandMatch = COMMAND_RE.exec(line);
  if (commandMatch) {
    const name = commandMatch[1];
    const modifier = commandMatch[2]?.trim() ?? "";
    if (!modifier)
      return { ...NOTHING, agent: name };
    if (modifier === "recover")
      return { ...NOTHING, agent: name, sessionMode: "recover" };
    return {
      ...NOTHING,
      error: `Unknown command syntax: '/${name} ${modifier}'. Put instructions on the lines after '/${name}', or use '/${name} recover'.`
    };
  }
  const dispatchMatch = DISPATCH_RE.exec(line);
  if (dispatchMatch)
    return { ...NOTHING, agent: dispatchMatch[1] };
  return;
}
function readControl(name, modifier) {
  if (!modifier)
    return { ...NOTHING, control: name };
  return {
    ...NOTHING,
    error: `'${controlLabel(name)}' takes nothing after it. To resume with an instruction, use '/<agent>' and put the instruction on the following lines.`
  };
}

// src/domain/work/author-membership.ts
var MEMBER_ASSOCIATIONS = ["OWNER", "MEMBER", "COLLABORATOR"];
function isMemberAssociation(value) {
  if (typeof value !== "string")
    return false;
  return MEMBER_ASSOCIATIONS.includes(value.trim().toUpperCase());
}

// src/domain/work/parked-parent.ts
function parkedParentLine(wait) {
  if (wait === undefined || wait.parent <= 0 || !wait.open || !wait.parked)
    return;
  return `Parent #${wait.parent}'s turn is parked on the work under it, and this issue is one of ` + "the children that park waits on. Resume the work here, or close the issue if it is no " + "longer needed \u2014 the parent's turn is collected when its last child closes.";
}

// src/domain/work/handover.ts
function holderOf(state) {
  if (state === "claimed")
    return "agent";
  if (state === "wrapped-up")
    return "person";
  return "machine";
}
function handoverOf(bodies, readers, ask) {
  if (ask <= 0)
    return { state: "unclaimed", ask: 0, run: 0 };
  let settled = { state: "unclaimed", ask, run: 0 };
  for (const body of bodies) {
    if (readers.quoted(body))
      continue;
    const claim = readers.claim(body);
    if (claim !== undefined && claim.ask === ask) {
      settled = { state: "claimed", ask, run: claim.run };
      continue;
    }
    const record = readers.handover(body);
    if (record !== undefined && record.ask === ask) {
      settled = { state: "wrapped-up", ask, run: record.run };
    }
  }
  return settled;
}
function handoverOfRun(bodies, readers, run) {
  if (run <= 0)
    return;
  let settled;
  for (const body of bodies) {
    if (readers.quoted(body))
      continue;
    const record = readers.handover(body);
    if (record !== undefined && record.run === run)
      settled = record;
  }
  return settled;
}
function wrapUpHandover(args) {
  const { ask, run, readers } = args;
  const asked = ask > 0 ? handoverOf(args.bodies, readers, ask) : undefined;
  const recorded = asked?.state === "wrapped-up" || handoverOfRun(args.bodies, readers, run) !== undefined;
  const answered = ask > 0 && args.bodies.some((body) => !readers.quoted(body) && readers.ended(body)?.answers === ask);
  if (recorded)
    return { write: false, why: "already-recorded" };
  if (asked?.state === "claimed")
    return { write: false, why: "taken" };
  if (answered)
    return { write: false, why: "answered" };
  if (!args.taker.read)
    return { write: false, why: "unreadable" };
  if (!args.taker.finished)
    return { write: false, why: "taker-still-live" };
  return { write: true, record: { state: "wrapped-up", ask, run } };
}
function handoverFailureNotice(agent, runUrl, notify = "", parentWait) {
  const parent = parkedParentLine(parentWait);
  return [
    `${mentionPrefix(notify)}this run stopped before it took the turn \u2014 no further run is coming for it.`,
    "",
    "No agent ran for it, so it decided nothing and nothing of its own was committed or",
    "merged. Its log names what stopped it:",
    runUrl,
    ...parent === undefined ? [] : ["", parent],
    "",
    ...recoveryLines(agent)
  ];
}

// src/domain/work/thread.ts
function eventOf(entry, readers) {
  if (entry.quoted)
    return;
  const ending = readers.ending(entry.body);
  if (ending !== "")
    return ending;
  if (readers.wrappedUp(entry.body))
    return "wrapped-up";
  if (readers.requestedAgent(entry.body) !== "")
    return "asked";
  if (readers.isMachineryHold(entry.body))
    return "asked";
  return;
}
function handoverAfter(event) {
  switch (event) {
    case "asked":
    case "handed-off":
      return "unclaimed";
    case "waiting":
      return "claimed";
    case "wrapped-up":
      return "wrapped-up";
    default:
      return;
  }
}
function whoseTurn(events) {
  const handover = handoverAfter(events[events.length - 1]);
  if (handover === undefined)
    return "person";
  return holderOf(handover) === "person" ? "person" : "agent";
}
function isRequest(body, readers) {
  return readers.requestedAgent(body) !== "" || readers.isDispatchMarker(body);
}
function askStanding(comments, readers, askId) {
  const claimedAsks = new Set;
  const answeredAsks = new Set;
  const supersededAsks = new Set;
  for (const entry of comments) {
    const superseded = readers.supersededAsk(entry.body);
    if (superseded !== undefined)
      supersededAsks.add(superseded);
    if (entry.quoted)
      continue;
    const claim = readers.claim(entry.body);
    if (claim !== undefined)
      claimedAsks.add(claim.ask);
    const answer = readers.answeredAsk(entry.body);
    if (answer !== undefined && answer > 0)
      answeredAsks.add(answer);
  }
  if (claimedAsks.has(askId))
    return "claimed";
  if (answeredAsks.has(askId))
    return "answered";
  if (supersededAsks.has(askId))
    return "superseded";
  let newerAsk = false;
  let actedOnSomethingElse = false;
  for (const entry of comments) {
    if (entry.quoted || entry.id <= askId)
      continue;
    if (isRequest(entry.body, readers)) {
      newerAsk = true;
      continue;
    }
    if (readers.claim(entry.body) !== undefined || readers.answeredAsk(entry.body) !== undefined || readers.ending(entry.body) !== "") {
      actedOnSomethingElse = true;
    }
  }
  if (newerAsk)
    return "newer-ask";
  return actedOnSomethingElse ? "moved-past" : "newest";
}
function shapedThread(comments, readers) {
  const kept = [];
  const events = [];
  let openClaim;
  let openClaimRun;
  for (const entry of comments) {
    if (entry.isHuman && (openClaim !== undefined || whoseTurn(events) === "agent"))
      continue;
    kept.push(entry);
    if (!entry.quoted) {
      const event = eventOf(entry, readers);
      const claim = readers.claim(entry.body);
      if (claim !== undefined) {
        openClaim = claim.ask;
        openClaimRun = claim.run;
      } else if (openClaim !== undefined) {
        const answered = readers.answeredAsk(entry.body);
        if (answered !== undefined && answered === openClaim && event !== "waiting")
          openClaim = undefined;
      }
      if (event !== undefined)
        events.push(event);
    }
  }
  const handover = openClaim !== undefined ? "claimed" : events[events.length - 1] === "wrapped-up" ? "wrapped-up" : "unclaimed";
  const holding = holderOf(handover);
  return {
    comments: kept,
    events,
    holder: holding === "machine" && whoseTurn(events) === "person" ? "person" : holding,
    ...openClaim !== undefined ? { openClaim: { ask: openClaim, run: openClaimRun ?? 0 } } : {}
  };
}

// src/adapters/github/thread.ts
function claimOf(body) {
  if (ENDED_TAG.readProse(body) !== undefined)
    return;
  return TOOK_TAG.readProse(body);
}
var readers = {
  ending: (body) => {
    const ended = ENDED_TAG.readProse(body)?.verb;
    if (ended === "handoff")
      return "handed-off";
    if (ended === "waiting")
      return "waiting";
    if (ended === "stopped" || ended === "limit" || ended === "done" || ended === "refused")
      return "returned";
    return "";
  },
  requestedAgent: (body) => parseCommentCommand(proseOnly(body)).agent,
  isDispatchMarker: (body) => DISPATCH_TAG.hasProse(body),
  claim: claimOf,
  answeredAsk: (body) => {
    const answers = ENDED_TAG.readProse(body)?.answers;
    return answers !== undefined && answers > 0 ? answers : undefined;
  },
  supersededAsk: (body) => SUPERSEDE_TAG.readProse(body)?.supersede,
  endingAgent: (body) => AGENT_TAG.readProse(body) ?? "",
  wrappedUp: (body) => HANDOVER_TAG.readProse(body) !== undefined,
  isMachineryHold: (body) => HOLD_TAG.hasProse(body)
};
var endingWalkReaders = {
  ending: readers.ending,
  quoted: isQuotation,
  claim: claimOf,
  ended: (body) => ENDED_TAG.readProse(body),
  handover: (body) => HANDOVER_TAG.readProse(body)
};
function isHumanComment(comment) {
  return actorOfUserType(comment.user?.type) === "person";
}
function entryOf(comment) {
  const isHuman = isHumanComment(comment);
  const body = comment.body ?? "";
  return {
    body: isHuman ? withoutTags(body) : body,
    isHuman,
    quoted: !isHuman && QUOTES_TAG.has(body),
    authorIsMember: isMemberAssociation(comment.author_association),
    at: comment.created_at
  };
}
function readRunWatchThread(repo, number) {
  const listed = listComments(repo, number);
  const entries = listed.map((comment) => ({
    ...entryOf(comment),
    createdAt: comment.created_at ?? "",
    id: comment.id
  }));
  return {
    dated: entries.map((entry) => ({ body: entry.body, createdAt: entry.createdAt })),
    entries,
    events: shapedThread(entries, readers).events
  };
}
function listComments(repo, number) {
  const listed = ghRead("api", `repos/${repo}/issues/${number}/comments`, "--paginate");
  mustSucceed(listed, `read comments on #${number}`);
  const pages = splitConcatenatedJson(listed.stdout);
  const flat = [];
  for (const page of pages) {
    if (Array.isArray(page))
      flat.push(...page);
  }
  return flat;
}
function readComments(repo, number, excludeCommentId) {
  const excluded = String(excludeCommentId ?? "").trim();
  const comments = listComments(repo, number).filter((comment) => String(comment.id) !== excluded).map((comment) => ({ id: comment.id, ...entryOf(comment) }));
  return shapedThread(comments, readers);
}
function newestWaiting(entries) {
  for (let index = entries.length - 1;index >= 0; index -= 1) {
    const entry = entries[index];
    if (entry.quoted)
      continue;
    const ended = ENDED_TAG.readProse(entry.body);
    if (ended?.verb === "waiting")
      return { at: entry.at ?? "", answers: ended.answers, awaitingChecks: isResultComment(entry.body) };
  }
  return;
}
function parkedOn(repo, number) {
  const shaped = readComments(repo, number);
  if (shaped.events[shaped.events.length - 1] !== "waiting")
    return false;
  if (newestWaiting(shaped.comments)?.awaitingChecks === true)
    return false;
  const last = shaped.comments[shaped.comments.length - 1];
  return last === undefined || readers.claim(last.body) === undefined;
}

// src/adapters/github/parked-parent.ts
function log3(message) {
  console.error(`[atomaton-parked-parent] ${message}`);
}
function parkedParentOf(repo, node) {
  const found = parentIssueOf(repo, node);
  if (!found.known)
    return;
  if (found.parent <= 0)
    return;
  return parkedParentAt(repo, found.parent);
}
function parkedParentAt(repo, parent) {
  const state = readTargetState(parent, repo);
  if (!state.known) {
    log3(`WARN could not read #${parent}'s state (${state.why}); no parent context is added`);
    return;
  }
  if (state.state !== "open")
    return { parent, open: false, parked: false };
  try {
    return { parent, open: true, parked: parkedOn(repo, parent) };
  } catch (error) {
    log3(`WARN could not read #${parent}'s thread (${error.message}); no parent context is added`);
    return;
  }
}

// src/domain/work/thread-standing.ts
function readThreadStanding(reads) {
  const thread = reads.thread();
  const nodeClosed = readOrFalse(reads.nodeClosed);
  const checks = readOrUndefined(reads.checks);
  if (thread === undefined)
    return { readable: false, nodeClosed, checks };
  const shaped = shapedThread(thread, reads.readers);
  const hold = newestHold(shaped.comments, reads.readers);
  const newest = newestTurnEvent(shaped.comments, reads.readers);
  return {
    readable: true,
    comments: shaped.comments,
    readers: reads.readers,
    holder: shaped.holder,
    nodeClosed,
    checks,
    ...shaped.openClaim !== undefined ? { openClaim: shaped.openClaim } : {},
    ...newest !== undefined ? { newestTurnEvent: newest } : {},
    ...hold !== undefined ? { machineryHold: hold } : {}
  };
}
function newestTurnEvent(comments, readers) {
  for (let index = comments.length - 1;index >= 0; index -= 1) {
    const entry = comments[index];
    const event = eventOf(entry, readers);
    if (event !== undefined)
      return { id: entry.id, event };
  }
  return;
}
function newestHold(comments, readers) {
  for (let index = comments.length - 1;index >= 0; index -= 1) {
    const entry = comments[index];
    if (entry.quoted)
      continue;
    if (readers.isMachineryHold(entry.body))
      return entry.id;
  }
  return;
}
function readOrFalse(read) {
  if (read === undefined)
    return false;
  try {
    return read();
  } catch {
    return false;
  }
}
function readOrUndefined(read) {
  if (read === undefined)
    return;
  try {
    return read();
  } catch {
    return;
  }
}
function standingComments(standing) {
  return standing.readable ? standing.comments : [];
}

// src/adapters/github/pull-request.ts
function viewArgs(repo, number, fields) {
  const json = typeof fields === "string" ? fields : fields.join(",");
  return ["pr", "view", String(number), "--repo", repo, "--json", json];
}
function whyNot(what, result) {
  return `${what}: ${result.stderr || result.stdout || `gh exited ${result.code}`}`;
}
function readPullRequest(repo, number, fields) {
  const what = `gh pr view ${number} --repo ${repo}`;
  const result = ghRead(...viewArgs(repo, number, fields));
  if (result.code !== 0)
    return { known: false, why: whyNot(what, result) };
  if (!result.stdout.trim())
    return { known: false, why: `${what}: gh printed nothing` };
  try {
    return { known: true, value: JSON.parse(result.stdout) };
  } catch {
    return { known: false, why: `${what}: the answer was not JSON` };
  }
}
var NO_PATCH = "[diff not shown: GitHub sent no patch for this file, which it does for a binary " + "and for a diff too large to render]";
var UNREADABLE_ENTRY = "[diff not shown: an entry of the file list could not be read, so at least one " + "file is missing from this diff]";

// src/domain/work/pr-validation.ts
var PASSING = new Set(["success", "skipped", "neutral"]);
function conclusionPassed(conclusion) {
  return PASSING.has((conclusion ?? "").trim().toLowerCase());
}

// src/domain/delivery/standing-verdict.ts
var MIRROR_EXTERNAL_ID = "atomaton-mirror";
function isMirrorCheckRun(run) {
  return run.external_id === MIRROR_EXTERNAL_ID;
}
function mirrorCheckRuns(runs) {
  return runs.filter((run) => isMirrorCheckRun(run));
}
var RANK = { passing: 0, pending: 1, failing: 2 };
var COMPLETED = "completed";
function standingOf(run) {
  if (run.status !== COMPLETED)
    return "pending";
  return conclusionPassed(run.conclusion) ? "passing" : "failing";
}
function verdictFor(runs, name) {
  const ofName = runs.filter((run) => run.name === name);
  const mirrors = mirrorCheckRuns(ofName);
  const speaking = mirrors.length > 0 ? mirrors : ofName;
  const spoken = speaking.reduce((a, b) => RANK[standingOf(b)] > RANK[standingOf(a)] ? b : a);
  const standing = standingOf(spoken);
  return {
    name,
    standing,
    evidence: { status: spoken.status, conclusion: spoken.conclusion },
    ...spoken.details_url ? { detailsUrl: spoken.details_url } : {},
    stale: mirrors.length > 0 && standing !== "passing" && ofName.some((run) => !isMirrorCheckRun(run) && standingOf(run) === "passing" && (run.completed_at ?? "") > (spoken.completed_at ?? ""))
  };
}
function standingVerdict(runs, name) {
  return runs.some((run) => run.name === name) ? verdictFor(runs, name) : { name, standing: "absent", stale: false };
}

// src/domain/delivery/merge-readiness.ts
var HEAD_WILL_CHANGE = new Set([
  "not-open",
  "draft",
  "conflicting",
  "behind",
  "mergeability-unknown"
]);
var CI_WOULD_BE_WASTED = new Set([
  ...HEAD_WILL_CHANGE,
  "checks-pending",
  "checks-failing"
]);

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

// src/domain/delivery/declared-secrets.ts
var RUN_CREDENTIALS = [
  "OPENAI_API_KEY",
  "OPENROUTER_API_KEY",
  "ORCAROUTER_API_KEY",
  "ANTHROPIC_API_KEY",
  "ATOMA_COPILOT_TOKEN",
  "CLAUDE_CODE_OAUTH_TOKEN",
  "GH_TOKEN"
];
var AGENT_ENV_NAMES = [
  "HOME",
  "PATH",
  "AGENT",
  "ATOMATON_UNTRUSTED_USER",
  MACHINERY_ROOT_VAR,
  "GITHUB_REPOSITORY",
  "BRANCH",
  "NUMBER",
  "NOTIFY",
  "TYPE",
  "ATOMATON_RELOAD_COUNT",
  "ATOMATON_OPS_LOG",
  "ATOMATON_RUN_DIR",
  "ATOMATON_RUN_URL",
  "ATOMATON_DISPATCHED_BY",
  "ATOMATON_ASK_ID",
  "GITHUB_RUN_ID",
  "XDG_CACHE_HOME",
  "XDG_CONFIG_HOME",
  "XDG_DATA_HOME",
  "BUN_INSTALL_CACHE_DIR",
  "npm_config_cache",
  "PIP_CACHE_DIR",
  "CARGO_HOME",
  "OPENAI_BASE_URL",
  "ATOMA_PROVIDER"
];
var RUN_STEP_NAMES = [
  "OPENROUTER_BASE_URL",
  "ORCAROUTER_BASE_URL",
  "ANTHROPIC_BASE_URL",
  "COPILOT_BASE_URL",
  "ATOMA_PROVIDER_IN",
  "OPENAI_BASE_URL_IN"
];
var TOOL_SECRETS = {
  field: "tools.secrets",
  reserved: new Set([...RUN_CREDENTIALS, ...AGENT_ENV_NAMES, ...RUN_STEP_NAMES])
};
var JOB_ENV = ["ATOMATON_COMMANDS", "GH_TOKEN"];
var PR_TREE_VAR = "ATOMATON_PR_TREE";
var CHECK_JOB_RESERVED = new Set([...JOB_ENV, MACHINERY_ROOT_VAR, PR_TREE_VAR]);
var DEPLOY_JOB_RESERVED = new Set([...JOB_ENV, "ATOMATON_DEPLOY_TARGET"]);

// src/domain/delivery/declared-jobs.ts
var DECLARED_JOB_KEYS = ["name", "runs_on", "commands", "secrets"];

// src/domain/delivery/check-jobs.ts
var CHECKS = { where: "checks.jobs", secrets: CHECK_JOB_RESERVED };
var NO_CHECKS = "This check verified nothing: `checks.jobs` in .github/atomaton/config.yaml is empty, " + "so a pull request satisfying it has not been tested. Add the commands that check this project, " + "or point `checks.your_workflow` at a workflow of your own.";

// src/domain/work/filed-issue.ts
var AGENT_ISSUE_OFF = "off";

// src/domain/delivery/merge-gates.ts
var CONDITION_KEYS = [
  "files_added",
  "files_removed",
  "files_modified",
  "files_changed",
  "labels",
  "title_matches"
];
var GATE_KEYS = ["reason", "when"];

// src/domain/delivery/deploy-jobs.ts
function refPatternProblem(pattern) {
  const body = pattern.endsWith("*") ? pattern.slice(0, -1) : pattern;
  if (body.includes("*")) {
    return `"${pattern}" uses a '*' somewhere other than the end, which this matcher cannot honour, ` + 'so it would match nothing. Write a literal ref, or a prefix followed by "*" \u2014 e.g. "v*".';
  }
  if (/[?[\]{}]/.test(body)) {
    return `"${pattern}" uses a glob character this matcher cannot honour, so it would match nothing. ` + 'Write a literal ref, or a prefix followed by "*".';
  }
  return "";
}
function readPatterns(raw, key, required, where, problems) {
  const list = raw ?? [];
  if (!Array.isArray(list) || list.some((p) => typeof p !== "string" || p.trim() === "")) {
    problems.push(`${where}: \`${key}\` must be an array of non-empty patterns.`);
    return null;
  }
  const patterns = list.map((p) => p.trim());
  const bad = patterns.map(refPatternProblem).find((problem) => problem !== "");
  if (bad) {
    problems.push(`${where}: ${bad}`);
    return null;
  }
  if (required && patterns.length === 0) {
    problems.push(`${where}: \`${key}\` needs at least one pattern \u2014 e.g. ["v*"].`);
    return null;
  }
  return patterns;
}
function refsFrom(keys) {
  const owned = [...keys.tags ? ["tags"] : [], ...keys.branches ? ["branches"] : []];
  return {
    keys: owned,
    read: (entry, where, problems) => {
      const tags = keys.tags ? readPatterns(entry.tags, "tags", true, where, problems) : [];
      const branches = keys.branches ? readPatterns(entry.branches, "branches", false, where, problems) : [];
      return tags === null || branches === null ? null : { tags, branches };
    }
  };
}
var DEPLOY_ARMS = {
  merge: {
    key: "on_merge",
    rules: {
      where: "deploy.on_merge",
      secrets: DEPLOY_JOB_RESERVED,
      extra: refsFrom({ branches: true })
    }
  },
  tag: {
    key: "on_tag",
    rules: {
      where: "deploy.on_tag",
      secrets: DEPLOY_JOB_RESERVED,
      extra: refsFrom({ branches: true, tags: true })
    }
  },
  demand: {
    key: "on_demand",
    rules: {
      where: "deploy.on_demand",
      secrets: DEPLOY_JOB_RESERVED,
      extra: { keys: [], read: () => ({ branches: [], tags: [] }) }
    }
  }
};
var TRIGGERS = Object.keys(DEPLOY_ARMS);

// src/domain/delivery/declared-config.ts
var NEW_RELEASE_MODES = ["issue", "pr", "pr-agent"];
var NEW_RELEASE_SCOPES = ["all", "marked"];
var MERGE_POLICIES = ["auto", "manual"];
var PATROL_MODES = ["on", "off"];
var CHAIN_LABELS = ["in_progress", "waiting_for_person", "sub_issue", "launched"];

// src/domain/delivery/shipped-workflows.ts
function dispatchableWorkflow(name) {
  const trimmed = name.trim();
  if (!trimmed) {
    throw new Error("a workflow can only be dispatched by a name, and this one is empty");
  }
  return trimmed;
}
var DEFAULT_CI_WORKFLOW = dispatchableWorkflow("atomaton-check.yml");
var DEFAULT_CD_WORKFLOW = dispatchableWorkflow("atomaton-deploy.yml");
var RUNNER_WORKFLOW = dispatchableWorkflow("atomaton-runner.yml");
var PR_VALIDATION_WORKFLOW = dispatchableWorkflow("atomaton-validate-pr.yml");
var UPDATE_WORKFLOW = dispatchableWorkflow("atomaton-update.yml");

// src/domain/delivery/deliverable-integrity.ts
var REQUIRED_AGENT_KEYS = [
  { key: "on_config_finding" },
  { key: "on_agent_issue", also: AGENT_ISSUE_OFF }
];
var CONFIG_SCHEMA = {
  children: {
    base_branch: null,
    environment: { children: { setup_commands: null, max_reloads: null } },
    checks: {
      children: {
        jobs: null,
        your_workflow: null
      }
    },
    deploy: {
      children: {
        on_merge: null,
        on_tag: null,
        on_demand: null,
        your_workflow: null
      }
    },
    merge: { children: { policy: null, governed_paths: null, gates: null } },
    update: { children: { on_new_release: null, detection_scope: null } },
    chain: {
      children: {
        after_runs_without_change: null,
        labels: { children: Object.fromEntries(CHAIN_LABELS.map((name) => [name, null])), anyName: null }
      }
    },
    patrol: { children: { mode: null } },
    agents: { children: { on_config_finding: null, on_update_conflict: null, on_agent_issue: null } },
    tools: {
      children: {
        secrets: null,
        watch: { anyName: null },
        servers: { anyName: { anyName: null } },
        packages: { children: { npm: null, bun: null, pip: null } }
      }
    }
  }
};
function jobKeys(rules) {
  return [...DECLARED_JOB_KEYS, ...rules.extra?.keys ?? []];
}
function alternativeSections(schema) {
  const sections = [];
  for (const [section, level] of Object.entries(schema.children ?? {})) {
    const children = Object.keys(level?.children ?? {});
    if (!children.includes("your_workflow"))
      continue;
    sections.push({ section, lists: children.filter((key) => key !== "your_workflow") });
  }
  return sections;
}
function configDeclaration(version) {
  const values = [
    { path: "update.on_new_release", values: NEW_RELEASE_MODES, noun: "mode" },
    { path: "update.detection_scope", values: NEW_RELEASE_SCOPES, noun: "scope" },
    { path: "merge.policy", values: MERGE_POLICIES, noun: "policy" },
    { path: "patrol.mode", values: PATROL_MODES, noun: "mode" }
  ];
  return {
    ...version === undefined ? {} : { version },
    schema: CONFIG_SCHEMA,
    values,
    requiredAgents: REQUIRED_AGENT_KEYS,
    alternatives: alternativeSections(CONFIG_SCHEMA),
    entryKeys: {
      checks: jobKeys(CHECKS),
      deploy: Object.fromEntries(Object.values(DEPLOY_ARMS).map((arm) => [arm.key, jobKeys(arm.rules)])),
      gates: { gate: GATE_KEYS, when: CONDITION_KEYS }
    }
  };
}
var DEPLOYED_CONFIG_DECLARATION = configDeclaration();

// src/adapters/runner/ops-log.ts
var OPS_LOG_PATH = process.env.ATOMATON_OPS_LOG ?? "/tmp/atomaton_ops.log";

// src/domain/work/run-report.ts
var DIED = new Set(["failure", "cancelled", "timed_out", "startup_failure", "stale"]);
// src/adapters/github/branch-placement.ts
var NO_BRANCH_MESSAGE = "This run is on a detached checkout with no local branch, so there is no branch to push: " + "commit_and_push and create_pr cannot publish this run's work. Report the work on the issue instead.";

// src/adapters/github/branch-rules.ts
var FEATURE_UNAVAILABLE = /upgrade to github|make this repository public/i;
function readBranchRules(repo, baseRef) {
  if (!baseRef)
    return { known: false, why: "no base branch was given" };
  const { code, stdout, stderr } = gh("api", `repos/${repo}/rules/branches/${baseRef}`);
  if (code) {
    if (FEATURE_UNAVAILABLE.test(`${stderr} ${stdout}`)) {
      return {
        known: true,
        enforceable: false,
        contexts: [],
        pullRequestRequired: false,
        why: "branch rules are not available on this repository (they are a paid feature on a " + "private one), so GitHub cannot require a status check or refuse a merge here"
      };
    }
    return { known: false, why: `the branch rules for ${baseRef} could not be read` };
  }
  try {
    const rules = JSON.parse(stdout || "[]");
    return {
      known: true,
      enforceable: true,
      contexts: rules.filter((rule) => rule.type === "required_status_checks").flatMap((rule) => rule.parameters?.required_status_checks ?? []).map((check) => check.context),
      pullRequestRequired: rules.some((rule) => rule.type === "pull_request")
    };
  } catch {
    return { known: false, why: `the branch rules for ${baseRef} were not valid JSON` };
  }
}

// src/domain/delivery/required-check.ts
var CHECK_JOB_NAME = "atomaton-check";

// src/entrypoints/machinery/lib/handoff-validation.ts
var COMMIT_IS_FINAL = new Set(["CLEAN", "UNSTABLE", "BLOCKED"]);
function log4(message) {
  console.error(`[atomaton-handoff] ${message}`);
}
function readChecks(repo, sha) {
  const { code, stdout, stderr } = ghRead("api", `repos/${repo}/commits/${sha}/check-runs?filter=all&per_page=100`);
  if (code) {
    log4(`WARN could not read the check runs on ${sha.slice(0, 7)}: ${stderr || stdout}`);
    return [];
  }
  try {
    const { check_runs = [] } = JSON.parse(stdout || "{}");
    return check_runs.map((run) => ({
      name: run.name ?? "",
      status: run.status ?? "",
      conclusion: run.conclusion ?? null,
      external_id: run.external_id ?? null
    }));
  } catch {
    log4(`WARN the check runs on ${sha.slice(0, 7)} were not JSON`);
    return [];
  }
}
function checksOnHead(repo, pr) {
  const sha = (pr.headRefOid ?? "").trim();
  const base = (pr.baseRefName ?? "").trim();
  if (!sha || !base)
    return;
  const rules = readBranchRules(repo, base);
  if (!rules.known)
    return;
  const contexts = rules.contexts.length > 0 ? rules.contexts : [CHECK_JOB_NAME];
  const checks = readChecks(repo, sha);
  return contexts.map((context) => standingVerdict(checks, context));
}

// src/entrypoints/machinery/lib/thread-standing.ts
function threadStandingOn(source) {
  const number = String(source.number);
  return readThreadStanding({
    readers,
    thread: () => readThread(source.repo, number),
    ...source.nodeClosed === false ? {} : { nodeClosed: () => nodeIsClosed(source.repo, number) },
    ...source.checks === true ? { checks: () => checksHaveConclusion(source.repo, number) } : {}
  });
}
function readThread(repo, number) {
  try {
    return readRunWatchThread(repo, number).entries;
  } catch (error) {
    console.error(`::warning::could not read the thread on #${number}: ${error.message}`);
    return;
  }
}
function nodeIsClosed(repo, number) {
  const state = readTargetState(number, repo);
  return state.known && state.state !== "open";
}
function checksHaveConclusion(repo, number) {
  const pr = readPullRequest(repo, Number(number), [
    "headRefOid",
    "baseRefName"
  ]);
  if (!pr.known)
    return;
  return checksOnHead(repo, pr.value);
}

// src/entrypoints/machinery/lib/script-ref.ts
import { basename } from "path";
import { fileURLToPath } from "url";
function defineScript(importMetaUrl) {
  return { runtimePath: `${SCRIPTS_DIR}/${basename(fileURLToPath(importMetaUrl))}` };
}

// src/entrypoints/machinery/report-pre-claim-failure.ts
var ref = defineScript(import.meta.url);
function main() {
  const { values } = parseArgs({
    args: Bun.argv.slice(2),
    options: {
      number: { type: "string" },
      agent: { type: "string" },
      "run-id": { type: "string" },
      ask: { type: "string" },
      "run-url": { type: "string" },
      notify: { type: "string" }
    }
  });
  if (!values.number || !values.agent) {
    console.error("usage: report-pre-claim-failure.ts --number N --agent AGENT --run-id ID [--ask ID] [--run-url URL] [--notify LOGIN]");
    process.exit(2);
  }
  const repo = process.env.GITHUB_REPOSITORY ?? "";
  const number = Number(values.number);
  const agent = values.agent;
  const standing = threadStandingOn({ repo, number });
  if (!standing.readable) {
    console.error(`::error::could not read #${number}'s thread, so its handover was not settled`);
    process.exitCode = 1;
    return;
  }
  const ask = Number(values.ask ?? 0) || 0;
  if (standing.nodeClosed) {
    console.error(`report-pre-claim-failure: #${number} is closed, so the handover run ${Number(values["run-id"] ?? 0) || 0} never took is not handed to a person`);
    return;
  }
  if (ask > 0) {
    const standingOfAsk = askStanding(standing.comments, standing.readers, ask);
    if (standingOfAsk === "newer-ask" || standingOfAsk === "moved-past" || standingOfAsk === "superseded") {
      console.error(`report-pre-claim-failure: ask ${ask} on #${number} reads ${standingOfAsk} on the thread; ` + `a later word owns the turn, so it is not declared dead here`);
      return;
    }
  }
  const decision = wrapUpHandover({
    bodies: standingComments(standing).map((comment) => comment.body),
    readers: endingWalkReaders,
    ask,
    run: Number(values["run-id"] ?? 0) || 0,
    taker: { read: true, finished: true }
  });
  if (!decision.write) {
    console.error(`report-pre-claim-failure: no handover to settle on #${number} (${decision.why}); nothing to do`);
    return;
  }
  let notify = (values.notify ?? "").trim();
  if (!notify) {
    try {
      notify = resolveNotify(repo, number);
    } catch (error) {
      console.error(`::warning::could not resolve who to notify: ${error.message}`);
    }
  }
  const body = handoverRecordBody(decision.record, handoverFailureNotice(agent, values["run-url"] ?? "", notify, parkedParentOf(repo, number)).join(`
`));
  const posted = commentOnDetailed(repo, number, body);
  if (!posted.ok) {
    console.error(`::error::could not post the failed run's handover record on #${number}: ${posted.stderr || posted.stdout}`);
    process.exitCode = 1;
  }
}
if (import.meta.main)
  main();
export {
  ref
};
