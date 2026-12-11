#!/usr/bin/env bun
// @bun

// src/entrypoints/machinery/post-result-comment.ts
import { existsSync as existsSync5, readFileSync as readFileSync5 } from "fs";
import { parseArgs } from "util";

// src/adapters/github/ending-comment.ts
import { existsSync, readFileSync, writeFileSync } from "fs";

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

// src/adapters/github/ending-comment.ts
function readEndingComment(path) {
  if (!path || !existsSync(path))
    return;
  try {
    const parsed = JSON.parse(readFileSync(path, "utf8"));
    if (typeof parsed.commentId !== "string" || !parsed.commentId)
      return;
    return { commentId: parsed.commentId, node: parsed.node ?? "" };
  } catch {
    return;
  }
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
function codeSegments(text) {
  return fenceSegments(text).flatMap((segment) => segment.code ? [segment] : spans(segment.text));
}
function spans(text) {
  const segments = [];
  let prose = "";
  let at = 0;
  while (at < text.length) {
    if (text[at] !== "`") {
      prose += text[at];
      at += 1;
      continue;
    }
    const opening = runLength(text, at);
    const lineEnd = text.indexOf(`
`, at);
    const closing = closingRun(text, at + opening, opening, lineEnd === -1 ? text.length : lineEnd);
    if (closing === -1) {
      prose += text.slice(at, at + opening);
      at += opening;
      continue;
    }
    if (prose)
      segments.push({ text: prose, code: false });
    prose = "";
    segments.push({ text: text.slice(at, closing + opening), code: true });
    at = closing + opening;
  }
  if (prose)
    segments.push({ text: prose, code: false });
  return segments;
}
function runLength(text, at) {
  let length = 0;
  while (text[at + length] === "`")
    length += 1;
  return length;
}
function closingRun(text, from, length, end) {
  let at = from;
  for (;; ) {
    const found = text.indexOf("`", at);
    if (found === -1 || found + length > end)
      return -1;
    const run = runLength(text, found);
    if (run === length)
      return found;
    at = found + run;
  }
}

// src/domain/work/mention.ts
var LOGIN_PATTERN = "[A-Za-z0-9](?:[A-Za-z0-9]|-(?=[A-Za-z0-9])){0,38}";
var MENTION = new RegExp(`(^|[^\\w@/-])@(${LOGIN_PATTERN})\\b(?!\\/)`, "g");
function mentionsIn(text) {
  const found = [];
  const seen = new Set;
  const prose = codeSegments(text).map((segment) => segment.code ? " " : segment.text).join("");
  for (const match of prose.matchAll(new RegExp(MENTION.source, "g"))) {
    const login = match[2];
    const key = login.toLowerCase();
    if (seen.has(key))
      continue;
    seen.add(key);
    found.push(login);
  }
  return found;
}
function mentionPrefix(login) {
  const name = (login ?? "").trim();
  return name ? `@${name} ` : "";
}
function escapeUnknownMentions(text, known) {
  const allowed = new Set([...known].map((login) => login.trim().toLowerCase()).filter(Boolean));
  const escaped = [];
  const transform = (segment) => segment.replace(MENTION, (whole, before, login) => {
    if (allowed.has(login.toLowerCase()))
      return whole;
    if (!escaped.includes(login))
      escaped.push(login);
    return `${before}\`@${login}\``;
  });
  return {
    text: codeSegments(text).map((segment) => segment.code ? segment.text : transform(segment.text)).join(""),
    escaped
  };
}
function escapedMentionNotice(escaped, reason = "unknown") {
  if (escaped.length === 0)
    return;
  const names = escaped.map((login) => `\`@${login}\``).join(", ");
  const one = escaped.length === 1;
  if (reason === "not-a-call") {
    return `> [!NOTE]
` + `> ${names} ${one ? "was" : "were"} written as ${one ? "a mention" : "mentions"} ` + `and had the notification removed: this run's text was not a call, so nothing in it ` + `was made. Nobody was notified. If ${one ? "the mention was" : "a mention was"} meant, mention them yourself.`;
  }
  return `> [!NOTE]
` + `> ${names} ${one ? "was" : "were"} written as ${one ? "a mention" : "mentions"} ` + `and had the notification removed: this run could not confirm ${one ? "that account" : "those accounts"} ` + `as a participant in this repository or this thread. Nobody was notified. If the mention was meant, mention them yourself.`;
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
function addresseeOf(resolution) {
  return resolution.kind === "resolved" ? resolution.addressee : undefined;
}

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

// src/domain/work/actor.ts
function actorFrom(declaresMachinery) {
  return declaresMachinery ? "machinery" : "person";
}

// src/adapters/github/actor.ts
function actorOfUserType(type) {
  return actorFrom((type ?? "").trim().toLowerCase() === "bot");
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
function log2(message) {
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
    log2(`WARN could not read #${parent}'s state (${state.why}); no parent context is added`);
    return;
  }
  if (state.state !== "open")
    return { parent, open: false, parked: false };
  try {
    return { parent, open: true, parked: parkedOn(repo, parent) };
  } catch (error) {
    log2(`WARN could not read #${parent}'s thread (${error.message}); no parent context is added`);
    return;
  }
}

// src/domain/work/loop-continuation.ts
function loopAbortFromSession(session) {
  const runs = session?.atoma_runs;
  if (!Array.isArray(runs) || runs.length === 0)
    return;
  const last = runs[runs.length - 1];
  const recorded = last?.loop_abort;
  if (typeof recorded !== "object" || recorded === null)
    return;
  const verdict = recorded;
  if (typeof verdict.rule !== "string" || verdict.rule === "")
    return;
  return {
    rule: verdict.rule,
    tool: typeof verdict.tool === "string" ? verdict.tool : "",
    arguments: typeof verdict.arguments === "string" ? verdict.arguments : "",
    count: typeof verdict.count === "number" ? verdict.count : 0,
    capped: verdict.capped === true,
    lastError: typeof verdict.last_error === "string" && verdict.last_error !== "" ? verdict.last_error : undefined
  };
}
function times(count) {
  return count > 1 ? `${count} times in a row` : "over and over";
}
function repeatedCallSentence(abort) {
  const call = abort.tool === "" ? "a tool" : `\`${abort.tool}\``;
  const count = times(abort.count);
  switch (abort.rule) {
    case "identical_answers":
      return `it called ${call} ${count} and got the same answer back every time`;
    case "empty_results":
      return `it called ${call} ${count} and every call returned nothing`;
    case "identical_failures":
      return `it called ${call} ${count} and every call failed the same way`;
    case "cycle":
      return `the same calls, starting with ${call}, came round in a circle ${count}`;
    default:
      return `it called ${call} ${count} and repeating it got no further (\`${abort.rule}\`)`;
  }
}
function repeatedArguments(abort) {
  return abort.arguments === "" ? undefined : abort.arguments;
}
function loopAbortLines(abort) {
  const lines = ["> [!WARNING]", `> The loop guard stopped this run: ${repeatedCallSentence(abort)}.`];
  const argumentsItRepeated = repeatedArguments(abort);
  if (argumentsItRepeated !== undefined)
    lines.push(`> The arguments it repeated were \`${argumentsItRepeated}\`.`);
  if (abort.capped) {
    lines.push("> The answer was cut off by the output cap, so repeating the call cannot reach what was cut.");
  }
  if (abort.lastError !== undefined) {
    lines.push("> It said:", ...abort.lastError.split(`
`).map((line) => `> ${line}`));
  }
  return lines;
}

// src/domain/record/tool-trouble.ts
var NAMED = 3;
function looksRefused(content) {
  return /blocked by hook|shell-guard:|Tool blocked/.test(content) || /is blocked by denylist pattern/.test(content) || /is not permitted by the allowlist/.test(content) || /Refusing to close issue #[0-9]+: opened by a human/.test(content);
}
function looksFailed(content) {
  if (looksRefused(content))
    return false;
  return /^\s*(Error|error):/.test(content) || /"status"\s*:\s*"(failed|error)"/.test(content);
}
function problemsIn(content) {
  const marker = /^--- \d+ problems? reported by the '([^']+)' server/m.exec(content);
  if (!marker)
    return [];
  const server = marker[1];
  const out = [];
  for (const line of content.slice(marker.index).split(`
`)) {
    const reported = /^(error|warning):\s*(.+)$/.exec(line.trim());
    if (reported)
      out.push({ server, problem: normaliseProblem(reported[2]) });
  }
  return out;
}
function normaliseProblem(text) {
  return text.replace(/\s+/g, " ").replace(/#[0-9]+/g, "#N").replace(/[0-9]{3,}/g, "N").trim().slice(0, 120);
}
function toolTroubleLine(session, from) {
  if (from === undefined || !Number.isFinite(from))
    return;
  const messages = session?.messages ?? [];
  const servers = new Map;
  let problems = 0;
  let stopped = 0;
  for (let i = Math.max(0, from);i < messages.length; i += 1) {
    const message = messages[i];
    if (message?.role !== "tool")
      continue;
    const content = typeof message.content === "string" ? message.content : "";
    for (const { server } of problemsIn(content)) {
      problems += 1;
      servers.set(server, (servers.get(server) ?? 0) + 1);
    }
    if (looksRefused(content) || looksFailed(content))
      stopped += 1;
  }
  if (problems === 0 && stopped === 0)
    return;
  const parts = [];
  if (problems > 0) {
    const ranked = [...servers.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]));
    const shown = ranked.slice(0, NAMED).map(([server]) => `\`${server}\``);
    const rest = ranked.length - shown.length;
    if (rest > 0)
      shown.push(`and ${rest} other server${rest === 1 ? "" : "s"}`);
    const said = servers.size === 1 ? "a server reported about itself" : "servers reported about themselves";
    parts.push(`${problems} problem${problems === 1 ? "" : "s"} ${said} (${shown.join(", ")})`);
  }
  if (stopped > 0)
    parts.push(`${stopped} refused or errored tool call${stopped === 1 ? "" : "s"}`);
  return `Counted from the session: ${parts.join(", ")}.`;
}

