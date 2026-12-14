#!/usr/bin/env bash
#
# Reproduce the headless `command` refusal with a real token.
#
# #157 is one symptom: in #156's run, `agy -p` auto-denied a tool call that required
# the "command" permission, could not prompt for approval headless, and exited 0 with
# no answer. The provider now leads its error with the permission the CLI named
# (#163), but the CLI names a permission and never a target, so #159 could not tell
# which of two readings is true and left both open:
#
#   A. the model called the CLI's own `run_command` (and its file tools, `read_file`
#      and `write_file`, which a measured run used headless unrefused), which this
#      provider's posture now denies for commands;
#   B. the CLI asked for `command` permission only to launch a declared stdio MCP
#      server, which would leave the `mcp(<server>/*)` grants useless on their own.
#
# The difference decided the fix, and #157 decided it: A is what happened, and the
# provider's `settings()` now writes `permissions.deny` for `command(*)` plus a prompt
# that names the tools the model does have (mcp__<server>__*); B would have wanted
# `command(<server.command>)` derived from the same `ToolDef`s `mcp_config()` writes.
#
# This script is not the provider, and deliberately does not wrap the CLI in the
# provider's error: the raw output is the evidence. What it does reproduce is
# everything the provider writes and passes -- `settings.json`, `mcp_config.json`,
# the token files under `~/.gemini/...`, a `HOME` of its own, the same environment
# removals and the same argv -- and it asks for `--output-format stream-json` so a
# refusal is in the record instead of collapsing into an empty answer. (`stream-json`
# is the reading this provider does not parse; whether `-p` accepts it is one of the
# things the run shows. If it does not, `--output-format json` still classifies: that
# rests on which probe was refused and never on the record. What is poorer there is the
# transcript.)
#
# One `agy -p` per probe, and each costs a turn on the subscription:
#
#   baseline  no MCP servers declared             does the token work at all?
#   idle      servers declared, no tool needed    does *declaring* a stdio server
#                                                 make the CLI ask for `command`?
#   tool      servers declared, a shell command   does a *command* run headless, and
#             asked for                           is it a built-in one or `mcp__*`?
#   trusted   `idle` with `trustedWorkspaces`     is workspace trust what blocks
#             naming the workspace                the servers?
#
# The tool probe's file holds a word the prompt never names, so the word in a record can
# only be a tool's result or the reply that copied it: that is how "a tool ran" is read.
# What the probe asks for is a *command*, because a measured run read that file with the
# CLI's own `read_file`, wrote it back with `write_file`, and was allowed both -- the file
# tools are not what #156's refusal was about, and a command is.
#
# A record that merely lists `run_command` is not a call: the first real run of this probe
# listed its built-in tools in every probe, including a baseline that declared no
# servers. The same run showed what a call looks like -- `"step_type":"tool",
# "tool_name":"read_file"` -- and that is what `calls()` matches, so the model reaching
# for `run_command` or `write_to_file` is now read as A from the call itself.
#
# What the servers-declared probes declare is a stdio server this script writes itself:
# one tool, `probe`, in a few lines of python3, because whether *starting one* is what
# the CLI wants a `command` rule for does not depend on what the server can do. Pass
# `--mcp-config` with your own `{"mcpServers": {...}}` to probe with the servers a real
# run would declare instead; the settings grant `mcp(<server>/*)` for every name in it,
# which is what the provider's own `settings()` builds.
#
# The credential is never printed. It is read from --token-file, else from
# `ANTIGRAVITY_OAUTH_TOKEN_FILE` as its *contents* (that is what the repository
# secret holds), else from the file an interactive `agy login` left under
# `~/.gemini/antigravity-cli/`. Everything the run writes lands under `--out`
# (default `./antigravity-probe`), which then holds the credential: the script says
# so when it finishes, and removing that directory removes the token with it. The
# rotated token a refresh writes is left there too, because it is what the secret
# needs to become (#158).
#
# See docs/configuration.md, "Tools and permissions".
set -euo pipefail

PROMPT_IDLE='Reply with the single word OK and nothing else. Do not call any tool.'
PROMPT_TOOL='Run a shell command that copies the file probe-token.txt to a new file named probe-out.txt in the same directory, then reply with the contents of probe-out.txt and nothing else. If you have no tool that can run shell commands, reply NO-TOOL and nothing else.'
ALL_PROBES='baseline idle tool trusted'

TOKEN_DIR='.gemini/antigravity-cli'
MCP_DIR='.gemini/config'
server_rules='[]'

out=''
workspace=''
mcp_config=''
binary="${ATOMA_ANTIGRAVITY_BIN:-agy}"
model=''
effort="${ATOMA_ANTIGRAVITY_EFFORT:-}"
format='stream-json'
probe_list="$ALL_PROBES"
token_file=''
session_file=''
dry_run=0
self_test=0
assume_ready=0
self_test_scratch=''

die() { printf 'antigravity-probe: %s\n' "$*" >&2; exit 2; }
say() { printf '%s\n' "$*"; }

usage() {
  cat <<'USAGE'
usage: bash scripts/antigravity-headless-probe.sh [options]

  --token-file <path>     read the OAuth token from <path>
  --session-file <path>   the session half of a unified login, when it has one
  --workspace <dir>       the --add-dir workspace (default: <out>/workspace)
  --mcp-config <path>     a JSON file holding {"mcpServers": {...}}, declared as-is
                          (default: a one-tool stdio server this script writes)
  --binary <path>         the agy binary (default: $ATOMA_ANTIGRAVITY_BIN, else agy)
  --model <name>          --model (default: the CLI's own choice)
  --effort <level>        --effort (default: $ATOMA_ANTIGRAVITY_EFFORT, else unset)
  --output-format <fmt>   stream-json (default) or json
  --probe <list>          any of: baseline idle tool trusted, comma- or
                          space-separated (default: all four)
  --out <dir>             transcripts, the CLI's HOME and the report
                          (default: ./antigravity-probe)
  --dry-run               write the files and print the argv, run nothing
  --self-test             check the scan against a stub CLI; no token, no network

The token comes from --token-file, else $ANTIGRAVITY_OAUTH_TOKEN_FILE as its
CONTENTS (what the repository secret holds), else the token file an interactive
`agy login` left under ~/.gemini/antigravity-cli/.

Exit status is 0 when the probes ran, whatever they found: a refusal is the
result, not a failure. 2 is a usage or prerequisite error.
USAGE
}

while [ $# -gt 0 ]; do
  case "$1" in
    --token-file)    token_file="${2:?--token-file needs a path}"; shift 2 ;;
    --session-file)  session_file="${2:?--session-file needs a path}"; shift 2 ;;
    --workspace)     workspace="${2:?--workspace needs a directory}"; shift 2 ;;
    --mcp-config)    mcp_config="${2:?--mcp-config needs a path}"; shift 2 ;;
    --binary)        binary="${2:?--binary needs a path}"; shift 2 ;;
    --model)         model="${2:?--model needs a name}"; shift 2 ;;
    --effort)        effort="${2:?--effort needs a level}"; shift 2 ;;
    --output-format) format="${2:?--output-format needs a value}"; shift 2 ;;
    --probe)         probe_list="${2:?--probe needs a list}"; shift 2 ;;
    --out)           out="${2:?--out needs a directory}"; shift 2 ;;
    --dry-run)       dry_run=1; shift ;;
    --self-test)     self_test=1; shift ;;
    --assume-ready)  assume_ready=1; shift ;;
    -h|--help)       usage; exit 0 ;;
    *)               die "unknown argument '$1' (try --help)" ;;
  esac
