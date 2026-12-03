---
name: review-large-pull-request
description: "Load when get_pr_diff refuses a pull request with GitHub's 406 — \"Sorry, the diff exceeded the maximum number of lines (20000)\" — and answers with no diff at all. The workaround is the REST files endpoint: paginated, one entry per changed file, each carrying its patch. Measured on #73; the durable fix belongs in the machinery template, not this tree (#74)."
---

# Reviewing a pull request whose diff GitHub refuses

GitHub renders a pull request's unified diff only up to a size ceiling and
answers `get_pr_diff` with an error and no diff above it (HTTP 406, "the diff
exceeded the maximum number of lines (20000)"). The truncation marker the tool
promises cannot appear: there is nothing to truncate.

The REST `files` endpoint is not under that ceiling. It lists one entry per
changed file, paginated, and each entry carries that file's own patch. This
repository is public, so it is reachable without a credential:

    fetch
      raw: true
      url: https://api.github.com/repos/yuma-seno/atoma/pulls/<number>/files?per_page=100&page=1

## How to read the answer

- Fetch pages in order (`page=2`, ...) until one comes back `[]`. `per_page=100`
  is the maximum. Measured on #73 of this repository on 2026-12-03, which
  `get_pr_diff` refused with the 406: files were served on the first page, each
  entry carrying `patch`, and `page=2` answered `[]`.
- Each entry has `filename`, `status` (`added`, `removed`, `modified`,
  `renamed`, `changed`), `previous_filename` (renames), `additions`,
  `deletions`, `changes`, and `patch` — the file's own hunks.
- `patch` holds the `@@` hunks and nothing else: no `diff --git a/ b/` header
  and no `index` / `---` / `+++` lines. The checkout is the ground truth around
  the hunks — open the file with `read` at the lines the hunks name before
  judging a change.

## What this answer cannot prove

An empty page ends the pagination, and it is the only completeness signal this
endpoint gives. Do not read the listed files as all changed files. For a
template-update pull request, `.github/atomaton-release.json` on the base
branch — the manifest the update was built from — is the cross-check, and the
update's PR body carries a table of files updated, added and removed.

An entry can also come back without a `patch` when the file itself is too
large for the endpoint to hand a delta back — the 406's shape, one file at a
time. A changed file without a patch is **not shown**, never **not changed**:
say so in the review, in words.

For a private repository this endpoint is not reachable unauthenticated and
there is no in-tree substitute; review on the web instead, and say that the
diff could not be read here.

## This is a workaround

The fix that should exist is in the machinery template
(`yuma-seno/atomaton`), where `get_pr_diff` falls back to this endpoint when
GitHub's diff media type refuses — see #74. When an update from a template
that has the fix lands, delete this skill.
