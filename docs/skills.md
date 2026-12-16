# Skills

A skill is a set of instructions an agent loads on demand. Skills come from a directory passed with `--skills-dir`. The tool that loads them, `load_skill`, is built into Atoma and is not configured in [tools.yaml](tools.md).

## Catalog format

Skills follow the folder form [agentskills.io specifies](https://agentskills.io/specification). The catalog is searched recursively. A skill is a directory holding a `SKILL.md`; a directory above a skill is only grouping and is not part of its name. The rest of a skill's directory (`scripts/`, `references/`, `assets/`) is the skill's own, and the loader reads none of it.

```
skills/
  engineering/
    environment/
      SKILL.md              # name: environment
      scripts/probe.sh
  docs/
    customer-doc/
      SKILL.md              # name: customer-doc
```

`SKILL.md` must start with YAML frontmatter, closed by a second `---`, followed by a non-empty instruction body:

```markdown
---
name: tdd
description: Test first.
---

Write a failing test before implementation.
```

| Field | Rule |
| --- | --- |
| `name` | 1–64 characters: lowercase letters, digits and single hyphens; no leading or trailing hyphen; equal to the name of the directory holding `SKILL.md` |
| `description` | non-empty, at most 1024 characters |

Other spec fields (`license`, `compatibility`, `metadata`, `allowed-tools`) are accepted and ignored.

The catalog is validated when a run starts, and any of these stops it with an error naming the file and the rule:

- a symbolic link anywhere in the catalog
- a duplicate `name`
- missing or unclosed frontmatter, a `name` or `description` outside the rules above, or an empty body

Files that are not a `SKILL.md` are ignored. A `--skills-dir` that is not a directory is also an error.

## Progressive disclosure

The system prompt carries only each skill's `name` and `description`, in the `{{AVAILABLE_SKILLS}}` placeholder of the prompt template. When the agent decides a skill applies, it calls `load_skill` with `{"skill_name": "<name>"}`. The full instructions come back as an ordinary tool result, so they stay in session history like any other.

Calling a skill's name as if it were a tool is answered with a message saying that it is a skill, naming `load_skill` and the exact call to make, and noting that nothing has run.

## The loader is built in

`load_skill` is added by Atoma itself and is not listed in `tools.yaml`. The tools file can only declare external MCP servers, so there is no setting to remove or rename `load_skill` or to change its parameters. Its name has no `server__` prefix, and an external server cannot define a tool in the reserved `atoma_builtin__` namespace (see [tools.md](tools.md#names-prefixes-and-reserved-namespaces)).
