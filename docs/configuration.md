# Configuration

Atoma resolves runtime settings from CLI flags, `atoma.toml`, and hard defaults.

## Generate `atoma.toml`

```bash
atoma init > atoma.toml
```

If you are running from source:

```bash
cargo run -- init > atoma.toml
```

Atoma discovers `atoma.toml` from the current directory upward through ancestor directories.

## Precedence rules

Run settings precedence (high to low):

1. CLI argument
2. selected profile in `atoma.toml`
3. `[defaults]` in `atoma.toml`
4. hard-coded default

Environment variable values loaded from config follow:

1. existing process environment
2. `[profile.<name>.env]`
3. top-level `[env]`

At runtime, config-defined env values are only injected when that key is not already set in the process.

## What a tool server does not inherit

A tool server atoma starts inherits this process's environment **minus the names atoma
treats as credentials**. It is not `env_clear()`: a server needs `PATH` to find its
interpreter and `HOME` for its caches, and an allowlist of what a runtime needs is
wrong the first time somebody adds a server written in another language.

Two things make up that list, and neither is written out by hand:

1. **Every provider credential this build knows** — including the names a provider
   only falls back to, such as `GITHUB_TOKEN` and `GH_TOKEN` for `github-copilot`.
   Adding a provider covers its names automatically, and the list is the whole
   provider table rather than the provider this run resolved to, so a name is
   stripped whichever provider is in use.
2. **Whatever `protect_env` names.** atoma cannot know your secrets — GitLab's
   `CI_JOB_TOKEN`, a Slack bot token, an in-house credential named after an in-house
   system — so it takes them as values instead of guessing:

```toml
protect_env = ["CI_JOB_TOKEN", "SLACK_BOT_TOKEN"]
```

The key is **top-level**, above any `[table]` header. A bare key written below one
belongs to that table and would do nothing. It is deliberately not per-profile: a
name protected under one profile and inherited under another is the kind of
difference nobody notices until it has leaked, so this is a floor for the whole
project rather than a run setting.

The removal happens before a server's own `env` is applied, so a server that
legitimately needs one of them names it in its own `env` in the tools file and gets
it back — for that one server and no other. See
[tools-and-skills.md](tools-and-skills.md).

In `--credentials-file` mode this is mostly moot, because none of these are in
atoma's environment to begin with. It earns its place when atoma is run by hand with
the secrets exported.

## Provider selection

Provider resolution order:

1. `provider:` in agent frontmatter
2. `ATOMA_PROVIDER` environment variable
3. auto-detection

One provider, one credential, one endpoint, and one variable that moves it:

| Provider | Credential | Endpoint | Override |
| --- | --- | --- | --- |
| `openai` | `OPENAI_API_KEY` | `https://api.openai.com/v1` | `OPENAI_BASE_URL` |
| `openai-responses` | `OPENAI_API_KEY` | `https://api.openai.com/v1` | `OPENAI_BASE_URL` |
| `openrouter` | `OPENROUTER_API_KEY` | `https://openrouter.ai/api/v1` | `OPENROUTER_BASE_URL` |
| `openrouter-responses` | `OPENROUTER_API_KEY` | `https://openrouter.ai/api/v1` | `OPENROUTER_BASE_URL` |
| `orcarouter` | `ORCAROUTER_API_KEY` | `https://api.orcarouter.ai/v1` | `ORCAROUTER_BASE_URL` |
| `orcarouter-responses` | `ORCAROUTER_API_KEY` | `https://api.orcarouter.ai/v1` | `ORCAROUTER_BASE_URL` |
| `anthropic` | `ANTHROPIC_API_KEY` | `https://api.anthropic.com` | `ANTHROPIC_BASE_URL` |
| `github-copilot` | `ATOMA_COPILOT_TOKEN` | `https://api.githubcopilot.com` | `COPILOT_BASE_URL` |
| `claude-code` | `CLAUDE_CODE_OAUTH_TOKEN` | `/usr/local/bin/claude` (a subprocess) | `ATOMA_CLAUDE_BIN` |
| `antigravity` | `ANTIGRAVITY_OAUTH_TOKEN_FILE` | `/usr/local/bin/agy` (a subprocess) | `ATOMA_ANTIGRAVITY_BIN` |
| `codex` | `CODEX_API_KEY` | `/usr/local/bin/codex` (a subprocess) | `ATOMA_CODEX_BIN` |

`openai` and `openai-responses` are one vendor reached two ways — chat completions
and the Responses API — so they share a credential and an endpoint. That pair is also
how to reach a provider with no row of its own: point `OPENAI_BASE_URL` at anything
that speaks either dialect. What you give up by doing that instead of using a named
provider is that the run's log says `openai`, so where it went is only visible in the
environment.

Each router serves both dialects, so each combination has a name. That is what puts
the destination in a run's log: `openai-responses` with `OPENAI_BASE_URL` pointed at a
router logs `openai-responses`, and only the environment says where it went.