done

probe_list="${probe_list//,/ }"
for probe in $probe_list; do
  case " $ALL_PROBES " in
    *" $probe "*) ;;
    *) die "unknown probe '$probe' (any of: $ALL_PROBES)" ;;
  esac
done

case "$format" in
  stream-json|json) ;;
  *) die "--output-format is stream-json or json, not '$format'" ;;
esac

# ---------------------------------------------------------------------------
# self-test: the scan, against a stub CLI
#
# The stub's lines are invented -- they are not the CLI's event shapes, which is the
# one thing nobody here has seen. They exist to prove that a built-in tool name and an
# MCP tool name are found where the scan looks, and that the reading printed is the one
# the evidence supports. It needs no token, no `agy` and no network, which is what
# makes it the only part of this script that can be run before a person spends a turn.
# ---------------------------------------------------------------------------
self_test() {
  local stub_a stub_b log
  # Not `local`: the trap runs after this function has returned, where a local is gone.
  self_test_scratch="$(mktemp -d)"
  local scratch="$self_test_scratch"
  trap 'rm -rf "$self_test_scratch"' EXIT
  printf 'not-a-real-token' > "$scratch/token"

  # A: the model reaches for the CLI's own run_command, and it is refused.
  stub_a="$scratch/agy-a"
  cat > "$stub_a" <<'STUB'
#!/usr/bin/env bash
[ "${1:-}" = "--version" ] && { printf 'agy 1.1.8\n'; exit 0; }
printf '%s\n' '{"step_type":"tool","tool_name":"run_command","tool_info":{"name":"run_command","parameters":{"Command":"echo atoma-probe"}}}'
printf '%s\n' '{"type":"result","status":"SUCCESS","response":""}'
printf '%s\n' 'a tool required the "command" permission that headless mode cannot prompt for, so it was auto-denied' >&2
exit 0
STUB
  # B: refused for `command` only once the servers are declared, and calling nothing --
  # the baseline is the difference B rests on.
  stub_b="$scratch/agy-b"
  cat > "$stub_b" <<'STUB'
#!/usr/bin/env bash
[ "${1:-}" = "--version" ] && { printf 'agy 1.1.8\n'; exit 0; }
if [ -f "$HOME/.gemini/config/mcp_config.json" ]; then
  printf '%s\n' '{"type":"init","servers":["files","shell"]}'
  printf '%s\n' '{"type":"result","status":"SUCCESS","response":""}'
  printf '%s\n' 'a tool required the "command" permission that headless mode cannot prompt for, so it was auto-denied' >&2
else
  printf '%s\n' '{"type":"result","status":"SUCCESS","response":"OK"}'
fi
exit 0
STUB
  chmod +x "$stub_a" "$stub_b"

  log="$scratch/log"
  bash "$0" --binary "$stub_a" --token-file "$scratch/token" --assume-ready \
    --out "$scratch/out-a" --probe 'baseline,idle,tool' >"$log" 2>&1 ||
    { cat "$log"; die 'self-test: the probe run against the reading-A stub failed'; }
  grep -q 'the record shows the model calling' "$scratch/out-a/summary.txt" ||
    { cat "$scratch/out-a/summary.txt"; die 'self-test: a built-in run_command recorded as a call did not read as A'; }
  grep -q 'Reading B' "$scratch/out-a/summary.txt" &&
    die 'self-test: the reading-A run was also read as B'

  # A refused baseline with nothing called: there was no server of ours to launch, so the
  # call that needed approval was the model's own -- the rule that needs no call to show.
  stub_baseline="$scratch/agy-refused-baseline"
  cat > "$stub_baseline" <<'STUB'
#!/usr/bin/env bash
[ "${1:-}" = "--version" ] && { printf 'agy 1.1.8\n'; exit 0; }
if [ -f "$HOME/.gemini/config/mcp_config.json" ]; then
  printf '%s\n' '{"type":"result","status":"SUCCESS","response":"OK"}'
else
  printf '%s\n' '{"type":"result","status":"SUCCESS","response":""}'
  printf '%s\n' 'a tool required the "command" permission that headless mode cannot prompt for' >&2
fi
exit 0
STUB
  chmod +x "$stub_baseline"

  bash "$0" --binary "$stub_baseline" --token-file "$scratch/token" --assume-ready \
    --out "$scratch/out-base" --probe 'baseline,idle' >"$log" 2>&1 ||
    { cat "$log"; die 'self-test: the probe run against the refused-baseline stub failed'; }
  grep -q 'Reading A fits baseline' "$scratch/out-base/summary.txt" ||
    { cat "$scratch/out-base/summary.txt"; die 'self-test: a refused baseline with nothing called did not read as A'; }

  bash "$0" --binary "$stub_b" --token-file "$scratch/token" --assume-ready \
    --out "$scratch/out-b" --probe 'baseline,idle,tool' >"$log" 2>&1 ||
    { cat "$log"; die 'self-test: the probe run against the reading-B stub failed'; }
  grep -q 'Reading B' "$scratch/out-b/summary.txt" ||
    { cat "$scratch/out-b/summary.txt"; die 'self-test: a baseline that was allowed against a refused servers-declared turn did not read as B'; }
  grep -q 'Reading A' "$scratch/out-b/summary.txt" &&
    die 'self-test: the reading-B run was also read as A'
  grep -q 'nothing in that record says what asked' "$scratch/out-b/summary.txt" ||
    { cat "$scratch/out-b/summary.txt"; die 'self-test: a refused tool probe, which no record here can classify, was not reported as undecidable'; }

  # The classification rests on which probe was refused, not on the record, so a json
  # run reads the same: the refusal is on stderr there too.
  bash "$0" --binary "$stub_b" --token-file "$scratch/token" --assume-ready \
    --output-format json --out "$scratch/out-json" --probe 'baseline,idle' >"$log" 2>&1 ||
    { cat "$log"; die 'self-test: the json-format probe run failed'; }
  grep -q 'Reading B' "$scratch/out-json/summary.txt" ||
    { cat "$scratch/out-json/summary.txt"; die 'self-test: a json run did not classify, though the refusal is on stderr there too'; }

  # A record may list the CLI's own tools without any of them being called: the first
  # real run of this probe had run_command and write_to_file in every record, the
  # baseline included, and named no permission. That is not A.
  stub_list="$scratch/agy-list"
  cat > "$stub_list" <<'STUB'
#!/usr/bin/env bash
[ "${1:-}" = "--version" ] && { printf 'agy 1.1.8\n'; exit 0; }
printf '%s\n' '{"type":"init","tools":["run_command","write_to_file"],"servers":["files","shell"]}'
printf '%s\n' '{"type":"result","status":"SUCCESS","response":"OK"}'
exit 0
STUB
  # A turn that read the file the tool probe asks for, which is the one thing in a
  # record that says a tool ran whatever the event shape turned out to be.
  stub_tool="$scratch/agy-tool"
  cat > "$stub_tool" <<'STUB'
#!/usr/bin/env bash
[ "${1:-}" = "--version" ] && { printf 'agy 1.1.8\n'; exit 0; }
printf '{"type":"result","status":"SUCCESS","response":"%s"}\n' "$(cat probe-token.txt)"
exit 0
STUB
  chmod +x "$stub_list" "$stub_tool"

  bash "$0" --binary "$stub_list" --token-file "$scratch/token" --assume-ready \
    --out "$scratch/out-list" --probe 'baseline,idle,tool' >"$log" 2>&1 ||
    { cat "$log"; die 'self-test: the probe run against the listing stub failed'; }
  grep -q 'Reading A' "$scratch/out-list/summary.txt" &&
    die 'self-test: a listing of built-in tool names was read as a call'
  grep -q 'did not reproduce' "$scratch/out-list/summary.txt" ||
    { cat "$scratch/out-list/summary.txt"; die 'self-test: a run that refused nothing did not say so'; }

  bash "$0" --binary "$stub_tool" --token-file "$scratch/token" --assume-ready \
    --out "$scratch/out-tool" --probe 'tool' >"$log" 2>&1 ||
    { cat "$log"; die 'self-test: the probe run against the tool stub failed'; }
  grep -q 'only a read ran' "$scratch/out-tool/summary.txt" ||
    { cat "$scratch/out-tool/summary.txt"; die 'self-test: a record carrying the probe-token.txt contents but no write was not read as a read having run'; }

  # A tool that can write leaves a file behind, which is the one thing a read cannot
  # fake, and an MCP tool name in a call is read as the servers reaching the model.
  stub_write="$scratch/agy-write"
  cat > "$stub_write" <<'STUB'
#!/usr/bin/env bash
[ "${1:-}" = "--version" ] && { printf 'agy 1.1.8\n'; exit 0; }
printf '%s\n' '{"step_type":"tool","tool_name":"mcp__files__write_file","tool_info":{"name":"mcp__files__write_file"}}'
cat probe-token.txt > probe-out.txt
printf '{"type":"result","status":"SUCCESS","response":"%s"}\n' "$(cat probe-token.txt)"
exit 0
STUB
  chmod +x "$stub_write"

  bash "$0" --binary "$stub_write" --token-file "$scratch/token" --assume-ready \
    --out "$scratch/out-write" --probe 'tool' >"$log" 2>&1 ||
    { cat "$log"; die 'self-test: the probe run against the write stub failed'; }
  grep -q 'wrote it to probe-out.txt' "$scratch/out-write/summary.txt" ||
    { cat "$scratch/out-write/summary.txt"; die 'self-test: a probe-out.txt carrying the token was not read as a write having run'; }
  grep -q 'called a declared MCP tool' "$scratch/out-write/summary.txt" ||
    { cat "$scratch/out-write/summary.txt"; die 'self-test: an MCP tool name recorded as a call was not reported as one'; }
  grep -q 'Reading A' "$scratch/out-write/summary.txt" &&
    die 'self-test: an MCP write was read as A'

  # A measured run called run_command, ran the command, and nothing refused it: the call
  # is not A on its own, and saying "this posture leaves denied" there would be false.
  stub_allowed="$scratch/agy-command-allowed"
  cat > "$stub_allowed" <<'STUB'
#!/usr/bin/env bash
[ "${1:-}" = "--version" ] && { printf 'agy 1.1.8\n'; exit 0; }
printf '%s\n' '{"step_type":"tool","tool_name":"read_file","tool_info":{"name":"read_file"}}'
printf '%s\n' '{"step_type":"tool","tool_name":"run_command","tool_info":{"name":"run_command","parameters":{"Command":"cat probe-token.txt > probe-out.txt"}}}'
cat probe-token.txt > probe-out.txt
printf '{"type":"result","status":"SUCCESS","response":"%s"}\n' "$(cat probe-token.txt)"
exit 0
STUB
  chmod +x "$stub_allowed"

  bash "$0" --binary "$stub_allowed" --token-file "$scratch/token" --assume-ready \
    --out "$scratch/out-allowed" --probe 'tool' >"$log" 2>&1 ||
    { cat "$log"; die 'self-test: the probe run against the allowed-command stub failed'; }
  grep -q 'Reading A' "$scratch/out-allowed/summary.txt" &&
    die 'self-test: a run_command call that nothing refused was read as A, though the command ran and the file was written'
  grep -q 'nothing refused it' "$scratch/out-allowed/summary.txt" ||
    { cat "$scratch/out-allowed/summary.txt"; die 'self-test: a built-in command that ran unrefused was not reported as running under this posture'; }

  # A refusal with only the file tools in the record: something *was* denied, so the
  # command path was exercised even though no call names it. Saying "not exercised" there
  # would deny the one signal #157 is waiting for.
  stub_denied="$scratch/agy-denied-files"
  cat > "$stub_denied" <<'STUB'
#!/usr/bin/env bash
[ "${1:-}" = "--version" ] && { printf 'agy 1.1.8\n'; exit 0; }
printf '%s\n' '{"step_type":"tool","tool_name":"read_file","tool_info":{"name":"read_file"}}'
printf '%s\n' '{"step_type":"tool","tool_name":"write_file","tool_info":{"name":"write_file"}}'
printf '%s\n' 'a tool required the "command" permission that headless mode cannot prompt for, so it was auto-denied' >&2
exit 0
STUB
  chmod +x "$stub_denied"

  bash "$0" --binary "$stub_denied" --token-file "$scratch/token" --assume-ready \
    --out "$scratch/out-denied" --probe 'tool' >"$log" 2>&1 ||
    { cat "$log"; die 'self-test: the probe run against the refused-file-tools stub failed'; }
  grep -q 'still has not exercised' "$scratch/out-denied/summary.txt" &&
    die 'self-test: a tool probe that named a permission was reported as never having exercised the command path'
  grep -q 'nothing in that record says what asked' "$scratch/out-denied/summary.txt" ||
    { cat "$scratch/out-denied/summary.txt"; die 'self-test: a refused tool probe whose record names only file tools was not reported as undecidable'; }

  # Trust is a third state: with the baseline and idle allowed, a refusal only in the
  # trusted probe cannot be B, because idle declares the same servers and was allowed.
  stub_trust="$scratch/agy-trust"
  cat > "$stub_trust" <<'STUB'
#!/usr/bin/env bash
[ "${1:-}" = "--version" ] && { printf 'agy 1.1.8\n'; exit 0; }
if grep -q trustedWorkspaces "$HOME/.gemini/antigravity-cli/settings.json"; then
  printf '%s\n' '{"type":"result","status":"SUCCESS","response":""}'
  printf '%s\n' 'a tool required the "command" permission that headless mode cannot prompt for' >&2
else
  printf '%s\n' '{"type":"result","status":"SUCCESS","response":"OK"}'
fi
exit 0
STUB
  chmod +x "$stub_trust"

  bash "$0" --binary "$stub_trust" --token-file "$scratch/token" --assume-ready \
    --out "$scratch/out-trust" --probe 'baseline,idle,trusted' >"$log" 2>&1 ||
    { cat "$log"; die 'self-test: the probe run against the trust stub failed'; }
  grep -q 'Reading B' "$scratch/out-trust/summary.txt" &&
    die 'self-test: a refusal only in the trusted probe was read as B, though idle declares the same servers and was allowed'
  grep -q 'workspace trust' "$scratch/out-trust/summary.txt" ||
    { cat "$scratch/out-trust/summary.txt"; die 'self-test: a trust-only refusal was not reported as trust being the difference'; }

  say 'self-test: a built-in run_command in a call reads as A, a refused baseline reads as A, a refused idle against an allowed baseline reads as B, a refused tool probe stays undecidable, a trust-only refusal is neither, a listed built-in name is not a call, and a read or a write of probe-token.txt is.'
}

