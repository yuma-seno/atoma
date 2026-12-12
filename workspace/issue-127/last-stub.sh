#!/bin/sh
if [ "$1" = "--version" ]; then printf '%s\n' 'agy 1.5.14'; exit 0; fi
printf '%s\000' "$@" > '/tmp/.tmphIUaQ3/args'
cat > '/tmp/.tmphIUaQ3/stdin'
printf '%s' "$HOME" > '/tmp/.tmphIUaQ3/home'
printf '%s' "$AGY_CLI_FORCE_FILE_TOKEN_STORAGE" > '/tmp/.tmphIUaQ3/force'
cp "$HOME/.gemini/antigravity-cli/antigravity-oauth-token" '/tmp/.tmphIUaQ3/token-before' 2>/dev/null
cp "$HOME/.gemini/antigravity-cli/antigravity-oauth-token-unified" '/tmp/.tmphIUaQ3/unified-before' 2>/dev/null
cp "$HOME/.gemini/antigravity-cli/antigravity-oauth-token-unified-session" '/tmp/.tmphIUaQ3/session-before' 2>/dev/null
cp "$HOME/.gemini/config/mcp_config.json" '/tmp/.tmphIUaQ3/mcp-config' 2>/dev/null
cp "$HOME/.gemini/antigravity-cli/settings.json" '/tmp/.tmphIUaQ3/settings' 2>/dev/null
cat <<'END'
{"conversation_id":"055a398f-db14-4c5f-abbb-1bf03f8120a7","response":"the second answer","status":"SUCCESS","usage":{"cache_read_tokens":8113,"input_tokens":10415,"output_tokens":657,"thinking_tokens":616,"total_tokens":11072}}
END