**Auto-detection is by credential.** Exactly one present selects that provider; two
present is an error naming both, because which to use is not something the
credentials decide — name it with `ATOMA_PROVIDER` or the agent's `provider:`, or
remove the one this run should not use. When a credential serves more than one row — a
vendor reached by two dialects — the chat-completions one wins, and the Responses one
has to be asked for by name.

`github-copilot` also accepts `GITHUB_TOKEN` or `GH_TOKEN`, and those deliberately
take no part in auto-detection: a run that talks to GitHub has one anyway, so
detecting Copilot from them would make every such run ambiguous. Select
`github-copilot` explicitly to use them.

`claude-code` is Claude Code's CLI run as a subprocess — one `claude -p` process per
completion — rather than an endpoint. Its credential is `CLAUDE_CODE_OAUTH_TOKEN`, the
subscription token the CLI reads, so a run holding only that token resolves to it. It
never reads `ANTHROPIC_API_KEY`: an API key is `anthropic`'s credential, and a run that
should pay per token selects that provider instead. A run holding both credentials is
the ambiguity auto-detection refuses, so name the one it should use with `provider:
claude-code` or `ATOMA_PROVIDER=claude-code`. Set `ATOMA_CLAUDE_BIN` if the binary is
not at `/usr/local/bin/claude`. A definition that selects this provider may set neither
`extra_body` nor `extra_headers`: a subprocess has no request body to merge into and no
header set to add to, so `atoma validate` refuses both rather than letting them be
ignored.

**Images a tool returns, on a CLI provider.** On a provider that runs its own agent loop
(`claude-code`, `codex`, `antigravity`), a tool server's picture reaches the model through
the CLI, and atoma never sees it: the result goes server → CLI → model, so the gate that
withholds a picture from a `vision: false` agent — applied where messages leave atoma, see
the runner — cannot be placed on this path. Neither CLI's configuration offers a way to
refuse image content from an MCP tool, so a run whose tools file includes a server that
returns pictures should either set `vision: true` or drop that server from a text-only
agent's tools file. What the gate still covers, on every provider, is a picture that
arrives in the conversation itself — a caller's pasted screenshot, or any other image
written into a message atoma holds — and the tools file, not atoma, is the boundary for
the rest. This is a documented limit rather than a gap someone forgot: the alternative
was for atoma to proxy every tool call the CLI makes, which would give up the whole point
of running the CLI's loop.

**Tools.** The CLI runs Claude Code's own agent loop, so it offers the tools and
executes the calls; what atoma can tell it is where the servers are. Atoma writes the
servers it resolved from the tools file into the JSON that `--mcp-config` names, and
passes `--strict-mcp-config` so that `.mcp.json` in the working directory,
`~/.claude.json` and any plugin are not loaded on top of them — a run's tools are the
ones its tools file declares. `--tools ""` turns the CLI's built-in tools off; without
it a `--permission-mode bypassPermissions` process would answer with Bash, Read and
WebFetch, including on whatever content the run was given. That flag cannot remove
`EndConversation` while an MCP tool remains, and it is accepted: it can only end the
conversation. `--permission-mode bypassPermissions` is also what lets the MCP tools run
without a permission prompt.

Three things follow from who does the work, and they are worth knowing before an agent
definition relies on this provider:

1. **The skill loader arrives as a server of atoma's own.** `load_skill` used to be the
   one tool a `claude-code` run could not have: atoma answered it in-process and the CLI
   can only call a tool a server offers. A run given a skills directory now has atoma
   start itself — `atoma skill-server --skills-dir <dir>`, written into `--mcp-config`
   beside the run's other servers — so Claude Code advertises it as
   `mcp__atoma_skills__load_skill`, and the system prompt names that spelling instead of
   `load_skill`. The server reads the same directory the run loaded and holds no
   credential. A run given no skills directory has nothing to serve, so no entry is
   written and the loader is named in the provider's one warning about tools the CLI cannot
   be given.
2. **A tool server is started by the CLI, not by atoma.** What it inherits is decided
   there, and atoma's rule that a server receives only the credentials its entry names
   (above) is a property of atoma's own `spawn_process`, which is not on this path.
3. **A server with `unprefixed` is reached as `mcp__<server>__<tool>`.** Claude Code
   names every MCP tool after the server it came from, and nothing on its side removes
   that prefix — so the bare `read`/`grep`/`bash` names that setting buys elsewhere are
   not what the model sees here.

A tool server atoma starts and then speaks HTTP to is refused for this provider: the
CLI can start a command and speak stdio to it, or connect to a url, not both, and
writing one of the two would be a server whose transport was silently lost.

**Per-server settings.** `request_timeout_secs` becomes the MCP entry's `timeout`, in
milliseconds. It is the nearest thing rather than the same thing: Claude Code applies
that clock to one tool call, where atoma applies it to every request to the server.
Nothing else in a server's entry carries, and the difference is worth knowing before
debugging a run that looks like it ignored a setting:

- `max_output_chars` still has no per-server counterpart: Claude Code's MCP entries take
  no output budget, and a result reaches the model as the server sent it. What atoma can
  say, it says in its own terms below the tool list — see the hooks section — but the
  result itself is the CLI's. A third-party server that returns a megabyte in one call
  spends it here in one message, and the lever for that is the server's own setting, not
  atoma's.
- `guess_severity_from_output` does nothing, because the server's log lines are read by
  the CLI rather than by atoma.
- `before_compaction` does not run: the CLI compacts its own context, and the session the
  archive would copy is not atoma's.

**Hooks.** A call the CLI makes never passes through atoma, so atoma's hook engine is not
on this path. The hooks are carried into the CLI's own instead, through a generated
`settings.json` passed with `--settings`: `tool_denylist`, `tool_allowlist` and
`before_tool` become `PreToolUse`, `after_tool` becomes `PostToolUse`, and each handler is
held to one server's tools (`mcp__<server>__.*`). The handler is `atoma claude-hook`, which
translates the CLI's event into atoma's hook contract, runs the same scripts, and answers
with `permissionDecision`. The order and the directions are the ones
[tools-and-skills.md](tools-and-skills.md#hooks-and-failure-behavior) documents: denylist
before allowlist before `before_tool`, and a before hook that cannot answer refuses the
call where an after hook that cannot answer only costs its notice. Every server gets a
`PostToolUse` handler whether or not its section declares anything, because that handler
is also where a tool ending the run is seen — see `session_ends` below.

**`session_ends`.** A tool that ends the session says so with
`_meta.session_ends: true` on its MCP result. The built-in loop reads it off the result it
executed; here the CLI executed the call, so the declaration never reaches atoma, and the
CLI is the only party holding it. The `PostToolUse` handler therefore looks for it — in
`_meta`, in `structuredContent`, and anywhere else in the tool's response, including a
response that arrived as serialized JSON — and records what it found in a marker file.
After the child exits, this provider reads that marker: when it is set, the text the model
wrote after the tool call is dropped rather than returned, and the run ends as
`SessionEnded`, exactly as a tool atoma executed itself would have ended it. The marker is
cleared before every completion, so a turn that declares nothing answers as it always did,
and a run whose tools never declare an ending is unaffected. Which path detected it is in
the marker and in the log line, because whether Claude Code forwards an MCP result's
metadata to a `PostToolUse` hook is its own decision and not something atoma can pin —
`_meta` and `structuredContent` are both searched, and the one that was found is named.

A list of tool names that would end a run when called was considered and left out: the
tools that declare this do it conditionally — atomaton's `create_pr` answers
`meta: validationDispatched ? { session_ends: true } : {}` — so a name would end runs that
were still going.

Two differences are worth knowing. Atoma hides a denied tool from the model at
registration, while the CLI is told about every tool its server advertises and refuses the
call, so the model can see, and try, a tool that will be refused. And a hook that reads
`payload.agent` gets `""`: the CLI names an agent only for a subagent, and this provider
starts none, so the field arrives empty where atoma's own path would have named the agent
running.

`antigravity` is Google Antigravity's CLI (`agy`) run the same way — one `agy -p` process
per completion — and its credential is `ANTIGRAVITY_OAUTH_TOKEN_FILE`: the *contents* of the
OAuth token file an interactive `agy login` writes under
`~/.gemini/antigravity-cli/`, because that is what a repository secret can hold and what a
person copies out of the file. A login writes one of two shapes — `antigravity-oauth-token`,
or the pair `antigravity-oauth-token-unified` and `antigravity-oauth-token-unified-session` —
and the secret carries contents rather than the name of the file they came out of, so the
run writes the credential under every one of those names: each version of the CLI then finds
it under the name its own login used. The second half of the pair is a second variable,
`ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE`, and it may be absent or empty — GitHub cannot store
an empty secret, and that file was empty on the machine the shape was measured on. It never
reads `GEMINI_API_KEY` and never falls back to ADC: the first bills a Gemini Developer API
account and the second a Google Cloud project, and neither is the subscription a run
selects this provider to spend. For the same reason both are *removed* from the CLI's
environment — a key exported in the run's shell cannot silently become the account that
pays. Set `ATOMA_ANTIGRAVITY_BIN` if the binary is not at `/usr/local/bin/agy`, and
`ATOMA_ANTIGRAVITY_EFFORT` (`low`, `medium`, `high`, `xhigh` or `max`) to pin a reasoning
effort. A definition that selects this provider may set neither `extra_body` nor
`extra_headers`, for the reason given for `claude-code`.

**The CLI runs under its own `~`.** `HOME` is pointed at
`<session directory>/antigravity/home`, so everything `agy` reads or writes through `~` is
this run's: the token files, its `settings.json`, its global `mcp_config.json`, and the
conversations a resumed turn continues. Every run has a home; one with no session file
gets a private directory for the completion, because there is nowhere its state could
travel from. The settings, the MCP config and the token files are written before each
completion and removed after it, so no credential outlives the turn. That is also the answer to which
configuration sources are excluded: the home holds only what this provider wrote, so there
is no global MCP config, `settings.json` or saved conversation to inherit. What `HOME`
cannot exclude is the platform keyring, which lives outside `~`: a headless runner has no
signed-in profile there, a developer's machine may, and whether
`AGY_CLI_FORCE_FILE_TOKEN_STORAGE=1` keeps agy off the keyring in that case is a check
against a real token. The exception is the workspace's
own `<repository>/.agents/mcp_config.json`, which the CLI documents and loads for its
workspace: no flag turns it off, and a repository that carries one adds servers to the run.

**Tools and permissions.** The CLI runs its own agent loop, so what atoma supplies is
where the servers are. The servers it resolved from the tools file are written into
`~/.gemini/config/mcp_config.json` — `command`/`args`/`env` for a server the CLI starts,
`serverUrl`/`headers` for one already running — and `settings.json` grants exactly those
servers with `mcp(<server>/*)` permission rules. `--dangerously-skip-permissions` is not
used, and neither is the CLI's `auto` mode left alone: `settings.json` pins
`"agentMode": ""`, the mode where an action that needs approval asks, so the CLI's own
`run_command` and `write_to_file` cannot act on the checkout. Its `toolPermission` key is
left at the `request-review` default for the same reason — the home is empty, so the
default is in force, and the other values either approve everything or grant sandboxed
commands nobody declared. Headless, an action that cannot get approval is *soft-denied*:
the run continues, prints a notice to stderr and exits 0, so a `SUCCESS` answer with no
text is treated as an error here rather than as an empty answer, and a good answer that
came with stderr output is logged.

**Reproducing a refusal.** The CLI names the permission it refused and never the call
that was refused, so a turn spent on a soft deny leaves only stderr, which is why the
error carries the whole of it. What actually asked for the permission is a check a
person makes: `scripts/antigravity-headless-probe.sh` writes those same
`settings.json`, `mcp_config.json` and token files into a `HOME` of its own, runs
`agy -p` for a baseline, a servers-declared, a tool-using and a workspace-trusted probe
with `--output-format stream-json`, and prints the permission the CLI named beside the
built-in and MCP tool calls in the record. It needs a real subscription token and spends
a turn per probe, so it is a person's check rather than a check CI can make: `--dry-run`
writes the files and prints the argv without spending one, and `--self-test` checks the
scan against a stub CLI.

Three things follow from who does the work, as they do for `claude-code`:

1. **The skill loader arrives as a server of atoma's own.** A run given a skills directory
   has atoma start itself — `atoma skill-server --skills-dir <dir>` — in the generated
   `mcp_config.json`, and the entry carries `"tools": {"load_skill": {"eager": true}}` so
   the tool is registered in the model's own declarations rather than left to be read off
   disk and called through `call_mcp_tool` a turn later. That makes its name
   `mcp_atoma_skills_load_skill`, and the system prompt names that spelling instead of
   `load_skill`. A run given no skills directory has nothing to serve, so no entry is
   written and the loader is named in the provider's one warning about tools the CLI cannot
   be given.
2. **A tool call never passes through atoma**, so atoma's hook engine is not on this path.
   `agy` has its own hook mechanism and this provider does not write one: the tools file's
   lists and scripts do not apply to a run of this provider.
3. **A server's tools are lazy unless the entry says otherwise.** `agy` caches each tool's
   schema under `<app-data-dir>/mcp/<server>/` and the model calls its own `call_mcp_tool`
   with the server and tool names, so `unprefixed` buys nothing here — there is no bare
   name in the model's declarations either way. A tool marked `"eager": true` is registered
   as `mcp_<server>_<tool>` instead. Atoma writes that flag for its skill server and no
   other entry.

A server atoma starts and then speaks HTTP to is refused, as for `claude-code`: the CLI's
config takes one transport per entry. `request_timeout_secs` becomes the entry's
`timeoutSeconds` as it is — this CLI's clock bounds the server's connection and each call
with one number, where atoma's bounds each call. `max_output_chars` and
`guess_severity_from_output` have no counterpart, for the reasons given for `claude-code`;
`before_compaction` does not run because the CLI compacts its own context, as it does
there.

**Session continuation.** The CLI keeps the conversation it answered — including the tool
calls it made — as newline-delimited JSON under its config directory. That file is the CLI's
format and stays that way: atoma reads none of it, and `session.json`'s `messages` carries the
answers as it does for every provider. What atoma carries besides them is the file itself,
byte for byte, in a session-level record:

```json
"provider_session": {
  "provider": "claude-code",
  "state": {
    "session_id": "3f6b1a3e-…",
    "covers": 42,
    "transcript": "{\"type\":\"user\",…}\n{…}\n"
  }
}
```

It is a field of the session rather than a file beside it, and that is the point: a save and a
restore that carries `session.json` alone carries the conversation the CLI needs to continue
(#107). It is a session field rather than one on a message, so no request body is ever built
from it and no other dialect sees it — a provider reads only a record carrying its own name in
`provider`.

The run still sets `CLAUDE_CONFIG_DIR` to `<session directory>/claude-code/config` and writes
the record out to `<session directory>/claude-code/transcripts/<id>.jsonl` before a resumed
turn, but both are this run's working copies: they are rebuilt from the record each time, and
a session restored somewhere else writes them there. A completion reads the transcript the CLI
just wrote back into the record, with `covers` saying how many of the session's non-system
messages it holds.

A run handed such a session — `--in-session` naming one a `claude-code` run wrote — passes
the transcript to the CLI as `--resume <absolute path>`. By path rather than by session id,
which is what keeps atoma from depending on where the CLI files its sessions. A turn that
resumes sends only the messages after the ones the record covers, because the rest is already
in the CLI's context. A first turn — a new session, or one another provider wrote — sends the
whole conversation, as every provider does.

`covers` is what stops a resumed session from going backwards. The record describes a prefix
of `messages`, so a session another provider appended to after it continues by sending that
tail: nothing is dropped and nothing is resumed over. A session that was compacted or edited
down to fewer messages than the record covers is not continued at all — the run says so and
starts a new CLI session from the messages as they are, rather than resuming a conversation
that no longer matches them. A `claude-code` record whose transcript is gone or unreadable is
an error, and the run stops naming what is wrong: a session that says it continues elsewhere
and cannot is somebody losing history, not a session beginning.

Sessions written before the record existed — a pointer in `provider_items` on the answer that
ended the turn, naming a file beside the session — are migrated: when that file is there it is
taken into the session and the pointer removed. A pointer naming a file that is not there is
the same error it always was. Either way the session is in the one form from then on, so a
save that carries `session.json` carries everything.

Two consequences worth knowing. The transcript is the CLI's, so atoma's context budget and
compaction do not reach it; the CLI compacts its own context (which is also why
`before_compaction` does not run, above). And sessions are not portable across providers in
the resuming direction: a `claude-code` session resumes under `claude-code` and nowhere else.
A session that changed provider over its life is still fine. The chat-completions body drops
the items tagged for another provider before the request is built, the Responses input sends
only the untagged items (which is where its own reasoning lives), and this provider ignores
entries it did not write — so each reads what it can use. The record itself is left alone by
every provider that keeps none (its hook does nothing), so a session that went to another
provider and came back to this one continues the CLI's conversation by sending the messages
the record does not cover — `covers` is behind them, so that tail goes over — rather than
starting over. This provider's own next turn replaces the record with a newer one covering
more of the conversation, and compaction's summary, which is an inference over part of the
conversation rather than a turn of it, neither resumes the record nor replaces it.

`antigravity` keeps a record of the same shape and the conversation itself: the CLI's own
`conversation_id`, the `covers` count, and the conversation's files, byte for byte, in a
session-level record:

```json
"provider_session": {
  "provider": "antigravity",
  "state": {
    "conversation_id": "055a398f-…",
    "covers": 42,
    "conversation_files": [
      { "path": ".gemini/antigravity-cli/conversations/055a398f-…", "contents": "…" }
    ]
  }
}
```

The files are what make the id resumable: `--conversation` is answered by the CLI looking
the id up in its own store under the run's `HOME`, which a later run builds again and a
restored session does not carry, so an id alone would resume nothing (#107). They travel in
the record and are written back under the home before the first turn, the same arrangement
`codex` has for its thread files. They are found by name — a file, or a whole directory,
under `.gemini/antigravity-cli/conversations` whose name carries the conversation id — and
only there: the home's other tenants are the token files, `settings.json` and the global
`mcp_config.json`, and a session record that carried the credential or a server's env into
the data branch would be the worst thing this provider could do. The bytes travel
base64-encoded, because the store holds SQLite databases as well as text; `contents` is
base64 of the file, not the file's text. The CLI's transcript format is read by nothing
here, and `session.json`'s `messages` carries the answers as it does for every provider. A
resumed turn passes `--conversation <id>` and sends the messages the record does not cover,
so the tail rule above is the same. A store that cannot be read whole — a conversation file
that exists and cannot be read — leaves the record without files rather than a record over
part of a conversation, and names the file it could not read. A record that cannot be read
— no conversation id, or nothing saying what it covers — is an error rather than a new
conversation over the same history. An answer that arrives in a different conversation than
the one resumed is logged and the record updated to the one the CLI used, so the session
does not keep pointing at a conversation nobody continued.

Two records carry no files, and both are answered when the session is resumed. A session
written before the conversation travelled with it holds the id-and-count form this
provider wrote first; its files are taken from the session directory's home, which is the
migration claude-code makes for its transcript. And a conversation the CLI answered
without leaving a file under the store — the store layout turned out to be somewhere
else, or the CLI files conversations in a form this does not recognise — keeps the id
alone, with a warning saying so. Both resume by `--conversation <id>`: the CLI looks the
conversation up itself, and a store elsewhere, a home that lost the conversation, or a
session restored elsewhere naming a conversation that is not there is the CLI's answer,
not a run that fails before its first turn. The refusal is for a record that names files
which cannot be written back — a path outside the store, or contents that do not decode —
which is a session file that says more than it can do.

The CLI refreshes its OAuth token and rewrites the token file when it does. That is
detected — every file the run wrote is compared with what it holds — and never treated as a
failure: the run keeps using the rotated token and logs one warning that the secret is now
stale. A GitHub secret cannot be written from a run, so the next run starts from the token
in the secret and may fail to authenticate; the fix is `agy login` again and a new secret.

CI checks all of this against a stub CLI. Whether the real CLI restores a transcript kept
outside `~/.claude` when it is given `--resume <path>` is checked after merge, with a
credential. For `antigravity`, a run with a real login settled the token questions: `agy`
accepts the prompt as `-p`'s value — the shape its own documentation shows, and the one it
names in the error it gives anything else, since there is no text-mode prompt on stdin and
`--input-format stream-json` is the only input mode that reads it — it reads the credential
out of the file names above, a refresh rewrites one of them, and the answer carried the word
it was asked for. The word matters because a `SUCCESS` status and a conversation id say a
turn ran, not that the prompt arrived.

What the stub cannot say about `antigravity` is where the real CLI files a conversation,
and none of that is measured yet either: what is owed is a check with a real token — that
after a turn there is a file or a directory under
`~/.gemini/antigravity-cli/conversations` whose name carries the conversation id, that
resuming after the session directory's home is rebuilt puts those files back where the CLI
looks, and that a session restored without the directory either resumes or names what is
missing. Until that check, the record's files are the shape the stub exercises: if the
real CLI files conversations elsewhere or under names without the id, the run says so —
the warning about a conversation the CLI left no file for — and the session keeps the
id-and-count record, which resumes by id from the session directory.

`codex` is OpenAI Codex's CLI (`codex`) run the same way — one `codex exec` process per
completion — and its credential is `CODEX_API_KEY`, the name the CLI's own non-interactive
documentation gives for a scripted run. It never reads `OPENAI_API_KEY`: that key is
`openai`'s, and it is *removed* from the CLI's environment, so a key exported in the run's
shell cannot become the account that pays. A run holding both credentials is the ambiguity
auto-detection refuses, so name the one it should use. Set `ATOMA_CODEX_BIN` if the binary
is not at `/usr/local/bin/codex`. A definition that selects this provider may set neither
`extra_body` nor `extra_headers`, for the reason given for `claude-code`.

**The CLI runs under its own `CODEX_HOME`.** `CODEX_HOME` is pointed at
`<session directory>/codex/home`, so what the CLI reads and files there is this run's: the
`config.toml` this provider writes, its `auth.json` (which this run does not write), and the
threads a resumed turn continues. The home is one directory for the whole run, because
`codex exec resume` looks for the thread under it; the `config.toml` is written before each
completion and removed after it, so no credential outlives the turn. A run with no session
file gets a directory for the completion and removes it when the call ends. What this
excludes is every other source under `~/.codex` — which includes a `codex login` session, so
a subscription login is not carried into a run: the credential this provider has a name for is
the API key, and a login-shaped one would need a credential name atoma does not have. A
*trusted* repository's `.codex/config.toml` is loaded by the CLI from the workspace and no
flag turns it off, so a repository carrying one adds servers to the run.

**Tools.** The CLI runs its own agent loop, so what atoma supplies is where the servers are.
The servers it resolved from the tools file are written into `config.toml` as
`[mcp_servers.<name>]` tables — `command`/`args`/`env` for a server the CLI starts, `url`
with `http_headers` for one already running — each with
`default_tools_approval_mode = "approve"`, because a headless run cannot answer an approval
prompt and a soft-denied tool is a run whose tools silently did nothing. The CLI's *own*
tools cannot be removed by a flag, so `--sandbox read-only` is passed on every turn: they may
read, and what writes during a run is atoma's tools over MCP. `--skip-git-repo-check` is
passed as well, because the sandbox has already made that check's protection unnecessary and
a run refused before it starts would be the worse answer. Three things follow from who does
the work, as they do for `claude-code`:

1. **The skill loader arrives as a server of atoma's own.** A run given a skills directory
   writes one more `[mcp_servers.atoma_skills]` table — `atoma skill-server --skills-dir
   <dir>`, with `tool_timeout_sec = 60` — beside the servers the tools file declared. codex
   advertises its tool as `mcp__atoma_skills__load_skill`, and the system prompt names that
   spelling instead of `load_skill`. The server reads the same directory the run loaded and
   holds no credential. A run given no skills directory has nothing to serve, so no table is
   written and the loader is named in the provider's one warning about tools the CLI cannot
   be given.
2. **A tool call never passes through atoma**, so atoma's hook engine is not on this path.
   The tools file's lists and scripts do not apply to a run of this provider. The one hook
   the CLI is given is atoma's own, described under "A tool that ends the session" below.
3. **Nothing from a tools file is renamed.** Which name the CLI shows the model for a
   server's tool is its own and cannot be derived from a definition, so the entry is keyed by
   the name atoma gave the server and no name table is built for it. The one name atoma does
   derive is its own loader's — `mcp__atoma_skills__load_skill`, above — because that server
   is atoma's and the prompt has to teach the name codex advertises.

**A tool that ends the session.** atoma's tools declare `_meta.session_ends` on a result that
ends the run — `create_pr` once it has started a validation, `request_close_issue` once the
aggregation is settled — and on a provider atoma drives itself the loop stops there. Here the
result goes to the CLI, so without a channel of its own the run would carry on and the
model's closing message would be answered as the run's ending (#164). Each completion
therefore writes one `PostToolUse` handler into the same `config.toml`. Its matcher is
`^mcp__.*$` — the tools that declare `session_ends` all declare it conditionally, so a list of
their names would end a run on a `create_pr` that failed to dispatch — and its command is
`atoma codex-hook --marker <path> --after <SERVER=SCRIPT> …`, which reads the result in the
event's `tool_response` for an ending — the same search the claude-code handler runs, over
`_meta`, `structuredContent` and a result serialized inside a string, so a server that
declares the ending in any of those slots is detected here too — and leaves a marker file in
the CLI's `CODEX_HOME`. The `--after` arguments are the run's `after_tool` scripts, each
named with the server that declared it and named on the command line rather than read back
from the tools file: the handler runs a server's scripts only for that server's tools — the
same scoping atoma's own loop and the claude-code handler apply — in the payload atoma's own
after hooks receive, and answers any notice with `hookSpecificOutput.additionalContext`,
which the CLI adds to the model's context beside the result it describes — the same route,
and the same scripts, the claude-code handler answers in. The access lists and
`before_tool` scripts are still not carried: a notice after the call cannot stand in for a
decision made before it. Once the child has exited,
the provider reads that marker and returns the completion as `SessionEnded` with the trailing
message dropped. `--dangerously-bypass-hook-trust` is passed with it: a non-managed hook runs
only after a person has trusted that exact definition in `/hooks`, and a headless run has
nobody to give that review. Whether the CLI runs a hook inside `--sandbox read-only`, and so
whether the marker can be written at all, has not been checked against the real CLI — if it
cannot, nothing is detected and the run behaves exactly as it did before.

A server atoma starts and then speaks HTTP to is refused, as for the others: the CLI's config
takes one transport per entry. `request_timeout_secs` becomes the entry's `tool_timeout_sec`
— the nearest setting the CLI has, since atoma's bounds every request to the server and this
bounds one call.

`max_output_chars` becomes the body's top-level `tool_output_token_limit`, the CLI's own
budget for one tool result: the tightest cap the run's servers declare, or atoma's default,
from `domain::tool_output` — the one source of truth both sides read. The CLI counts tokens
where atoma counts characters and atoma does not estimate the conversion, so the number is
carried as it stands. On Japanese output the CLI then truncates somewhat sooner than
atoma's own loop would; on English output — one token to about four characters — the cap is
about four times looser than atoma's 8,000 characters. Both are the same cheaper wrong
direction (truncating a result twice is recoverable; never truncating it is the defect this
cap exists for), and neither is an equivalence: the number bounds waste, it does not copy
atoma's cut. A per-tool
`output_token_limit` would track atoma's per-server setting more closely, but it is keyed
by the tool name the CLI's catalog shows, which atoma cannot read back and will not guess.
`guess_severity_from_output` has no counterpart, for the reasons given for `claude-code`.

**Session continuation.** The CLI names the thread it opened in the first event of the
stream, and `codex exec resume <thread_id>` continues it — out of `$CODEX_HOME`, which for a
run is a temporary directory. So the thread's own files travel with the session, as
`claude-code`'s transcript does: the record carries the id, how much of the conversation it
covers, and the files `sessions/` holds for that id, byte for byte,

```json
"provider_session": {
  "provider": "codex",
  "state": {
    "thread_id": "0199a213-…",
    "covers": 42,
    "thread_files": [
      { "path": "sessions/2026/01/01/rollout-0199a213-….jsonl", "contents": "{…}\n" }
    ]
  }
}
```

and `resume_session` writes them back under the new run's home before the first turn, so a
`session.json` restored on another machine still resumes. Only `sessions/` is read — the
CLI's `auth.json` sits beside it at the top of the home, and a credential must not travel
into a session file. A resumed turn passes the id and sends only the messages after the ones
`covers` counts. A run whose CLI leaves no file this provider recognises records nothing and
warns, so the next run starts a new thread from the messages rather than resuming one that
cannot be found. The tail rule, the compaction rule and the one-provider-only rule are the same as
above: a session compacted or edited down to fewer messages than the record covers starts a
new thread from the messages as they are, with a warning, and a record carrying another
provider's name is neither read nor touched. A `codex` record that cannot be read — no
thread id, or nothing saying what it covers — is an error rather than a new thread over the
same conversation.

CI checks this against a stub CLI. What a stub cannot say is whether the real CLI takes
what this provider gives it, and none of that is measured yet: what is owed is a check with
a real credential — that `codex exec --json` accepts the flags passed here and prints the
event stream parsed here (`thread.started`, an `agent_message` item, `turn.completed` with
its token counts), that it reads `CODEX_API_KEY`, and that `codex exec resume <thread_id>`
continues a thread and takes its prompt on stdin as the first turn does.

Routers that attribute requests to an application receive Atoma's own name and
repository (OpenRouter reads them as `X-Title` and `HTTP-Referer`). They are fixed:
the question they answer is which application is asking, and that is this one
whoever deploys it. Who is paying is the API key. Only the providers that read them
receive them.

## Headers an agent adds

An agent definition's `extra_headers` are sent with every request that agent makes,
for a setting a provider reads from a header rather than from the body.

```yaml
extra_headers:
  X-OrcaRouter-Session-Id: atomaton-engineer
```

A header Atoma sets itself is refused by `atoma validate` rather than merged, since
those carry authentication, the shape of the body, the API version, and which model
catalogue the account may reach.

## Request timeout and retries

`ATOMA_LLM_TIMEOUT` bounds a single completion request, in seconds (default `300`). Absent, non-numeric, and zero values fall back to the default.

Treat this as a stall detector rather than a generation budget. A provider that has returned nothing for several minutes has usually stopped responding altogether, and raising the ceiling only delays detecting that. Raise it when a model legitimately generates for longer than the default; lower it to abandon a stalling endpoint sooner.

Each request is attempted up to 3 times, with a 1s then 4s pause between attempts. Retried:

- connect, timeout, and body/decode errors
- HTTP 429 and 5xx
- a response body that was cut off mid-payload

Not retried, because the outcome cannot change:

- any other non-success status
- a provider error object returned under HTTP 200
- a body whose JSON structure does not match the expected response shape

Worst-case wall clock for one request is therefore roughly `3 × ATOMA_LLM_TIMEOUT`. Account for that when raising the timeout under a CI job limit.

The providers that run a coding CLI — `claude-code`, `codex`, `antigravity` — get the same
treatment for a *turn* rather than for a request, since a turn there is one process.
Retried, with the same 3 re-asks and a 1s then 4s then 16s pause:

- a process that dies without answering
- a process killed at `ATOMA_LLM_TIMEOUT`
- output that stops parsing, which is what a process dying mid-line leaves

Not retried: a CLI that answered with its own error (`is_error`, `turn.failed`, a
non-`SUCCESS` envelope), or that finished the turn by having a tool call denied — the same
request reaches the same answer. Each attempt is a whole turn, so the worst case for one of
these is roughly `4 × ATOMA_LLM_TIMEOUT` plus the pauses, and a retried turn can repeat a
tool call the lost attempt had already made.

## Representative config

```toml
protect_env = ["CI_JOB_TOKEN"]

[defaults]
agent_def = "agents/orchestrator.md"
tools_file = "tools.yaml"
skills_dir = "skills"
template = "prompt-template.md"
output = "text"

[profile.review]
agent_def = "agents/reviewer.md"
output = "json"

[env]
ATOMA_PROVIDER = "openrouter"

[profile.review.env]
ATOMA_PROVIDER = "anthropic"
```

## Paths and profile notes

- Path fields in config (`agent_def`, `tools_file`, `skills_dir`, `template`) are consumed as provided.
- `--profile` requires a discovered `atoma.toml`.
- Unknown profile names fail fast.
- Default `agent_def` is `agent.md` when none is supplied.
- Default `output` is `text`.
- There is no default ceiling on a run. See [runtime.md](runtime.md).

## Validation workflow

Validate definitions before run:

```bash
atoma validate --agent-def agents/orchestrator.md --tools-file tools.yaml
```

Validation checks:

- Agent definition parses.
- `knows_about` files exist and are parseable.
- Each `knows_about` target includes `agent` in `callable_by`.
- `callable_by` values are limited to `user` or `agent`.
- `extra_body` does not include reserved keys `model` or `messages`.
- `extra_body.tools`, when present, is an array so it can be merged with the runtime tool definitions. See [agents.md](agents.md).
- `mcp_servers` entries exist in `tools.yaml` when a tools file is given.

Two findings are warnings rather than errors: a server that sets both
`tool_allowlist` and `tool_denylist` — defined, since the denylist is checked first,
and allowed at run time — and `mcp_servers` named with no `--tools-file` to check
them against, which is a check that did not happen. Both are printed and the command
still succeeds, which is the answer `atoma run` gives for the same configuration.

`--strict` makes every warning an error. Whether a pull request may carry one is the
caller's policy, not something atoma can know, so it is asked for rather than
assumed — the counterpart of `atoma run --fail-on-tool-findings`.

`--with-live-tools` adds one more check that a file alone cannot answer: it starts
every declared server, asks what it advertises, and fails on anything wrong with the
configuration — a guard pattern matching nothing, a tool name two servers claim. That
is the strict check, and the right one for a pull-request gate. See
[tools-and-skills.md](tools-and-skills.md#what-atoma-finds-wrong-with-a-tools-file).