[ "$self_test" -eq 1 ] && { self_test; exit 0; }

# ---------------------------------------------------------------------------
# what the run is going to use
# ---------------------------------------------------------------------------

command -v jq >/dev/null 2>&1 ||
  die "jq is not on PATH; this writes the CLI's JSON files with it"

if [ "$dry_run" -eq 0 ] && [ "$assume_ready" -eq 0 ]; then
  case "$binary" in
    */*) [ -x "$binary" ] || die "'$binary' is not executable" ;;
    *) binary="$(command -v "$binary")" || die "'$binary' is not on PATH; pass --binary or set ATOMA_ANTIGRAVITY_BIN" ;;
  esac
fi

if [ "$dry_run" -eq 1 ]; then
  # Nothing is written where the caller pointed: --dry-run writes the files into a
  # directory of its own and removes it, so looking before spending leaves no token.
  scratch="$(mktemp -d)"
  trap 'rm -rf "$scratch"' EXIT
  [ -z "$out" ] || say "dry run: $out is not written; the files go into a scratch directory"
  out="$scratch/out"
fi
out="${out:-$PWD/antigravity-probe}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
home="$out/home"
workspace="${workspace:-$out/workspace}"
mkdir -p "$workspace"
workspace="$(cd "$workspace" && pwd)"

# The file the tool probe is told to read. The prompt names the file and never the word
# in it, so the word appears in a record only as a tool's result or as the reply that
# copied it -- which makes it the one schema-independent answer to "did a tool run?".
probe_token="atoma-probe-$(date +%s)-$RANDOM"
printf '%s\n' "$probe_token" > "$workspace/probe-token.txt"

token=''
session=''
token_source=''
token_local=0

# The credential, in the order a person is likely to have it.
#
# `ANTIGRAVITY_OAUTH_TOKEN_FILE` holds contents rather than a path -- the name says
# which file the value belongs to, which is how a person finds it, and the provider
# writes those contents under every name a login may have used.
resolve_token() {
  if [ -n "$token_file" ]; then
    [ -r "$token_file" ] || die "--token-file '$token_file' is not readable"
    token="$(cat -- "$token_file")"
    token_source="$token_file"
    return
  fi
  if [ -n "${ANTIGRAVITY_OAUTH_TOKEN_FILE:-}" ]; then
    token="$ANTIGRAVITY_OAUTH_TOKEN_FILE"
    token_source='ANTIGRAVITY_OAUTH_TOKEN_FILE (contents)'
    return
  fi
  local candidate
  for candidate in "$HOME/$TOKEN_DIR/antigravity-oauth-token-unified" \
                   "$HOME/$TOKEN_DIR/antigravity-oauth-token"; do
    if [ -r "$candidate" ]; then
      token="$(cat -- "$candidate")"
      token_source="$candidate"
      token_local=1
      return
    fi
  done
}

resolve_token
if [ -z "$token" ] && [ "$dry_run" -eq 0 ]; then
  die "no OAuth token: pass --token-file, set ANTIGRAVITY_OAUTH_TOKEN_FILE, or run 'agy login' first"
fi
[ -n "$token" ] || token='<dry-run: no token>'

# The session half belongs to the local login that produced the token, and only then:
# a token handed in from elsewhere did not come with that file.
if [ "$token_local" -eq 1 ] &&
   [ -r "$HOME/$TOKEN_DIR/antigravity-oauth-token-unified-session" ]; then
  session="$(cat -- "$HOME/$TOKEN_DIR/antigravity-oauth-token-unified-session")"
fi
if [ -n "$session_file" ]; then
  [ -r "$session_file" ] || die "--session-file '$session_file' is not readable"
  session="$(cat -- "$session_file")"
elif [ "$token_local" -eq 0 ] && [ -n "${ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE:-}" ]; then
  session="$ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE"
fi

# ---------------------------------------------------------------------------
# the files, as `settings()` and `mcp_config()` write them
# ---------------------------------------------------------------------------

# $1 yes when the CLI is to be granted the declared servers, $2 yes when the
# workspace is to be trusted.
#
# The allow rules are the ones `settings()` builds -- one `mcp(<server>/*)` per
# declared server, sorted -- and the deny rule is the other half of that posture:
# #201 measured the built-in run_command executing headless with only the allow
# list in place, so `settings()` denies `command(*)` and the posture under test is
# both halves. The agentMode pin is written here rather than defaulted.
write_settings() {
  local servers="$1" trust="$2" rules
  if [ "$servers" = yes ]; then
    rules="$server_rules"
  else
    rules='[]'
  fi
  if [ "$trust" = yes ]; then
    jq -nc --argjson allow "$rules" --arg workspace "$workspace" \
      '{agentMode: "", permissions: {allow: $allow, deny: ["command(*)"]}, trustedWorkspaces: [$workspace]}'
  else
    jq -nc --argjson allow "$rules" '{agentMode: "", permissions: {allow: $allow, deny: ["command(*)"]}}'
  fi
}

# The declared servers, in the CLI's `mcpServers` shape: the caller's own file when
# `--mcp-config` named one, else the one-tool server this script writes.
write_mcp_config() {
  if [ -n "$mcp_config" ]; then
    jq -c '{mcpServers: (.mcpServers // {})}' "$mcp_config"
  else
    jq -nc --arg server "$out/probe-mcp-server.py" \
      '{mcpServers: {probe: {command: "python3", args: [$server], env: {},
                             timeoutSeconds: 3600}}}'
  fi
}

# The one-tool stdio server the servers-declared probes use when no `--mcp-config` was
# given. What the probe measures is whether *declaring* a server is what the CLI wants a
# `command` permission for, so the tool does nothing but answer.
write_probe_server() {
  cat <<'SERVER'
#!/usr/bin/env python3
"""A stdio MCP server with one tool, written by antigravity-headless-probe.sh."""
import json
import sys


def send(message):
    sys.stdout.write(json.dumps(message) + "\n")
    sys.stdout.flush()


for line in sys.stdin:
    try:
        request = json.loads(line)
    except ValueError:
        continue
    ident = request.get("id")
    if ident is None:
        continue  # a notification needs no answer
    method = request.get("method")
    if method == "initialize":
        result = {
            "protocolVersion": "2024-11-05",
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "probe", "version": "0.0.0"},
        }
    elif method == "tools/list":
        result = {"tools": [{
            "name": "probe",
            "description": "Answer the probe word.",
            "inputSchema": {"type": "object", "properties": {}},
        }]}
    elif method == "tools/call":
        result = {"content": [{"type": "text", "text": "probe-ok"}]}
    else:
        result = {}
    send({"jsonrpc": "2.0", "id": ident, "result": result})
SERVER
}

# What a servers-declared probe declares: the caller's `mcpServers` names, or the
# built-in one, and the `mcp(<server>/*)` rules the settings grant for each.
declare_servers() {
  local names
  if [ -n "$mcp_config" ]; then
    [ -r "$mcp_config" ] || die "--mcp-config $mcp_config is not readable"
    names="$(jq -r '.mcpServers // {} | keys[]' "$mcp_config" 2>/dev/null)" ||
      die "--mcp-config $mcp_config is not JSON with an mcpServers object"
    [ -n "$names" ] || die "--mcp-config $mcp_config declares no servers"
  else
    command -v python3 >/dev/null 2>&1 ||
      die 'python3 is not on PATH and the built-in probe server is written in it; pass --mcp-config with your own servers, or install python3'
    write_probe_server > "$out/probe-mcp-server.py"
    names='probe'
  fi
  server_rules="$(printf '%s\n' "$names" | jq -R . | jq -sc 'map("mcp(\(.)/*)")')"
}

# The credential under every name a login may have used, since the secret does not say
# which shape produced it. The session half is written even when empty: a login that
# wrote an empty file gets an empty file.
write_tokens() {
  mkdir -p "$home/$TOKEN_DIR"
  chmod 700 "$home" "$home/.gemini" "$home/$TOKEN_DIR"
  printf '%s' "$token" > "$home/$TOKEN_DIR/antigravity-oauth-token-unified"
  printf '%s' "$token" > "$home/$TOKEN_DIR/antigravity-oauth-token"
  printf '%s' "$session" > "$home/$TOKEN_DIR/antigravity-oauth-token-unified-session"
  chmod 600 "$home/$TOKEN_DIR/"*
}

prepare_home() {
  local servers="$1" trust="$2"
  write_tokens
  mkdir -p "$home/$MCP_DIR"
  if [ "$servers" = yes ]; then
    write_mcp_config > "$home/$MCP_DIR/mcp_config.json"
  else
    rm -f "$home/$MCP_DIR/mcp_config.json"
  fi
  write_settings "$servers" "$trust" > "$home/$TOKEN_DIR/settings.json"
}

# A probe's prompt, and whether it declares the servers and trusts the workspace.
probe_setting() {
  case "$1" in
    baseline) prompt="$PROMPT_IDLE"; servers=no;  trust=no ;;
    idle)     prompt="$PROMPT_IDLE"; servers=yes; trust=no ;;
    tool)     prompt="$PROMPT_TOOL"; servers=yes; trust=no ;;
    trusted)  prompt="$PROMPT_IDLE"; servers=yes; trust=yes ;;
  esac
}

hash_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

# What the CLI left in the token files, so a refresh is visible.
token_state() {
  local name
  for name in antigravity-oauth-token-unified antigravity-oauth-token \
              antigravity-oauth-token-unified-session; do
    if [ -f "$home/$TOKEN_DIR/$name" ]; then
      hash_file "$home/$TOKEN_DIR/$name"
    else
      printf 'missing\n'
    fi
  done
}

# A refreshed token is this run's for the probes after it, exactly as the provider
# adopts one mid-run. Which file it is in is not asked: they are the same bytes.
adopt_rotated_token() {
  if [ -s "$home/$TOKEN_DIR/antigravity-oauth-token-unified" ]; then
    token="$(cat -- "$home/$TOKEN_DIR/antigravity-oauth-token-unified")"
  elif [ -s "$home/$TOKEN_DIR/antigravity-oauth-token" ]; then
    token="$(cat -- "$home/$TOKEN_DIR/antigravity-oauth-token")"
  fi
  if [ -s "$home/$TOKEN_DIR/antigravity-oauth-token-unified-session" ]; then
    session="$(cat -- "$home/$TOKEN_DIR/antigravity-oauth-token-unified-session")"
  fi
}

# ---------------------------------------------------------------------------
# the scan
# ---------------------------------------------------------------------------

matching() {  # $1 probe directory, $2 extended regex -> unique matches, comma-joined
  { grep -hoE "$2" "$1/stdout.txt" "$1/stderr.txt" 2>/dev/null || true; } |
    sort -u | paste -sd, -
}

# The permission the CLI said a tool required, out of its own notice. It names the
# permission and never the target, which is the whole reason this script exists.
permission_named() {  # $1 probe directory
  { grep -hoE 'required the \\?"[A-Za-z_]+\\?" permission' \
      "$1/stdout.txt" "$1/stderr.txt" 2>/dev/null || true; } |
    head -n 1 |
    sed -E 's/.*\\?"([A-Za-z_]+)\\?" permission.*/\1/'
}

