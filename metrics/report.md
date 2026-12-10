# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-10.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 98 | 3.1% | 134 | 1,033 | 15 | 11.5 |
| Last 30 days | 147 | 6.1% | 129 | 1,033 | 13 | 10.7 |
| Last year | 147 | 6.1% | 129 | 1,033 | 13 | 10.7 |
| All time | 147 | 6.1% | 129 | 1,033 | 13 | 10.7 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 138 |
| `failed` | 8 |
| `stopped` | 1 |

## Last 7 days

45 sessions.

**Ran to an end without a report:** 16 of 44 sessions whose last run the core recorded as `completed` — 36.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**63,884,845 tokens** over 37 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.1% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,292,462 | 3,933,307 | 5,948,647 | 5,948,647 | 63,884,845 |
| messages per session | 98 | 245 | 294 | 294 | 5,296 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 16 | 35.6% |
| `reviewer` | 15 | 33.3% |
| `atomaton` | 14 | 31.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 994 | 6 | 31 | 0.6% |
| `read` | 597 | 3 | 8 | 0.5% |
| `grep` | 299 | 1 | 0 | 0.3% |
| `edit` | 288 | 8 | 0 | 2.8% |
| `fetch` | 75 | 2 | 0 | 2.7% |
| `get_check_runs` | 51 | 4 | 0 | 7.8% |
| `get_pr` | 37 | 0 | 0 | 0% |
| `commit_and_push` | 33 | 6 | 0 | 18.2% |
| `load_skill` | 31 | 0 | 0 | 0% |
| `get_issue_comments` | 30 | 0 | 0 | 0% |
| `get_issue` | 26 | 0 | 0 | 0% |
| `get_pr_diff` | 23 | 1 | 0 | 4.3% |
| `create_pr` | 22 | 2 | 0 | 9.1% |
| `check_merge_readiness` | 21 | 0 | 0 | 0% |
| `glob` | 21 | 0 | 0 | 0% |
| `get_branch` | 20 | 0 | 0 | 0% |
| `get_pr_reviews` | 18 | 0 | 0 | 0% |
| `list` | 18 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 1 | 0 | 7.1% |
| `list_pr_review_comments` | 11 | 0 | 0 | 0% |
| `merge_pr` | 11 | 0 | 0 | 0% |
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
| `other` | 702 | 70.6% |
| `search` | 112 | 11.3% |
| `edit` | 108 | 10.9% |
| `open` | 43 | 4.3% |
| `verify` | 29 | 2.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 28 | 90.3% |
| `web-search` | 2 | 6.5% |
| `pipeline-setup` | 1 | 3.2% |

## Last 30 days

71 sessions.

**Ran to an end without a report:** 22 of 69 sessions whose last run the core recorded as `completed` — 31.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**85,644,014 tokens** over 62 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,093,991 | 3,448,809 | 5,948,647 | 5,948,647 | 85,644,014 |
| messages per session | 80 | 229 | 294 | 294 | 7,737 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 28 | 39.4% |
| `engineer` | 25 | 35.2% |
| `atomaton` | 18 | 25.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,544 | 19 | 36 | 1.2% |
| `read` | 854 | 4 | 8 | 0.5% |
| `grep` | 447 | 2 | 0 | 0.4% |
| `edit` | 362 | 9 | 0 | 2.5% |
| `fetch` | 111 | 2 | 0 | 1.8% |
| `get_check_runs` | 72 | 4 | 0 | 5.6% |
| `get_pr` | 63 | 0 | 0 | 0% |
| `commit_and_push` | 47 | 6 | 0 | 12.8% |
| `glob` | 45 | 0 | 0 | 0% |
| `load_skill` | 44 | 0 | 0 | 0% |
| `get_issue_comments` | 42 | 0 | 0 | 0% |
| `list` | 42 | 1 | 0 | 2.4% |
| `check_merge_readiness` | 38 | 0 | 0 | 0% |
| `get_pr_diff` | 36 | 4 | 0 | 11.1% |
| `create_pr` | 34 | 5 | 0 | 14.7% |
| `get_issue` | 34 | 0 | 0 | 0% |
| `get_pr_reviews` | 32 | 0 | 0 | 0% |
| `get_branch` | 25 | 0 | 0 | 0% |
| `list_pr_review_comments` | 23 | 0 | 0 | 0% |
| `request_close_issue` | 22 | 1 | 0 | 4.5% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 14 | 0 | 0 | 0% |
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
| `other` | 1,040 | 67.4% |
| `search` | 187 | 12.1% |
| `edit` | 148 | 9.6% |
| `open` | 127 | 8.2% |
| `verify` | 42 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 36 | 81.8% |
| `environment` | 2 | 4.5% |
| `web-search` | 2 | 4.5% |
| `writing/japanese` | 2 | 4.5% |
| `delivery/pipeline-setup` | 1 | 2.3% |
| `pipeline-setup` | 1 | 2.3% |

