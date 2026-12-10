# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-10.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 100 | 3% | 134 | 1,033 | 15 | 11.5 |
| Last 30 days | 149 | 6% | 129 | 1,033 | 13 | 10.7 |
| Last year | 149 | 6% | 129 | 1,033 | 13 | 10.7 |
| All time | 149 | 6% | 129 | 1,033 | 13 | 10.7 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 140 |
| `failed` | 8 |
| `stopped` | 1 |

## Last 7 days

46 sessions.

**Ran to an end without a report:** 16 of 45 sessions whose last run the core recorded as `completed` — 35.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**64,919,966 tokens** over 38 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.1% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,292,462 | 3,933,307 | 5,948,647 | 5,948,647 | 64,919,966 |
| messages per session | 98 | 245 | 294 | 294 | 5,378 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 16 | 34.8% |
| `reviewer` | 16 | 34.8% |
| `atomaton` | 14 | 30.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 997 | 6 | 31 | 0.6% |
| `read` | 615 | 3 | 8 | 0.5% |
| `grep` | 311 | 2 | 0 | 0.6% |
| `edit` | 288 | 8 | 0 | 2.8% |
| `fetch` | 75 | 2 | 0 | 2.7% |
| `get_check_runs` | 52 | 4 | 0 | 7.7% |
| `get_pr` | 39 | 0 | 0 | 0% |
| `commit_and_push` | 33 | 6 | 0 | 18.2% |
| `load_skill` | 32 | 0 | 0 | 0% |
| `get_issue_comments` | 31 | 0 | 0 | 0% |
| `get_issue` | 26 | 0 | 0 | 0% |
| `get_pr_diff` | 24 | 1 | 0 | 4.2% |
| `check_merge_readiness` | 23 | 0 | 0 | 0% |
| `create_pr` | 23 | 2 | 0 | 8.7% |
| `get_branch` | 21 | 0 | 0 | 0% |
| `glob` | 21 | 0 | 0 | 0% |
| `get_pr_reviews` | 19 | 0 | 0 | 0% |
| `list` | 18 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 1 | 0 | 7.1% |
| `list_pr_review_comments` | 12 | 0 | 0 | 0% |
| `merge_pr` | 12 | 0 | 0 | 0% |
| `write` | 11 | 0 | 0 | 0% |
| `create_sub_issue` | 10 | 0 | 0 | 0% |
| `launch_sub_agent` | 10 | 0 | 0 | 0% |
| `search_code` | 7 | 0 | 0 | 0% |
| `update_pr` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `search_issues` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 3 | 2 | 0 | 66.7% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 705 | 70.7% |
| `search` | 112 | 11.2% |
| `edit` | 108 | 10.8% |
| `open` | 43 | 4.3% |
| `verify` | 29 | 2.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 29 | 90.6% |
| `web-search` | 2 | 6.3% |
| `pipeline-setup` | 1 | 3.1% |

## Last 30 days

72 sessions.

**Ran to an end without a report:** 22 of 70 sessions whose last run the core recorded as `completed` — 31.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**86,679,135 tokens** over 63 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 3,448,809 | 5,948,647 | 5,948,647 | 86,679,135 |
| messages per session | 80 | 229 | 294 | 294 | 7,819 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 29 | 40.3% |
| `engineer` | 25 | 34.7% |
| `atomaton` | 18 | 25% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,547 | 19 | 36 | 1.2% |
| `read` | 872 | 4 | 8 | 0.5% |
| `grep` | 459 | 3 | 0 | 0.7% |
| `edit` | 362 | 9 | 0 | 2.5% |
| `fetch` | 111 | 2 | 0 | 1.8% |
| `get_check_runs` | 73 | 4 | 0 | 5.5% |
| `get_pr` | 65 | 0 | 0 | 0% |
| `commit_and_push` | 47 | 6 | 0 | 12.8% |
| `glob` | 45 | 0 | 0 | 0% |
| `load_skill` | 45 | 0 | 0 | 0% |
| `get_issue_comments` | 43 | 0 | 0 | 0% |
| `list` | 42 | 1 | 0 | 2.4% |
| `check_merge_readiness` | 40 | 0 | 0 | 0% |
| `get_pr_diff` | 37 | 4 | 0 | 10.8% |
| `create_pr` | 35 | 5 | 0 | 14.3% |
| `get_issue` | 34 | 0 | 0 | 0% |
| `get_pr_reviews` | 33 | 0 | 0 | 0% |
| `get_branch` | 26 | 0 | 0 | 0% |
| `list_pr_review_comments` | 24 | 0 | 0 | 0% |
| `request_close_issue` | 22 | 1 | 0 | 4.5% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 15 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `create_sub_issue` | 10 | 0 | 0 | 0% |
| `launch_sub_agent` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `list_prs` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 3 | 2 | 0 | 66.7% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,043 | 67.4% |
| `search` | 187 | 12.1% |
| `edit` | 148 | 9.6% |
| `open` | 127 | 8.2% |
| `verify` | 42 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 37 | 82.2% |
| `environment` | 2 | 4.4% |
| `web-search` | 2 | 4.4% |
| `writing/japanese` | 2 | 4.4% |
| `delivery/pipeline-setup` | 1 | 2.2% |
| `pipeline-setup` | 1 | 2.2% |

