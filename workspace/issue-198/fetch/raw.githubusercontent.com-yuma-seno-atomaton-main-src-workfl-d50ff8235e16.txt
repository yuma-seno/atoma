/**
 * The agent itself: the stop watcher started before it, and the step that runs it
 * under a budget.
 *
 * That step is the one in this job with no token, which is why the steps around it
 * are shaped the way they are.
 */

import { TypedOutputsStep } from "../actions/base.ts";
import { CONFIG_FILE as CONFIG_FILE_PATH, TOOL_USER, UNTRUSTED_USER } from "../../domain/machinery/machinery-layout.ts";
import { EXPORTED_MACHINERY, scriptCommandWithArgs } from "../actions/script-call.ts";
import { ref as writeToolsFileRef } from "../../entrypoints/machinery/write-tools-file.ts";
import { ref as launchAtomaRef } from "../../entrypoints/machinery/launch-atoma.ts";
import { ref as watchForStopRef } from "../../entrypoints/machinery/watch-for-stop.ts";
import {
  CREDENTIALS_FILE,
  MACHINERY,
  RUN_DIR,
  RUN_DIR_EXPR,
  STOP_FILE,
  TOOLS_DIR_PATH,
  TOOL_CACHE,
  DEFAULTS_PATH,
} from "./paths.ts";
import { notifyStep } from "./preflight.ts";
import { MIN_AGENT_BUDGET_SECS, claimTurnStep, deadlineStep, hasTurn } from "./prepare.ts";

/**
 * Starts the poller that turns a `/stop` comment into a file the agent can see.
 *
 * Its own step, and not part of "Run agent", for the reason that step gives for
 * carrying no credentials: that step's bash lives for the whole run, so anything in
 * its `env:` is exposed for minutes to everything the agent starts. This step exits
 * immediately and leaves a background process behind, whose environment belongs to a
 * different user than the tool servers run as.
 *
 * `--since` is stamped here rather than inside the watcher, so it is the moment the
 * run began watching and not the moment of the first poll. A stop typed between
 * those two would otherwise be missed, at the worst possible time to miss one: a
 * person who saw a run start badly and said so immediately.
 */
export const startStopWatcherStep = new TypedOutputsStep({
  name: "Watch for a stop request",
  if: hasTurn,
  shell: "bash",
  env: { GH_TOKEN: "${{ github.token }}", NUMBER: "${{ inputs.number }}" },
  run: `SINCE=$(date -u +%Y-%m-%dT%H:%M:%SZ)
nohup ${scriptCommandWithArgs(EXPORTED_MACHINERY, watchForStopRef, {
  number: "\${NUMBER}",
  "stop-file": STOP_FILE,
  since: "\${SINCE}",
})} > "${RUN_DIR}/stop-watch.log" 2>&1 &
echo $! > "${RUN_DIR}/stop-watch.pid"
echo "watching #\${NUMBER} for /stop since \${SINCE}"
`,
});

/**
 * The environment atoma and the tool servers read, in one place because two
 * steps launch atoma now.
 *
 * Everything here is a value the runner does not already carry: the node, the
 * provider host, the ops log, the ask. The step that runs the second turn has to
 * hand atoma the same ones, or the second turn is not the same run -- an empty
 * `AGENT` sends `--agent-def` at a file named `.md`, and an empty `NUMBER` leaves
 * every tool server unable to name the node it is working on. One object rather
 * than two copies, so they cannot drift; a step's `env:` is this plus whatever
 * that step alone needs.
 *
 * `AGENT` is not here: it is exported inside each step's own run instead, so that
 * a step's `env:` stays the list of names a secret's use is audited against.
 */