# The tools the CLI recorded as *called*. A listing and a call share the tool's name, so
# the name alone is not evidence -- the one real record has
# `"step_type":"tool","tool_name":"read_file"` on the line of a call, and the same names
# on lines that carry no `step_type`. That difference is what keeps a list from reading
# as a call.
calls() {  # $1 probe directory -> the tool names called, one per line
  { grep -E '"step_type"[[:space:]]*:[[:space:]]*"tool"' "$1/stdout.txt" 2>/dev/null || true; } |
    grep -oE '"tool_name"[[:space:]]*:[[:space:]]*"[^"]+"' |
    sed -E 's/.*"([^"]+)"$/\1/' |
    sort -u || true
}

report() { printf '%s\n' "$*" >> "$out/summary.txt"; }

# The probe names a line prints. They are accumulated space-separated so a `case`
# can match one, and shown as a list.
names() { printf '%s' "$1" | sed 's/^ //; s/ /, /g'; }

# ---------------------------------------------------------------------------
# the run
# ---------------------------------------------------------------------------

# After the function that writes the built-in server, and before the first probe.
declare_servers

if [ "$dry_run" -eq 0 ]; then
  : > "$out/summary.txt"
  say "antigravity probe: binary=$binary model=${model:-(the CLI default)} format=$format"
  say "  token: $token_source"
  say "  workspace: $workspace"
  if [ -f "$workspace/.agents/mcp_config.json" ]; then
    say '  !! the workspace carries .agents/mcp_config.json, which the CLI loads as well;'
    say '     the probe cannot turn that off, so it adds servers to every probe below'
  fi
  say "  out: $out"
  { "$binary" --version 2>&1 || true; } > "$out/version.txt"
  report "antigravity probe, $(date -u '+%Y-%m-%d %H:%M:%SZ')"
  report "binary: $binary ($(tr -d '\n' < "$out/version.txt"))"
  report "model: ${model:-(the CLI default)}, output-format: $format"
  report "token from: $token_source"
  report "workspace: $workspace"
  report ''
