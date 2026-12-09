# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-09.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 45 | 0% | 134 | 1,033 | 13 | 11.0 |
| Last 30 days | 88 | 6.8% | 129 | 1,033 | 13 | 10.5 |
| Last year | 88 | 6.8% | 129 | 1,033 | 13 | 10.5 |
| All time | 88 | 6.8% | 129 | 1,033 | 13 | 10.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 82 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

26 sessions.

**Ran to an end without a report:** 7 of 26 sessions whose last run the core recorded as `completed` — 26.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**25,038,904 tokens** over 24 runs that reported them, **98.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 782,252 | 1,722,134 | 3,887,962 | 3,887,962 | 25,038,904 |
| messages per session | 74 | 220 | 264 | 264 | 2,316 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 9 | 34.6% |
| `reviewer` | 9 | 34.6% |
| `engineer` | 8 | 30.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 399 | 5 | 14 | 1.3% |
| `read` | 283 | 1 | 2 | 0.4% |
| `grep` | 147 | 1 | 0 | 0.7% |
| `edit` | 97 | 1 | 0 | 1% |
| `fetch` | 44 | 1 | 0 | 2.3% |
| `get_check_runs` | 26 | 1 | 0 | 3.8% |
| `glob` | 22 | 0 | 0 | 0% |
| `get_pr` | 21 | 0 | 0 | 0% |
| `get_issue_comments` | 17 | 0 | 0 | 0% |
| `commit_and_push` | 15 | 3 | 0 | 20% |
| `load_skill` | 15 | 0 | 0 | 0% |
| `get_issue` | 13 | 0 | 0 | 0% |
| `check_merge_readiness` | 12 | 0 | 0 | 0% |
| `get_pr_diff` | 12 | 4 | 0 | 33.3% |
| `list` | 12 | 0 | 0 | 0% |
| `create_pr` | 10 | 1 | 0 | 10% |
| `get_pr_reviews` | 10 | 0 | 0 | 0% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `list_pr_review_comments` | 7 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 5 | 0 | 0 | 0% |
| `write` | 5 | 0 | 0 | 0% |
| `merge_pr` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `launch_sub_agent` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `update_pr` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 251 | 62.9% |
| `search` | 54 | 13.5% |
| `edit` | 40 | 10% |
| `open` | 30 | 7.5% |
| `verify` | 24 | 6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 13 | 86.7% |
| `web-search` | 2 | 13.3% |

## Last 30 days

48 sessions.

**Ran to an end without a report:** 13 of 47 sessions whose last run the core recorded as `completed` — 27.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**42,424,760 tokens** over 44 runs that reported them, **98.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**91.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 789,461 | 1,722,134 | 3,887,962 | 3,887,962 | 42,424,760 |
| messages per session | 73 | 220 | 264 | 264 | 4,509 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 20 | 41.7% |
| `engineer` | 15 | 31.3% |
| `atomaton` | 13 | 27.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 908 | 17 | 19 | 1.9% |
| `read` | 513 | 2 | 2 | 0.4% |
| `grep` | 281 | 2 | 0 | 0.7% |
| `edit` | 169 | 2 | 0 | 1.2% |
| `fetch` | 75 | 1 | 0 | 1.3% |
| `get_check_runs` | 43 | 1 | 0 | 2.3% |
| `get_pr` | 43 | 0 | 0 | 0% |
| `glob` | 35 | 0 | 0 | 0% |
| `list` | 32 | 1 | 0 | 3.1% |
| `load_skill` | 28 | 0 | 0 | 0% |
| `commit_and_push` | 27 | 3 | 0 | 11.1% |
| `get_issue_comments` | 27 | 0 | 0 | 0% |
| `check_merge_readiness` | 26 | 0 | 0 | 0% |
| `get_pr_diff` | 22 | 4 | 0 | 18.2% |
| `get_pr_reviews` | 22 | 0 | 0 | 0% |
| `create_pr` | 21 | 4 | 0 | 19% |
| `get_issue` | 20 | 0 | 0 | 0% |
| `list_pr_review_comments` | 17 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 13 | 0 | 0 | 0% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `write` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `merge_pr` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `list_prs` | 4 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `launch_sub_agent` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `update_pr` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 550 | 60.6% |
| `search` | 129 | 14.2% |
| `open` | 112 | 12.3% |
| `edit` | 80 | 8.8% |
| `verify` | 37 | 4.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 21 | 75% |
| `environment` | 2 | 7.1% |
| `web-search` | 2 | 7.1% |
| `writing/japanese` | 2 | 7.1% |
| `delivery/pipeline-setup` | 1 | 3.6% |