## Last year

72 sessions.

**Ran to an end without a report:** 22 of 70 sessions whose last run the core recorded as `completed` — 31.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**86,679,135 tokens** over 63 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 3,448,809 | 5,948,647 | 5,948,647 | 86,679,135 |
| messages per session | 80 | 229 | 294 | 294 | 7,819 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 29 | 40.3% |
| `engineer` | 25 | 34.7% |
| `atomaton` | 18 | 25% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,547 | 19 | 36 | 1.2% |
| `read` | 872 | 4 | 8 | 0.5% |
| `grep` | 459 | 3 | 0 | 0.7% |
| `edit` | 362 | 9 | 0 | 2.5% |
| `fetch` | 111 | 2 | 0 | 1.8% |
| `get_check_runs` | 73 | 4 | 0 | 5.5% |
| `get_pr` | 65 | 0 | 0 | 0% |
| `commit_and_push` | 47 | 6 | 0 | 12.8% |
| `glob` | 45 | 0 | 0 | 0% |
| `load_skill` | 45 | 0 | 0 | 0% |
| `get_issue_comments` | 43 | 0 | 0 | 0% |
| `list` | 42 | 1 | 0 | 2.4% |
| `check_merge_readiness` | 40 | 0 | 0 | 0% |
| `get_pr_diff` | 37 | 4 | 0 | 10.8% |
| `create_pr` | 35 | 5 | 0 | 14.3% |
| `get_issue` | 34 | 0 | 0 | 0% |
| `get_pr_reviews` | 33 | 0 | 0 | 0% |
| `get_branch` | 26 | 0 | 0 | 0% |
| `list_pr_review_comments` | 24 | 0 | 0 | 0% |
| `request_close_issue` | 22 | 1 | 0 | 4.5% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 15 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `create_sub_issue` | 10 | 0 | 0 | 0% |
| `launch_sub_agent` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `list_prs` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 3 | 2 | 0 | 66.7% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,043 | 67.4% |
| `search` | 187 | 12.1% |
| `edit` | 148 | 9.6% |
| `open` | 127 | 8.2% |
| `verify` | 42 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 37 | 82.2% |
| `environment` | 2 | 4.4% |
| `web-search` | 2 | 4.4% |
| `writing/japanese` | 2 | 4.4% |
| `delivery/pipeline-setup` | 1 | 2.2% |
| `pipeline-setup` | 1 | 2.2% |

## All time

75 sessions.

**Ran to an end without a report:** 22 of 70 sessions whose last run the core recorded as `completed` — 31.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 3 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**86,679,135 tokens** over 63 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 3,448,809 | 5,948,647 | 5,948,647 | 86,679,135 |
| messages per session | 75 | 229 | 294 | 294 | 7,828 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 29 | 38.7% |
| `engineer` | 28 | 37.3% |
| `atomaton` | 18 | 24% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,547 | 19 | 36 | 1.2% |
| `read` | 872 | 4 | 8 | 0.5% |
| `grep` | 459 | 3 | 0 | 0.7% |
| `edit` | 362 | 9 | 0 | 2.5% |
| `fetch` | 111 | 2 | 0 | 1.8% |
| `get_check_runs` | 73 | 4 | 0 | 5.5% |
| `get_pr` | 65 | 0 | 0 | 0% |
| `commit_and_push` | 47 | 6 | 0 | 12.8% |
| `glob` | 45 | 0 | 0 | 0% |
| `load_skill` | 45 | 0 | 0 | 0% |
| `get_issue_comments` | 43 | 0 | 0 | 0% |
| `list` | 42 | 1 | 0 | 2.4% |
| `check_merge_readiness` | 40 | 0 | 0 | 0% |
| `get_pr_diff` | 37 | 4 | 0 | 10.8% |
| `create_pr` | 35 | 5 | 0 | 14.3% |
| `get_issue` | 34 | 0 | 0 | 0% |
| `get_pr_reviews` | 33 | 0 | 0 | 0% |
| `get_branch` | 26 | 0 | 0 | 0% |
| `list_pr_review_comments` | 24 | 0 | 0 | 0% |
| `request_close_issue` | 22 | 1 | 0 | 4.5% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 15 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `create_sub_issue` | 10 | 0 | 0 | 0% |
| `launch_sub_agent` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `list_prs` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 3 | 2 | 0 | 66.7% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,043 | 67.4% |
| `search` | 187 | 12.1% |
| `edit` | 148 | 9.6% |
| `open` | 127 | 8.2% |
| `verify` | 42 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 37 | 82.2% |
| `environment` | 2 | 4.4% |
| `web-search` | 2 | 4.4% |
| `writing/japanese` | 2 | 4.4% |
| `delivery/pipeline-setup` | 1 | 2.2% |
| `pipeline-setup` | 1 | 2.2% |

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