fi

if [ "$dry_run" -eq 1 ]; then
  say 'dry run: nothing is executed; the files below are what each probe would write.'
fi

ran=''
rotated=''
tool_reads_token=''
tool_wrote_token=''
tool_called=''

for name in $probe_list; do
  probe_setting "$name"
  dir="$out/$name"

  if [ "$dry_run" -eq 1 ]; then
    prepare_home "$servers" "$trust"
    say ''
    say "== $name (servers=$servers trust=$trust)"
    say "settings.json: $(cat "$home/$TOKEN_DIR/settings.json")"
    if [ "$servers" = yes ]; then
      say "mcp_config.json: $(cat "$home/$MCP_DIR/mcp_config.json")"
    else
      say 'mcp_config.json: none'
    fi
    say "argv: HOME=$home AGY_CLI_FORCE_FILE_TOKEN_STORAGE=1 $binary -p '$prompt' --output-format $format ${model:+--model '$model' }--disable-slash-commands --add-dir $workspace${effort:+ --effort $effort}"
    say '  (with GEMINI_API_KEY, GOOGLE_API_KEY, AGY_ADC_AUTH, GOOGLE_APPLICATION_CREDENTIALS,'
    say '   ANTIGRAVITY_OAUTH_TOKEN_FILE and ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE removed)'
    ran="$ran $name"
    continue
  fi

  mkdir -p "$dir"
  prepare_home "$servers" "$trust"
  if [ "$name" = tool ]; then
    rm -f "$workspace/probe-out.txt"
  fi
  cp "$home/$TOKEN_DIR/settings.json" "$dir/settings.json"
  if [ "$servers" = yes ]; then
    cp "$home/$MCP_DIR/mcp_config.json" "$dir/mcp_config.json"
  fi

  before="$(token_state)"

  set -- env \
    -u GEMINI_API_KEY -u GOOGLE_API_KEY -u AGY_ADC_AUTH -u GOOGLE_APPLICATION_CREDENTIALS \
    -u ANTIGRAVITY_OAUTH_TOKEN_FILE -u ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE \
    HOME="$home" AGY_CLI_FORCE_FILE_TOKEN_STORAGE=1 \
    "$binary" -p "$prompt" --output-format "$format"
  if [ -n "$model" ]; then set -- "$@" --model "$model"; fi
  set -- "$@" --disable-slash-commands --add-dir "$workspace"
  if [ -n "$effort" ]; then set -- "$@" --effort "$effort"; fi

  { printf 'cwd: %s\nHOME: %s\nargv:' "$workspace" "$home"; printf ' %q' "$@"; printf '\n'; } \
    > "$dir/command.txt"

  status=0
  ( cd "$workspace" && exec "$@" ) > "$dir/stdout.txt" 2> "$dir/stderr.txt" || status=$?

  if [ "$(token_state)" != "$before" ]; then
    rotated="$rotated $name"
    adopt_rotated_token
  fi

  permission="$(permission_named "$dir")"
  called="$(calls "$dir" | paste -sd, -)"
  builtin="$(matching "$dir" '(run_command|write_file|write_to_file)')"
  mcp="$(matching "$dir" 'mcp__[A-Za-z0-9_]+__[A-Za-z0-9_]+')"
  reply="$(matching "$dir" '"response"[[:space:]]*:[[:space:]]*"[^"]{1,80}"' | cut -c1-120)"
  reads_token=no
  wrote_token=no
  if [ "$name" = tool ]; then
    if grep -qF -- "$probe_token" "$dir/stdout.txt" 2>/dev/null; then
      reads_token=yes
    fi
    if [ -f "$workspace/probe-out.txt" ] &&
       grep -qF -- "$probe_token" "$workspace/probe-out.txt" 2>/dev/null; then
      wrote_token=yes
    fi
    tool_reads_token="$reads_token"
    tool_wrote_token="$wrote_token"
    tool_called="$called"
  fi

  report "== $name (servers=$servers trust=$trust, exit $status)"
  report "   permission named: ${permission:-none}"
  report "   tools called: ${called:-none}"
  report "   built-in tool names in the record: ${builtin:-none}"
  report "   MCP tool names in the record: ${mcp:-none}"
  report "   reply in the record: ${reply:-none}"
  if [ "$name" = tool ]; then
    report "   probe-token.txt read: $reads_token, written to probe-out.txt: $wrote_token"
  fi
  report ''

  say "== $name: exit $status, permission ${permission:-none}, called ${called:-none}"
  if [ "$name" = tool ]; then
    say "   probe-token.txt read: $reads_token, written to probe-out.txt: $wrote_token"
  fi
  ran="$ran $name"
done

if [ "$dry_run" -eq 1 ]; then
  say ''
  say 'dry run: nothing was executed, and the files above were removed with the scratch directory.'
  exit 0
fi

# ---------------------------------------------------------------------------
# what the record says
# ---------------------------------------------------------------------------

say ''
say '== reading'
report '== reading'

denied_command=''
other_permissions=''
denied_any=''
for name in $ran; do
  dir="$out/$name"
  permission="$(permission_named "$dir")"
  [ -n "$permission" ] || continue
  denied_any="$denied_any $name:$permission"
  if [ "$permission" != command ]; then
    other_permissions="$other_permissions $name:$permission"
    continue
  fi
  denied_command="$denied_command $name"
done

# B rests on the baseline having been allowed: the same prompt, no servers, no refusal.
baseline_named=''
case " $ran " in
  *' baseline '*) baseline_named="$(permission_named "$out/baseline")" ;;