## Last year

48 sessions.

**Ran to an end without a report:** 13 of 47 sessions whose last run the core recorded as `completed` — 27.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**42,424,760 tokens** over 44 runs that reported them, **98.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**91.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 789,461 | 1,722,134 | 3,887,962 | 3,887,962 | 42,424,760 |
| messages per session | 73 | 220 | 264 | 264 | 4,509 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 20 | 41.7% |
| `engineer` | 15 | 31.3% |
| `atomaton` | 13 | 27.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 908 | 17 | 19 | 1.9% |
| `read` | 513 | 2 | 2 | 0.4% |
| `grep` | 281 | 2 | 0 | 0.7% |
| `edit` | 169 | 2 | 0 | 1.2% |
| `fetch` | 75 | 1 | 0 | 1.3% |
| `get_check_runs` | 43 | 1 | 0 | 2.3% |
| `get_pr` | 43 | 0 | 0 | 0% |
| `glob` | 35 | 0 | 0 | 0% |
| `list` | 32 | 1 | 0 | 3.1% |
| `load_skill` | 28 | 0 | 0 | 0% |
| `commit_and_push` | 27 | 3 | 0 | 11.1% |
| `get_issue_comments` | 27 | 0 | 0 | 0% |
| `check_merge_readiness` | 26 | 0 | 0 | 0% |
| `get_pr_diff` | 22 | 4 | 0 | 18.2% |
| `get_pr_reviews` | 22 | 0 | 0 | 0% |
| `create_pr` | 21 | 4 | 0 | 19% |
| `get_issue` | 20 | 0 | 0 | 0% |
| `list_pr_review_comments` | 17 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 13 | 0 | 0 | 0% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `write` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `merge_pr` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `list_prs` | 4 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `launch_sub_agent` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `update_pr` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 550 | 60.6% |
| `search` | 129 | 14.2% |
| `open` | 112 | 12.3% |
| `edit` | 80 | 8.8% |
| `verify` | 37 | 4.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 21 | 75% |
| `environment` | 2 | 7.1% |
| `web-search` | 2 | 7.1% |
| `writing/japanese` | 2 | 7.1% |
| `delivery/pipeline-setup` | 1 | 3.6% |

## All time

49 sessions.

**Ran to an end without a report:** 13 of 47 sessions whose last run the core recorded as `completed` — 27.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 1 session with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**42,424,760 tokens** over 44 runs that reported them, **98.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**91.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 789,461 | 1,722,134 | 3,887,962 | 3,887,962 | 42,424,760 |
| messages per session | 72 | 220 | 264 | 264 | 4,512 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 20 | 40.8% |
| `engineer` | 16 | 32.7% |
| `atomaton` | 13 | 26.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 908 | 17 | 19 | 1.9% |
| `read` | 513 | 2 | 2 | 0.4% |
| `grep` | 281 | 2 | 0 | 0.7% |
| `edit` | 169 | 2 | 0 | 1.2% |
| `fetch` | 75 | 1 | 0 | 1.3% |
| `get_check_runs` | 43 | 1 | 0 | 2.3% |
| `get_pr` | 43 | 0 | 0 | 0% |
| `glob` | 35 | 0 | 0 | 0% |
| `list` | 32 | 1 | 0 | 3.1% |
| `load_skill` | 28 | 0 | 0 | 0% |
| `commit_and_push` | 27 | 3 | 0 | 11.1% |
| `get_issue_comments` | 27 | 0 | 0 | 0% |
| `check_merge_readiness` | 26 | 0 | 0 | 0% |
| `get_pr_diff` | 22 | 4 | 0 | 18.2% |
| `get_pr_reviews` | 22 | 0 | 0 | 0% |
| `create_pr` | 21 | 4 | 0 | 19% |
| `get_issue` | 20 | 0 | 0 | 0% |
| `list_pr_review_comments` | 17 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 13 | 0 | 0 | 0% |
| `get_branch` | 12 | 0 | 0 | 0% |
| `write` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `merge_pr` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `list_prs` | 4 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `launch_sub_agent` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `update_pr` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 550 | 60.6% |
| `search` | 129 | 14.2% |
| `open` | 112 | 12.3% |
| `edit` | 80 | 8.8% |
| `verify` | 37 | 4.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 21 | 75% |
| `environment` | 2 | 7.1% |
| `web-search` | 2 | 7.1% |
| `writing/japanese` | 2 | 7.1% |
| `delivery/pipeline-setup` | 1 | 3.6% |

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
- `pipeline-setup`
- `secrets-in-a-check`
- `vector-design`
- `visual-design`
