# Agent definitions

An agent definition is a Markdown file: YAML frontmatter that says which model to
talk to and what the agent may reach, followed by an optional body that becomes the
agent's role prompt. You pass it to `atoma run --agent-def <file>` and check it with
`atoma validate --agent-def <file>`.

This page starts with the smallest file that works and gets deeper as you read on.
For choosing a provider and its credential see [providers.md](providers.md); for the
tools file that `mcp_servers` refers to see [tools.md](tools.md); for skills see
[skills.md](skills.md); for everything else atoma reads from `atoma.toml` see
[configuration.md](configuration.md).

## The smallest agent

```markdown
---
name: helper
description: Answers questions about this repository.
model: gpt-5
---
```

Three frontmatter fields are required; everything else has a default. With no body,
the `description` is used as the role prompt.

Add a body to say how the agent should behave:

```markdown
---
name: helper
description: Answers questions about this repository.
model: gpt-5
---

Answer briefly. Quote the file and line you relied on.
```

## File format

- The file must start with `---` (leading whitespace is ignored).
- The frontmatter ends at the next line that starts with `---`. A file with no closing
  delimiter is rejected.
- The frontmatter must parse as YAML into the fields below. Unknown keys are ignored,
  so a typo in an optional key (`mcp_server:`) is silently a no-op: run `validate` and
  read what it prints.
- Everything after the closing delimiter, trimmed, is the body. An empty body is the
  same as no body.

## Frontmatter fields