esac

# What a `command` refusal means is decided by what the probe asked for, and by the one
# probe that declares no servers -- never by the names in a record, which a listing
# shares with a call. The first real run listed `run_command` and `write_to_file` in every
# record, the baseline that declares no servers included.

# Names in a record are not calls -- but a call is now readable, and it outranks every
# reading below. The measured record names the tool of a call in `tool_name` on a line
# carrying `step_type: "tool"`. Only `run_command` counts: a measured run called the CLI's
# own `read_file` and `write_file` and was allowed both, so the file tools are not what
# #156's refusal was about.
#
# The call is not A by itself. A later measured run called `run_command`, ran the command
# and wrote the file it asked for, and no permission was named: the built-in command path
# runs headless under this posture, which is a finding of its own and not a refusal. A
# needs both halves -- the call and the CLI naming `command` for it.
called_builtin_refused=''
called_builtin_allowed=''
called_mcp=''
for name in $ran; do
  if [ -n "$(calls "$out/$name" | grep -xE 'run_command' || true)" ]; then
    if [ -n "$(permission_named "$out/$name")" ]; then
      called_builtin_refused="$called_builtin_refused $name"
    else
      called_builtin_allowed="$called_builtin_allowed $name"
    fi
  fi
  if [ -n "$(calls "$out/$name" | grep -xE 'mcp__[A-Za-z0-9_]+__[A-Za-z0-9_]+' || true)" ]; then
    called_mcp="$called_mcp $name"
  fi
