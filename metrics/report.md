# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-10.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 95 | 3.2% | 134 | 1,033 | 14 | 11.8 |
| Last 30 days | 144 | 6.3% | 129 | 1,033 | 13 | 10.9 |
| Last year | 144 | 6.3% | 129 | 1,033 | 13 | 10.9 |
| All time | 144 | 6.3% | 129 | 1,033 | 13 | 10.9 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 135 |
| `failed` | 8 |
| `stopped` | 1 |

## Last 7 days

43 sessions.

**Ran to an end without a report:** 15 of 42 sessions whose last run the core recorded as `completed` — 35.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**61,720,387 tokens** over 36 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.1% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,292,462 | 3,933,307 | 5,948,647 | 5,948,647 | 61,720,387 |
| messages per session | 93 | 245 | 294 | 294 | 5,067 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 15 | 34.9% |
| `atomaton` | 14 | 32.6% |
| `reviewer` | 14 | 32.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 963 | 6 | 31 | 0.6% |
| `read` | 549 | 3 | 8 | 0.5% |
| `grep` | 278 | 1 | 0 | 0.4% |
| `edit` | 276 | 8 | 0 | 2.9% |
| `fetch` | 71 | 2 | 0 | 2.8% |
| `get_check_runs` | 47 | 3 | 0 | 6.4% |
| `get_pr` | 35 | 0 | 0 | 0% |
| `commit_and_push` | 32 | 6 | 0 | 18.8% |
| `load_skill` | 30 | 0 | 0 | 0% |
| `get_issue_comments` | 28 | 0 | 0 | 0% |
| `get_issue` | 25 | 0 | 0 | 0% |
| `get_pr_diff` | 22 | 1 | 0 | 4.5% |
| `create_pr` | 21 | 2 | 0 | 9.5% |
| `glob` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 20 | 0 | 0 | 0% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `get_pr_reviews` | 17 | 0 | 0 | 0% |
| `list` | 16 | 0 | 0 | 0% |
| `request_close_issue` | 13 | 1 | 0 | 7.7% |
| `write` | 11 | 0 | 0 | 0% |
| `create_sub_issue` | 10 | 0 | 0 | 0% |
| `launch_sub_agent` | 10 | 0 | 0 | 0% |
| `list_pr_review_comments` | 10 | 0 | 0 | 0% |
| `merge_pr` | 10 | 0 | 0 | 0% |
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
| `other` | 680 | 70.6% |
| `edit` | 108 | 11.2% |
| `search` | 103 | 10.7% |
| `open` | 43 | 4.5% |
| `verify` | 29 | 3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 27 | 90% |
| `web-search` | 2 | 6.7% |
| `pipeline-setup` | 1 | 3.3% |

## Last 30 days

69 sessions.

**Ran to an end without a report:** 21 of 67 sessions whose last run the core recorded as `completed` — 31.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**83,479,556 tokens** over 61 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 3,448,809 | 5,948,647 | 5,948,647 | 83,479,556 |
| messages per session | 80 | 240 | 294 | 294 | 7,508 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 27 | 39.1% |
| `engineer` | 24 | 34.8% |
| `atomaton` | 18 | 26.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,513 | 19 | 36 | 1.3% |
| `read` | 806 | 4 | 8 | 0.5% |
| `grep` | 426 | 2 | 0 | 0.5% |
| `edit` | 350 | 9 | 0 | 2.6% |
| `fetch` | 107 | 2 | 0 | 1.9% |
| `get_check_runs` | 68 | 3 | 0 | 4.4% |
| `get_pr` | 61 | 0 | 0 | 0% |
| `commit_and_push` | 46 | 6 | 0 | 13% |
| `glob` | 45 | 0 | 0 | 0% |
| `load_skill` | 43 | 0 | 0 | 0% |
| `get_issue_comments` | 40 | 0 | 0 | 0% |
| `list` | 40 | 1 | 0 | 2.5% |
| `check_merge_readiness` | 37 | 0 | 0 | 0% |
| `get_pr_diff` | 35 | 4 | 0 | 11.4% |
| `create_pr` | 33 | 5 | 0 | 15.2% |
| `get_issue` | 33 | 0 | 0 | 0% |
| `get_pr_reviews` | 31 | 0 | 0 | 0% |
| `get_branch` | 23 | 0 | 0 | 0% |
| `list_pr_review_comments` | 22 | 0 | 0 | 0% |
| `request_close_issue` | 21 | 1 | 0 | 4.8% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 13 | 0 | 0 | 0% |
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
| `other` | 1,018 | 67.3% |
| `search` | 178 | 11.8% |
| `edit` | 148 | 9.8% |
| `open` | 127 | 8.4% |
| `verify` | 42 | 2.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 35 | 81.4% |
| `environment` | 2 | 4.7% |
| `web-search` | 2 | 4.7% |
| `writing/japanese` | 2 | 4.7% |
| `delivery/pipeline-setup` | 1 | 2.3% |
| `pipeline-setup` | 1 | 2.3% |

