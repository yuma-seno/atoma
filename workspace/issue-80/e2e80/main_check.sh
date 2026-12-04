#!/bin/sh
# Re-run the atoma#80 end-to-end check against the merged main tree:
# stdin is a FIFO whose writer opens it and never writes or closes.
set -u
W=/tmp/atomaton-workspace/e2e80
cd /home/runner/work/atoma/atoma || exit 1
echo '{"OPENAI_API_KEY":"sk-dummy-not-used"}' > "$W/creds.json"
printf '{"messages":[{"role":"user","content":"existing turn"}]}\n' > "$W/main-session.json"
before=$(sha256sum "$W/main-session.json" | cut -d' ' -f1)
rm -f "$W/fifo2"
mkfifo "$W/fifo2"
sleep 150 > "$W/fifo2" &
HOLDER=$!
start=$(date +%s)
timeout 200 ./target/debug/atoma run --agent-def "$W/agent.md" \
  --in-session "$W/main-session.json" --credentials-file "$W/creds.json" \
  --output json < "$W/fifo2" > "$W/main-out.json" 2> "$W/main-err.log"
echo "exit=$?"
echo "elapsed=$(( $(date +%s) - start ))s"
kill "$HOLDER" 2>/dev/null
after=$(sha256sum "$W/main-session.json" | cut -d' ' -f1)
echo "session unchanged: $([ "$before" = "$after" ] && echo yes || echo no) ($before)"
cat "$W/main-out.json"
grep -i '^Error' "$W/main-err.log"
