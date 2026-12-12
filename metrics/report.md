# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-12.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 95 | 3.2% | 134 | 967 | 17 | 11.0 |
| Last 30 days | 153 | 5.9% | 129 | 1,033 | 13 | 10.8 |
| Last year | 153 | 5.9% | 129 | 1,033 | 13 | 10.8 |
| All time | 153 | 5.9% | 129 | 1,033 | 13 | 10.8 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 144 |
| `failed` | 8 |
| `stopped` | 1 |

## Last 7 days

41 sessions.

**Ran to an end without a report:** 16 of 40 sessions whose last run the core recorded as `completed` — 40%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**64,014,442 tokens** over 35 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,449,032 | 3,933,307 | 5,948,647 | 5,948,647 | 64,014,442 |
| messages per session | 98 | 245 | 294 | 294 | 5,073 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 15 | 36.6% |
| `reviewer` | 14 | 34.1% |
| `atomaton` | 12 | 29.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 936 | 5 | 27 | 0.5% |
| `read` | 569 | 2 | 8 | 0.4% |
| `grep` | 288 | 2 | 0 | 0.7% |
| `edit` | 277 | 8 | 0 | 2.9% |
| `fetch` | 81 | 4 | 0 | 4.9% |
| `get_check_runs` | 49 | 4 | 0 | 8.2% |
| `get_pr` | 33 | 0 | 0 | 0% |
| `get_issue_comments` | 30 | 0 | 0 | 0% |
| `commit_and_push` | 29 | 4 | 0 | 13.8% |
| `load_skill` | 28 | 0 | 0 | 0% |
| `get_issue` | 26 | 0 | 0 | 0% |
| `create_pr` | 21 | 2 | 0 | 9.5% |
| `get_branch` | 21 | 0 | 0 | 0% |
| `get_pr_diff` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 20 | 0 | 0 | 0% |
| `get_pr_reviews` | 17 | 0 | 0 | 0% |
| `glob` | 16 | 0 | 0 | 0% |
| `list` | 14 | 0 | 0 | 0% |
| `request_close_issue` | 13 | 1 | 0 | 7.7% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `list_pr_review_comments` | 11 | 0 | 0 | 0% |
| `merge_pr` | 11 | 0 | 0 | 0% |
| `write` | 10 | 0 | 0 | 0% |
| `search_code` | 7 | 0 | 0 | 0% |
| `update_pr` | 7 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 1 | 0 | 50% |
| `sync_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 656 | 70.1% |
| `search` | 112 | 12% |
| `edit` | 100 | 10.7% |
| `open` | 41 | 4.4% |
| `verify` | 27 | 2.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 24 | 85.7% |
| `web-search` | 3 | 10.7% |
| `pipeline-setup` | 1 | 3.6% |

## Last 30 days

74 sessions.

**Ran to an end without a report:** 23 of 72 sessions whose last run the core recorded as `completed` — 31.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**88,350,008 tokens** over 65 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 3,448,809 | 5,948,647 | 5,948,647 | 88,350,008 |
| messages per session | 80 | 229 | 294 | 294 | 7,919 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 29 | 39.2% |
| `engineer` | 25 | 33.8% |
| `atomaton` | 20 | 27% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,548 | 19 | 36 | 1.2% |
| `read` | 881 | 4 | 8 | 0.5% |
| `grep` | 462 | 3 | 0 | 0.6% |
| `edit` | 362 | 9 | 0 | 2.5% |
| `fetch` | 128 | 5 | 0 | 3.9% |
| `get_check_runs` | 73 | 4 | 0 | 5.5% |
| `get_pr` | 65 | 0 | 0 | 0% |
| `commit_and_push` | 47 | 6 | 0 | 12.8% |
| `load_skill` | 47 | 0 | 0 | 0% |
| `glob` | 45 | 0 | 0 | 0% |
| `get_issue_comments` | 44 | 0 | 0 | 0% |
| `list` | 43 | 1 | 0 | 2.3% |
| `check_merge_readiness` | 40 | 0 | 0 | 0% |
| `get_pr_diff` | 37 | 4 | 0 | 10.8% |
| `create_pr` | 35 | 5 | 0 | 14.3% |
| `get_issue` | 35 | 0 | 0 | 0% |
| `get_pr_reviews` | 33 | 0 | 0 | 0% |
| `get_branch` | 26 | 0 | 0 | 0% |
| `list_pr_review_comments` | 24 | 0 | 0 | 0% |
| `request_close_issue` | 23 | 1 | 0 | 4.3% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 15 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `list_prs` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 3 | 2 | 0 | 66.7% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,044 | 67.4% |
| `search` | 187 | 12.1% |
| `edit` | 148 | 9.6% |
| `open` | 127 | 8.2% |
| `verify` | 42 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 38 | 80.9% |
| `web-search` | 3 | 6.4% |
| `environment` | 2 | 4.3% |
| `writing/japanese` | 2 | 4.3% |
| `delivery/pipeline-setup` | 1 | 2.1% |
| `pipeline-setup` | 1 | 2.1% |

## Last year

74 sessions.

**Ran to an end without a report:** 23 of 72 sessions whose last run the core recorded as `completed` — 31.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**88,350,008 tokens** over 65 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 3,448,809 | 5,948,647 | 5,948,647 | 88,350,008 |
| messages per session | 80 | 229 | 294 | 294 | 7,919 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 29 | 39.2% |
| `engineer` | 25 | 33.8% |
| `atomaton` | 20 | 27% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,548 | 19 | 36 | 1.2% |
| `read` | 881 | 4 | 8 | 0.5% |
| `grep` | 462 | 3 | 0 | 0.6% |
| `edit` | 362 | 9 | 0 | 2.5% |
| `fetch` | 128 | 5 | 0 | 3.9% |
| `get_check_runs` | 73 | 4 | 0 | 5.5% |
| `get_pr` | 65 | 0 | 0 | 0% |
| `commit_and_push` | 47 | 6 | 0 | 12.8% |
| `load_skill` | 47 | 0 | 0 | 0% |
| `glob` | 45 | 0 | 0 | 0% |
| `get_issue_comments` | 44 | 0 | 0 | 0% |
| `list` | 43 | 1 | 0 | 2.3% |
| `check_merge_readiness` | 40 | 0 | 0 | 0% |
| `get_pr_diff` | 37 | 4 | 0 | 10.8% |
| `create_pr` | 35 | 5 | 0 | 14.3% |
| `get_issue` | 35 | 0 | 0 | 0% |
| `get_pr_reviews` | 33 | 0 | 0 | 0% |
| `get_branch` | 26 | 0 | 0 | 0% |
| `list_pr_review_comments` | 24 | 0 | 0 | 0% |
| `request_close_issue` | 23 | 1 | 0 | 4.3% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 15 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `list_prs` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 3 | 2 | 0 | 66.7% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,044 | 67.4% |
| `search` | 187 | 12.1% |
| `edit` | 148 | 9.6% |
| `open` | 127 | 8.2% |
| `verify` | 42 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 38 | 80.9% |
| `web-search` | 3 | 6.4% |
| `environment` | 2 | 4.3% |
| `writing/japanese` | 2 | 4.3% |
| `delivery/pipeline-setup` | 1 | 2.1% |
| `pipeline-setup` | 1 | 2.1% |

## All time

77 sessions.

**Ran to an end without a report:** 23 of 72 sessions whose last run the core recorded as `completed` — 31.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 3 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**88,350,008 tokens** over 65 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 3,448,809 | 5,948,647 | 5,948,647 | 88,350,008 |
| messages per session | 75 | 229 | 294 | 294 | 7,928 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 29 | 37.7% |
| `engineer` | 28 | 36.4% |
| `atomaton` | 20 | 26% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,548 | 19 | 36 | 1.2% |
| `read` | 881 | 4 | 8 | 0.5% |
| `grep` | 462 | 3 | 0 | 0.6% |
| `edit` | 362 | 9 | 0 | 2.5% |
| `fetch` | 128 | 5 | 0 | 3.9% |
| `get_check_runs` | 73 | 4 | 0 | 5.5% |
| `get_pr` | 65 | 0 | 0 | 0% |
| `commit_and_push` | 47 | 6 | 0 | 12.8% |
| `load_skill` | 47 | 0 | 0 | 0% |
| `glob` | 45 | 0 | 0 | 0% |
| `get_issue_comments` | 44 | 0 | 0 | 0% |
| `list` | 43 | 1 | 0 | 2.3% |
| `check_merge_readiness` | 40 | 0 | 0 | 0% |
| `get_pr_diff` | 37 | 4 | 0 | 10.8% |
| `create_pr` | 35 | 5 | 0 | 14.3% |
| `get_issue` | 35 | 0 | 0 | 0% |
| `get_pr_reviews` | 33 | 0 | 0 | 0% |
| `get_branch` | 26 | 0 | 0 | 0% |
| `list_pr_review_comments` | 24 | 0 | 0 | 0% |
| `request_close_issue` | 23 | 1 | 0 | 4.3% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 15 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `list_prs` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 3 | 2 | 0 | 66.7% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,044 | 67.4% |
| `search` | 187 | 12.1% |
| `edit` | 148 | 9.6% |
| `open` | 127 | 8.2% |
| `verify` | 42 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 38 | 80.9% |
| `web-search` | 3 | 6.4% |
| `environment` | 2 | 4.3% |
| `writing/japanese` | 2 | 4.3% |
| `delivery/pipeline-setup` | 1 | 2.1% |
| `pipeline-setup` | 1 | 2.1% |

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
