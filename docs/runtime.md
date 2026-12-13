# Runtime

This page explains how `atoma run` executes, stores context, and exits.

## Inference loop

Per iteration, Atoma:

1. sends current session messages to the selected provider
2. reads the first choice
3. if `tool_calls` are present, executes them together -- see
   [A turn's calls run together](#a-turns-calls-run-together)
4. appends assistant/tool messages to session
5. repeats until a final completion condition is reached

Completion handling:

- `stop` or `end_turn`: successful completion
- `length`: returns truncated text with completion reason `length`; with no text at all it
  is a contentless completion (see below)
- `content_filter`: run fails
- unknown finish reason: run fails

Every assistant message a run adds carries the provider's reason for it as
`finish_reason` — `stop`, `length`, `content_filter` or `tool_calls`. It is how a session
read afterwards says why each turn ended, including the turns whose ending no longer shows
in the text. The field is Atoma's own and is stripped before the request goes out.

## Contentless completions

A completion carrying neither text nor tool calls is not an answer: there is nothing in it
to append to the session for the model to have said or done. It is re-requested with a note
in the session saying the previous attempt returned nothing, the shape the dropped-stream
and repetition re-asks already use, so a turn that stumbled and recovered is visible rather
than looking like it never happened.

This is bounded: after 2 consecutive contentless completions the run fails, naming the
last attempt's finish reason. The bound covers all three shapes — an empty `tool_calls`
array, `stop`/`end_turn` with empty text, and `length` with nothing returned. Any
productive completion resets the counter. A `length` completion that *carried* text is a
partial answer, not a contentless one, and still ends the run as `completed` with
completion reason `length`.

For transport-level failures and the request timeout, see
[configuration.md](configuration.md).

## Where a run stops

A run has no ceiling unless the caller asks for one. It ends when the agent says it
is finished, when a tool asks for the session to end, or when the loop is detected to
be broken -- the same tool call failing identically three times in a row.

No default ceiling, because the only one available to a default is a count of turns,
and a count of turns is a proxy for "this run has stopped getting anywhere" that is
wrong in both directions. Measured in one repository: a task finished in 17 tool
calls, and the same task framed thirteen times larger was cut off at 200 turns having
made 169 distinct searches and repeated only 6 -- working, and stopped for it.

Three opt-in stops exist for callers who need one:

| Flag | Meaning |
| --- | --- |
| `--max-runtime-secs N` | Stop after N seconds of wall clock. |
| `--max-iterations N` | Stop after N turns. |
| `--stop-file FILE` | Stop once FILE exists. |

The two ceilings can also be set as `max_runtime_secs` or `max_iterations` under
`[defaults]` or a profile in `atoma.toml`, though a runtime limit usually belongs on
the command line: it describes the circumstances of one invocation, not the agent.
`--stop-file` has no configuration key at all — a path fixed in a config file is a
path that may already exist when a run starts, which would stop every run on its
first turn.

None of the three is a failure. Atoma checks all of them between exchanges, where the
conversation is whole and every tool call has its result, saves the session, returns
the corresponding error, and the CLI exits with status 2. The session is resumable
with `--in-session`.

All three share that status, so it cannot say which of them happened. Which one it was
is in `ended_because`, in the `--output json` envelope and in the session's `atoma_runs`
— see [Output modes and exit behavior](#output-modes-and-exit-behavior).

`--max-runtime-secs` is the one to reach for under a CI job with its own timeout. Set
it below that timeout: a run that is killed by the job never reaches the step that
saves the session, so its work is gone rather than resumable.

`--stop-file` is for a caller that has to be able to change its mind — a person
watching a run go the wrong way, an hour before any budget would notice. Nothing
polls it for you: the caller creates the file when it decides, from wherever it is.

A file rather than a signal, for the same reason the ceilings are checked where they
are. `SIGTERM` arrives in the middle of a request; the file is read at the top of a
turn. And what needs to reach a running agent usually comes from another machine,
where a signal cannot go and a shared path or a small poller can.

## Tool history and `session_ends`

Tool calls are persisted as ordinary conversation history:

- assistant message with `tool_calls`
- tool messages with `tool_call_id`

If any tool returns `_meta.session_ends: true`, runtime ends the loop cleanly and returns `SessionEnded`.

On an external CLI provider (`claude-code`) the tools run in the CLI's own loop instead,
so the declaration is detected there and reported on the completion; the run still ends the
same way, and the text the model wrote afterwards is not its answer. See
[configuration.md](configuration.md#provider-selection).

In this path:

- session can still be saved
- no assistant text response is printed
- process exits successfully
- with `--output json`, the envelope is printed like any other ending, with `response`
  and `finish_reason` as `null` and `ended_because` as `completed` — this is how a run
  that finished by opening a pull request ends, and it is a success

### Who can see `_meta`

`_meta` rides on the tool server's MCP response, so a loop has it only if it reads that
response. Atoma's own loop does (`src/infra/mcp.rs`). On `claude-code`, `antigravity` and
`codex` the CLI owns the loop and calls the server itself, so what reaches atoma is whatever
that CLI hands its hook — and one of them already carries the result: `codex`'s `PostToolUse`
event has the MCP call response as `tool_response`, and `src/infra/codex_hooks.rs` reads
`_meta.session_ends` out of it ("A tool that ends the session" in
[Configuration](configuration.md)). `antigravity` has no such reader today: its `PostToolUse`
gives the hook only the text output of the call, so there is nothing in the payload a reader
could hold.

For `antigravity`, the hooks documentation gives `PostToolUse` a `result` that is "the text
output of the tool call" and no field for the response's `_meta`, so nothing in that contract
lets a server end an `agy` run. Whether a CLI version sends more than its documentation says
is measured rather than assumed: `scripts/antigravity-hook-meta-probe.py` starts a stub MCP
server whose result carries `_meta` with `session_ends` next to a random marker, captures the
`PostToolUse` payload, and reports which marker arrived and where — nowhere, inside `result`'s
text, or at a path of its own, which is the same field `codex` delivers as `tool_response`. It
writes only into a throwaway workspace below `$TMPDIR` and needs a machine with a signed-in
`agy`; `setup`, `report` and `selftest` are the commands a person runs.

## A turn's calls run together

The calls one model turn asks for are dispatched before any of them is awaited, so calls
to different servers overlap. Calls to the **same** server queue on that server's
connection, which answers one request at a time — that is a property of the connection,
not a policy.

One consequence: the loop guard judges a turn's calls in order once their results are in,
so a verdict on the third of four calls does not stop the fourth from running — it was
dispatched at the same moment. The verdict still stops the run, or buys it its one
recovery note, before the model is asked anything else.

## Where the loop guard sees the calls

The loop guard (#35) judges a sequence of tool calls. On the providers atoma drives itself
that sequence is atoma's: every call passes through `execute_tool_calls`. On a provider
whose CLI owns the agent loop atoma never sees the call, so each CLI adapter reads the
progress its CLI reports into the **same** tracker and the same signature — `claude-code`
from the `assistant`/`user` event pairs that carry each call and its result, `codex` from
the `item.completed` events that are calls (`mcp_tool_call`, `command_execution`,
`file_change`, `web_search`). The thresholds, the recovery note and the stop are shared, so
a CLI run caught going round is caught the same way and stopped by the same rules, and
`loop_abort` and `loop_recoveries` mean the same thing on both.

`antigravity` is not covered, because nothing it reports can be measured here: the envelope
this provider reads (`--output-format json`) carries no tool calls at all, its stream format
has never been recorded in this repository, and a `PostToolUse` payload has no field for a
call's arguments — a signature built from it would be the tool's name alone, which four
different reads of four different files would produce as well. The module doc in
`src/infra/llm/antigravity.rs` says what would have to be measured before it can be.

## Session semantics

`--in-session`:

- if file exists, load JSON session
- if not, start with empty session

`--out-session`:

- when set, save final session there
- when omitted but `--in-session` is set, save back to `--in-session`

System message behavior:

- Atoma rebuilds system prompt each run
- existing `system` messages are removed and replaced

Prompt source behavior:

- `--prompt-file` has priority
- otherwise stdin is read when piped, and that read is bounded: a writer that keeps the
  pipe open fails the run after 60 seconds, with the session left as it was read, instead
  of waiting for a close that never comes
- otherwise run continues with existing session only

## Output modes and exit behavior

`--output text` (default):

- prints the final assistant text, and nothing else
- prints nothing at all when a tool ended the session, when a ceiling or a stop file
  ended the run, or when the run failed

`--output json` prints one envelope on stdout on **every** exit path: a completion, a
session a tool ended, each of the three deliberate stops, and a failure. The key set is
the same on all of them, so a caller does not have to know which happened before it can
read an answer.

| Field | Type | Meaning |
| --- | --- | --- |
| `response` | string \| null | Final assistant text. `null` on every ending that has none — a session a tool ended, a deliberate stop, a failure. |
| `finish_reason` | `stop` \| `length` \| null | Why the model stopped. `null` wherever `response` is. |
| `usage.prompt_tokens` | number | Summed over the inferences this run made, a compaction's summarizing inference included. Partial on a run that did not finish, which is what that run actually spent. |
| `usage.completion_tokens` | number | As above. |
| `usage.total_tokens` | number | As above. |
| `usage.cached_prompt_tokens` | number \| null | How much of the prompt the provider served from its cache. `null` means no inference reported one, which is not the same as zero and must not be read as a cache that did nothing. |
| `usage.written_prompt_tokens` | number \| null | How much of the prompt the provider wrote into its cache. `null` on the same terms. |
| `session_path` | string \| null | Where the session was written, when `--in-session` or `--out-session` asked for one. |
| `ended_because` | string | Why the run ended: one of the five words below. |
| `loop_abort` | object \| null | The loop guard's verdict, `null` when the guard did not stop this run. `rule` is `identical_failures`, `identical_answers`, `cycle` or `empty_results`; `tool` and `arguments` name the call that repeated (`arguments` shortened, with the real size when it was cut); `count` is how many calls the rule counted; `call` is which tool call of the run the verdict was reached on, counting from 1; `capped` says the repeated answer was itself truncated by the output cap, so the same call cannot return what was cut; `last_error` carries the error text for `identical_failures`. |
| `loop_recoveries` | number | How many loop-guard recovery notes this run was handed. At most one per run, and only under `--loop-retries`: the run is told what it is repeating and what to do instead, and continues. Zero on a run the guard did not catch and on one it stopped without offering a note; a run that was caught, told, and went on reports `1` here and `null` in `loop_abort`. |
| `seconds` | number | Wall clock for the whole run, including parsing the agent definition and starting every tool server. |
| `iterations` | number | Round trips the inference loop made. Counted as each response arrives, so a contentless completion that was re-requested counts — it was waited on and it was billed. A compaction's summarizing inference is a round trip in `usage` but not in this count: it is not a turn of the conversation. |

`ended_because` is the entire vocabulary:

| Word | Meaning | Exit |
| --- | --- | --- |
| `completed` | The agent returned text, or a tool ended the session with `_meta.session_ends`. Both are successes. | `0` |
| `iterations` | `--max-iterations` was reached. | `2` |
| `runtime` | `--max-runtime-secs` was reached. | `2` |
| `stopped` | The path given to `--stop-file` existed. | `2` |
| `failed` | Anything else: the provider, a tool, a loop cut short for repeating itself, a provider that kept returning contentless completions. | non-zero error |

Read `ended_because`, not the exit status. The three deliberate stops share `2` with each
other and with clap's own argument-parsing error, so the status cannot tell them apart
and no further statuses are being added: a number has too little room to say which
ceiling was hit, while the word says it exactly.

The same five words, with `seconds` and `iterations`, are also appended to the session
file as `atoma_runs` — one record per run, so a resumed session carries the history of
every run that touched it. A run the loop guard stopped carries the same `loop_abort`
object there, so the file says what the run was repeating and not only that it stopped;
a run it caught and recovered carries `loop_recoveries: 1` instead, which is the pair a
reader counts to see whether the note avoided an abort or merely preceded one. Both are built from the same measurements. The difference is
that the envelope describes one run and is always printed, while `atoma_runs` is the
history and exists only when `--in-session` or `--out-session` asked for a file.

The two stderr log lines are unchanged and still carry the same numbers for callers that
grep: `ATOMA_TOKEN_USAGE` once per run, `ATOMA_INFERENCE_USAGE` once per round trip. A
compaction's summarizing inference is a round trip, so it writes an
`ATOMA_INFERENCE_USAGE` line too, with an extra `kind=compaction` field. They are no
longer the only place the cache counts exist.

## Machine-readable lines

Three lines are addressed to the environment rather than to a person. Each is an `ATOMA_`
name, a colon, then space-separated `key=value`:

```
ATOMA_TOKEN_USAGE: prompt=… completion=… total=… cached=… written=…
ATOMA_INFERENCE_USAGE: iteration=… prompt=… completion=… cached=… written=… request=…
ATOMA_INFERENCE_USAGE: iteration=… prompt=… completion=… cached=… written=… request=… kind=compaction
ATOMA_CONFIG_FINDING: kind=dead_guard severity=warn server=files_ro pattern=files_ro__read tools=read,grep
ATOMA_LLM_ERROR: label=Anthropic code=free_rate_limited type=orcarouter_api_error
```

**The fields are the contract and the sentence beside them is not.** Parse `kind=`,
`code=`, `severity=` and the fields beside them; never the English. A caller that greps
the prose is a caller whose tooling atoma breaks by rewording a warning, which is why
these lines carry fields and no sentence at all — the paragraph that a person reads is a
separate, neighbouring log line.

`ATOMA_LLM_ERROR` is written when a provider delivers an error **object** — under HTTP
200, or as a chunk in the middle of a stream, which is where a rate limit hit halfway
through an answer arrives, since the status was already sent when the stream opened. Its
fields are:

| Field | Meaning |
| --- | --- |
| `label` | Which call failed: `Anthropic`, `OpenAI Responses`, `LLM`. The only field that is atoma's rather than the provider's. |
| `code` | The provider's `code` — an identifier, unlike the message, which is prose and is localized by at least one provider here. Absent when the provider sent none, including when it sent an empty one. |
| `type` | The provider's `type`. Absent on the same terms. |

There is deliberately no table of what a `code` means. The same number is terminal for one
vendor and transient for another, and the codes arrive as strings here and integers there;
collecting the values from real runs is what decides whether a table is worth having.
Nothing in atoma branches on these fields yet — they are logged so that they can be.

The same run also carries what `atoma` did about it. Every provider that says *when* to
come back gets obeyed: a `Retry-After` in seconds is honoured up to two minutes, and only
where the provider sent none does the run fall back to its own backoff. The retry line
says which of the two it used.

## Troubleshooting

| Symptom | Likely cause | Recovery action |
| --- | --- | --- |
| `--profile requires an atoma.toml` | Profile requested without config discovery | Run from a directory under your `atoma.toml`, or pass explicit CLI flags |
| `Agent has mcp_servers configured but --tools-file was not specified` | Agent requests MCP servers and no tools file was given | Pass `--tools-file` or remove `mcp_servers` from agent |
| `Tool 'X' not found in tools file` | Agent `mcp_servers` and tools YAML keys do not match | Align names exactly and re-run `atoma validate` |
| Hook script not found | Relative hook path cannot be resolved from tools file directory | Fix path in `tools.yaml` and ensure file exists |
| `Unknown skill` from `load_skill` | Skill name not present in loaded catalog | Use one of the names listed in `AVAILABLE_SKILLS` |
| `LLM returned an empty response (finish_reason: X) ... times in a row` | Provider kept returning contentless completions. A `length` here means the model hit its output-token ceiling before producing anything — often a reasoning model spending the whole budget on thoughts | Check provider/endpoint health; on OpenRouter, pin routing with `extra_body.provider`. If the reason is `length`, raise the output-token ceiling or shorten the request |
| `Failed to parse ... response` | Body did not match the expected shape (truncated bodies are retried automatically) | Verify the model is served in an OpenAI-compatible format at the configured base URL |
| Single request takes far longer than expected | Upstream endpoint stalled; each attempt waits `ATOMA_LLM_TIMEOUT` | Lower `ATOMA_LLM_TIMEOUT` to fail faster, and route away from the stalling endpoint |
