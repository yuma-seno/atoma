def sub(p, old, new):
    s = open(p, encoding='utf-8').read()
    assert s.count(old) == 1, (p, old)
    open(p, 'w', encoding='utf-8').write(s.replace(old, new))
p='docs/runtime.md'
sub(p, '''    C -- no --> E["Send session messages<br/>to the provider (streamed)"]
    E --> F''', '''    C -- no --> E["Send session messages<br/>to the provider (streamed)"]
    E --> T{"Refused as<br/>too long?"}
    T -- "yes, first time this turn" --> D2["Compact the session"]
    D2 -- ok --> E
    D2 -- "could not compact" --> S
    T -- "yes, again" --> S
    T -- no --> F''')
sub(p, '''Two further soft stops are not flags:''', '''Two further soft stops are not flags:''')
sub(p, '''"context_limit"`, exit 2).

### The loop guard''', '''"context_limit"`, exit 2).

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

### The loop guard''')
sub(p, '''| `context_limit` | The session exceeded `context_limit` and could not be compacted. | `2` |''', '''| `context_limit` | The session exceeded `context_limit`, or the provider refused the prompt as too long, and compaction did not solve it. | `2` |''')
p='docs/troubleshooting.md'
sub(p, '''| Usage text, and exit 2, before anything runs |''', '''| `the provider refused the prompt as too long: <provider's report>` | `context_limit` | The model refused the prompt, and either the session could not be compacted or it was refused again afterwards (often one very large tool result, which compaction keeps). | Resume with a model that has a larger window, or shorten the session by hand. Setting `context_limit` makes compaction start earlier. |
| Usage text, and exit 2, before anything runs |''')
p='docs/agents.md'
sub(p, 'when absent there is no compaction. |', 'when absent there is no compaction, except after the provider refuses a prompt as too long ([runtime.md](runtime.md#context-limit)). |')