## Last year

71 sessions.

**Ran to an end without a report:** 22 of 69 sessions whose last run the core recorded as `completed` — 31.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**85,644,014 tokens** over 62 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,093,991 | 3,448,809 | 5,948,647 | 5,948,647 | 85,644,014 |
| messages per session | 80 | 229 | 294 | 294 | 7,737 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 28 | 39.4% |
| `engineer` | 25 | 35.2% |
| `atomaton` | 18 | 25.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,544 | 19 | 36 | 1.2% |
| `read` | 854 | 4 | 8 | 0.5% |
| `grep` | 447 | 2 | 0 | 0.4% |
| `edit` | 362 | 9 | 0 | 2.5% |
| `fetch` | 111 | 2 | 0 | 1.8% |
| `get_check_runs` | 72 | 4 | 0 | 5.6% |
| `get_pr` | 63 | 0 | 0 | 0% |
| `commit_and_push` | 47 | 6 | 0 | 12.8% |
| `glob` | 45 | 0 | 0 | 0% |
| `load_skill` | 44 | 0 | 0 | 0% |
| `get_issue_comments` | 42 | 0 | 0 | 0% |
| `list` | 42 | 1 | 0 | 2.4% |
| `check_merge_readiness` | 38 | 0 | 0 | 0% |
| `get_pr_diff` | 36 | 4 | 0 | 11.1% |
| `create_pr` | 34 | 5 | 0 | 14.7% |
| `get_issue` | 34 | 0 | 0 | 0% |
| `get_pr_reviews` | 32 | 0 | 0 | 0% |
| `get_branch` | 25 | 0 | 0 | 0% |
| `list_pr_review_comments` | 23 | 0 | 0 | 0% |
| `request_close_issue` | 22 | 1 | 0 | 4.5% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 14 | 0 | 0 | 0% |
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
| `other` | 1,040 | 67.4% |
| `search` | 187 | 12.1% |
| `edit` | 148 | 9.6% |
| `open` | 127 | 8.2% |
| `verify` | 42 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 36 | 81.8% |
| `environment` | 2 | 4.5% |
| `web-search` | 2 | 4.5% |
| `writing/japanese` | 2 | 4.5% |
| `delivery/pipeline-setup` | 1 | 2.3% |
| `pipeline-setup` | 1 | 2.3% |

## All time

74 sessions.

**Ran to an end without a report:** 22 of 69 sessions whose last run the core recorded as `completed` — 31.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 3 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**85,644,014 tokens** over 62 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,093,991 | 3,448,809 | 5,948,647 | 5,948,647 | 85,644,014 |
| messages per session | 80 | 229 | 294 | 294 | 7,746 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 28 | 37.8% |
| `reviewer` | 28 | 37.8% |
| `atomaton` | 18 | 24.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,544 | 19 | 36 | 1.2% |
| `read` | 854 | 4 | 8 | 0.5% |
| `grep` | 447 | 2 | 0 | 0.4% |
| `edit` | 362 | 9 | 0 | 2.5% |
| `fetch` | 111 | 2 | 0 | 1.8% |
| `get_check_runs` | 72 | 4 | 0 | 5.6% |
| `get_pr` | 63 | 0 | 0 | 0% |
| `commit_and_push` | 47 | 6 | 0 | 12.8% |
| `glob` | 45 | 0 | 0 | 0% |
| `load_skill` | 44 | 0 | 0 | 0% |
| `get_issue_comments` | 42 | 0 | 0 | 0% |
| `list` | 42 | 1 | 0 | 2.4% |
| `check_merge_readiness` | 38 | 0 | 0 | 0% |
| `get_pr_diff` | 36 | 4 | 0 | 11.1% |
| `create_pr` | 34 | 5 | 0 | 14.7% |
| `get_issue` | 34 | 0 | 0 | 0% |
| `get_pr_reviews` | 32 | 0 | 0 | 0% |
| `get_branch` | 25 | 0 | 0 | 0% |
| `list_pr_review_comments` | 23 | 0 | 0 | 0% |
| `request_close_issue` | 22 | 1 | 0 | 4.5% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 14 | 0 | 0 | 0% |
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
| `other` | 1,040 | 67.4% |
| `search` | 187 | 12.1% |
| `edit` | 148 | 9.6% |
| `open` | 127 | 8.2% |
| `verify` | 42 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 36 | 81.8% |
| `environment` | 2 | 4.5% |
| `web-search` | 2 | 4.5% |
| `writing/japanese` | 2 | 4.5% |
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
