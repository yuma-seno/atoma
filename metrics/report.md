# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-09.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 51 | 0% | 134 | 1,033 | 13 | 10.8 |
| Last 30 days | 94 | 6.4% | 129 | 1,033 | 13 | 10.4 |
| Last year | 94 | 6.4% | 129 | 1,033 | 13 | 10.4 |
| All time | 94 | 6.4% | 129 | 1,033 | 13 | 10.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 88 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

28 sessions.

**Ran to an end without a report:** 8 of 28 sessions whose last run the core recorded as `completed` — 28.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**31,231,553 tokens** over 26 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.6% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,093,991 | 3,448,809 | 3,933,307 | 3,933,307 | 31,231,553 |
| messages per session | 75 | 220 | 269 | 269 | 2,754 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 10 | 35.7% |
| `atomaton` | 9 | 32.1% |
| `reviewer` | 9 | 32.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 511 | 5 | 18 | 1% |
| `read` | 316 | 1 | 3 | 0.3% |
| `grep` | 151 | 1 | 0 | 0.7% |
| `edit` | 139 | 3 | 0 | 2.2% |
| `fetch` | 48 | 1 | 0 | 2.1% |
| `get_check_runs` | 28 | 1 | 0 | 3.6% |
| `get_pr` | 23 | 0 | 0 | 0% |
| `glob` | 22 | 0 | 0 | 0% |
| `commit_and_push` | 19 | 4 | 0 | 21.1% |
| `get_issue_comments` | 17 | 0 | 0 | 0% |
| `load_skill` | 17 | 0 | 0 | 0% |
| `get_issue` | 14 | 0 | 0 | 0% |
| `check_merge_readiness` | 13 | 0 | 0 | 0% |
| `get_pr_diff` | 13 | 4 | 0 | 30.8% |
| `create_pr` | 12 | 1 | 0 | 8.3% |
| `list` | 12 | 0 | 0 | 0% |
| `get_branch` | 10 | 0 | 0 | 0% |
| `get_pr_reviews` | 10 | 0 | 0 | 0% |
| `write` | 8 | 0 | 0 | 0% |
| `list_pr_review_comments` | 7 | 0 | 0 | 0% |
| `request_close_issue` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `merge_pr` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 4 | 0 | 0 | 0% |
| `update_pr` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 348 | 68.1% |
| `search` | 56 | 11% |
| `edit` | 53 | 10.4% |
| `open` | 30 | 5.9% |
| `verify` | 24 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 14 | 82.4% |
| `web-search` | 2 | 11.8% |
| `pipeline-setup` | 1 | 5.9% |

## Last 30 days

50 sessions.

**Ran to an end without a report:** 14 of 49 sessions whose last run the core recorded as `completed` — 28.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**48,617,409 tokens** over 46 runs that reported them, **98.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**91.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 2,080,636 | 3,933,307 | 3,933,307 | 48,617,409 |
| messages per session | 74 | 220 | 269 | 269 | 4,947 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 20 | 40% |
| `engineer` | 17 | 34% |
| `atomaton` | 13 | 26% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,020 | 17 | 23 | 1.7% |
| `read` | 546 | 2 | 3 | 0.4% |
| `grep` | 285 | 2 | 0 | 0.7% |
| `edit` | 211 | 4 | 0 | 1.9% |
| `fetch` | 79 | 1 | 0 | 1.3% |
| `get_check_runs` | 45 | 1 | 0 | 2.2% |
| `get_pr` | 45 | 0 | 0 | 0% |
| `glob` | 35 | 0 | 0 | 0% |
| `list` | 32 | 1 | 0 | 3.1% |
| `commit_and_push` | 31 | 4 | 0 | 12.9% |
| `load_skill` | 30 | 0 | 0 | 0% |
| `check_merge_readiness` | 27 | 0 | 0 | 0% |
| `get_issue_comments` | 27 | 0 | 0 | 0% |
| `create_pr` | 23 | 4 | 0 | 17.4% |
| `get_pr_diff` | 23 | 4 | 0 | 17.4% |
| `get_pr_reviews` | 22 | 0 | 0 | 0% |
| `get_issue` | 21 | 0 | 0 | 0% |
| `list_pr_review_comments` | 17 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `get_branch` | 14 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 0 | 0 | 0% |
| `write` | 14 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `merge_pr` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 7 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 4 | 0 | 0 | 0% |
| `list_prs` | 4 | 0 | 0 | 0% |
| `update_pr` | 4 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 647 | 63.4% |
| `search` | 131 | 12.8% |
| `open` | 112 | 11% |
| `edit` | 93 | 9.1% |
| `verify` | 37 | 3.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 22 | 73.3% |
| `environment` | 2 | 6.7% |
| `web-search` | 2 | 6.7% |
| `writing/japanese` | 2 | 6.7% |
| `delivery/pipeline-setup` | 1 | 3.3% |
| `pipeline-setup` | 1 | 3.3% |

## Last year

50 sessions.

