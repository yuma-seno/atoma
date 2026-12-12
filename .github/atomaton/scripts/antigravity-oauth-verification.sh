#!/usr/bin/env bash
#
# The headless proof that an OAuth login survives the move into CI (#129).
#
#   Actions -> Atomaton Deploy -> Run workflow -> target: antigravity-oauth-verification
#
# Two repository secrets are expected:
#
#   ANTIGRAVITY_OAUTH_TOKEN_FILE           the contents of the file `agy login` wrote
#   ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE   the `-unified-session` half, when there is one
#
# Three questions are answered, in the order the evidence needs them:
#
#   1. Does an `agy` installed fresh in a directory this job owns accept the token it was
#      given, headlessly, and report `status: SUCCESS` with a `conversation_id`?
#   2. Which of the three token file names does it read, and does it rewrite that file --
#      that is, does the token rotate? Both are read off SHA256 digests taken before and
#      after each completion, so the answer is a diff rather than a claim.
#   3. Does atoma's own `antigravity` provider work with the same credential, and does the
#      session it keeps carry the conversation id? That is the half the provider's code owns.
#
# A rotation is reported and not repaired: a run cannot write a GitHub secret, so the next
# run starts from the token in the secret. Whether that token is still good is what the
# second completion below is for.
#
# This runs on the default branch, started by a person, with a real login behind it. It
# prints what it found; a failure here is an answer about the CLI or the token, not a flake
# to retry past.
#
# It is selectable only once its `deploy.on_demand` entry is on the default branch, because
# the plan job checks out that branch to read `deploy`. A merge into a sub-issue's branch
# does not publish it; the branch that has to reach the default branch is the parent's.
set -euo pipefail

# The access token's own lifetime is the only thing that decides whether a refresh happens,
# so this wait is not a threshold to tune: a run that sees no rotation is reporting that the
# credential was still fresh.
wait_seconds=60

# The envelope this provider parses and `--conversation` are the CLI's as of this version.
agy_floor=1.1.8

work="$(mktemp -d)"
home="$work/home"
tokens="$home/.gemini/antigravity-cli"
mkdir -p "$home" "$tokens" "$work/bin"
# The credential is in this directory, so nothing here outlives the job either way.
trap 'rm -rf "$work"' EXIT

names=(
  antigravity-oauth-token
  antigravity-oauth-token-unified
  antigravity-oauth-token-unified-session
)

# One digest per token file, in the order above. An absent file is said to be absent rather
# than hashed into something that looks like a rotation.
digests() {
  local name
  for name in "${names[@]}"; do
    if [ -f "$tokens/$name" ]; then
      printf '%s  %s\n' "$(sha256sum "$tokens/$name" | cut -d' ' -f1)" "$name"
    else
      printf '%s  %s\n' "absent" "$name"
    fi
  done
}

echo '::group::Install agy into a directory this job owns'
# The vendor ships one installer and it serves the latest build for the platform, so there is
# no version to pin: the version this got is printed, and one below the floor is refused.
HOME="$home" bash -c 'curl -fsSL https://antigravity.google/cli/install.sh | bash -s -- --dir "$1"' _ "$work/bin"
agy="$work/bin/agy"
version="$("$agy" --version 2>&1 | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -1 || true)"
echo "agy $version at $agy"
if [ -z "$version" ] || [ "$(printf '%s\n%s\n' "$agy_floor" "$version" | sort -V | head -1)" != "$agy_floor" ]; then
  echo "::error::agy $agy_floor or newer is required and this is '${version:-no version}', so nothing below measures the provider this repository supports."
  exit 1
fi
echo '::endgroup::'

echo '::group::Place the token files where the provider places them'
token="${ANTIGRAVITY_OAUTH_TOKEN_FILE:?ANTIGRAVITY_OAUTH_TOKEN_FILE is not set: add the contents of the login file as a repository secret}"
# Every name, for the reason the provider writes every name: the secret carries contents and
# not the name of the file they came out of, so a run cannot tell which shape of login it was
# given. The session half is empty when its secret is unset -- GitHub cannot store an empty
# secret, and the file was empty on the machine this shape was measured on.
printf '%s' "$token" > "$tokens/antigravity-oauth-token"
printf '%s' "$token" > "$tokens/antigravity-oauth-token-unified"
printf '%s' "${ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE:-}" > "$tokens/antigravity-oauth-token-unified-session"
for name in "${names[@]}"; do
  printf '  %s: %s bytes\n' "$name" "$(wc -c < "$tokens/$name")"
