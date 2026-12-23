# Tools

Atoma gets its tools from MCP servers declared in a tools file (`tools.yaml`), passed with `--tools-file`. It starts or connects to each server, asks it `tools/list`, and offers the result to the agent. Which servers an agent may use is set by `mcp_servers` in its definition; see [agents.md](agents.md). The one built-in tool, `load_skill`, is covered in [skills.md](skills.md).

## Connect one server

```yaml
filesystem:
  command: npx
  args: ["-y", "@modelcontextprotocol/server-filesystem", "."]
```

Each top-level key is a server name. This one is callable as `filesystem__read_file`, `filesystem__list_directory` and so on. Check the file without running an agent:

```
atoma validate --agent-def ./agent.md --tools-file ./tools.yaml
```

Add `--with-live-tools` to also start the servers and audit the file against what they advertise (see [Findings](#what-atoma-finds-wrong-with-a-tools-file)).

## Server fields

| Field | Meaning |
| --- | --- |
| `command`, `args` | Program to start, speaking MCP over stdio. `args` expand `${NAME}` from the environment (`${NAME:-default}` is supported). |
| `env` | Environment for the child. Values expand `${NAME}` from the run's credentials. A name with no value is warned about once per name; write `${NAME:-}` for an optional key and no warning is given. |
| `url`, `headers` | A server reached over Streamable HTTP. `url` expands from the environment, `headers` from credentials. |
| `hooks` | Allow/deny lists and scripts; see [Hooks](#hooks). |
| `unprefixed` | `true` names this server's tools as they are, without `server__`. |
| `request_timeout_secs` | Limit for one `tools/list` or `tools/call`; see [Timeouts](#timeouts). |
| `max_output_chars` | Characters of one tool result that reach the model. Default 8000; `0` or absent means the default. Longer results keep head and tail and say how much was dropped. |
| `guess_severity_from_output` | Read a severity out of the server's own output; see [When a server is not well](#when-a-server-is-not-well). |

Top-level `hooks:` is reserved, so a server cannot be named `hooks`. It applies to every server; see [Hooks](#hooks).

## Where a server is

`command` starts a server. `url` reaches one that is already running. Both together start one and then speak HTTP to it. A server with neither is refused when the file is read, as is a `url` that is not `http://` or `https://`.

```yaml
# A child process over stdio. The usual case.
shell:
  command: bun
  args: ["run", "./scripts/shell.ts"]

# Already running somewhere else.
warehouse:
  url: https://mcp.internal.example.com/mcp
  headers:
    Authorization: "Bearer ${WAREHOUSE_TOKEN}"

# Started here, spoken to over HTTP.
indexer:
  command: ./scripts/indexer
  url: http://127.0.0.1:9137/mcp
  env:
    GH_TOKEN: "${GH_TOKEN}"
```

| | `command` | `url` | both |
|---|---|---|---|
| transport | stdio | Streamable HTTP | Streamable HTTP |
| credential goes in | `env` | `headers` | `env`, and `headers` if wanted |
| server output Atoma can read | stderr | none | stderr and stdout |
| lifetime | the run | independent of the run | the run |

**Credentials reach a server only through its own block.** A server Atoma starts inherits Atoma's environment with the credential names removed, then gets its own `env` applied, so `GH_TOKEN: "${GH_TOKEN}"` restores one credential for that server alone. The names removed are the provider credentials plus `protect_env` in `atoma.toml`; see [configuration.md](configuration.md).

Two combinations are refused when the file is read, rather than ignored: `env` without `command` (there is no child to apply it to) and `headers` without `url` (nothing to send them on).

When Atoma starts a server and also speaks HTTP to it, `initialize` is retried until it answers, bounded by `ATOMA_MCP_INIT_TIMEOUT`. A `url` Atoma did not start is tried once, so a typo fails at once rather than after the full wait.

Streamable HTTP here means one POST per message, with either a JSON or an SSE response; the `Mcp-Session-Id` and protocol version the server answers with are sent on later requests. The older HTTP+SSE transport, the server-initiated `GET` stream, `Last-Event-ID` resumption and OAuth are not implemented (put a token in `headers`), and the session is not closed with `DELETE` at the end of the run.

## Timeouts

| Setting | Default | What it bounds |
| --- | --- | --- |
| `request_timeout_secs` (per server) | `ATOMA_MCP_TIMEOUT` | One `tools/list` or `tools/call` on that server. |
| `ATOMA_MCP_TIMEOUT` | 60s | The default for every server without its own setting. |
| `ATOMA_MCP_INIT_TIMEOUT` | 120s | Waiting for an Atoma-started HTTP server to answer `initialize`. |
| `ATOMA_HOOK_TIMEOUT` | 30s | Each hook script. |

For all three environment variables, `0`, blank and unparseable mean the default; `request_timeout_secs: 0` also means the default.

```yaml
shell:
  command: bun
  args: ["run", "./scripts/shell.ts"]
  request_timeout_secs: 3600
```

Raise `request_timeout_secs` only for a server whose work genuinely takes minutes. A tool's own timeout argument does not raise it: a `shell_execute` given `timeout_seconds: 600` is still cut off at the server's limit, and the error names the tool, not the limit. The limit is also the only thing that notices a server which has stopped responding, so a large value is a long wait before a stuck run says so.

### When a call times out

The call fails and the agent sees an error naming the tool. The server is not told, so it may still write its answer later. Atoma matches the JSON-RPC `id` of each answer to the request in flight, discards a late one, and logs a `warn` naming both ids. Without that check the next call would read the abandoned answer, and every answer after it would belong to the previous question.

## When a server is not well

A server can degrade without failing, for example by answering every search with unranked results after its reranker failed to load. So a server's report about itself is attached to its next tool result:

```
...the tool's answer...

--- 1 problem reported by the 'search' server, not part of the answer above ---
warning: could not preload the reranker (EACCES), results are first-stage ordered
```

Nothing is attached on a healthy call. Only warnings and errors travel; lower levels stay in the run log. The same report is attached once, and at most twenty distinct ones travel with a single result, after which a count replaces them. Two channels feed it:

- **`notifications/message`** (MCP's `logging` capability). Atoma asks for `warning` and above with `logging/setLevel` and takes severity from the notification's `level`. It works over any transport, and it is the only channel for a server Atoma did not start.
- **The server's own output**, for a server without the logging capability. This is **off unless the server sets `guess_severity_from_output: true`**, because the severity is guessed from words (`error`, `fatal`, `panic`, `warn` and their plurals) and the guess misfires on servers it was not calibrated on: npm's deprecation notice printed by `npx` would otherwise be reported as a problem with the server. With it off, every line still goes to the run log; only the attachment stops. The channel exists only for a server Atoma started: stderr over stdio, stderr and stdout over HTTP.

```yaml
search:
  command: bun
  args: ["run", "./scripts/search.ts"]
  guess_severity_from_output: true
```

## What atoma finds wrong with a tools file

Both `atoma run` and `atoma validate --with-live-tools` start every declared server, ask it `tools/list`, and compare the answer with the file:

| Finding | Severity | Meaning |
| --- | --- | --- |
| `dead_guard` | `warn` | A pattern in `tool_allowlist` or `tool_denylist` matches no tool the server advertises. It reads as a guard and guards nothing, usually because a `server__` prefix was left on. |
| `duplicate_tool` | `error` | Two servers offer one tool name, which routing cannot resolve. The run stops. |

`atoma run` writes each finding once to stderr as a line of fields:

```
ATOMA_CONFIG_FINDING: kind=dead_guard severity=warn server=files_ro pattern=files_ro__read tools=read,grep,glob
ATOMA_CONFIG_FINDING: kind=duplicate_tool severity=error tool=read servers=files,files_ro
```

`dead_guard` carries `server`, `pattern` and `tools` (comma-separated, empty if the server advertises none); `duplicate_tool` carries `tool` and `servers`. Values percent-encode whitespace, `,` and `%`. The fields are the contract; any prose beside them may be reworded in a release. An `error` finding emits its line and stops the run before any `--output json` envelope exists. `atoma validate --with-live-tools` prints the same findings as prose on stderr and exits non-zero; it does not write this line.

`atoma run --fail-on-tool-findings` refuses to run on any finding. It is off by default: stopping does not close a guard that has stopped guarding, and it removes the agent's chance to repair the file. For a pull-request gate, prefer `atoma validate --with-live-tools`.

## Names, prefixes and reserved namespaces

- A tool's callable name is `server__tool`, or `tool` when its server sets `unprefixed: true`.
- `builtin__` is reserved for built-ins. An external tool whose name starts with it fails startup with "External tool uses reserved Atoma namespace". This also means no external server can be named `builtin` with tools under it. The built-in server is advertised as `builtin` (falling back to `builtin_skills` when a server already has that name).
- `load_skill` is the built-in tool's name, and no `server__` prefix is added to it.

`tool_allowlist` and `tool_denylist` are written with the names the **server** advertises (`read`, `create_pr`), never with the `server__` prefix, whatever `unprefixed` says. A pattern written with the prefix matches nothing and is reported as `dead_guard`. An allowlist whose patterns all miss refuses every tool on that server, so the run starts and nothing it offers can be called. Hook payloads, by contrast, carry the prefixed name.

## Hooks

```yaml
hooks:                                  # every server
  before_tool: ./scripts/audit_hook

filesystem:
  command: npx
  args: ["-y", "@modelcontextprotocol/server-filesystem", "."]
  hooks:
    tool_allowlist: ["read*", "list*"]
    tool_denylist: ["write_file"]
    before_tool: ./scripts/before_hook
    after_tool: ./scripts/after_hook
```

A call passes these in order:

1. denylist, then allowlist
2. each `before_tool` script
3. the MCP call
4. each `after_tool` script

**Lists.** A pattern is an exact name or ends in a single `*` (`read*`). The denylist is checked first, so a tool matching both lists is blocked. Setting both is allowed; it logs a warning naming that order, and `atoma validate --strict` turns it into a failure (see [configuration.md](configuration.md#validation-workflow)). A tool that a list blocks is refused when called.

**Scripts.** `before_tool`, `after_tool` and `before_compaction` take one path or a list. Relative paths resolve against the directory of the tools file, and a path that does not exist is an error when the file is loaded. Scripts run in order, with the file-wide ones before the server's own. Each gets a JSON payload on stdin; stderr goes to the run log. The `ATOMA_HOOK_TIMEOUT` limit applies to each.

| Hook | Payload | Expected stdout | On failure |
| --- | --- | --- | --- |
| `before_tool` | `{"agent", "tool", "arguments"}` | `{"allow": true}` or `{"allow": false, "reason": "..."}` | **Fail closed**: a non-zero exit, a timeout, a failure to start, invalid JSON, `allow` missing or not `true` all block the call. The first refusal wins and later scripts do not run. |
| `after_tool` | `{"agent", "tool", "arguments", "result"}` | optional `{"notice": "..."}` | **Fail open**: any failure is logged as a warning and the call's result stands. A non-empty `notice` is appended to the result. |
| `before_compaction` | `{"agent", "session_path", "prompt_tokens", "context_limit"}` | `{"archived": true}` once the old session is saved elsewhere | **Fail open**: anything else reads as "not archived" and compaction goes ahead. File-wide `hooks:` only; the key under a server is ignored. |

`before_tool` sees the arguments before the call and cannot change them; it can only allow or refuse.