**Ran to an end without a report:** 14 of 49 sessions whose last run the core recorded as `completed` — 28.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**48,617,409 tokens** over 46 runs that reported them, **98.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**91.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 2,080,636 | 3,933,307 | 3,933,307 | 48,617,409 |
| messages per session | 74 | 220 | 269 | 269 | 4,947 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 20 | 40% |
| `engineer` | 17 | 34% |
| `atomaton` | 13 | 26% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,020 | 17 | 23 | 1.7% |
| `read` | 546 | 2 | 3 | 0.4% |
| `grep` | 285 | 2 | 0 | 0.7% |
| `edit` | 211 | 4 | 0 | 1.9% |
| `fetch` | 79 | 1 | 0 | 1.3% |
| `get_check_runs` | 45 | 1 | 0 | 2.2% |
| `get_pr` | 45 | 0 | 0 | 0% |
| `glob` | 35 | 0 | 0 | 0% |
| `list` | 32 | 1 | 0 | 3.1% |
| `commit_and_push` | 31 | 4 | 0 | 12.9% |
| `load_skill` | 30 | 0 | 0 | 0% |
| `check_merge_readiness` | 27 | 0 | 0 | 0% |
| `get_issue_comments` | 27 | 0 | 0 | 0% |
| `create_pr` | 23 | 4 | 0 | 17.4% |
| `get_pr_diff` | 23 | 4 | 0 | 17.4% |
| `get_pr_reviews` | 22 | 0 | 0 | 0% |
| `get_issue` | 21 | 0 | 0 | 0% |
| `list_pr_review_comments` | 17 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `get_branch` | 14 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 0 | 0 | 0% |
| `write` | 14 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `merge_pr` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 7 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 4 | 0 | 0 | 0% |
| `list_prs` | 4 | 0 | 0 | 0% |
| `update_pr` | 4 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 647 | 63.4% |
| `search` | 131 | 12.8% |
| `open` | 112 | 11% |
| `edit` | 93 | 9.1% |
| `verify` | 37 | 3.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 22 | 73.3% |
| `environment` | 2 | 6.7% |
| `web-search` | 2 | 6.7% |
| `writing/japanese` | 2 | 6.7% |
| `delivery/pipeline-setup` | 1 | 3.3% |
| `pipeline-setup` | 1 | 3.3% |

## All time

52 sessions.

**Ran to an end without a report:** 14 of 49 sessions whose last run the core recorded as `completed` — 28.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 2 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**48,617,409 tokens** over 46 runs that reported them, **98.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**91.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 2,080,636 | 3,933,307 | 3,933,307 | 48,617,409 |
| messages per session | 73 | 208 | 269 | 269 | 4,953 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 20 | 38.5% |
| `engineer` | 19 | 36.5% |
| `atomaton` | 13 | 25% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,020 | 17 | 23 | 1.7% |
| `read` | 546 | 2 | 3 | 0.4% |
| `grep` | 285 | 2 | 0 | 0.7% |
| `edit` | 211 | 4 | 0 | 1.9% |
| `fetch` | 79 | 1 | 0 | 1.3% |
| `get_check_runs` | 45 | 1 | 0 | 2.2% |
| `get_pr` | 45 | 0 | 0 | 0% |
| `glob` | 35 | 0 | 0 | 0% |
| `list` | 32 | 1 | 0 | 3.1% |
| `commit_and_push` | 31 | 4 | 0 | 12.9% |
| `load_skill` | 30 | 0 | 0 | 0% |
| `check_merge_readiness` | 27 | 0 | 0 | 0% |
| `get_issue_comments` | 27 | 0 | 0 | 0% |
| `create_pr` | 23 | 4 | 0 | 17.4% |
| `get_pr_diff` | 23 | 4 | 0 | 17.4% |
| `get_pr_reviews` | 22 | 0 | 0 | 0% |
| `get_issue` | 21 | 0 | 0 | 0% |
| `list_pr_review_comments` | 17 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `get_branch` | 14 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 0 | 0 | 0% |
| `write` | 14 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `merge_pr` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 7 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 4 | 0 | 0 | 0% |
| `list_prs` | 4 | 0 | 0 | 0% |
| `update_pr` | 4 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 647 | 63.4% |
| `search` | 131 | 12.8% |
| `open` | 112 | 11% |
| `edit` | 93 | 9.1% |
| `verify` | 37 | 3.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 22 | 73.3% |
| `environment` | 2 | 6.7% |
| `web-search` | 2 | 6.7% |
| `writing/japanese` | 2 | 6.7% |
| `delivery/pipeline-setup` | 1 | 3.3% |
| `pipeline-setup` | 1 | 3.3% |

## Degraded answers

A tool can answer and report that it answered badly — a search that came back unranked, a log that went nowhere. The call succeeded, so it is neither a failure nor a refusal, and it is easy for one of these to run for months with nobody reading it. **Read `last seen` before `reports`**: an old count is a fixed fault. That date is when the session file was last written, which is the run that touched it last and not necessarily the run that reported the problem — so it errs recent.

Nothing reported a problem alongside an answer.

## Never used

Over all time, because something used once a year is still used. Each of these sits in the prompt of every run and returns nothing.

Every declared server has been called at least once.

Skills never loaded:

- `agent-prompt-surface`
- `customer-doc`
- `gh-actions-surface`
- `invariant-shape`
- `on-demand-audit`
- `secrets-in-a-check`
- `vector-design`
- `visual-design`
