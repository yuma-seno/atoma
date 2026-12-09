# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-09.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 63 | 0% | 132 | 1,033 | 14 | 10.5 |
| Last 30 days | 106 | 5.7% | 126 | 1,033 | 13 | 10.3 |
| Last year | 106 | 5.7% | 126 | 1,033 | 13 | 10.3 |
| All time | 106 | 5.7% | 126 | 1,033 | 13 | 10.3 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 100 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

33 sessions.

**Ran to an end without a report:** 10 of 33 sessions whose last run the core recorded as `completed` — 30.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**45,326,960 tokens** over 31 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,093,991 | 3,887,962 | 5,948,647 | 5,948,647 | 45,326,960 |
| messages per session | 80 | 228 | 274 | 274 | 3,591 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 12 | 36.4% |
| `reviewer` | 11 | 33.3% |
| `atomaton` | 10 | 30.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 680 | 7 | 25 | 1% |
| `read` | 394 | 2 | 6 | 0.5% |
| `grep` | 195 | 1 | 0 | 0.5% |
| `edit` | 194 | 5 | 0 | 2.6% |
| `fetch` | 64 | 2 | 0 | 3.1% |
| `get_check_runs` | 39 | 3 | 0 | 7.7% |
| `get_pr` | 27 | 0 | 0 | 0% |
| `glob` | 27 | 0 | 0 | 0% |
| `commit_and_push` | 25 | 5 | 0 | 20% |
| `load_skill` | 19 | 0 | 0 | 0% |
| `get_issue_comments` | 18 | 0 | 0 | 0% |
| `get_pr_diff` | 18 | 4 | 0 | 22.2% |
| `check_merge_readiness` | 17 | 0 | 0 | 0% |
| `list` | 16 | 0 | 0 | 0% |
| `create_pr` | 15 | 1 | 0 | 6.7% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `get_branch` | 14 | 0 | 0 | 0% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `write` | 11 | 0 | 0 | 0% |
| `list_pr_review_comments` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `merge_pr` | 7 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `update_pr` | 5 | 0 | 0 | 0% |
| `create_root_issue` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_prs` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 488 | 71.8% |
| `edit` | 75 | 11% |
| `search` | 57 | 8.4% |
| `open` | 31 | 4.6% |
| `verify` | 29 | 4.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 16 | 84.2% |
| `web-search` | 2 | 10.5% |
| `pipeline-setup` | 1 | 5.3% |

## Last 30 days

55 sessions.

**Ran to an end without a report:** 16 of 54 sessions whose last run the core recorded as `completed` — 29.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**62,712,816 tokens** over 51 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 3,042,107 | 5,948,647 | 5,948,647 | 62,712,816 |
| messages per session | 75 | 228 | 274 | 274 | 5,784 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 22 | 40% |
| `engineer` | 19 | 34.5% |
| `atomaton` | 14 | 25.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,189 | 19 | 30 | 1.6% |
| `read` | 624 | 3 | 6 | 0.5% |
| `grep` | 329 | 2 | 0 | 0.6% |
| `edit` | 266 | 6 | 0 | 2.3% |
| `fetch` | 95 | 2 | 0 | 2.1% |
| `get_check_runs` | 56 | 3 | 0 | 5.4% |
| `get_pr` | 49 | 0 | 0 | 0% |
| `glob` | 40 | 0 | 0 | 0% |
| `commit_and_push` | 37 | 5 | 0 | 13.5% |
| `list` | 36 | 1 | 0 | 2.8% |
| `load_skill` | 32 | 0 | 0 | 0% |
| `check_merge_readiness` | 31 | 0 | 0 | 0% |
| `get_issue_comments` | 28 | 0 | 0 | 0% |
| `get_pr_diff` | 28 | 4 | 0 | 14.3% |
| `create_pr` | 26 | 4 | 0 | 15.4% |
| `get_pr_reviews` | 24 | 0 | 0 | 0% |
| `get_issue` | 22 | 0 | 0 | 0% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `list_pr_review_comments` | 18 | 0 | 0 | 0% |
| `write` | 17 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `merge_pr` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `update_pr` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 787 | 66.2% |
| `search` | 132 | 11.1% |
| `edit` | 115 | 9.7% |
| `open` | 113 | 9.5% |
| `verify` | 42 | 3.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 24 | 75% |
| `environment` | 2 | 6.3% |
| `web-search` | 2 | 6.3% |
| `writing/japanese` | 2 | 6.3% |
| `delivery/pipeline-setup` | 1 | 3.1% |
| `pipeline-setup` | 1 | 3.1% |

## Last year

55 sessions.

**Ran to an end without a report:** 16 of 54 sessions whose last run the core recorded as `completed` — 29.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**62,712,816 tokens** over 51 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 3,042,107 | 5,948,647 | 5,948,647 | 62,712,816 |
| messages per session | 75 | 228 | 274 | 274 | 5,784 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 22 | 40% |
| `engineer` | 19 | 34.5% |
| `atomaton` | 14 | 25.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,189 | 19 | 30 | 1.6% |
| `read` | 624 | 3 | 6 | 0.5% |
| `grep` | 329 | 2 | 0 | 0.6% |
| `edit` | 266 | 6 | 0 | 2.3% |
| `fetch` | 95 | 2 | 0 | 2.1% |
| `get_check_runs` | 56 | 3 | 0 | 5.4% |
| `get_pr` | 49 | 0 | 0 | 0% |
| `glob` | 40 | 0 | 0 | 0% |
| `commit_and_push` | 37 | 5 | 0 | 13.5% |
| `list` | 36 | 1 | 0 | 2.8% |
| `load_skill` | 32 | 0 | 0 | 0% |
| `check_merge_readiness` | 31 | 0 | 0 | 0% |
| `get_issue_comments` | 28 | 0 | 0 | 0% |
| `get_pr_diff` | 28 | 4 | 0 | 14.3% |
| `create_pr` | 26 | 4 | 0 | 15.4% |
| `get_pr_reviews` | 24 | 0 | 0 | 0% |
| `get_issue` | 22 | 0 | 0 | 0% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `list_pr_review_comments` | 18 | 0 | 0 | 0% |
| `write` | 17 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `merge_pr` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `update_pr` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 787 | 66.2% |
| `search` | 132 | 11.1% |
| `edit` | 115 | 9.7% |
| `open` | 113 | 9.5% |
| `verify` | 42 | 3.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 24 | 75% |
| `environment` | 2 | 6.3% |
| `web-search` | 2 | 6.3% |
| `writing/japanese` | 2 | 6.3% |
| `delivery/pipeline-setup` | 1 | 3.1% |
| `pipeline-setup` | 1 | 3.1% |

## All time

58 sessions.

**Ran to an end without a report:** 16 of 54 sessions whose last run the core recorded as `completed` — 29.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 3 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**62,712,816 tokens** over 51 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 3,042,107 | 5,948,647 | 5,948,647 | 62,712,816 |
| messages per session | 74 | 228 | 274 | 274 | 5,793 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 22 | 37.9% |
| `reviewer` | 22 | 37.9% |
| `atomaton` | 14 | 24.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,189 | 19 | 30 | 1.6% |
| `read` | 624 | 3 | 6 | 0.5% |
| `grep` | 329 | 2 | 0 | 0.6% |
| `edit` | 266 | 6 | 0 | 2.3% |
| `fetch` | 95 | 2 | 0 | 2.1% |
| `get_check_runs` | 56 | 3 | 0 | 5.4% |
| `get_pr` | 49 | 0 | 0 | 0% |
| `glob` | 40 | 0 | 0 | 0% |
| `commit_and_push` | 37 | 5 | 0 | 13.5% |
| `list` | 36 | 1 | 0 | 2.8% |
| `load_skill` | 32 | 0 | 0 | 0% |
| `check_merge_readiness` | 31 | 0 | 0 | 0% |
| `get_issue_comments` | 28 | 0 | 0 | 0% |
| `get_pr_diff` | 28 | 4 | 0 | 14.3% |
| `create_pr` | 26 | 4 | 0 | 15.4% |
| `get_pr_reviews` | 24 | 0 | 0 | 0% |
| `get_issue` | 22 | 0 | 0 | 0% |
| `get_branch` | 18 | 0 | 0 | 0% |
| `list_pr_review_comments` | 18 | 0 | 0 | 0% |
| `write` | 17 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `merge_pr` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `update_pr` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 787 | 66.2% |
| `search` | 132 | 11.1% |
| `edit` | 115 | 9.7% |
| `open` | 113 | 9.5% |
| `verify` | 42 | 3.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 24 | 75% |
| `environment` | 2 | 6.3% |
| `web-search` | 2 | 6.3% |
| `writing/japanese` | 2 | 6.3% |
| `delivery/pipeline-setup` | 1 | 3.1% |
| `pipeline-setup` | 1 | 3.1% |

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