// src/domain/record/tool-tally.ts
var NAMED2 = 4;
function toolCallTally(session) {
  const names = [];
  for (const message of session?.messages ?? []) {
    for (const call of message.tool_calls ?? []) {
      const name = call.function?.name;
      if (typeof name === "string" && name !== "")
        names.push(name);
    }
  }
  if (names.length === 0)
    return;
  const counts = new Map;
  for (const name of names)
    counts.set(name, (counts.get(name) ?? 0) + 1);
  const ranked = [...counts.entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]));
  const shown = ranked.slice(0, NAMED2).map(([name, n]) => `\`${name}\` ${n}`);
  const rest = ranked.slice(NAMED2);
  if (rest.length > 0) {
    const restCalls = rest.reduce((sum, [, n]) => sum + n, 0);
    shown.push(`and ${rest.length} other tool${rest.length === 1 ? "" : "s"} ${restCalls}`);
  }
  return `Spent on: ${names.length} tool calls \u2014 ${shown.join(", ")}.`;
}

// src/domain/work/ending-calls.ts
var DIRECTIVE = new RegExp(`^\\/(${AGENT_NAME_PATTERN})$`);
function calledHumans(text, humans) {
  const allowed = new Set([...humans].map((login) => login.trim().toLowerCase()).filter(Boolean));
  const called = [];
  for (const login of mentionsIn(text)) {
    if (!allowed.has(login.toLowerCase()))
      continue;
    if (called.some((seen) => seen.toLowerCase() === login.toLowerCase()))
      continue;
    called.push(login);
  }
  return called;
}

