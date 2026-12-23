# Troubleshooting

Find the exit status or the message you saw, then read across: symptom, cause, what to do.
Message text is quoted from `src/`; `<…>` marks a value that varies. How a run executes
and ends is explained in [runtime.md](runtime.md).

## Start from the exit status

| Exit | Meaning | Where to look next |
| --- | --- | --- |
| `0` | The agent returned text, or a tool ended the session with `_meta.session_ends`. Both are successes, and the second prints no text. | — |
| `1` | A failure: the error message is on stderr (the log). With `--output json` the envelope has `ended_because: "failed"` when the run had started. | [Failures](#failures-exit-1) |
| `2` | A soft stop (`iterations`, `runtime`, `stopped`, `loop`, `context_limit`), **or** a command-line parsing error from clap. | [Soft stops](#soft-stops-exit-2) |

Status `2` cannot tell the soft stops apart. Read `ended_because` from the `--output json`
envelope, or from the last record of `atoma_runs` in the session file.

## Soft stops (exit 2)

The session is saved (when `--in-session` or `--out-session` is set) and resumable with
`--in-session`.

| Symptom | `ended_because` | Cause | What to do |
| --- | --- | --- | --- |
| `Inference loop exceeded maximum iterations (<N>)` | `iterations` | `--max-iterations` (or `max_iterations` in `atoma.toml`) was reached. | Resume with `--in-session`, raise the limit, or remove it. |
| `Inference loop exceeded its time limit (<N>s)` | `runtime` | `--max-runtime-secs` (or `max_runtime_secs`) was reached. | Resume with `--in-session`; raise the limit. If a CI job kills the run first, the session is lost, so set this below the job's timeout. |
| `Stop requested via <path>` | `stopped` | The file given to `--stop-file` exists. | Remove the file before resuming; a leftover file stops the next run on its first turn. |
| `Aborting: the last <N> tokens used only <M> distinct words (<P>%), and '<word>' alone appeared <K> times. This is a reasoning loop rather than an answer, and it would have run to the output ceiling.` | `loop` | The streamed answer's vocabulary collapsed and `--loop-retries` was not set. | Resume by hand, or pass `--loop-retries` to discard the looping completion and re-ask the turn. |
| `Session exceeded its context limit (<N> of <M> tokens) and could not be compacted; the session on disk is intact and resumable` | `context_limit` | The prompt passed the agent's `context_limit` and compaction was not possible (nothing older to summarize, the summary would still not fit, or the summarizing inference failed). | Raise `context_limit`, or compact the session yourself, then resume. |
| `the provider refused the prompt as too long: <provider's report>` | `context_limit` | The model refused the prompt, and either the session could not be compacted or it was refused again afterwards (often one very large tool result, which compaction keeps). | Resume with a model that has a larger window, or shorten the session by hand. Setting `context_limit` makes compaction start earlier. |
| Usage text, and exit 2, before anything runs | none | clap rejected the command line (unknown flag, missing value). | Run `atoma run --help`. There is no envelope and no `ended_because`. |

## Failures (exit 1)

### Setup, before the first turn

Nothing is written to the session file for these; an `--in-session` file is left as it was.

| Message | Cause | What to do |
| --- | --- | --- |
| `--profile requires an atoma.toml configuration file` | `--profile` was given but no `atoma.toml` was found in the current directory or an ancestor. | Run from under the directory holding `atoma.toml`, or drop `--profile` and pass explicit flags. |
| `Profile '<name>' not found in atoma.toml` | The profile name is not under `[profiles]`. | Check the spelling against `atoma.toml`. |
| `Unsupported output format: <value>. Valid values: text, json` | `--output` (or the configured output) is neither. | Use `text` or `json`. |
| `Failed to parse agent definition` (with `Could not find closing `---` for frontmatter in: "<path>"` or `Failed to parse YAML frontmatter in: "<path>"` beneath it) | The agent file is missing, not valid, or its frontmatter is malformed. With no `--agent-def` and no configured one, the path is `agent.md` in the current directory. | Fix the frontmatter, or pass `--agent-def`. `atoma validate --agent-def <file>` checks it without a run. |
| `Agent has mcp_servers configured but --tools-file was not specified` | The agent lists `mcp_servers` and no tools file was given. | Pass `--tools-file` (or set it in `atoma.toml`), or remove `mcp_servers` from the agent. |
| `mcp_servers '<name>': no server by that name. The tools file declares: <a, b>. (tools file: "<path>")` (or `…the tools file declares no servers at all.`) | An `mcp_servers` entry does not match a key in the tools file. | Make the names match exactly, then run `atoma validate --agent-def <file> --tools-file <file>`. |
| `Failed to read tools file: "<path>"` / `Failed to parse tools YAML: "<path>"` | The tools file is missing or not valid YAML. | Fix the path or the YAML. |
| `Hook script not found: '<resolved>' (resolved from '<script>')` | A hook path is relative and is resolved from the **tools file's** directory. | Fix the path in the tools file and make sure the script exists. |
| `Agent '<name>' listed in knows_about but its definition was not found at: "<path>"` | `knows_about` names an agent whose `<name>.md` is not beside the agent definition. | Add the file or remove the entry. |
| `Failed to read prompt file: "<path>"` | `--prompt-file` does not exist or is unreadable. | Fix the path. |
| `Failed to read template file: "<path>"` | `--template` does not exist or is unreadable. | Fix the path. |
| `Failed to parse session JSON: "<path>"` / `Failed to read session file: "<path>"` | The `--in-session` file exists but is not a session. (A file that does not exist is not an error: the run starts empty.) | Restore the file, or point `--in-session` at a new path. |
| `stdin did not close within 60s -- a writer is probably holding the pipe open. Failing the run rather than hanging before its first turn; pass the prompt with --prompt-file to avoid the pipe entirely.` | stdin is not a terminal and its writer kept the pipe open. A job runner that inherits an open stdin does this. | Pass `--prompt-file`, or close stdin (`< /dev/null`). |
| `<CREDENTIAL> is not set, and the <provider> provider authenticates with it. Set it … Or choose another provider with ATOMA_PROVIDER (one of: …).` | `ATOMA_PROVIDER` or the agent's `provider:` names a provider whose credential is missing. A CLI provider's message also offers signing in with its CLI. | Set the credential. See [providers.md](providers.md). |
| `No provider credential is set. Set one of <…>, or name a provider with ATOMA_PROVIDER (one of: <…>).` | No credential found, so no provider can be auto-selected. | Export one provider credential. |
| `More than one provider credential is set (<A, B>), so which one to use is not decided by the credentials. Name the provider with ATOMA_PROVIDER or the agent definition's `provider:` field, or remove the credentials this run should not use.` | Two credentials are present; Atoma refuses to pick. | Set `ATOMA_PROVIDER` or `provider:` in the agent, or unset one. |
| A fatal `ATOMA_CONFIG_FINDING:` line (e.g. `kind=duplicate_tool severity=error`) | Two servers claim one tool name, or another fatal tool-server finding. Fatal findings stop the run regardless of flags. | Rename or drop one server. |
| Any `ATOMA_CONFIG_FINDING:` line, run stops | `--fail-on-tool-findings` is set, so every finding stops the run. | Fix the finding, or drop the flag to log and continue. |

### Model and provider, during the run

The session is saved on these when a session file is configured.

| Message | Cause | What to do |
| --- | --- | --- |
| `LLM returned an empty response (finish_reason: stop) 3 times in a row` / `…(finish_reason: length) 3 times in a row` / `LLM returned an empty tool_calls array 3 times in a row` | The provider returned neither text nor tool calls three times consecutively. A `length` here means the model hit its output-token ceiling before producing anything, often a reasoning model spending its whole budget on thoughts. | Check provider and endpoint health; on OpenRouter, pin routing with `extra_body.provider`. For `length`, raise the output-token ceiling or shorten the request. |
| `LLM response was blocked by content filter` | The provider answered `content_filter`. | Change the prompt or the model; the run does not retry. |
| `LLM returned finish_reason 'tool_calls' but no tool_calls in message` | The provider reported tool calls and sent none. | Provider-side defect; retry, or route to another endpoint. |
| `No choices returned from LLM` | The response had an empty `choices` array. | As above. |
| `Failed to parse <label> response. The model may be unavailable or returning an unexpected format.` | The body did not match the expected shape. Truncated bodies are retried up to 3 attempts before this appears. | Verify the model is served in the format the configured provider expects at the configured base URL. |
| `the response stopped arriving before it finished: <cause>` (as the final error) | The stream was cut mid-answer 4 times in a row (the first 3 are re-asked, carrying the text that arrived). | Check the network and the endpoint; resume with `--in-session`. |
| One request takes far longer than expected | An upstream endpoint stalled; each attempt waits `ATOMA_LLM_TIMEOUT` (default 300 seconds). | Lower `ATOMA_LLM_TIMEOUT` to fail faster, and route away from the stalling endpoint. See [configuration.md](configuration.md). |
| `ATOMA_LLM_ERROR: label=… code=… type=…` in the log, then a failure | The provider delivered an error object, possibly in the middle of a stream (a rate limit hit halfway through an answer arrives this way). | Read `code` and `type` for the provider's own identifier. A provider's `Retry-After` of up to 120 seconds is obeyed before the run's own backoff. |

### Tools and the loop guard

| Message | Cause | What to do |
| --- | --- | --- |
| `Aborting after <3> identical failed calls to '<tool>' with arguments <…> (tool call <N> of this run). Change the tool or arguments before retrying.` (`rule: identical_failures`) | The same call failed 3 times in a row. A `before_tool` hook refusal repeats identically, so an agent ignoring one ends here. | Read `last_error` in `loop_abort`; fix the cause of the failure. |
| `Aborting: '<tool>' was called <4> times in a row with the same arguments <…> (…) and returned the same answer every time. Nothing was learned; the run is going round.` (`rule: identical_answers`) | The same call returned the same bytes 4 times in a row. If `capped` is true, the answer was truncated by the output cap and the same call cannot return what was cut. | Have the agent read a narrower range; or resume with a prompt that says what it already read. |
| `Aborting: the last <4> calls repeat a cycle of earlier ones, ending at '<tool>' …` (`rule: cycle`) | Calls A, B, A, B … each differ from the previous but repeat. | Resume with a changed instruction. |
| `Aborting: '<tool>' was called <20> times in a row with the same arguments <…>, whatever it answered. The run is going round.` (`rule: identical_calls`) | The same call 20 times in a row, whatever it answered (a polled value that changes every time is not progress). | Give the agent a different way to wait or to check. |
| `Aborting: the last <8> calls returned nothing at all, most recently '<tool>' …` (`rule: empty_results`) | Eight calls in a row returned nothing. | Check that the thing searched for exists where the agent is looking. |

All five end the run as `failed`, exit 1, with the verdict in `loop_abort`. Passing
`--loop-retries` gives a run one recovery note before the guard stops it for good.

| Message (as a tool result, not an exit) | Cause | What to do |
| --- | --- | --- |
| `Invalid JSON arguments for tool '<name>': <error>` followed by `Raw: <…>` | The model wrote tool arguments that are not JSON. The call is not dispatched, and the model sees this as the result. | None needed unless it repeats; a repeat feeds the loop guard as a failure. |
| `Error: <message>` | A dispatched tool call failed. | Read the message; it is the server's. |
| `No skill is called '<name>'. The ones that exist are: <a, b>.` | `load_skill` was given a name that is not in the catalog. | Use one of the names listed. See [skills.md](skills.md). |
| A skill name called as if it were a tool | Skills are loaded with `load_skill`, not called by name. | The error names the tool that loads it. |

## Resuming after a stop or failure

1. Check the run's own account: `ended_because` in the envelope, or the last entry of
   `atoma_runs` in the session file.
2. Fix what it names: remove a stop file, raise a ceiling, change the prompt.
3. Run again with `--in-session <same file>`. Atoma rebuilds the system prompt, keeps the
   history, and appends the new run to `atoma_runs`.