export const atomatonRunEnv = {
  GITHUB_RUN_ID: "${{ github.run_id }}",
  // The node this run sits on. `NUMBER` is its number — the issue's on an issue
  // run, the pull request's on a PR run — and `TYPE` is its kind. This is
  // deliberately not `fetch`'s session resolution below: a PR run's conversation
  // is its parent issue's, and its tools act on the pull request. See
  // `adapters/runner/run-node.ts` for the two axes, and #259/#248 for the one
  // name that used to carry both.
  NUMBER: "${{ inputs.number }}",
  TYPE: "${{ inputs.type }}",
  // The tally this run arrived with. `reload_environment` reads it to
  // decide whether it may rebuild again -- and a contract test requires every
  // `process.env` a tool server reads to appear in AGENT_ENV, because a missing
  // one reads as zero and silently buys extra reloads.
  ATOMATON_RELOAD_COUNT: "${{ inputs.reload_count }}",
  // The ask this run claimed (#285). Session-ending tools write it back onto
  // their endings (`answers=`), which is what closes the ask the claim opened.
  // Empty `inputs.ask` — a body-started run — falls to the ask the claim step
  // minted (#636): the marker's id is what the claim took, and the ending has to
  // answer it back, or the claim it opened would stand unclosed. Skipped claim
  // (no turn) leaves both empty, and the ending answers nothing, as before.
  ATOMATON_ASK_ID: `\${{ inputs.ask || ${claimTurnStep.rawOutputs.ask} }}`,
  NOTIFY: notifyStep.outputs.notify,
  // The agent that started this run, or empty when a person or the machinery
  // did. Read by the prompt layer so the run knows who to report back to.
  ATOMATON_DISPATCHED_BY: "${{ inputs.dispatched_by }}",
  // The uid `run_as_untrusted.sh` drops the shell and third-party servers to,
  // by name. Empty here would make the wrapper exec the server as the tool user
  // -- the exact non-failure #777 reports -- so the name is spelled rather than
  // read from the environment: the users are created in the prepared step from
  // the constants that hold it, so only the wrapper launch can drift, and the
  // carry preflight in the step below is what answers for that.
  ATOMATON_UNTRUSTED_USER: UNTRUSTED_USER,
  // Structured JSON-lines log every MCP tool mutation/dispatch decision
  // is written to (see adapters/runner/ops-log.ts) -- the per-run audit trail the
  // post steps read the merge, the readiness answer and the changes out of.
  ATOMATON_OPS_LOG: `${RUN_DIR_EXPR}/atomaton_ops.log`,
  // Repository variables, not secrets: which provider to use, which host to reach,
  // and where a provider's CLI binary is. The `_IN` suffix keeps them out of the
  // names Atoma reads until the script has checked they are non-empty, so an unset
  // variable cannot defeat provider auto-detection by arriving as an empty string.
  OPENAI_BASE_URL_IN: "${{ vars.OPENAI_BASE_URL }}",
  ATOMA_PROVIDER_IN: "${{ vars.ATOMA_PROVIDER }}",
  // The codex provider runs `/usr/local/bin/codex` unless this says otherwise, and
  // nothing installs that binary for it: an adopter that puts it somewhere else has
  // no other name to say so with.
  ATOMA_CODEX_BIN_IN: "${{ vars.ATOMA_CODEX_BIN }}",
};