// src/shared/redaction.ts
var PATTERNS = [
  /\bsk-[A-Za-z0-9_-]{16,}/g,
  /\bsk-ant-[A-Za-z0-9_-]{16,}/g,
  /\bgh[pousr]_[A-Za-z0-9]{16,}/g,
  /\bgithub_pat_[A-Za-z0-9_]{20,}/g,
  /\bAKIA[0-9A-Z]{16}\b/g,
  /\bASIA[0-9A-Z]{16}\b/g,
  /\bxox[abposr]-[A-Za-z0-9-]{10,}/g,
  /\bAIza[0-9A-Za-z_-]{35}\b/g,
  /-----BEGIN [A-Z ]*PRIVATE KEY-----(?:[\s\S]*?-----END [A-Z ]*PRIVATE KEY-----|(?:\r?\n[A-Za-z0-9+/=]{16,})*)/g
];
var REDACTED = "[redacted]";
function redact(text, literals = []) {
  let out = text;
  for (const literal of literals)
    out = out.split(literal).join(REDACTED);
  for (const pattern of PATTERNS)
    out = out.replace(pattern, REDACTED);
  return out;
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

// src/entrypoints/machinery/lib/callees.ts
import { existsSync as existsSync2, readFileSync as readFileSync2 } from "fs";
var NO_CALLEES = { humans: [], participants: [], notify: "" };
function readCalleesFile(path) {
  if (!path || !existsSync2(path))
    return NO_CALLEES;
  try {
    const parsed = JSON.parse(readFileSync2(path, "utf8"));
    const logins = (value) => Array.isArray(value) ? value.filter((login) => typeof login === "string" && login !== "") : [];
    return {
      humans: logins(parsed.humans),
      participants: logins(parsed.participants),
      notify: typeof parsed.notify === "string" ? parsed.notify : ""
    };
  } catch {
    return NO_CALLEES;
  }
}

// src/entrypoints/machinery/lib/failure-notice.ts
import { existsSync as existsSync3, readFileSync as readFileSync3 } from "fs";
var INTERESTING = /error|fail|panic|exception|unauthorized|warn/i;
var EXCERPT_LINES = 5;
var TERMINAL_ESCAPE = /\u001b\][^\u0007\u001b]*(?:\u0007|\u001b\\|$)|\u001b\[[0-?]*[ -/]*[@-~]|\u001b[()#][0-9A-Za-z]|\u001b[ -~]/g;
var CONTROL = /[\u0000-\u0008\u000b-\u001f\u007f-\u009f]/g;
function plainText(line) {
  return line.replace(TERMINAL_ESCAPE, "").replace(CONTROL, "");
}
function logExcerpt(text) {
  return text.split(`
`).filter((line) => INTERESTING.test(line)).slice(-EXCERPT_LINES).map((line) => redact(plainText(line))).join(`
`).trim();
}
function logExcerptFrom(path) {
  if (!path || !existsSync3(path))
    return "";
  try {
    return logExcerpt(readFileSync3(path, "utf8"));
  } catch {
    return "";
  }
}
function failureLines(args) {
  const lines = [
    `${mentionPrefix(args.notify)}Atomaton: \`${args.agent}\` did not finish.`,
    "",
    "**The session was saved.** What this run worked out is still there.",
    "",
    ...recoveryLines(args.agent)
  ];
  if (args.runUrl)
    lines.push("", `Workflow logs: ${args.runUrl}`);
  if (args.excerpt) {
    lines.push("", "From the log, which is often about the infrastructure rather than the work:", "```", args.excerpt, "```");
  }
  return lines;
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

// src/adapters/github/comments.ts
function commentOnWithIdDetailed(repo, number, body) {
  const result = gh("api", `repos/${repo}/issues/${number}/comments`, "--method", "POST", "-f", `body=${body}`, "--jq", ".id");
  const id = result.code === 0 ? result.stdout.trim() || null : null;
  return { ...result, ok: result.code === 0, id };
}
var READ_BACK_DELAYS_MS = [500, 1000, 2000];
function commentOnVerified(repo, number, body) {
  const posted = commentOnWithIdDetailed(repo, number, body);
  const id = posted.id;
  if (id === null) {
    const why = posted.stderr.trim() || posted.stdout.trim();
    return {
      code: 1,
      stdout: "",
      stderr: `the comment on #${number} was not posted${why === "" ? "" : `: ${why}`}`,
      ok: false,
      id: null,
      readBack: "",
      readOk: false,
      readError: why
    };
  }
  const wanted = body.trim();
  let readBack = "";
  let readOk = false;
  let readError = "";
  for (let attempt = 0;; attempt += 1) {
    const read = ghRead("api", `repos/${repo}/issues/comments/${id}`, "--jq", ".body");
    readOk = read.code === 0;
    readBack = read.code === 0 ? read.stdout : "";
    readError = read.code === 0 ? "" : read.stderr.trim() || read.stdout.trim() || `exit ${read.code}`;
    if (read.code === 0 && readBack.trim() === wanted) {
      return { code: 0, stdout: id, stderr: "", ok: true, id, readBack, readOk: true, readError: "" };
    }
    const delay = READ_BACK_DELAYS_MS[attempt];
    if (delay === undefined)
      break;
    Bun.sleepSync(delay);
  }
  return {
    code: 1,
    stdout: id,
    stderr: `the comment on #${number} did not read back as it was written`,
    ok: false,
    id,
    readBack,
    readOk,
    readError
  };
}

// src/entrypoints/machinery/lib/posted-comment.ts
async function postCommentVerified(args) {
  const repo = args.repo.trim();
  if (repo === "") {
    throw new Error(`could not post ${args.what}: no repository to post to`);
  }
  const posted = commentOnVerified(repo, args.number, args.body);
  if (posted.ok) {
    if (posted.id === null) {
      throw new Error(`could not post ${args.what}: the post answered ok with no id to read back`);
    }
    return { id: posted.id, body: posted.readBack };
  }
  if (posted.id === null) {
    throw new Error(`could not post ${args.what}: ${posted.stderr}`);
  }
  if (!posted.readOk) {
    throw new Error(`${args.what} never read back on #${args.number} (comment ${posted.id}): ${posted.readError}`);
  }
  throw new Error(`${args.what} did not read back as written: comment ${posted.id} was accepted ` + `with a different body (${describeMismatch(args.body.trim(), posted.readBack.trim())})`);
}
function describeMismatch(wrote, read) {
  const want = wrote.split(`
`);
  const got = read.split(`
`);
  for (let line = 0;line < Math.max(want.length, got.length); line += 1) {
    if (want[line] === got[line])
      continue;
    const show = (text) => text === undefined ? "(nothing)" : JSON.stringify(text.length > 80 ? `${text.slice(0, 77)}...` : text);
    return `line ${line + 1}: wrote ${show(want[line])}, read ${show(got[line])}`;
  }
  return "the same lines, differing only in trailing whitespace";
}

// src/entrypoints/machinery/lib/post-result/ending.ts
function endedTag(ending) {
  switch (ending.ended) {
    case "stopped":
      return "stopped";
    case "spent":
    case "looped":
      return "limit";
    case "handed-off":
      return "handoff";
    case "parked":
      return "waiting";
    case "awaiting-checks":
      return "waiting";
    case "chain-over":
      return "refused";
    case "failed":
    case "no-report":
    case "finished":
      return "done";
  }
}
function cutShort(endedBecause) {
  return endedBecause === "stopped" || endedBecause === "runtime" || endedBecause === "iterations" || endedBecause === "loop" || endedBecause === "context_limit" || endedBecause === "failed";
}
function reachedLimit(endedBecause) {
  return endedBecause === "runtime" || endedBecause === "iterations" || endedBecause === "loop" || endedBecause === "context_limit";
}
function howItWasCutShort(endedBecause) {
  if (endedBecause === "stopped")
    return "was stopped";
  if (endedBecause === "loop")
    return "got stuck repeating itself";
  if (endedBecause === "failed")
    return "did not finish";
  if (endedBecause === "context_limit")
    return "ran out of context";
  return endedBecause === "iterations" ? "ran out of iterations" : "ran out of time";
}

// src/domain/work/closed-target.ts
function isMerged(target) {
  return target.known && target.kind === "pr" && target.state === "done";
}

// src/domain/work/completion-mention.ts
function shouldMentionOnCompletion(signals) {
  if (!signals.notify)
    return false;
  if (signals.chainContinues || signals.ending.continues === true)
    return false;
  if (signals.ending.ended === "no-report")
    return true;
  if (signals.ending.next)
    return false;
  if (signals.ending.ended === "awaiting-checks")
    return false;
  if (signals.ending.ended === "parked")
    return false;
  if (signals.agentCalledHuman && signals.ending.ended === "finished")
    return false;
  if (signals.isSubIssue && signals.issueClosed)
    return false;
  return true;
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
function workOpenUnder(signals) {
  return signals.openUnderUnread === true || (signals.openUnder ?? 0) > 0;
}

// src/entrypoints/machinery/lib/post-result/footer.ts
function buildFooter(args) {
  const lines = ["---"];
  if (args.tokenLine !== undefined)
    lines.push(args.tokenLine);
  const metrics = args.repo ? ` \xB7 [metrics](https://github.com/${args.repo}/blob/atomaton-data/metrics/report.md)` : "";
  lines.push(`_run by [${args.agent}](${args.runUrl})${metrics}_`);
  if (args.toolTrouble !== undefined)
    lines.push(`_${args.toolTrouble}_`);
  if (args.endedBecause === "stopped") {
    const saved = "\u23F8\uFE0F _Stopped on request. **The session is saved.**";
    if (args.target !== undefined && isMerged(args.target)) {
      lines.push(`${saved} This pull request is merged already, so there is nothing to resume._`);
    } else if (args.target !== undefined && args.target.known && args.target.state !== "open") {
      lines.push(`${saved} That thread is closed \u2014 reopen it to continue._`);
    } else {
      lines.push(`${saved} Comment \`!resume\` to continue, or \`/${args.agent}\` ` + `with an instruction below._`);
    }
  } else if (reachedLimit(args.endedBecause)) {
    lines.push(`\u26A0\uFE0F _The run ${howItWasCutShort(args.endedBecause)}. Comment \`/${args.agent}\` to continue._`);
  }
  if (args.spentOn !== undefined)
    lines.push(`_${args.spentOn}_`);
  return lines.join(`
`);
}
function appendFooter(args) {
  const current = gh("api", `repos/${args.repo}/issues/comments/${args.commentId}`, "--jq", ".body");
  if (current.code !== 0 || !current.stdout.trim()) {
    console.error(`could not read the ending comment ${args.commentId}: ` + `${current.stderr || current.stdout || "(empty body)"} -- the footer is not appended`);
    return;
  }
  const body = `${current.stdout.trim()}

${buildFooter({
    agent: args.agent,
    runUrl: args.runUrl,
    repo: args.repo,
    tokenLine: args.tokenLine,
    toolTrouble: args.toolTrouble
  })}`;
  const updated = gh("api", `repos/${args.repo}/issues/comments/${args.commentId}`, "--method", "PATCH", "-f", `body=${body}`);
  if (updated.code !== 0) {
    console.error(`could not append the footer: ${updated.stderr || updated.stdout}`);
    return;
  }
  console.error(`footer appended to the ending comment ${args.commentId}`);
}

// src/entrypoints/machinery/lib/post-result/comment-body.ts
function mentionLine(ending, args) {
  const parent = parkedParentLine(args.parentWait);
  if (args.endedBecause === "failed") {
    return `@${args.notify} \u2014 **${args.agent}** stopped mid-run, and no agent will run next. ` + continuation(args, "Resume it, or say what to do instead.") + (parent === undefined ? "" : `

${parent}`);
  }
  if (cutShort(args.endedBecause)) {
    return `@${args.notify} \u2014 **${args.agent}** ${howItWasCutShort(args.endedBecause)} ` + `before it finished, and no agent will run next. ` + continuation(args, "Resume it, or say what to do instead.") + (parent === undefined ? "" : `

${parent}`);
  }
  if (ending.ended === "no-report") {
    return `@${args.notify} \u2014 **${args.agent}** ended without writing a report. Nothing interrupted it ` + `and nothing runs next; it simply left no closing text, so there is nothing here to review. ` + `What it did is in its saved session.`;
  }
  return `@${args.notify} \u2014 **${args.agent}** task completed. No agent runs next; review the results or say what to do.`;
}
function continuation(args, resume) {
  if (args.target === undefined)
    return resume;
  if (isMerged(args.target)) {
    const elsewhere = args.parentIssue !== undefined && args.parentIssue > 0 ? `Continue on #${args.parentIssue}, the issue this pull request delivered.` : "Continue on the issue this pull request delivered.";
    return `The work this pull request carried is merged already, so there is nothing here to resume. ${elsewhere}`;
  }
  if (args.target.known && args.target.state !== "open") {
    return "That thread is closed, so there is nothing left to resume here \u2014 reopen it to continue, or say what to do instead.";
  }
  return resume;
}
function endingHere(args) {
  return endingOf({
    succeeded: true,
    endedBecause: args.endedBecause ?? "",
    loopLimitReached: false,
    chainContinues: isTrue(args.chainContinues),
    chainContinuesUnread: args.chainContinuesUnread === true,
    directive: args.directive,
    reported: args.reported === true,
    readinessBlockers: args.readinessBlockers,
    readinessUnread: args.readinessUnread === true,
    merged: args.merged === true,
    openUnder: args.openUnder,
    openUnderUnread: args.openUnderUnread === true
  });
}
function makesCompletionMention(signals) {
  return shouldMentionOnCompletion({
    ending: endingHere(signals),
    chainContinues: isTrue(signals.chainContinues),
    notify: signals.notify,
    agentCalledHuman: signals.agentCalledHuman === true,
    isSubIssue: signals.isSubIssue ?? false,
    issueClosed: signals.issueClosed ?? false
  });
}
function buildCommentBody(args) {
  const ending = endingHere(args);
  const failed = args.endedBecause === "failed";
  const lines = [
    AGENT_TAG.write(args.agent),
    CHANGED_TAG.write(args.changed === true ? "yes" : "no"),
    ENDED_TAG.write({
      verb: endedTag(ending),
      answers: Number(args.ask ?? 0) || 0,
      run: Number(args["run-id"] ?? 0) || 0
    })
  ];
  if (failed) {
    lines.push(...failureLines({ agent: args.agent, excerpt: args.excerpt ?? "" }), "");
  }
  if (args.loopAbort !== undefined) {
    lines.push(...loopAbortLines(args.loopAbort).map((line) => redact(line)), "");
  }
  if (args.endingInvalid === true) {
    lines.push("> [!WARNING]", "> This run's closing message called more than one thing, so none of its calls", "> was made and nothing it named was started or notified. Below is what it wrote.", "");
  } else if (args.salvaged === true) {
    lines.push("> [!WARNING]", "> This run ended before it wrote a report. Below is the last thing it said,", "> from the middle of the work \u2014 not a conclusion.", "");
  } else if (args.wroteNothing === true) {
    lines.push("> [!WARNING]", "> This run ended before it said anything at all, so there is no report below;", "> what it had done is in its saved session.", "");
  }
  if (args.output.trim() !== "")
    lines.push(withoutTags(args.output), "");
  const escapedNotice = escapedMentionNotice(args.escapedMentions ?? [], args.escapedMentionsReason ?? "unknown");
  if (escapedNotice !== undefined)
    lines.push("", escapedNotice, "");
  if (makesCompletionMention(args)) {
    lines.push(mentionLine(ending, args), "");
  }
  lines.push(buildFooter({
    agent: args.agent,
    runUrl: args.runUrl,
    repo: args.repo,
    tokenLine: args.tokenLine,
    toolTrouble: args.toolTrouble,
    endedBecause: args.endedBecause,
    target: args.target,
    spentOn: args.spentOn
  }));
  return lines.join(`
`);
}

// src/entrypoints/machinery/lib/post-result/run-facts.ts
import { existsSync as existsSync4, readFileSync as readFileSync4 } from "fs";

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
function readPullRequestObject(repo, number) {
  const what = `gh api repos/${repo}/pulls/${number}`;
  const result = ghRead("api", `repos/${repo}/pulls/${number}`);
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

// src/domain/record/token-line.ts
function renderTokenLine(u) {
  const split = `${u.prompt ?? "?"} prompt + ${u.completion ?? "?"} completion`;
  const share = u.cached === undefined ? "" : `, ${u.cached} of the prompt cached`;
  return `_Tokens: ${u.total ?? "?"} total (${split}${share})_`;
}

// src/entrypoints/machinery/lib/post-result/run-facts.ts
function tokenUsageLine(logsFile) {
  if (!existsSync4(logsFile))
    return;
  const usageLine = readFileSync4(logsFile, "utf8").split(`
`).find((l) => l.includes("ATOMA_TOKEN_USAGE:"));
  if (!usageLine)
    return;
  const prompt = /prompt=(\d+)/.exec(usageLine)?.[1];
  const completion = /completion=(\d+)/.exec(usageLine)?.[1];
  const total = /total=(\d+)/.exec(usageLine)?.[1];
  const cached = /cached=(\d+)/.exec(usageLine)?.[1];
  return renderTokenLine({ total, prompt, completion, cached });
}
function nodeFacts(number, type, interrupted) {
  const repo = process.env.GITHUB_REPOSITORY ?? "";
  if (type !== "issue") {
    if (!interrupted)
      return { isSubIssue: false, issueClosed: false };
    const read = readPullRequestObject(repo, Number(number));
    if (!read.known) {
      return { isSubIssue: false, issueClosed: false, target: { known: false, why: read.why } };
    }
    const { state, merged_at: mergedAt, body } = read.value;
    if (state !== "open" && state !== "closed") {
      const why = `unrecognised pull request state ${JSON.stringify(state ?? null)}`;
      return { isSubIssue: false, issueClosed: false, target: { known: false, why } };
    }
    return {
      isSubIssue: false,
      issueClosed: false,
      target: { known: true, kind: "pr", state: state === "open" ? "open" : mergedAt ? "done" : "abandoned" },
      parentIssue: PARENT_ISSUE_TAG.readProse(body ?? "")
    };
  }
  const target = readTargetState(number, repo);
  const found = parentIssueOf(repo, Number(number));
  const parent = found.known && found.parent > 0 ? found.parent : undefined;
  return {
    isSubIssue: parent !== undefined,
    issueClosed: target.known && target.state !== "open",
    target,
    parentIssue: parent
  };
}
function readSession(path) {
  if (!path || !existsSync4(path))
    return;
  try {
    return JSON.parse(readFileSync4(path, "utf8"));
  } catch {
    return;
  }
}
function lastAgentText(sessionPath, from) {
  if (from === undefined || !Number.isFinite(from))
    return;
  const messages = readSession(sessionPath)?.messages ?? [];
  for (let i = messages.length - 1;i >= from; i -= 1) {
    const message = messages[i];
    if (message?.role !== "assistant")
      continue;
    const content = message.content;
    if (typeof content === "string" && content.trim() !== "")
      return content;
  }
  return;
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
function ownHold(standing, ask, run) {
  if (!standing.readable)
    return;
  const hold = standing.machineryHold;
  if (hold === undefined)
    return;
  const { comments, readers } = standing;
  const from = comments.findIndex((entry) => entry.id === ask);
  const to = comments.findIndex((entry) => entry.id === hold);
  if (from < 0 || to <= from)
    return;
  for (const entry of comments.slice(from + 1, to)) {
    if (entry.quoted)
      continue;
    const claim = readers.claim(entry.body);
    if (claim !== undefined) {
      if (claim.run !== run)
        return;
      continue;
    }
    if (eventOf(entry, readers) !== undefined && !readers.isMachineryHold(entry.body))
      return;
  }
  return hold;
}

// src/domain/work/handback.ts
var NEWER_CLAIM = "a newer claim holds the turn";
function handbackStands(state) {
  const { standing, anchor } = state;
  if (!standing.readable) {
    return {
      stands: false,
      why: "the thread could not be read, so whether this handover is still the newest word could not be judged"
    };
  }
  if (standing.nodeClosed) {
    return { stands: false, why: "the node is closed, and a closed node is nobody's turn to hand to a person" };
  }
  if (state.checksScope !== "none" && standing.checks !== undefined && standing.checks.length > 0) {
    const owned = standing.checks.every((verdict) => state.checksScope === "concluded" ? verdict.standing === "passing" || verdict.standing === "failing" : verdict.standing === "passing");
    if (owned) {
      return {
        stands: false,
        why: state.checksScope === "passing" ? "the head's required checks have concluded passing, so the verdict that wrote them owns the hand-off" : "the head's required checks have their conclusion, and the verdict that wrote it owns the hand-off"
      };
    }
  }
  if (anchor.newest === undefined) {
    return {
      stands: false,
      why: "the handover names no anchor on the thread, so it cannot be identified as the thread's newest word"
    };
  }
  const { comments, readers } = standing;
  const anchorIndex = comments.findIndex((entry) => entry.id === anchor.newest);
  if (anchorIndex < 0) {
    return { stands: true };
  }
  const newest = standing.newestTurnEvent;
  const newestAt = newest === undefined ? -1 : comments.findIndex((entry) => entry.id === newest.id);
  const moved = newest !== undefined && newestAt > anchorIndex && ownStartMarker(comments, readers, anchor, anchorIndex) !== newest.id;
  if (moved) {
    return { stands: false, why: "the thread's newest turn event is newer than this handover's own word" };
  }
  if (anchor.ask !== undefined) {
    if (anchor.run !== undefined) {
      const askEntry = comments.find((entry) => entry.id === anchor.ask);
      if (askEntry !== undefined && !askEntry.quoted) {
        const claim = readers.claim(askEntry.body);
        if (claim !== undefined && claim.run !== anchor.run)
          return { stands: false, why: NEWER_CLAIM };
      }
    }
    if (comments.some((entry) => readers.supersededAsk(entry.body) === anchor.ask)) {
      return { stands: false, why: NEWER_CLAIM };
    }
  }
  for (const entry of comments.slice(anchorIndex + 1)) {
    if (entry.quoted)
      continue;
    const claim = readers.claim(entry.body);
    if (claim !== undefined && claim.run !== anchor.run)
      return { stands: false, why: NEWER_CLAIM };
  }
  return { stands: true };
}
function ownStartMarker(comments, readers, anchor, from) {
  if (anchor.ask === undefined || anchor.run === undefined || anchor.run <= 0)
    return;
  let marker;
  let claimed = 0;
  for (let index = from + 1;index < comments.length; index += 1) {
    const entry = comments[index];
    if (entry.quoted)
      continue;
    const claim = readers.claim(entry.body);
    if (claim !== undefined && (claim.ask !== anchor.ask || claim.run !== anchor.run))
      return;
    if (readers.isMachineryHold(entry.body))
      return;
    if (eventOf(entry, readers) === undefined) {
      if (claim !== undefined && marker !== undefined)
        claimed += 1;
      continue;
    }
    if (marker !== undefined || !readers.isDispatchMarker(entry.body))
      return;
    marker = entry.id;
    if (claim !== undefined)
      claimed += 1;
  }
  return marker !== undefined && claimed > 0 ? marker : undefined;
}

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
function log3(message) {
  console.error(`[atomaton-handoff] ${message}`);
}
function readChecks(repo, sha) {
  const { code, stdout, stderr } = ghRead("api", `repos/${repo}/commits/${sha}/check-runs?filter=all&per_page=100`);
  if (code) {
    log3(`WARN could not read the check runs on ${sha.slice(0, 7)}: ${stderr || stdout}`);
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
    log3(`WARN the check runs on ${sha.slice(0, 7)} were not JSON`);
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

// src/entrypoints/machinery/post-result-comment.ts
var ref = defineScript(import.meta.url);
function colourForStepFailure(stepFailed, atomaFailed, note) {
  if (!stepFailed || atomaFailed)
    return;
  console.error(note ?? "The machinery failed, not the agent; the notice healed the thread, but the run stays red.");
  process.exitCode = 1;
}
async function main() {
  const { values } = parseArgs({
    args: Bun.argv.slice(2),
    options: {
      number: { type: "string" },
      agent: { type: "string" },
      type: { type: "string" },
      notify: { type: "string" },
      directive: { type: "string" },
      "chain-continues": { type: "string" },
      "chain-continues-unread": { type: "string" },
      "ended-because": { type: "string" },
      reported: { type: "string" },
      "readiness-blockers": { type: "string" },
      "readiness-unread": { type: "string" },
      merged: { type: "string" },
      "open-under": { type: "string" },
      "open-under-unread": { type: "string" },
      "messages-before": { type: "string" },
      "run-url": { type: "string" },
      changed: { type: "string" },
      session: { type: "string" },
      output: { type: "string" },
      "logs-file": { type: "string" },
      "ending-comment": { type: "string" },
      "ending-invalid": { type: "string" },
      "people-file": { type: "string" },
      ask: { type: "string" },
      "run-id": { type: "string" },
      outcome: { type: "string" },
      "atoma-failed": { type: "string" }
    }
  });
  if (!values.number || !values.agent || !values["run-url"]) {
    console.error("usage: post-result-comment.ts --number N --agent NAME --run-url URL [...]");
    process.exit(2);
  }
  const outputFile = values.output;
  if (!outputFile) {
    console.error("post-result-comment.ts: --output is required (the agent's stdout file)");
    process.exit(2);
  }
  const redacted = redact(existsSync5(outputFile) ? readFileSync5(outputFile, "utf8") : "");
  let output = redacted;
  let salvaged = false;
  let wroteNothing = false;
  const stepFailed = values.outcome === "failure";
  const endedBecause = values["ended-because"] || (stepFailed ? "failed" : "");
  const endedEarly = cutShort(endedBecause);
  const failed = endedBecause === "failed";
  if (!output.trim() && endedEarly) {
    const last = lastAgentText(values.session, Number(values["messages-before"]));
    if (last !== undefined) {
      output = redact(last);
      salvaged = true;
      console.error("salvaged the agent's last message from the session (cut short)");
    }
  }
  if (!output.trim()) {
    const ending = stepFailed ? undefined : readEndingComment(values["ending-comment"]);
    if (ending) {
      console.error(`appending the result footer onto the tool's ending comment ${ending.commentId} (on ${ending.node})`);
      appendFooter({
        repo: process.env.GITHUB_REPOSITORY ?? "",
        commentId: ending.commentId,
        agent: values.agent,
        runUrl: values["run-url"],
        tokenLine: tokenUsageLine(values["logs-file"] ?? ""),
        toolTrouble: toolTroubleLine(readSession(values.session), Number(values["messages-before"]))
      });
      writeStepOutput({ comment_id: ending.commentId });
      return;
    }
    if (failed) {
      console.error("the run failed with nothing to report -- posting the failure notice rather than nothing.");
    } else if (endedEarly) {
      wroteNothing = true;
      output = endedBecause === "stopped" ? "_This run was stopped before it said anything._" : `_This run ${howItWasCutShort(endedBecause)} before it said anything._`;
      console.error("the run was cut short with nothing to report -- posting the notice rather than nothing.");
    } else {
      wroteNothing = true;
      output = "_This run ended without saying anything._";
      console.error("atomaton_output.txt is empty and no session-ending tool recorded a comment " + "-- posting the no-report notice rather than skipping.");
    }
  }
  if (failed && !salvaged && output.trim() !== "")
    salvaged = true;
  const endingInvalid = isTrue(values["ending-invalid"]);
  const notACall = endingInvalid || salvaged || endedEarly;
  const callees = readCalleesFile(values["people-file"]);
  const known = notACall ? [] : callees.participants;
  const callable = notACall ? [] : callees.humans;
  const checked = escapeUnknownMentions(output, known);
  if (checked.escaped.length > 0) {
    console.error(`escaped ${checked.escaped.length} mention(s): ${checked.escaped.join(", ")}`);
  }
  const called = calledHumans(output, callable);
  const facts = nodeFacts(values.number, values.type, cutShort(values["ended-because"]));
  const directive = addresseeOf(agentResolver()(values.directive ?? ""));
  const openUnderCount = Number.parseInt(values["open-under"] ?? "", 10);
  const mentionSignals = {
    notify: values.notify,
    directive,
    chainContinues: values["chain-continues"],
    chainContinuesUnread: isTrue(values["chain-continues-unread"]),
    endedBecause,
    reported: isTrue(values.reported),
    readinessBlockers: (values["readiness-blockers"] ?? "").split(",").map((kind) => kind.trim()).filter(Boolean),
    readinessUnread: isTrue(values["readiness-unread"]),
    merged: isTrue(values.merged),
    openUnder: Number.isFinite(openUnderCount) ? openUnderCount : undefined,
    openUnderUnread: isTrue(values["open-under-unread"]),
    agentCalledHuman: called.length === 1,
    isSubIssue: facts.isSubIssue,
    issueClosed: facts.issueClosed
  };
  const advice = { target: facts.target, parentIssue: facts.parentIssue };
  const parentWait = endedEarly && makesCompletionMention(mentionSignals) && values.type === "issue" ? parkedParentOf(process.env.GITHUB_REPOSITORY ?? "", Number(values.number)) : undefined;
  const askId = Number(values.ask ?? 0) || 0;
  const runId = Number(values["run-id"] ?? 0) || 0;
  const ending = endingHere(mentionSignals);
  const personWard = makesCompletionMention(mentionSignals) || ending.ended === "awaiting-checks";
  if (personWard && askId > 0) {
    const standing = threadStandingOn({
      repo: process.env.GITHUB_REPOSITORY ?? "",
      number: values.number,
      checks: ending.ended === "awaiting-checks"
    });
    const hold = ending.ended === "awaiting-checks" ? ownHold(standing, askId, runId) : undefined;
    const verdict = handbackStands({
      standing,
      checksScope: ending.ended === "awaiting-checks" ? "concluded" : "none",
      anchor: { newest: hold ?? askId, ask: askId, ...runId > 0 ? { run: runId } : {} }
    });
    if (!verdict.stands) {
      console.error(`the result comment on #${values.number} stands down: ${verdict.why}`);
      console.error("the run's ending was not posted: something newer owns the turn, and its flow will speak for it");
      colourForStepFailure(stepFailed, isTrue(values["atoma-failed"]), "The machinery failed, not the agent; the run stays red even with the ending stood down.");
      return;
    }
  }
  const body = buildCommentBody({
    ...mentionSignals,
    ...advice,
    parentWait,
    agent: values.agent,
    salvaged,
    wroteNothing,
    endingInvalid,
    runUrl: values["run-url"],
    ask: values.ask,
    "run-id": values["run-id"],
    repo: process.env.GITHUB_REPOSITORY ?? "",
    output: checked.text,
    escapedMentions: checked.escaped,
    escapedMentionsReason: notACall ? "not-a-call" : "unknown",
    changed: isTrue(values.changed),
    toolTrouble: toolTroubleLine(readSession(values.session), Number(values["messages-before"])),
    tokenLine: tokenUsageLine(values["logs-file"] ?? ""),
    spentOn: reachedLimit(endedBecause) ? toolCallTally(readSession(values.session)) : undefined,
    excerpt: failed ? logExcerptFrom(values["logs-file"]) : undefined,
    loopAbort: loopAbortFromSession(readSession(values.session))
  });
  const posted = await postCommentVerified({
    repo: process.env.GITHUB_REPOSITORY ?? "",
    number: values.number,
    body,
    what: `the result comment on #${values.number}`
  }).catch((e) => {
    throw new Error(`Failed to post result comment: ${e instanceof Error ? e.message : String(e)}`);
  });
  const commentId = posted.id;
  writeStepOutput({
    comment_id: commentId,
    notified: makesCompletionMention(mentionSignals)
  });
  console.error(`Posted comment ID: ${commentId}`);
  colourForStepFailure(stepFailed, isTrue(values["atoma-failed"]));
}
if (import.meta.main)
  main();
export {
  ref
};
