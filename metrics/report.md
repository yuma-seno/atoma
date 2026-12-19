# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-19.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 317 | 3.5% | 59 | 1,714 | 8 | 7.6 |
| Last 30 days | 518 | 3.9% | 87 | 1,714 | 9 | 8.0 |
| Last year | 518 | 3.9% | 87 | 1,714 | 9 | 8.0 |
| All time | 518 | 3.9% | 87 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 498 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

129 sessions.

**Ran to an end without a report:** 22 of 126 sessions whose last run the core recorded as `completed` — 17.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**196,725,166 tokens** over 159 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.4% of that prompt was served from cache**, over the 157 of 159 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 433,686 | 2,828,842 | 18,554,626 | 25,491,973 | 196,725,166 |
| messages per session | 55 | 227 | 544 | 632 | 12,031 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 47 | 36.4% |
| `engineer` | 37 | 28.7% |
| `atomaton` | 33 | 25.6% |
| `architect` | 7 | 5.4% |
| `antigravity-engineer` | 2 | 1.6% |
| `antigravity-test` | 2 | 1.6% |
| `designer` | 1 | 0.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,436 | 69 | 44 | 2.8% |
| `read` | 1,028 | 12 | 6 | 1.2% |
| `grep` | 498 | 4 | 0 | 0.8% |
| `edit` | 416 | 31 | 0 | 7.5% |
| `fetch` | 123 | 21 | 0 | 17.1% |
| `check_merge_readiness` | 100 | 0 | 0 | 0% |
| `commit_and_push` | 99 | 3 | 0 | 3% |
| `get_issue_comments` | 84 | 0 | 0 | 0% |
| `create_pr` | 80 | 14 | 0 | 17.5% |
| `get_pr` | 75 | 0 | 2 | 0% |
| `get_check_runs` | 72 | 1 | 0 | 1.4% |
| `get_issue` | 66 | 0 | 0 | 0% |
| `list` | 49 | 0 | 0 | 0% |
| `merge_pr` | 48 | 0 | 0 | 0% |
| `load_skill` | 44 | 0 | 0 | 0% |
| `request_close_issue` | 43 | 3 | 0 | 7% |
| `get_pr_diff` | 41 | 0 | 0 | 0% |
| `get_branch` | 33 | 0 | 0 | 0% |
| `glob` | 31 | 1 | 0 | 3.2% |
| `get_pr_reviews` | 29 | 0 | 0 | 0% |
| `write` | 29 | 0 | 0 | 0% |
| `create_sub_issue` | 26 | 2 | 0 | 7.7% |
| `update_pr` | 25 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `search_code` | 19 | 0 | 0 | 0% |
| `list_pr_review_comments` | 18 | 0 | 0 | 0% |
| `delegate_large` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 10 | 0 | 0 | 0% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `list_prs` | 9 | 0 | 2 | 0% |
| `sync_branch` | 8 | 5 | 0 | 62.5% |
| `delegate_readonly` | 7 | 0 | 1 | 0% |
| `search_remote_code` | 7 | 1 | 0 | 14.3% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,369 | 56.2% |
| `search` | 391 | 16.1% |
| `edit` | 362 | 14.9% |
| `open` | 166 | 6.8% |
| `verify` | 148 | 6.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 39 | 88.6% |
| `web-search` | 3 | 6.8% |
| `pipeline-setup` | 1 | 2.3% |
| `vector-design` | 1 | 2.3% |

## Last 30 days

222 sessions.