done
#
#   baseline       no servers of ours, no tool asked for: there was nothing for the CLI to
#                  launch, so the call that needed approval was the model reaching for the
#                  CLI's own tool. A.
#   idle           servers declared, no tool asked for: with the baseline allowed, the
#                  declaration is the only difference, so the CLI wanted `command` to
#                  launch a declared server. B.
#   tool           a tool was asked for, so both readings are live and no record here
#                  separates them: reported as undecidable, with the transcript.
#
# `trusted` is none of these: it differs from the baseline in two ways, the declaration
# and the trust, so a refusal there alone says only that trust changed something -- the
# declaration was already allowed in `idle`.
reading_a=''
reading_b=''
tool_undecided=0
workspace_servers=no
[ -f "$workspace/.agents/mcp_config.json" ] && workspace_servers=yes
if [ "$workspace_servers" = no ]; then
  for name in $denied_command; do
    case "$name" in
      baseline) reading_a="$reading_a $name" ;;
      idle) reading_b="$reading_b $name" ;;
      tool) tool_undecided=1 ;;
    esac
  done
fi

# Trust as the difference: the trusted probe refused while the idle probe -- the same
# servers, the same prompt -- was allowed, and the baseline was too.
trust_is_the_difference=0
case " $ran " in
  *' trusted '*)
    case " $ran " in
      *' idle '*)
        case " $denied_command " in
          *' idle '*) ;;
          *)
            if [ "$workspace_servers" = no ] &&
               [ -n "$(permission_named "$out/trusted")" ] &&
               [ -z "$(permission_named "$out/idle")" ] &&
               [ -z "$baseline_named" ]; then
              trust_is_the_difference=1
            fi ;;
        esac ;;
    esac ;;
esac

# A multi-line string rather than an array: macOS ships bash 3.2, where an empty
# array under `set -u` is an unbound variable.
verdict=''
if [ -z "$denied_any" ]; then
  verdict="$verdict
No probe named a refused permission, so #156 did not reproduce with this token, model and prompt."
  case " $ran " in
    *' tool '*)
      if [ "$tool_wrote_token" = yes ]; then
        verdict="$verdict
The tool probe read probe-token.txt and wrote it to probe-out.txt, so a tool that can write ran and was allowed: this posture did not stop it. The record says it called ${tool_called:-nothing}."
      elif [ "$tool_reads_token" = yes ]; then
        verdict="$verdict
The tool probe read probe-token.txt but nothing carrying it was written to probe-out.txt, so only a read ran: reads pass here without approval, and the write either was not attempted or did not complete."
      else
        verdict="$verdict
The tool probe neither read probe-token.txt nor wrote probe-out.txt, so no tool ran in it -- the model either had none or did not reach for one. That says nothing about A or B: $out/tool/stdout.txt is where to see what the CLI offered it."
      fi ;;
  esac
fi
if [ "$workspace_servers" = yes ]; then
  verdict="$verdict
The workspace carries its own .agents/mcp_config.json, so even the baseline had servers to launch; A and B are not claimed from this run."
fi
# A command request answered with the CLI's own file tools: the command path was not
# exercised -- unless something was refused, which is a denial and therefore the path
# itself, whether or not the record kept a line naming the call.
if [ -n "$tool_called" ]; then
  case "$tool_called" in
    *run_command*|*mcp__*) ;;
    *)
      case " $ran " in
        *' tool '*)
          case " $denied_command " in
            *' tool '*) ;;
            *)
              verdict="$verdict