export const runAgentStep = new TypedOutputsStep(
  {
    name: "Run agent",
    id: "atoma",
    if: `${hasTurn} && ${claimTurnStep.rawOutputs.claimed} == 'true'`,
    // Not "ignore the failure". The failure stays in `steps.atoma.outcome` --
    // `conclusion` is what turns success -- and every condition below reads the
    // outcome exactly as before. What this buys is that the failure reaches the
    // step that reports it: "Post result comment" converts the failure into the
    // turn-ending comment it owes the thread, and the colour is decided there —
    // an agent failure whose notice posted is green, the machinery's is red even
    // beside its notice. The boundary flag in the run below is how the two are
    // told apart. Without this, a failure that was
    // already reported as a comment also turned the run red -- the same news
    // twice, in Notifications, where it drowns the runs whose red is their only
    // signal.
    //
    // The run script is thin now, because GitHub bounds one expression at
    // 21,000 characters and this step had grown past it -- every
    // workflow_dispatch was refused at parse time, so no agent run could start
    // (measured: HTTP 422, "Exceeded max expression length 21000"). What
    // remains here is the glue and the contracts: the tools file, the sudo
    // preflights, the boundary flag, and one call per script. The environment
    // is `lib/agent-env.ts`, the invocation `lib/atoma-launch.ts`, the second
    // turn `decide-reask.ts` and `ask-again.ts` in the step below, the step
    // outputs `summarize-run.ts`.
    "continue-on-error": true,
    // No credentials here, and that is the point of the step above.
    //
    // This step's bash lives for the whole of `atoma run`, so anything in its
    // `env:` sits in `/proc/<pid>/environ` for minutes, readable by every tool
    // server the agent starts. `unsetenv` cannot take it back -- that file
    // reflects what was on the stack at exec. So the values are written to a file
    // by the previous step, whose bash exits before the agent begins, and atoma
    // deletes that file before starting any server.
    //
    // `GITHUB_PERSONAL_ACCESS_TOKEN` is gone rather than moved: nothing in either
    // repository reads it. It was a token in an environment for no consumer.
    env: { ...atomatonRunEnv },
    shell: "bash",
    run: `AGENT="\${{ inputs.agent }}"
# Exported (not just a local shell var) so MCP tool-server subprocesses
# spawned by \`atoma run\` below can read the current agent's name, e.g. to
# tag artifacts they create (PRs, issues) with their origin agent.
export AGENT

# Exported because the invocation below passes each one explicitly to \`env\`, and a
# step's \`env:\` block is present in the shell's environment already -- this makes
# the dependency visible rather than implicit.
export GITHUB_RUN_ID NUMBER NOTIFY TYPE ATOMATON_OPS_LOG ATOMATON_DISPATCHED_BY ATOMATON_ASK_ID ATOMATON_UNTRUSTED_USER

# The tools file is written now, from the config, rather than shipped. See
# \`scripts/write-tools-file.ts\` for what shipping a generated file cost.
#
# From the MACHINERY config, which is the default branch's: a tools file names a
# \`command\` for every server, so whoever writes it chooses what this run starts.
# Generating from the pull request's own config would let a pull request decide its
# own execution environment, which is the one rule none of this may cross.
#
# \`--hook-base\` is the machinery's \`tools/\` directory, because that is where the
# hook scripts are. The output goes to the run directory and is thrown away with it.
#
# Guarded, not bare: the guard names the failure — the machinery could not produce
# the tools file, atoma never started — instead of leaving the step's exit code to
# say it, and it stops the step here, before the failure branch below can write the
# boundary flag. A failure here is the MACHINERY's, and "Post result comment" reads
# from \`atoma_failed\` staying unset.
if ! ${scriptCommandWithArgs(EXPORTED_MACHINERY, writeToolsFileRef, {
  config: `${MACHINERY}/${CONFIG_FILE_PATH}`,
  defaults: `${MACHINERY}/${DEFAULTS_PATH}`,
  out: `${RUN_DIR}/tools.yaml`,
  "hook-base": `${MACHINERY}/${TOOLS_DIR_PATH}`,
})}; then
  echo "::error::could not write the tools file from the machinery config; atoma never started"
  exit 1
fi

# The agent's environment, the budget and the invocation are \`lib/agent-env.ts\`
# and \`lib/atoma-launch.ts\` now. The step had grown past GitHub's 21,000-character
# bound on one expression -- every dispatch was refused at parse time, so no agent
# run could start -- and the logic moved into files that can be unit-tested. The
# entries the environment carries are the contract with \`AGENT_ENV_NAMES\`, and
# \`agent-environment.test.ts\` holds the two together by calling \`buildAgentEnv\`;
# the provider base URL and provider name are promoted there, only when non-empty,
# for the reason the guard below still names.

# Preflighting \`sudo\`, because the real invocation cannot separate a sudo refusal
# from atoma's own exit: \`|| EXIT_CODE=$?\` below catches both, and a failure once
# atoma has run is attributed to atoma. \`sudo -n -u "$TOOL_USER" true\` is everything
# the invocation needs from sudo — the user, the passwordless grant — at no cost, so
# a refusal is caught here, while it is still nameable and while the boundary flag is
# still unwritten: "Post result comment" reads that as the machinery's. The residue is a
# sudo that passes the preflight and fails the real invocation, which arrives as
# atoma's exit code and is attributed to atoma; nothing in this script can
# distinguish the two, and the log will say.
if ! sudo -n -u "${TOOL_USER}" true 2>/dev/null; then
  echo "::error::cannot run the tool servers as ${TOOL_USER}: sudo refused; atoma never started"
  exit 1
fi

# And the downward grant the wrapper uses. The shell and every third-party server
# reach their uid through this, and the real invocation cannot say which sudo
# failed -- so it is asked here, twice, while the failure is still nameable and
# the boundary flag is still unwritten.
#
# The first asks for the grant itself: no rule, no drop, atoma never starts.
#
# The second asks what the grant DOES with a value. Measured on the runner:
# \`sudo -E\` there answers "preserving the entire environment is not supported,
# '-E' is ignored" and exits 0, so a check on status alone reports a broken
# environment as healthy -- and the breakage it hides is every wrapped server
# starting without the names its own \`env:\` block declares, which is how a
# project's image credential vanishes. The wrapper sends the environment entry
# by entry for exactly this reason (run_as_untrusted.sh); the value must survive
# that path, and empty means it does not.
if ! sudo -n -u "${TOOL_USER}" sudo -n -u "${UNTRUSTED_USER}" true 2>/dev/null; then
  echo "::error::cannot run the shell and third-party servers as ${UNTRUSTED_USER}: the sudo rule is missing; atoma never started"
  exit 1
fi

CARRY_RESULT="$(sudo -n -u "${TOOL_USER}" sudo -n -u "${UNTRUSTED_USER}" env ATOMATON_PREFLIGHT_CARRY=pass bash -c 'printf %s "$ATOMATON_PREFLIGHT_CARRY"' 2>/dev/null)" || {
  echo "::error::the sudo grant to ${UNTRUSTED_USER} refused an explicit environment entry; atoma never started"
  exit 1
}
if [ "$CARRY_RESULT" != "pass" ]; then
  echo "::error::the sudo grant to ${UNTRUSTED_USER} did not carry an explicit environment entry across; every wrapped server would start without the environment its own env: block names; atoma never started"
  exit 1
fi

EXIT_CODE=0
# NOT a capture: '$( )' takes stdout, and the launch script prints nothing there
# by design -- a capture read as empty on every success, so the ending checks ran
# on a code that was neither 0 nor 2, every green run published 'atoma_failed',
# and the result comment said "ended without writing a report" over a report it
# was displaying, with the chain dead. The '||' arm is the only writer after the
# initial 0.
${scriptCommandWithArgs(EXPORTED_MACHINERY, launchAtomaRef, {
  "run-dir": `${RUN_DIR}`,
  "tool-cache": `${TOOL_CACHE}`,
  "tools-file": `${RUN_DIR}/tools.yaml`,
  "credentials-file": `${CREDENTIALS_FILE}`,
  "stop-file": `${STOP_FILE}`,
  "deadline-at": deadlineStep.outputs.at,
  "min-budget-secs": `${MIN_AGENT_BUDGET_SECS}`,
  out: `${RUN_DIR}/atomaton_output.txt`,
  logs: `${RUN_DIR}/atomaton_logs.txt`,
})} || EXIT_CODE=$?

echo "=== Atoma Logs ===" >&2
cat "${RUN_DIR}/atomaton_logs.txt" >&2

# The exit code this turn had, for the two steps that decide what follows: whether
# the run is asked for the one second turn it is allowed, and the ending the post
# steps report. The decision itself is "Decide on the second turn"'s -- it reads the
# thread, which needs a token, and this step deliberately holds none (see its env:
# above: this bash lives for the whole of atoma run).
#
# Nothing here exits on atoma's failure: the exit code the run ends on is the one
# the second turn leaves, and a first-turn failure that a second turn repairs must
# not colour this step.
echo "exit_code=$EXIT_CODE" >> "$GITHUB_OUTPUT"
`,
  },
  // What the decision and the reporting read. The reason the run is asked again and
  // the budget decided for it are published by the step that decides them.
  ["exit_code"] as const,
);