done
echo '::endgroup::'

echo '::group::Pick a model the CLI takes'
# atoma always passes `--model` from the agent definition, and headless `agy` refuses a slug
# it does not know rather than falling back, so the slug is taken from the CLI itself.
#
# `models` needs the credential as much as a completion does: it reads the login out of the
# same `~`, so it gets the same `HOME` and the same forced file storage. Without them the
# first run of this job said "Please sign in to view available models" and named no slug
# (#129) -- the token was in place and nothing had looked at it yet.
#
# A slug is lower-case, which is what keeps a header such as `Available models:` from being
# taken for one. `models` exits 0 with no slug when it cannot list them, so both streams are
# printed: which one names the cause is then visible rather than guessed.
env -u GEMINI_API_KEY -u GOOGLE_API_KEY -u AGY_ADC_AUTH -u GOOGLE_APPLICATION_CREDENTIALS \
  HOME="$home" AGY_CLI_FORCE_FILE_TOKEN_STORAGE=1 \
  "$agy" models > "$work/models.txt" 2> "$work/models.log" || true
model="$(awk 'NF >= 2 && $1 ~ /^[a-z0-9][a-z0-9.-]*$/ { print $1; exit }' "$work/models.txt")"
printf '%s\n' '--- agy models (stdout)'
sed 's/^/  /' "$work/models.txt" || true
printf '%s\n' '--- agy models (stderr)'
sed 's/^/  /' "$work/models.log" || true
if [ -z "$model" ]; then
  echo "::error::agy models named no model slug. If the output above says it cannot see a login, the credential is the problem; if it lists models in a shape this pattern does not read, the slug is the first column of a lower-case line. Either way nothing below ran."
  exit 1
fi
echo "model: $model"
echo '::endgroup::'

# One headless completion, hashed on both sides.
#
# Sets last_rc, last_status, last_conversation and last_rotated for the caller.
completion() {
  local label=$1
  last_rc=0
  digests > "$work/before"
  printf '%s\n' "--- ${label}: token files before"
  sed 's/^/  /' "$work/before"

  # The shape the provider runs: the prompt as the value of `-p`, one JSON envelope on
  # stdout. `-p` takes that value -- the CLI exits 2 when the next argument is another flag
  # -- and there is no text-mode prompt on stdin: `--input-format stream-json` is the only
  # input mode that reads stdin, and it needs `--output-format stream-json`, which this job
  # does not parse. The other ways to authenticate are removed, exactly as the provider
  # removes them -- a key exported in this job's shell would otherwise be spent instead of
  # the subscription.
  env -u GEMINI_API_KEY -u GOOGLE_API_KEY -u AGY_ADC_AUTH -u GOOGLE_APPLICATION_CREDENTIALS \
    HOME="$home" AGY_CLI_FORCE_FILE_TOKEN_STORAGE=1 \
    "$agy" -p 'Reply with the single word OK.' --output-format json \
    --model "$model" --disable-slash-commands --add-dir "$PWD" \
    > "$work/envelope.json" 2> "$work/agy.log" || last_rc=$?

  digests > "$work/after"
  printf '%s\n' "--- ${label}: token files after"
  sed 's/^/  /' "$work/after"

  last_status="$(jq -r '.status // "no envelope"' "$work/envelope.json" 2>/dev/null || printf 'no envelope')"
  last_conversation="$(jq -r '.conversation_id // ""' "$work/envelope.json" 2>/dev/null || true)"
  printf 'exit=%s status=%s conversation_id=%s\n' "$last_rc" "$last_status" "${last_conversation:-none}"
  last_answer="$(jq -r '.response // empty' "$work/envelope.json" 2>/dev/null | head -3 || true)"
  printf '%s\n' "${last_answer:-none}" | sed 's/^/  answer: /'
  jq -r '.error // empty' "$work/envelope.json" 2>/dev/null | sed 's/^/  error: /' || true
  sed 's/^/  agy stderr: /' "$work/agy.log" || true

  # The prompt asked for one specific word, so the answer has to contain it: a `SUCCESS`
  # status and a conversation id say a turn ran, not that the prompt arrived. Without this,
  # a call shape that sends something else entirely still looks like a passing verification.
  if [ "$last_status" = "SUCCESS" ] && [ "${last_answer#*OK}" = "$last_answer" ]; then
    echo "::error::${label}: SUCCESS, but the answer does not contain OK. The prompt asked for that word, so the prompt this job sent is not the prompt the CLI ran -- the completions below are not evidence of anything until the call shape is right."
    exit 1
  fi

  if cmp -s "$work/before" "$work/after"; then
    last_rotated=no
    printf '%s\n' "${label}: no rotation -- every token file is byte-identical"
  else
    last_rotated=yes
    printf '%s\n' "${label}: ROTATION -- the CLI rewrote a token file:"
    diff -u "$work/before" "$work/after" | sed 's/^/  /' || true
    printf '%s\n' "${label}: the token in ANTIGRAVITY_OAUTH_TOKEN_FILE is now stale, and a later run starts from that one."
  fi
}

