# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-09.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 69 | 0% | 135 | 1,033 | 15 | 10.5 |
| Last 30 days | 112 | 5.4% | 129 | 1,033 | 13 | 10.3 |
| Last year | 112 | 5.4% | 129 | 1,033 | 13 | 10.3 |
| All time | 112 | 5.4% | 129 | 1,033 | 13 | 10.3 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 106 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

37 sessions.

**Ran to an end without a report:** 11 of 37 sessions whose last run the core recorded as `completed` — 29.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**52,639,997 tokens** over 35 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 3,887,962 | 5,948,647 | 5,948,647 | 52,639,997 |
| messages per session | 80 | 245 | 274 | 274 | 4,029 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 13 | 35.1% |
| `atomaton` | 12 | 32.4% |
| `reviewer` | 12 | 32.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 764 | 7 | 25 | 0.9% |
| `read` | 430 | 3 | 6 | 0.7% |
| `edit` | 227 | 6 | 0 | 2.6% |
| `grep` | 219 | 1 | 0 | 0.5% |
| `fetch` | 70 | 2 | 0 | 2.9% |
| `get_check_runs` | 43 | 3 | 0 | 7% |
| `get_pr` | 31 | 0 | 0 | 0% |
| `commit_and_push` | 28 | 6 | 0 | 21.4% |
| `glob` | 28 | 0 | 0 | 0% |
| `load_skill` | 23 | 0 | 0 | 0% |
| `get_issue_comments` | 20 | 0 | 0 | 0% |
| `get_pr_diff` | 19 | 4 | 0 | 21.1% |
| `check_merge_readiness` | 18 | 0 | 0 | 0% |
| `get_issue` | 18 | 0 | 0 | 0% |
| `list` | 17 | 0 | 0 | 0% |
| `create_pr` | 16 | 1 | 0 | 6.3% |
| `get_branch` | 16 | 0 | 0 | 0% |
| `get_pr_reviews` | 13 | 0 | 0 | 0% |
| `write` | 12 | 0 | 0 | 0% |
| `request_close_issue` | 10 | 1 | 0 | 10% |
| `list_pr_review_comments` | 9 | 0 | 0 | 0% |
| `merge_pr` | 8 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `list_prs` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 2 | 0 | 100% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 550 | 72% |
| `edit` | 84 | 11% |
| `search` | 67 | 8.8% |
| `open` | 34 | 4.5% |
| `verify` | 29 | 3.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 20 | 87% |
| `web-search` | 2 | 8.7% |
| `pipeline-setup` | 1 | 4.3% |

## Last 30 days

59 sessions.

**Ran to an end without a report:** 17 of 58 sessions whose last run the core recorded as `completed` — 29.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**70,025,853 tokens** over 55 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 795,110 | 3,448,809 | 5,948,647 | 5,948,647 | 70,025,853 |
| messages per session | 75 | 240 | 274 | 274 | 6,222 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 23 | 39% |
| `engineer` | 20 | 33.9% |
| `atomaton` | 16 | 27.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,273 | 19 | 30 | 1.5% |
| `read` | 660 | 4 | 6 | 0.6% |
| `grep` | 353 | 2 | 0 | 0.6% |
| `edit` | 299 | 7 | 0 | 2.3% |
| `fetch` | 101 | 2 | 0 | 2% |
| `get_check_runs` | 60 | 3 | 0 | 5% |
| `get_pr` | 53 | 0 | 0 | 0% |
| `glob` | 41 | 0 | 0 | 0% |
| `commit_and_push` | 40 | 6 | 0 | 15% |
| `list` | 37 | 1 | 0 | 2.7% |
| `load_skill` | 36 | 0 | 0 | 0% |
| `check_merge_readiness` | 32 | 0 | 0 | 0% |
| `get_issue_comments` | 30 | 0 | 0 | 0% |
| `get_pr_diff` | 29 | 4 | 0 | 13.8% |
| `create_pr` | 27 | 4 | 0 | 14.8% |
| `get_issue` | 25 | 0 | 0 | 0% |
| `get_pr_reviews` | 25 | 0 | 0 | 0% |
| `get_branch` | 20 | 0 | 0 | 0% |
| `list_pr_review_comments` | 19 | 0 | 0 | 0% |
| `request_close_issue` | 18 | 1 | 0 | 5.6% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `merge_pr` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 2 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 849 | 66.7% |
| `search` | 142 | 11.2% |
| `edit` | 124 | 9.7% |
| `open` | 116 | 9.1% |
| `verify` | 42 | 3.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 28 | 77.8% |
| `environment` | 2 | 5.6% |
| `web-search` | 2 | 5.6% |
| `writing/japanese` | 2 | 5.6% |
| `delivery/pipeline-setup` | 1 | 2.8% |
| `pipeline-setup` | 1 | 2.8% |