**Ran to an end without a report:** 48 of 217 sessions whose last run the core recorded as `completed` — 22.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**345,890,958 tokens** over 247 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 245 of 247 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 617,483 | 3,530,286 | 12,145,033 | 25,491,973 | 345,890,958 |
| messages per session | 70 | 229 | 519 | 632 | 22,851 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 84 | 37.8% |
| `engineer` | 70 | 31.5% |
| `atomaton` | 56 | 25.2% |
| `architect` | 7 | 3.2% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,543 | 101 | 88 | 2.2% |
| `read` | 2,232 | 21 | 14 | 0.9% |
| `grep` | 1,141 | 7 | 0 | 0.6% |
| `edit` | 929 | 44 | 0 | 4.7% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 164 | 0 | 2 | 0% |
| `commit_and_push` | 162 | 9 | 0 | 5.6% |
| `check_merge_readiness` | 158 | 0 | 0 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `create_pr` | 125 | 19 | 0 | 15.2% |
| `get_issue` | 122 | 0 | 0 | 0% |
| `load_skill` | 106 | 0 | 0 | 0% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 90 | 4 | 0 | 4.4% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 69 | 0 | 0 | 0% |
| `request_close_issue` | 69 | 4 | 0 | 5.8% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 37 | 0 | 0 | 0% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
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
| `other` | 2,844 | 62.6% |
| `search` | 597 | 13.1% |
| `edit` | 577 | 12.7% |
| `open` | 300 | 6.6% |
| `verify` | 225 | 5% |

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

222 sessions.

**Ran to an end without a report:** 48 of 217 sessions whose last run the core recorded as `completed` — 22.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**345,890,958 tokens** over 247 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 245 of 247 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 617,483 | 3,530,286 | 12,145,033 | 25,491,973 | 345,890,958 |
| messages per session | 70 | 229 | 519 | 632 | 22,851 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 84 | 37.8% |
| `engineer` | 70 | 31.5% |
| `atomaton` | 56 | 25.2% |
| `architect` | 7 | 3.2% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,543 | 101 | 88 | 2.2% |
| `read` | 2,232 | 21 | 14 | 0.9% |
| `grep` | 1,141 | 7 | 0 | 0.6% |
| `edit` | 929 | 44 | 0 | 4.7% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 164 | 0 | 2 | 0% |
| `commit_and_push` | 162 | 9 | 0 | 5.6% |
| `check_merge_readiness` | 158 | 0 | 0 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `create_pr` | 125 | 19 | 0 | 15.2% |
| `get_issue` | 122 | 0 | 0 | 0% |
| `load_skill` | 106 | 0 | 0 | 0% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 90 | 4 | 0 | 4.4% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 69 | 0 | 0 | 0% |
| `request_close_issue` | 69 | 4 | 0 | 5.8% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 37 | 0 | 0 | 0% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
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
| `other` | 2,844 | 62.6% |
| `search` | 597 | 13.1% |
| `edit` | 577 | 12.7% |
| `open` | 300 | 6.6% |
| `verify` | 225 | 5% |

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

234 sessions.

**Ran to an end without a report:** 48 of 217 sessions whose last run the core recorded as `completed` — 22.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**345,890,958 tokens** over 247 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 245 of 247 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 617,483 | 3,530,286 | 12,145,033 | 25,491,973 | 345,890,958 |
| messages per session | 68 | 228 | 519 | 632 | 22,889 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 84 | 35.9% |
| `engineer` | 81 | 34.6% |
| `atomaton` | 57 | 24.4% |
| `architect` | 7 | 3% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,543 | 101 | 88 | 2.2% |
| `read` | 2,232 | 21 | 14 | 0.9% |
| `grep` | 1,141 | 7 | 0 | 0.6% |
| `edit` | 929 | 44 | 0 | 4.7% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 164 | 0 | 2 | 0% |
| `commit_and_push` | 162 | 9 | 0 | 5.6% |
| `check_merge_readiness` | 158 | 0 | 0 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `create_pr` | 125 | 19 | 0 | 15.2% |
| `get_issue` | 122 | 0 | 0 | 0% |
| `load_skill` | 106 | 0 | 0 | 0% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 90 | 4 | 0 | 4.4% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 69 | 0 | 0 | 0% |
| `request_close_issue` | 69 | 4 | 0 | 5.8% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 37 | 0 | 0 | 0% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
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
| `other` | 2,844 | 62.6% |
| `search` | 597 | 13.1% |
| `edit` | 577 | 12.7% |
| `open` | 300 | 6.6% |
| `verify` | 225 | 5% |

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