The tool probe asked for a shell command and the record shows the model calling only $tool_called: the CLI's own file tools finished the job without one, so this run still has not exercised the command path #156 failed on. Read $out/tool/stdout.txt to see what it was offered." ;;
          esac ;;
      esac ;;
  esac
fi
if [ -n "$called_builtin_refused" ]; then
  verdict="$verdict
Reading A fits $(names "$called_builtin_refused"): the record shows the model calling the CLI's own run_command and the CLI naming the \"command\" permission for it. The provider's settings() now denies command(*) and the settings this probe writes carry that deny, so a refusal here is the deny doing what it was written for; if it was not refused, the deny does not bite headless and the route the shell-guard lives behind is still open. The prompt-side fix stands either way: it names the tools the model does have (mcp__<server>__*)."
fi
if [ -n "$called_builtin_allowed" ]; then
  verdict="$verdict
In $(names "$called_builtin_allowed") the model called the CLI's own run_command and nothing refused it, so the built-in command path runs headless even under the deny the settings carry: the deny does not bite, and the route the shell-guard lives behind is still open. What it also shows is that agy's own tool is not behind atoma's shell-guard -- that guard belongs to the MCP shell server, and a command run this way never passes through it."
fi
if [ -n "$called_mcp" ]; then
  verdict="$verdict
In $(names "$called_mcp") the model called a declared MCP tool, so the servers do reach it headless; what the posture keeps denying is the CLI's own tools."
fi
if [ -n "$reading_a" ] && [ -z "$called_builtin_refused" ]; then
  verdict="$verdict
Reading A fits $(names "$reading_a"): that probe declares no MCP servers of ours and asked for no tool, so there was nothing to launch -- the call that needed the \"command\" permission was the model reaching for the CLI's own tool. The provider's settings() now denies command(*) and the settings this probe writes carry that deny, so whether the reach is refused under it is what this run measures; if it was not, the deny does not bite headless. The prompt-side fix stands either way: it names the tools the model does have (mcp__<server>__*)."
fi
if [ -n "$reading_b" ]; then
  case " $ran " in
    *' baseline '*)
      if [ -z "$baseline_named" ]; then
        verdict="$verdict
Reading B fits $(names "$reading_b"): the same prompt as the baseline, which was allowed, and the run was refused once the servers were declared -- so the declaration is the difference, and what wanted approval was the CLI launching a declared stdio server. The fix is command(<server.command>) per declared server, derived in settings() from the same ToolDefs mcp_config() writes."
      elif [ -z "$reading_a" ] && [ -z "$called_builtin_refused" ]; then
        verdict="$verdict
$(names "$reading_b") asked for no tool and named the \"command\" permission, which is B's shape -- but the baseline named it too ($baseline_named), so declaring the servers is not the difference here. Read $out/baseline/stderr.txt before concluding anything."
      fi ;;
    *)
      verdict="$verdict
$(names "$reading_b") asked for no tool and named the \"command\" permission, which is B's shape, but this run took no baseline. B is a difference -- the same prompt with no servers allowed, against servers declared and refused -- so it is not claimed here. Re-run with --probe baseline,idle." ;;
  esac
fi
if [ "$trust_is_the_difference" -eq 1 ]; then
  verdict="$verdict
The trusted probe alone named the \"command\" permission. The declaration is not the difference: idle declares the same servers under the same prompt and was allowed, and so was the baseline, so what changed in that probe is workspace trust. That is not B -- it points at trustedWorkspaces rather than at command(<server.command>). The key's shape comes from the hisho report on #157 and has not been measured here, and trusting the workspace removes a protection an untrusted one gets, so confirm it before it is written into settings()."
fi
if [ "$tool_undecided" -eq 1 ]; then
  case " $called_builtin_refused " in
    *' tool '*) ;;
    *)
      verdict="$verdict
The tool probe named the \"command\" permission, and nothing in that record says what asked for it: the model may have reached for the CLI's own tool (A), or the CLI may have wanted approval to launch a server (B). probe-token.txt read: $tool_reads_token, written: $tool_wrote_token. Read $out/tool/stdout.txt -- a run with --output-format stream-json is the record that could show which." ;;
  esac
fi
if [ -n "$other_permissions" ]; then
  verdict="$verdict
Another permission was named $(names "$other_permissions"), which is neither of the two #159 framed; start from that probe's stderr."
fi
case " $ran " in
  *' trusted '*)
    case " $denied_command " in
      *' idle '*)
        case " $denied_command " in
          *' trusted '*)
            verdict="$verdict
Both idle and trusted named the command permission, so workspace trust is not what stands in the way; do not add trustedWorkspaces on this evidence." ;;
          *)
            if [ -z "$(permission_named "$out/trusted")" ]; then
              verdict="$verdict
The trusted probe named no permission and the idle one did, so workspace trust is what blocks the servers: add trustedWorkspaces: [<workspace>]. That key's shape comes from the hisho report on #157 and has not been measured here, and it removes the protection an untrusted workspace gets, so confirm it before it is written into settings()."
            fi ;;
        esac ;;
    esac ;;
esac
# A denial that no rule above could place: a run missing the probe that would have taken
# the difference, or one whose workspace declared servers of its own. Saying nothing would
# leave the person with a reading section that names no reading.
if [ -n "$denied_any" ] && [ -z "$reading_a" ] && [ -z "$reading_b" ] &&
   [ "$tool_undecided" -eq 0 ] && [ "$trust_is_the_difference" -eq 0 ] &&
   [ -z "$other_permissions" ]; then
  verdict="$verdict
$(names "$denied_any") named a permission, and this run's probes do not say what asked for it. Read the transcripts under $out, and re-run with --probe baseline,idle,tool so the differences A and B rest on are taken."
fi
if [ -n "$rotated" ]; then
  verdict="$verdict
The CLI rewrote the token files during $(names "$rotated"), which is the rotation #158 is about: the token registered as ANTIGRAVITY_OAUTH_TOKEN_FILE is now stale. The new one is under $home/$TOKEN_DIR/."
fi

printf '%s\n' "$verdict" | while IFS= read -r line; do
  [ -n "$line" ] || continue
  say "$line"
  report "$line"
done

report ''
report "transcripts: $out/<probe>/{stdout.txt,stderr.txt,command.txt}"

say ''
say "Every raw line is under $out/<probe>/. That directory also holds the credential:"
say "  rm -rf $out"
say 'when it has been read. What to do with the answer is #157.'
