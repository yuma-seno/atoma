# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-22.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 128 | 3.1% | 32 | 509 | 6 | 6.5 |
| Last 30 days | 522 | 3.8% | 86 | 1,714 | 9 | 8.0 |
| Last year | 522 | 3.8% | 86 | 1,714 | 9 | 8.0 |
| All time | 522 | 3.8% | 86 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 502 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

60 sessions.

**Ran to an end without a report:** 5 of 60 sessions whose last run the core recorded as `completed` — 8.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**17,343,669 tokens** over 70 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.6% of that prompt was served from cache**, over the 68 of 70 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 209,173 | 478,742 | 822,834 | 822,834 | 17,343,669 |
| messages per session | 25 | 96 | 268 | 268 | 2,452 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 23 | 38.3% |
| `engineer` | 18 | 30% |
| `atomaton` | 13 | 21.7% |
| `architect` | 5 | 8.3% |
| `designer` | 1 | 1.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 325 | 6 | 8 | 1.8% |
| `read` | 167 | 9 | 2 | 5.4% |
| `grep` | 117 | 2 | 0 | 1.7% |
| `create_pr` | 44 | 11 | 0 | 25% |
| `commit_and_push` | 37 | 0 | 0 | 0% |
| `check_merge_readiness` | 36 | 0 | 0 | 0% |
| `merge_pr` | 29 | 0 | 0 | 0% |
| `edit` | 24 | 1 | 0 | 4.2% |
| `request_close_issue` | 18 | 0 | 0 | 0% |
| `write` | 13 | 0 | 0 | 0% |
| `glob` | 11 | 1 | 0 | 9.1% |
| `create_sub_issue` | 10 | 1 | 0 | 10% |
| `fetch` | 10 | 2 | 0 | 20% |
| `delegate_large` | 9 | 0 | 0 | 0% |
| `get_pr` | 9 | 0 | 0 | 0% |
| `list` | 9 | 0 | 0 | 0% |
| `load_skill` | 7 | 0 | 0 | 0% |
| `search_code` | 7 | 0 | 0 | 0% |
| `delegate_readonly` | 5 | 0 | 1 | 0% |
| `get_check_runs` | 5 | 0 | 0 | 0% |
| `get_issue` | 5 | 0 | 0 | 0% |
| `get_pr_diff` | 5 | 0 | 0 | 0% |
| `search_issues` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 1 | 0% |
| `read_public_thread` | 2 | 0 | 1 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `get_issue_comments` | 1 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 205 | 63.1% |
| `edit` | 52 | 16% |
| `open` | 28 | 8.6% |
| `search` | 25 | 7.7% |
| `verify` | 15 | 4.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 6 | 85.7% |
| `vector-design` | 1 | 14.3% |

## Last 30 days

226 sessions.

**Ran to an end without a report:** 48 of 221 sessions whose last run the core recorded as `completed` — 21.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**347,082,841 tokens** over 251 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 249 of 251 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 615,722 | 3,448,809 | 12,145,033 | 25,491,973 | 347,082,841 |
| messages per session | 70 | 229 | 519 | 632 | 22,918 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 84 | 37.2% |
| `engineer` | 70 | 31% |
| `atomaton` | 60 | 26.5% |
| `architect` | 7 | 3.1% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,546 | 102 | 88 | 2.2% |
| `read` | 2,237 | 21 | 14 | 0.9% |
| `grep` | 1,151 | 8 | 0 | 0.7% |
| `edit` | 929 | 44 | 0 | 4.7% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 164 | 0 | 2 | 0% |
| `commit_and_push` | 162 | 9 | 0 | 5.6% |
| `check_merge_readiness` | 158 | 0 | 0 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `create_pr` | 125 | 19 | 0 | 15.2% |
| `get_issue` | 123 | 0 | 0 | 0% |
| `load_skill` | 106 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 90 | 4 | 0 | 4.4% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 69 | 0 | 0 | 0% |
| `request_close_issue` | 69 | 4 | 0 | 5.8% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `update_pr` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,847 | 62.6% |
| `search` | 597 | 13.1% |
| `edit` | 577 | 12.7% |
| `open` | 300 | 6.6% |
| `verify` | 225 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 89 | 84% |
| `web-search` | 9 | 8.5% |
| `environment` | 2 | 1.9% |
| `pipeline-setup` | 2 | 1.9% |
| `writing/japanese` | 2 | 1.9% |
| `delivery/pipeline-setup` | 1 | 0.9% |
| `vector-design` | 1 | 0.9% |

## Last year

226 sessions.

**Ran to an end without a report:** 48 of 221 sessions whose last run the core recorded as `completed` — 21.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**347,082,841 tokens** over 251 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 249 of 251 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 615,722 | 3,448,809 | 12,145,033 | 25,491,973 | 347,082,841 |
| messages per session | 70 | 229 | 519 | 632 | 22,918 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 84 | 37.2% |
| `engineer` | 70 | 31% |
| `atomaton` | 60 | 26.5% |
| `architect` | 7 | 3.1% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,546 | 102 | 88 | 2.2% |
| `read` | 2,237 | 21 | 14 | 0.9% |
| `grep` | 1,151 | 8 | 0 | 0.7% |
| `edit` | 929 | 44 | 0 | 4.7% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 164 | 0 | 2 | 0% |
| `commit_and_push` | 162 | 9 | 0 | 5.6% |
| `check_merge_readiness` | 158 | 0 | 0 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `create_pr` | 125 | 19 | 0 | 15.2% |
| `get_issue` | 123 | 0 | 0 | 0% |
| `load_skill` | 106 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 90 | 4 | 0 | 4.4% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 69 | 0 | 0 | 0% |
| `request_close_issue` | 69 | 4 | 0 | 5.8% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `update_pr` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,847 | 62.6% |
| `search` | 597 | 13.1% |
| `edit` | 577 | 12.7% |
| `open` | 300 | 6.6% |
| `verify` | 225 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 89 | 84% |
| `web-search` | 9 | 8.5% |
| `environment` | 2 | 1.9% |
| `pipeline-setup` | 2 | 1.9% |
| `writing/japanese` | 2 | 1.9% |
| `delivery/pipeline-setup` | 1 | 0.9% |
| `vector-design` | 1 | 0.9% |