## Last year

69 sessions.

**Ran to an end without a report:** 21 of 67 sessions whose last run the core recorded as `completed` — 31.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**83,479,556 tokens** over 61 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 3,448,809 | 5,948,647 | 5,948,647 | 83,479,556 |
| messages per session | 80 | 240 | 294 | 294 | 7,508 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 27 | 39.1% |
| `engineer` | 24 | 34.8% |
| `atomaton` | 18 | 26.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,513 | 19 | 36 | 1.3% |
| `read` | 806 | 4 | 8 | 0.5% |
| `grep` | 426 | 2 | 0 | 0.5% |
| `edit` | 350 | 9 | 0 | 2.6% |
| `fetch` | 107 | 2 | 0 | 1.9% |
| `get_check_runs` | 68 | 3 | 0 | 4.4% |
| `get_pr` | 61 | 0 | 0 | 0% |
| `commit_and_push` | 46 | 6 | 0 | 13% |
| `glob` | 45 | 0 | 0 | 0% |
| `load_skill` | 43 | 0 | 0 | 0% |
| `get_issue_comments` | 40 | 0 | 0 | 0% |
| `list` | 40 | 1 | 0 | 2.5% |
| `check_merge_readiness` | 37 | 0 | 0 | 0% |
| `get_pr_diff` | 35 | 4 | 0 | 11.4% |
| `create_pr` | 33 | 5 | 0 | 15.2% |
| `get_issue` | 33 | 0 | 0 | 0% |
| `get_pr_reviews` | 31 | 0 | 0 | 0% |
| `get_branch` | 23 | 0 | 0 | 0% |
| `list_pr_review_comments` | 22 | 0 | 0 | 0% |
| `request_close_issue` | 21 | 1 | 0 | 4.8% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 13 | 0 | 0 | 0% |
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
| `other` | 1,018 | 67.3% |
| `search` | 178 | 11.8% |
| `edit` | 148 | 9.8% |
| `open` | 127 | 8.4% |
| `verify` | 42 | 2.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 35 | 81.4% |
| `environment` | 2 | 4.7% |
| `web-search` | 2 | 4.7% |
| `writing/japanese` | 2 | 4.7% |
| `delivery/pipeline-setup` | 1 | 2.3% |
| `pipeline-setup` | 1 | 2.3% |

## All time

72 sessions.

**Ran to an end without a report:** 21 of 67 sessions whose last run the core recorded as `completed` — 31.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 3 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**83,479,556 tokens** over 61 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 3,448,809 | 5,948,647 | 5,948,647 | 83,479,556 |
| messages per session | 75 | 229 | 294 | 294 | 7,517 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 27 | 37.5% |
| `reviewer` | 27 | 37.5% |
| `atomaton` | 18 | 25% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,513 | 19 | 36 | 1.3% |
| `read` | 806 | 4 | 8 | 0.5% |
| `grep` | 426 | 2 | 0 | 0.5% |
| `edit` | 350 | 9 | 0 | 2.6% |
| `fetch` | 107 | 2 | 0 | 1.9% |
| `get_check_runs` | 68 | 3 | 0 | 4.4% |
| `get_pr` | 61 | 0 | 0 | 0% |
| `commit_and_push` | 46 | 6 | 0 | 13% |
| `glob` | 45 | 0 | 0 | 0% |
| `load_skill` | 43 | 0 | 0 | 0% |
| `get_issue_comments` | 40 | 0 | 0 | 0% |
| `list` | 40 | 1 | 0 | 2.5% |
| `check_merge_readiness` | 37 | 0 | 0 | 0% |
| `get_pr_diff` | 35 | 4 | 0 | 11.4% |
| `create_pr` | 33 | 5 | 0 | 15.2% |
| `get_issue` | 33 | 0 | 0 | 0% |
| `get_pr_reviews` | 31 | 0 | 0 | 0% |
| `get_branch` | 23 | 0 | 0 | 0% |
| `list_pr_review_comments` | 22 | 0 | 0 | 0% |
| `request_close_issue` | 21 | 1 | 0 | 4.8% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 13 | 0 | 0 | 0% |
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
| `other` | 1,018 | 67.3% |
| `search` | 178 | 11.8% |
| `edit` | 148 | 9.8% |
| `open` | 127 | 8.4% |
| `verify` | 42 | 2.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 35 | 81.4% |
| `environment` | 2 | 4.7% |
| `web-search` | 2 | 4.7% |
| `writing/japanese` | 2 | 4.7% |
| `delivery/pipeline-setup` | 1 | 2.3% |
| `pipeline-setup` | 1 | 2.3% |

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