| Field | Type | Required | Default | Meaning |
| --- | --- | --- | --- | --- |
| `name` | string | yes | — | The agent's name, substituted for `{{AGENT_NAME}}`. |
| `description` | string | yes | — | What the agent is for. Shown to other agents that list it in `knows_about`, and used as the role prompt when there is no body. |
| `model` | string | yes | — | The model identifier, passed to the provider as written. |
| `provider` | string | no | none | Provider override. When absent the provider comes from `ATOMA_PROVIDER` or is detected from the credential that is set. See [providers.md](providers.md). |
| `vision` | bool | no | `false` | Whether the model can read images. When `false`, a tool that returns an image gives the model a text result naming this setting instead of the image. |
| `context_limit` | integer | no | none | The model's real context window, in tokens. When set, atoma compacts once the prompt has grown past it; when absent there is no compaction, except after the provider refuses a prompt as too long ([runtime.md](runtime.md#context-limit)). |
| `knows_about` | list of strings | no | `[]` | Colleagues this agent can see and delegate to. See [Colleagues](#colleagues-and-validation). |
| `mcp_servers` | list of strings | no | `[]` | Tool servers this agent uses. Each name must be a server in the tools file. See [tools.md](tools.md). |
| `extra_body` | map | no | `{}` | Keys merged into the LLM request body. See [below](#extra_body). |
| `extra_headers` | map of string to string | no | `{}` | Headers sent with every request. See [below](#extra_headers). |

`provider` is checked by `validate` against the providers this build has; an unknown or
empty name is an error, and the message lists the valid ones. `atoma --help` prints the
same list.

A `callable_by` key left over from older definitions is ignored, not refused. Listing an
agent in another's `knows_about` is what makes it callable; nothing else declares it.

## `extra_body`

`extra_body` keys are merged into the request body the provider receives.

- `model`, `messages`, `input`, `system` and `store` are reserved. They are dropped
  from the request, and `validate` reports each one as an error.
- `tools` is **appended** to the tool definitions atoma builds at run time, never
  substituted for them, so every MCP tool keeps its JSON Schema while the agent adds
  provider-side tools such as `{"type": "openrouter:web_search"}`. It must be an
  array; `validate` rejects anything else.
- Every other key overrides whatever atoma put in that place, including `tool_choice`.

On the `anthropic` provider the request is assembled in Anthropic's native format, so
`max_tokens`, `tools` and `tool_choice` are also ignored there. `validate` does not
report these three.

A provider that is not reached over HTTP (`claude-code`, `codex`, `antigravity`) has no
request body to merge into, so `validate` refuses `extra_body` and `extra_headers` on
them.

```yaml
extra_body:
  temperature: 0
  tools:
    - type: openrouter:web_search
```

## `extra_headers`

Headers added to every request this agent makes, for a setting a provider reads from a
header rather than from the body. A header atoma sets itself (authentication, content
type, the Anthropic API version, and any header a provider sets for its own use) is
refused by `validate`, whatever case it is written in, instead of being merged.

```yaml
extra_headers:
  X-OrcaRouter-Session-Id: my-agent-session
```

## Body and role prompt

The body is the role prompt: it is substituted for `{{AGENT_ROLE_PROMPT}}` in the system
prompt template. With no body, `description` is substituted instead.

## Colleagues and validation

Each `knows_about` entry is a colleague name. atoma resolves it to `<name>.md` in the
**same directory** as the current agent file, and shows its `name` and `description` to
the agent in the `{{COLLEAGUES_LIST}}` section of the prompt. With no colleagues that
section reads "No other agents were given to this run."

- At run time, a colleague file that is missing or does not parse stops the run before
  the first model call.
- `atoma validate` makes the same two checks ahead of time and reports each as an error.

atoma only tells the agent who its colleagues are. How work is handed to one is up to
whatever embeds atoma and its `--template`; the built-in template does not define a
handover convention.

## Prompt template variables

The system prompt is built from a template. The built-in template is used unless you pass
`--template <file>`, which replaces it entirely. These variables are substituted, and
they are the whole vocabulary:

| Variable | Value |
| --- | --- |
| `{{AGENT_NAME}}` | `name` from the frontmatter. |
| `{{AGENT_ROLE_PROMPT}}` | The body, or `description` when there is none. |
| `{{COLLEAGUES_LIST}}` | One `` - `name`: description `` line per `knows_about` entry, or a sentence saying there are none. |
| `{{AVAILABLE_SKILLS}}` | One `` - `name`: description `` line per skill (metadata only, not the instructions), or "No skills currently available." |
| `{{LOAD_SKILL_TOOL}}` | The name of the tool that loads a skill: `load_skill`. |
| `{{WORKING_DIRECTORY}}` | The directory atoma was started in. |

A template that contains a `{{NAME}}` (capitals, digits and underscores) outside this
list would reach the model as literal text, so `atoma validate --template <file>` reports
it as an error. A custom template does not have to use every variable. Tool schemas are
not part of the template: they travel in the request's `tools` field.

## Validating

```sh
atoma validate --agent-def ./reviewer.md
atoma validate --agent-def ./reviewer.md --tools-file ./tools.yml
atoma validate --agent-def ./reviewer.md --template ./prompt-template.md
atoma validate --agent-def ./reviewer.md --skills-dir ./skills
```

`validate` checks: the file parses; every `knows_about` target exists and parses;
`extra_body` has no reserved key and `tools` is an array; `extra_headers` has no header
atoma sets; `provider` is known and accepts `extra_body`/`extra_headers`; with
`--tools-file`, the file parses and every `mcp_servers` entry is in it; with
`--template`, every placeholder is known; with `--skills-dir`, the skills load under the
rules in [skills.md](skills.md).

Some findings are warnings (printed, exit status unchanged): `mcp_servers` is set but no
`--tools-file` was given, so those names were not checked; or a tool server sets both
`tool_allowlist` and `tool_denylist`. `--strict` turns warnings into errors. `validate`
does not need a credential.

## Complete example

`reviewer.md`:

```markdown
---
name: reviewer
description: Reviews pull requests for correctness and test gaps.
model: gpt-5
provider: openai
vision: true
context_limit: 400000
knows_about:
  - engineer
mcp_servers:
  - filesystem
extra_body:
  temperature: 0
extra_headers:
  X-Request-Source: agent-docs
---

You review one pull request at a time.

Prioritise behavioural regressions and missing tests. When you raise a problem,
cite a concrete file and line and give the smallest way to reproduce it.
```

`engineer.md`, in the same directory, so `knows_about` resolves:

```markdown
---
name: engineer
description: Implements a small, well-defined change and opens a pull request.
model: gpt-5
---
```

`tools.yml`, so `mcp_servers` resolves (see [tools.md](tools.md) for the format):

```yaml
filesystem:
  command: npx
  args: ["-y", "@modelcontextprotocol/server-filesystem", "."]
```