## Last year

59 sessions.

**Ran to an end without a report:** 17 of 58 sessions whose last run the core recorded as `completed` — 29.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**70,025,853 tokens** over 55 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 795,110 | 3,448,809 | 5,948,647 | 5,948,647 | 70,025,853 |
| messages per session | 75 | 240 | 274 | 274 | 6,222 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 23 | 39% |
| `engineer` | 20 | 33.9% |
| `atomaton` | 16 | 27.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,273 | 19 | 30 | 1.5% |
| `read` | 660 | 4 | 6 | 0.6% |
| `grep` | 353 | 2 | 0 | 0.6% |
| `edit` | 299 | 7 | 0 | 2.3% |
| `fetch` | 101 | 2 | 0 | 2% |
| `get_check_runs` | 60 | 3 | 0 | 5% |
| `get_pr` | 53 | 0 | 0 | 0% |
| `glob` | 41 | 0 | 0 | 0% |
| `commit_and_push` | 40 | 6 | 0 | 15% |
| `list` | 37 | 1 | 0 | 2.7% |
| `load_skill` | 36 | 0 | 0 | 0% |
| `check_merge_readiness` | 32 | 0 | 0 | 0% |
| `get_issue_comments` | 30 | 0 | 0 | 0% |
| `get_pr_diff` | 29 | 4 | 0 | 13.8% |
| `create_pr` | 27 | 4 | 0 | 14.8% |
| `get_issue` | 25 | 0 | 0 | 0% |
| `get_pr_reviews` | 25 | 0 | 0 | 0% |
| `get_branch` | 20 | 0 | 0 | 0% |
| `list_pr_review_comments` | 19 | 0 | 0 | 0% |
| `request_close_issue` | 18 | 1 | 0 | 5.6% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `merge_pr` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 2 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 849 | 66.7% |
| `search` | 142 | 11.2% |
| `edit` | 124 | 9.7% |
| `open` | 116 | 9.1% |
| `verify` | 42 | 3.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 28 | 77.8% |
| `environment` | 2 | 5.6% |
| `web-search` | 2 | 5.6% |
| `writing/japanese` | 2 | 5.6% |
| `delivery/pipeline-setup` | 1 | 2.8% |
| `pipeline-setup` | 1 | 2.8% |

## All time

62 sessions.

**Ran to an end without a report:** 17 of 58 sessions whose last run the core recorded as `completed` — 29.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 3 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**70,025,853 tokens** over 55 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 795,110 | 3,448,809 | 5,948,647 | 5,948,647 | 70,025,853 |
| messages per session | 74 | 228 | 274 | 274 | 6,231 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 23 | 37.1% |
| `reviewer` | 23 | 37.1% |
| `atomaton` | 16 | 25.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,273 | 19 | 30 | 1.5% |
| `read` | 660 | 4 | 6 | 0.6% |
| `grep` | 353 | 2 | 0 | 0.6% |
| `edit` | 299 | 7 | 0 | 2.3% |
| `fetch` | 101 | 2 | 0 | 2% |
| `get_check_runs` | 60 | 3 | 0 | 5% |
| `get_pr` | 53 | 0 | 0 | 0% |
| `glob` | 41 | 0 | 0 | 0% |
| `commit_and_push` | 40 | 6 | 0 | 15% |
| `list` | 37 | 1 | 0 | 2.7% |
| `load_skill` | 36 | 0 | 0 | 0% |
| `check_merge_readiness` | 32 | 0 | 0 | 0% |
| `get_issue_comments` | 30 | 0 | 0 | 0% |
| `get_pr_diff` | 29 | 4 | 0 | 13.8% |
| `create_pr` | 27 | 4 | 0 | 14.8% |
| `get_issue` | 25 | 0 | 0 | 0% |
| `get_pr_reviews` | 25 | 0 | 0 | 0% |
| `get_branch` | 20 | 0 | 0 | 0% |
| `list_pr_review_comments` | 19 | 0 | 0 | 0% |
| `request_close_issue` | 18 | 1 | 0 | 5.6% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `merge_pr` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 2 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 849 | 66.7% |
| `search` | 142 | 11.2% |
| `edit` | 124 | 9.7% |
| `open` | 116 | 9.1% |
| `verify` | 42 | 3.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 28 | 77.8% |
| `environment` | 2 | 5.6% |
| `web-search` | 2 | 5.6% |
| `writing/japanese` | 2 | 5.6% |
| `delivery/pipeline-setup` | 1 | 2.8% |
| `pipeline-setup` | 1 | 2.8% |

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
