# Runtime

This page explains how `atoma run` executes: the inference loop, where a run stops,
how tool calls are dispatched, how sessions are saved and resumed, what is printed,
and what the exit status means. For symptoms and fixes keyed by exit code or error
message, see [troubleshooting.md](troubleshooting.md). For the keys that set the
defaults mentioned here, see [configuration.md](configuration.md).

## Inference loop

Each pass through the loop is one turn. Before a turn is sent, the loop checks the
stop conditions described in [Where a run stops](#where-a-run-stops), and the context
budget (see [Context limit](#context-limit)).

```mermaid
flowchart TD
    A([Turn starts]) --> B{"stop file exists,<br/>--max-iterations or<br/>--max-runtime-secs reached?"}
    B -- yes --> S["Soft stop:<br/>save session, exit 2"]
    B -- no --> C{"context_limit set and<br/>last prompt over it?"}
    C -- yes --> D["Compact the session"]
    D -- "could not compact" --> S
    D -- ok --> E
    C -- no --> E["Send session messages<br/>to the provider (streamed)"]
    E --> T{"Refused as<br/>too long?"}
    T -- "yes, first time this turn" --> D2["Compact the session"]
    D2 -- ok --> E
    D2 -- "could not compact" --> S
    T -- "yes, again" --> S
    T -- no --> F{"Vocabulary collapsed<br/>(repetition)?"}
    F -- "yes, no --loop-retries" --> S
    F -- "yes, --loop-retries" --> E
    F -- no --> G{"Completion has<br/>tool_calls?"}
    G -- yes --> H["Dispatch every call of the turn<br/>together, append tool results"]
    H --> I{"Any result has<br/>_meta.session_ends?"}
    I -- yes --> J(["Run ends: completed,<br/>no response text"])
    I -- no --> K{"Loop guard verdict?"}
    K -- "no" --> A
    K -- "yes, --loop-retries and<br/>no recovery spent yet" --> L["Append one recovery note"]
    L --> A
    K -- "yes, otherwise" --> M["Failure:<br/>save session, exit 1"]
    G -- no --> N{"Text empty?"}
    N -- "yes, up to 2 in a row" --> E
    N -- "yes, a third time" --> M
    N -- no --> O{"finish_reason"}
    O -- "stop or length" --> P(["Run ends: completed<br/>with the text"])
    O -- content_filter --> M
```

Per turn, Atoma:

1. sends the current session messages to the selected provider, streaming the answer
2. reads the first choice
3. if `tool_calls` are present, executes them together — see
   [A turn's calls run together](#a-turns-calls-run-together) — and appends the
   assistant message and the tool results to the session
4. repeats until one of the endings in the diagram is reached

Completion handling (`src/application/runner/execution.rs`):

- `stop`: successful completion. A final message whose last character is `:` or `：`
  reads as the introduction to a tool call that never came; the run asks for the call
  or a finished report, at most twice, and then accepts the message as it is.
- `length`: successful completion, with the truncated text and completion reason
  `length`. With no text at all it is a contentless completion (below).
- `content_filter`: the run fails with `LLM response was blocked by content filter`.
- `tool_calls` finish reason with no calls in the message: the run fails with
  `LLM returned finish_reason 'tool_calls' but no tool_calls in message`.

Every assistant message a run adds carries the provider's reason for it as
`finish_reason` — `stop`, `length`, `content_filter` or `tool_calls`. It is how a session
read afterwards says why each turn ended. The field is Atoma's own and is stripped before
the request goes out.

### Contentless completions

A completion carrying neither text nor tool calls is not an answer. It is re-requested
with a note in the session saying the previous attempt returned nothing, so a turn that
stumbled and recovered is visible rather than looking like it never happened.

This is bounded: after 2 consecutive re-requests, the third contentless completion
fails the run with `LLM returned <what> 3 times in a row`, where `<what>` is
`an empty response (finish_reason: stop)`, `an empty response (finish_reason: length)` or
`an empty tool_calls array`. Any productive completion resets the counter. A `length`
completion that *carried* text is a partial answer and still ends the run as `completed`.

### Dropped streams and repetition

- **Stream cut off mid-answer.** The turn is asked again with the text that did arrive
  kept in the session and a note to continue from where it stopped, up to 3 times in a
  row; after that the run fails with the transport error.
- **Vocabulary collapse in the streamed text.** The detector aborts the request with
  `Aborting: the last N tokens used only M distinct words ...`. By default that ends
  the run as `ended_because: "loop"` (exit 2). With `--loop-retries` the aborted
  completion is discarded (the model never sees its own loop), a note saying what was
  seen is appended, and the turn is asked again, without a count limit —
  `--max-runtime-secs` and `--stop-file` are re-checked before each re-ask.

For transport-level failures, retries and the request timeout, see
[configuration.md](configuration.md). A provider's `Retry-After` of up to 120 seconds
is honoured before the run's own backoff is used.

## Where a run stops

A run has no ceiling unless the caller asks for one. It ends when the agent says it
is finished, when a tool asks for the session to end, or when one of the guards below
stops it.

No default turn ceiling, because a count of turns is a proxy for "this run has stopped
getting anywhere" that is wrong in both directions: a long task that is making
progress is cut off, and a short loop is not caught.

Three opt-in stops exist (`src/cli.rs`):

| Flag | Meaning | `ended_because` |
| --- | --- | --- |
| `--max-runtime-secs N` | Stop after N seconds of wall clock. | `runtime` |
| `--max-iterations N` | Stop after N turns. | `iterations` |
| `--stop-file FILE` | Stop once FILE exists. | `stopped` |

`--max-iterations` and `--max-runtime-secs` can also be set as `max_iterations` or
`max_runtime_secs` under `[defaults]` or a profile in `atoma.toml`, though a runtime
limit usually belongs on the command line: it describes the circumstances of one
invocation, not the agent. `--stop-file` has no configuration key — a path fixed in a
config file may already exist when a run starts, which would stop every run on its
first turn.

Atoma checks all three at the top of a turn (and again before each `--loop-retries`
re-ask), where the conversation is whole and every tool call has its result. It saves
the session and exits with status 2. The session is resumable with `--in-session`.

`--max-runtime-secs` is the one to reach for under a CI job with its own timeout. Set
it below that timeout: a run killed by the job never reaches the step that saves the
session, so its work is gone rather than resumable.

`--stop-file` is for a caller that has to be able to change its mind. Nothing polls it
for you: the caller creates the file when it decides. It is a file rather than a signal
because `SIGTERM` arrives in the middle of a request, while the file is read at the top
of a turn, and because what needs to reach a running agent usually comes from another
machine.

Two further soft stops are not flags:

- **Repetition** (above): `ended_because: "loop"`, exit 2.
- **Context limit** (below): `ended_because: "context_limit"`, exit 2.

### Context limit

If the agent definition sets `context_limit` and the previous inference reported a
prompt at or above 80% of it (or, before the first inference of a resumed session, the
session's estimated size does), Atoma compacts the session: older messages are replaced by a summary
(one extra summarizing inference; `before_compaction` hooks from the tools file run
first), logged as `ATOMA_COMPACTION: N of M messages replaced by a summary`, and
counted in `compactions`. The recent messages kept verbatim take at most a third of the
window, less the system prompt and whatever the provider counted beyond the messages
(an ACP CLI's own instructions and tools), so a compacted session is about a third of
the window plus its summary. Skills the agent loaded in the replaced messages are not
summarized: they follow the summary verbatim, as the same `load_skill` exchange, so the
agent need not load them again. They are paid from the share of the window kept for
recent turns, up to half of it; a skill too large for that is summarized like any other
message. Thinking an ACP executor streams is given to the summarizing inference along
with the messages it preceded, the newest first, within what the request leaves below the
compaction trigger (counted at a token and a half a non-ASCII character), and is never sent back to the model otherwise. An ACP executor asks its running session for the summary, as one more turn that the provider has mostly cached already; a tool called in that turn is refused without running. After a second refused call, or when that turn fails, and when the provider refused the prompt as too long, the summary is asked in a separate session instead, as one text block, the request first and the system prompt left out; for `antigravity`, whose CLI cuts a prompt after about 190 KB, it is held to 160,000 bytes by shortening the older tool results first, then leaving out the oldest messages after the first. When compaction is not possible — only one exchange in the session,
the result would still not fit, or the summarizing inference failed — and the prompt is at or past
the limit itself, the run stops with `Session exceeded its context limit (N of M tokens) and could not be
compacted; the session on disk is intact and resumable` (`ended_because:
"context_limit"`, exit 2).

A provider can also refuse a prompt as too long before any measurement has reached the
trigger, for example after one very large tool result. Atoma then compacts the session,
with or without `context_limit`, and asks the same turn again, once. If the session
cannot be compacted, or the provider refuses again, the run stops with `the provider
refused the prompt as too long: ...` (`ended_because: "context_limit"`, exit 2). The
newest exchange is kept verbatim, so a single result that is itself too large for the
model ends the run this way.

The refusal is recognised from the error's structure, never from its wording:

| Provider path | What marks the refusal |
| --- | --- |
| HTTP | status 413, `error.code` `context_length_exceeded` or `model_max_prompt_tokens_exceeded`, or `error.metadata.error_type` with either word |
| Responses API failed reply | `error.code` or `error_type` with either word |
| `codex` | ACP error `data.codexErrorInfo` `contextWindowExceeded` |

`claude-code` and `antigravity` report nothing Atoma can tell apart, and the Anthropic
API's 400 is a plain `invalid_request_error`. Those refusals end the run as `failed`.

### The loop guard

Separately from the repetition detector, a tool-call guard (`src/domain/tool_loop.rs`)
watches calls in a row and stops the run when one of these rules fires:

| `loop_abort.rule` | Fires on |
| --- | --- |
| `identical_failures` | the same call failing 3 times in a row |
| `identical_answers` | the same call returning the same bytes 4 times in a row |
| `cycle` | 4 calls in a row repeating a cycle of earlier ones (window of 6) |
| `identical_calls` | the same call 20 times in a row, whatever it answered |
| `empty_results` | 8 calls in a row returning nothing |

This is a **failure** — `ended_because: "failed"`, exit 1 — unlike the soft stops above,
and the session is still saved. With `--loop-retries`, the first verdict of a run
(where the rule has a recovery note) instead appends a message saying what the run is
repeating and what to do instead, and the run continues. That recovery is given once
per run: the same call again reaches the next threshold and the run stops.

## Tool history and `session_ends`

Tool calls are persisted as ordinary conversation history:

- assistant message with `tool_calls`
- tool messages with `tool_call_id`

A call whose arguments are not valid JSON is not dispatched; the model gets
`Invalid JSON arguments for tool '<name>': ...` as the tool result and can write the
call again. A call that errors gets `Error: <message>` as its result.

If any tool returns `_meta.session_ends: true`, the runtime ends the loop cleanly after
that turn's results are appended. An explicit `session_ends` wins over a loop-guard
verdict reached on the same turn.

On the external CLI providers (`claude-code`, `antigravity`, `codex`), tool calls
execute through Atoma's local HTTP MCP bridge (`src/infra/mcp_bridge.rs`) and
`AcpPolicyHost` (`src/application/runner/acp.rs`), so `_meta.session_ends: true` is
observed directly by Atoma on every provider. The turn stops cleanly and any trailing
assistant prose after the call is discarded.

In this path:

- the session is still saved
- no assistant text response is printed
- the process exits `0`
- with `--output json`, the envelope is printed like any other ending, with `response`
  and `finish_reason` as `null` and `ended_because` as `completed` — this is how a run
  that finished by opening a pull request ends, and it is a success

`_meta` rides on the MCP tool response. Because Atoma spawns and mediates every
external MCP server (`src/infra/mcp.rs`), it inspects `_meta.session_ends` identically
across API providers and the CLI providers.

## A turn's calls run together

The calls one model turn asks for are dispatched before any of them is awaited, so calls
to different servers overlap. Calls to the **same** server queue on that server's
connection, which answers one request at a time — that is a property of the connection,
not a policy.

One consequence: the loop guard judges a turn's calls in order once their results are in,
so a verdict on the third of four calls does not stop the fourth from running — it was
dispatched at the same moment. The verdict still stops the run, or buys it its one
recovery note, before the model is asked anything else. The whole batch is answered
first, so the session is never left with an unanswered call.

## Session semantics

```mermaid
flowchart TD
    A([atoma run]) --> B{"--in-session<br/>given?"}
    B -- no --> C["Start with an empty session"]
    B -- yes --> D{"File exists?"}
    D -- no --> C
    D -- yes --> E{"Valid session JSON?"}
    E -- no --> X1["Fail: Failed to parse session JSON<br/>exit 1, nothing written"]
    E -- yes --> F["Load messages"]
    C --> G
    F --> G["Replace the system message,<br/>append the prompt"]
    G --> H["Inference loop"]
    H --> R{"How did it end?"}
    R -- "text, or a tool<br/>ended the session" --> Z0["ended_because completed"]
    R -- "iterations, runtime,<br/>stopped, loop, context_limit" --> Z2["Soft stop"]
    R -- "anything else" --> Z1["ended_because failed"]
    Z0 --> W{"--out-session, else<br/>--in-session, set?"}
    Z2 --> W
    Z1 --> W
    W -- yes --> V["Append run record to atoma_runs,<br/>write the session atomically"]
    W -- no --> U["No session file"]
    V --> Q{"Exit"}
    U --> Q
    Q -- completed --> E0(["exit 0"])
    Q -- "soft stop" --> E2(["exit 2"])
    Q -- failed --> E1(["exit 1"])
```

`--in-session FILE`:

- if the file exists, load it as JSON; a file that does not parse fails the run with
  `Failed to parse session JSON: "<path>"`
- if it does not exist, start with an empty session

`--out-session FILE`:

- when set, save the final session there
- when omitted but `--in-session` is set, save back to `--in-session`
- when neither is set, nothing is saved

The session is written once, at the end, and atomically (written to a temporary file and
renamed). It is written on every ending that gets as far as the inference loop — a
completion, a session a tool ended, each soft stop, and a failure — so a failed run is
resumable too. A failure *before* the loop (an agent definition that will not parse, a
tools file or server that will not start, an unreadable prompt file) writes nothing and
leaves the input session as it was. A tool call left without a result is answered with a
placeholder on save, so the file can be resumed.

System message behaviour:

- Atoma rebuilds the system prompt on each run
- existing `system` messages are removed and the new one is inserted first

Prompt source (the user message appended for this run):

- `--prompt-file` has priority
- otherwise stdin is read when it is not a terminal, bounded: a writer that keeps the pipe
  open fails the run after 60 seconds with `stdin did not close within 60s ...`, with
  the session left as it was read. Whitespace-only stdin counts as no prompt.
- otherwise the run continues with the existing session only

## Output modes and exit behavior

`--output text` (default; `json` is the other accepted value):

- prints the final assistant text, and nothing else
- prints nothing at all when a tool ended the session, when a soft stop ended the run, or
  when the run failed

An unsupported value fails with `Unsupported output format: <value>. Valid values: text, json`.

`--output json` prints one envelope on stdout on **every** exit path that reaches the
run: a completion, a session a tool ended, each soft stop, and a failure. The key set is
the same on all of them.

| Field | Type | Meaning |
| --- | --- | --- |
| `response` | string \| null | Final assistant text. `null` on every ending that has none. |
| `finish_reason` | `stop` \| `length` \| null | Why the model stopped. `null` wherever `response` is. |
| `usage.prompt_tokens` | number | Summed over the inferences this run made, a compaction's summarizing inference included. Partial on a run that did not finish. |
| `usage.completion_tokens` | number | As above. |
| `usage.total_tokens` | number | As above. |
| `usage.cached_prompt_tokens` | number \| null | How much of the prompt the provider served from its cache. `null` means no inference reported one, which is not the same as zero. |
| `usage.written_prompt_tokens` | number \| null | How much of the prompt the provider wrote into its cache. `null` on the same terms. |
| `session_path` | string \| null | Where the session is written, when `--in-session` or `--out-session` asked for one. |
| `ended_because` | string | Why the run ended: one of the seven words below. |
| `loop_abort` | object \| null | The tool-call guard's verdict, `null` when it did not stop this run. `rule`, `tool`, `arguments` (shortened, with the real size when cut), `count`, `call` (which tool call of the run, from 1), `capped` (the repeated answer was itself truncated by the output cap) and, for `identical_failures`, `last_error`. |
| `inference_failure` | object \| null | Why inference failed, `null` on every other ending. See [Inference failures](#inference-failures). |
| `loop_recoveries` | number | How many guard recovery notes this run was handed: 0 or 1, and only under `--loop-retries`. A run that was caught, told, and went on reports `1` here and `null` in `loop_abort`. |
| `seconds` | number | Wall clock for the whole run, including parsing the agent definition and starting every tool server. |
| `iterations` | number | Round trips the inference loop made, counted as each response arrives, so a re-requested contentless completion counts. A compaction's summarizing inference is in `usage` but not in this count. |
| `compactions` | number | How many times the session was compacted in this run. |

The envelope is printed whenever the run function returns, including its failures. A
failure before the run starts (a missing `--profile` config, an unsupported `--output`
value) prints no envelope.

`ended_because` is the entire vocabulary:

| Word | Meaning | Exit |
| --- | --- | --- |
| `completed` | The agent returned text, or a tool ended the session with `_meta.session_ends`. Both are successes. | `0` |
| `iterations` | `--max-iterations` was reached. | `2` |
| `runtime` | `--max-runtime-secs` was reached. | `2` |
| `stopped` | The path given to `--stop-file` existed. | `2` |
| `loop` | The streamed answer's vocabulary collapsed and `--loop-retries` was not set. | `2` |
| `context_limit` | The session exceeded `context_limit`, or the provider refused the prompt as too long, and compaction did not solve it. | `2` |
| `failed` | Anything else: the provider, a tool-call loop-guard verdict, a provider that kept returning contentless completions, a setup error. | `1` |

(`src/application/runner/execution.rs` `soft_stop_ending`, and `src/main.rs`, where a soft
stop calls `std::process::exit(2)` and any other error returns from `main`, which Rust
reports as status 1.)

Read `ended_because`, not the exit status. The soft stops share `2` with each other and
with clap's own argument-parsing error, so the status cannot tell them apart; the word
says exactly which one happened. A run that never gets as far as running — including a
bad command line — has no `ended_because` at all.

The same words, with `seconds`, `iterations`, `compactions`, `server_calls` (`server ->
tool -> calls`), `messages`, `started` and `ended`, are also appended to the session
file as `atoma_runs` — one record per run, so a resumed session carries the history of
every run that touched it. A run the guard stopped carries the same `loop_abort`
object there, and a run it caught and recovered carries `loop_recoveries: 1` instead.
The envelope describes one run and is printed whenever `--output json` is set; `atoma_runs`
is the history and exists only when a session file is written.

### Inference failures

A run that ends `failed` because inference did carries `inference_failure`, in the
envelope and in its `atoma_runs` record. No other ending has it in the record: not a
success, not a soft stop, not a loop-guard verdict, and not a setup error, which saves
no session at all.

```json
{ "ended_because": "failed",
  "inference_failure": { "kind": "transient", "code": 529, "type": "overloaded_error" } }
```

| `kind` | What the provider's structure said |
| --- | --- |
| `quota` | the allowance is used up: status or code 402, `insufficient_quota`, `billing_error`, `codex-acp`'s usage and spend limits, `agy`'s "Individual quota reached", ACP error `-32003` |
| `auth` | 401, 403, an authentication or permission error type, ACP error `-32000` |
| `transient` | 429, 502, 503, 504, 529, or a rate-limit or overload error type |
| `request` | 400, 404, 413, 422, or an invalid-request or unknown-model error type |
| `provider` | everything else: 500, a dropped connection, a blocked or contentless answer, and anything with no structure to read |

The rows are tried in this order, so a 429 naming `insufficient_quota` is `quota`.
`code` is the HTTP status, or the provider's numeric code where there is no status, and
`type` is the provider's own identifier; either is absent when there is none. Branch on
`kind` alone. A compaction summary that fails is not an inference failure here: the run
ends `context_limit`.

`atoma_runs` has no length limit.

## Machine-readable lines

Four lines go to the log (stderr) addressed to the environment rather than to a person.
Each is an `ATOMA_` name, a colon, then space-separated `key=value`, except
`ATOMA_COMPACTION`, which is a plain sentence:

```
ATOMA_TOKEN_USAGE: prompt=… completion=… total=… cached=… written=…
ATOMA_INFERENCE_USAGE: iteration=… prompt=… completion=… cached=… written=… request=…
ATOMA_INFERENCE_USAGE: iteration=… prompt=… completion=… cached=… written=… request=… kind=compaction
ATOMA_INFERENCE_USAGE: iteration=… prompt=… completion=… cached=… written=… request=unknown kind=acp_turn session_turn=…
ATOMA_CONFIG_FINDING: kind=dead_guard severity=warn server=files_ro pattern=files_ro__read tools=read,grep
ATOMA_LLM_ERROR: label=Anthropic code=free_rate_limited type=orcarouter_api_error
ATOMA_COMPACTION: 12 of 40 messages replaced by a summary
```

- `ATOMA_TOKEN_USAGE` is written once per completed run. `cached=` and `written=` say
  `unknown` when no inference reported one.
- `ATOMA_INFERENCE_USAGE` is written once per round trip; `request=` is the provider's
  own request id, or `unknown`.
  A CLI provider (ACP) writes one per turn with `kind=acp_turn`; `session_turn=` counts
  the turns of the current provider session from 1, so `session_turn=1` is a turn sent
  to a freshly started session (a cold cache), and `request=` is always `unknown`.
- `ATOMA_CONFIG_FINDING` is written once per tool-server configuration finding, fatal
  ones included (see `--fail-on-tool-findings` below).

**The fields are the contract and the sentence beside them is not.** Parse `kind=`,
`code=`, `severity=` and the fields beside them; never the English. Values are
percent-encoded where they would break the grammar: whitespace, `,` and `%` itself
(`src/infra/machine_line.rs`).

`ATOMA_LLM_ERROR` is written when a provider delivers an error **object** — under HTTP
200, or as a chunk in the middle of a stream. Its fields:

| Field | Meaning |
| --- | --- |
| `label` | Which call failed: `Anthropic`, `OpenAI Responses`, `LLM`. The only field that is Atoma's rather than the provider's. |
| `code` | The provider's `code`. Absent when the provider sent none, or an empty one. |
| `type` | The provider's `type`. Absent on the same terms. |

There is deliberately no table of what a `code` means: the same number is terminal for one
vendor and transient for another. Nothing in Atoma branches on these fields.

### `--fail-on-tool-findings`

Off by default. A finding is what Atoma notices when it asks each tool server what it has,
for example a guard pattern matching none of that server's tools. Some are fatal on their
own — two servers claiming one tool name — and stop the run whatever this flag says. With
the flag, any finding stops the run. For a pull-request gate, `atoma validate
--with-live-tools` is the better place.