## All time

238 sessions.

**Ran to an end without a report:** 48 of 221 sessions whose last run the core recorded as `completed` — 21.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**347,082,841 tokens** over 251 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 249 of 251 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 615,722 | 3,448,809 | 12,145,033 | 25,491,973 | 347,082,841 |
| messages per session | 67 | 228 | 519 | 632 | 22,956 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 84 | 35.3% |
| `engineer` | 81 | 34% |
| `atomaton` | 61 | 25.6% |
| `architect` | 7 | 2.9% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,546 | 102 | 88 | 2.2% |
| `read` | 2,237 | 21 | 14 | 0.9% |
| `grep` | 1,151 | 8 | 0 | 0.7% |
| `edit` | 929 | 44 | 0 | 4.7% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 164 | 0 | 2 | 0% |
| `commit_and_push` | 162 | 9 | 0 | 5.6% |
| `check_merge_readiness` | 158 | 0 | 0 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `create_pr` | 125 | 19 | 0 | 15.2% |
| `get_issue` | 123 | 0 | 0 | 0% |
| `load_skill` | 106 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 90 | 4 | 0 | 4.4% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 69 | 0 | 0 | 0% |
| `request_close_issue` | 69 | 4 | 0 | 5.8% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `update_pr` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,847 | 62.6% |
| `search` | 597 | 13.1% |
| `edit` | 577 | 12.7% |
| `open` | 300 | 6.6% |
| `verify` | 225 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 89 | 84% |
| `web-search` | 9 | 8.5% |
| `environment` | 2 | 1.9% |
| `pipeline-setup` | 2 | 1.9% |
| `writing/japanese` | 2 | 1.9% |
| `delivery/pipeline-setup` | 1 | 0.9% |
| `vector-design` | 1 | 0.9% |

## Degraded answers

A tool can answer and report that it answered badly — a search that came back unranked, a log that went nowhere. The call succeeded, so it is neither a failure nor a refusal, and it is easy for one of these to run for months with nobody reading it. **Read `last seen` before `reports`**: an old count is a fixed fault. That date is when the session file was last written, which is the run that touched it last and not necessarily the run that reported the problem — so it errs recent.

Nothing reported a problem alongside an answer.

## Never used

Over all time, because something used once a year is still used. Each of these sits in the prompt of every run and returns nothing.

Every declared server has been called at least once.

Skills never loaded:

- `agent-prompt-surface`
- `customer-doc`
- `diagram`
- `explainer-video`
- `gh-actions-surface`
- `invariant-shape`
- `object-design`
- `on-demand-audit`
- `project-bootstrap`
- `reference-repos`
- `screenshot`
- `secrets-in-a-check`
- `testing`
- `visual-design`

## GitHub API calls

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Patrol** | (all) | 20 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `api rate_limit` | 6 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 2 |
| **Atomaton Entry** | (all) | 3 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 2 |
| Atomaton Entry | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 25 calls.

### By hour

| hour (UTC) | runs | calls | by workflow |
| --- | --- | --- | --- |
| 2026-12-22 03:00 | 2 | 1 | Atomaton Check: 1, Atomaton Deploy Entry: 0 |
| 2026-12-22 04:00 | 4 | 23 | Atomaton Patrol: 10, Atomaton Deploy: 4, Atomaton Deploy Entry: 1, Atomaton PR Closed: 8 |
| 2026-12-22 05:00 | 3 | 15 | Atomaton Patrol: 10, Atomaton Entry: 3, Atomaton New Release: 2 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | core.used Δ |
| --- | --- | --- | --- | --- |
| **50978296686#1** |  |  | 10 | 0 |
| 50978296686 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 50978296686 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 50978296686 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 50978296686 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| **50979556481#1** |  |  | 3 |  |
| 50979556481 | Atomaton Entry / route | `api repos/:repo/issues/:n` | 2 |  |
| 50979556481 | Atomaton Entry / route | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |
| **50978095872#1** |  |  | 2 |  |
| 50978095872 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 50978095872 | Atomaton New Release / notify | `issue list` | 1 |  |
| **50973321365#1** |  |  | 10 | 0 |
| 50973321365 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 50973321365 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 50973321365 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 50973321365 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| **50968169573#1** |  |  | 4 |  |
| 50968169573 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| 50968169573 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/ce8ae26593cda8b1122e0ffa2c78292ec2617333...014c4bb5ecc5a26983515ec419145b11081f5ee7` | 1 |  |
| 50968169573 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| 50968169573 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |
| **50968125447#1** |  |  | 1 |  |
| 50968125447 | Atomaton Deploy Entry / hand-off | `workflow run` | 1 |  |
| **50967464582#1** |  |  | 1 |  |
| 50967464582 | Atomaton Check / checks-w1 | `api repos/:repo/releases/latest` | 1 |  |
| **50968129542#1** |  |  | 8 |  |
| 50968129542 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |
| 50968129542 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |
| 50968129542 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |
| 50968129542 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/fc22084e55713412b796b1944fccb845f2478e3e/check-runs` | 1 |  |
| 50968129542 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |
| 50968129542 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |
| 50968129542 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |
| **50966570261#1** |  |  | 0 |  |