completion "first completion"
first_rc=$last_rc
first_status=$last_status
first_conversation=$last_conversation
first_rotated=$last_rotated

if [ "$first_status" != "SUCCESS" ] || [ -z "$first_conversation" ]; then
  echo "::error::the headless completion did not report SUCCESS with a conversation_id (exit=$first_rc status=$first_status). That is the finding: this login does not work headlessly here, and the output above is its evidence."
  exit 1
fi

echo '::group::Second completion, a minute later, for the rotation interval'
sleep "$wait_seconds"
completion "second completion, ${wait_seconds}s after the first"
second_rotated=$last_rotated
if [ "$last_status" != "SUCCESS" ]; then
  echo "::error::the second completion came back $last_status (exit=$last_rc): the token the first run left behind, or the one in the secret, is no longer accepted. The digests above say which file changed."
  exit 1
fi
echo '::endgroup::'

echo '::group::One completion through atoma antigravity provider'
cargo build --release --locked
cat > "$work/agent.md" <<EOF
---
name: oauth-verification
description: One headless completion through the antigravity provider, to prove the token transplant (#129).
model: $model
---
EOF

atoma_rc=0
printf '%s\n' 'Reply with the single word OK.' | \
  ATOMA_PROVIDER=antigravity ATOMA_ANTIGRAVITY_BIN="$agy" ATOMA_LLM_TIMEOUT=300 \
  ./target/release/atoma run \
    --agent-def "$work/agent.md" \
    --in-session "$work/session.json" --out-session "$work/session.json" \
    --max-iterations 1 --output json \
    > "$work/atoma.json" 2> "$work/atoma.log" || atoma_rc=$?

atoma_conversation="$(jq -r '.provider_session.state.conversation_id // ""' "$work/session.json" 2>/dev/null || true)"
printf 'exit=%s conversation_id=%s\n' "$atoma_rc" "${atoma_conversation:-none}"
sed 's/^/  atoma: /' "$work/atoma.log" || true
if grep -q 'rewrote its OAuth token file' "$work/atoma.log"; then
  atoma_rotated=yes
  echo 'atoma saw a rotation in this completion: the provider compared the file it wrote and the CLI left a different token there.'
else
  atoma_rotated=no
  echo 'atoma saw no rotation in this completion.'
fi

if [ "$atoma_rc" -ne 0 ] || [ -z "$atoma_conversation" ]; then
  echo "::error::atoma's antigravity provider did not answer with a conversation id (exit=$atoma_rc). The agy probe above is unaffected; this half is the provider's own path."
  exit 1
fi
echo '::endgroup::'

echo '::group::What to paste into #129'
cat <<EOF
agy version:        $version
model:              $model
first completion:   exit=$first_rc status=$first_status conversation_id=$first_conversation
second completion:  ${wait_seconds}s later, status=$last_status
rotation:           first=$first_rotated second=$second_rotated (the per-completion digest diffs above say which token file changed)
atoma provider:     exit=$atoma_rc conversation_id=$atoma_conversation rotation=$atoma_rotated
EOF
echo 'Identical digests mean the token was still fresh; a changed line names the file the CLI actually rewrites, which is the answer to "does the token rotate, and which shape of login does this CLI read".'
echo '::endgroup::'
