#!/bin/sh
# Stand-in for `claude-agent-acp`: opens and resumes sessions, and leaves the
# transcript the provider looks for. A checked-in file, because a test that writes
# a script and then executes it can hit "text file busy".
while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed -n 's/.*"id":\("[^"]*"\|[0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*)
      result='{"protocolVersion":1,"agentCapabilities":{"mcpCapabilities":{"http":true},"sessionCapabilities":{"resume":{}}}}'
      ;;
    *'"method":"session/new"'*)
      result='{"sessionId":"fake-session"}'
      mkdir -p "$CLAUDE_CONFIG_DIR/projects/p"
      echo '{}' >"$CLAUDE_CONFIG_DIR/projects/p/fake-session.jsonl"
      ;;
    *) result='{}' ;;
  esac
  printf '{"jsonrpc":"2.0","id":%s,"result":%s}\n' "$id" "$result"
done
