#!/bin/sh
# Stand-in for `agy acp`: opens a session and fails the prompt the way its words ask for.
while IFS= read -r line; do
  id=$(printf '%s\n' "$line" | sed -n 's/.*"id":\("[^"]*"\|[0-9][0-9]*\).*/\1/p')
  reply='"result":{}'
  case "$line" in
    *'"method":"initialize"'*)
      reply='"result":{"protocolVersion":1,"agentCapabilities":{"mcpCapabilities":{"http":true}}}'
      ;;
    *'"method":"session/new"'*)
      reply='"result":{"sessionId":"fake-session"}'
      ;;
    *'"method":"session/prompt"'*)
      case "$line" in
        *'fail: quota'*)
          printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"fake-session","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"\\n⚠ Individual quota reached. Resets in 1h."}}}}\n'
          reply='"result":{"stopReason":"end_turn"}'
          ;;
        *'fail: overloaded'*)
          reply='"error":{"code":-32603,"message":"Internal error","data":{"errorKind":"overloaded"}}'
          ;;
        *'fail: signed out'*)
          reply='"error":{"code":-32000,"message":"Authentication required"}'
          ;;
        *'fail: unnamed'*)
          reply='"error":{"code":-32603,"message":"Internal error"}'
          ;;
      esac
      ;;
  esac
  [ -n "$id" ] && printf '{"jsonrpc":"2.0","id":%s,%s}\n' "$id" "$reply"
done
