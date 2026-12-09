# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-09.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 64 | 0% | 134 | 1,033 | 15 | 10.5 |
| Last 30 days | 107 | 5.6% | 126 | 1,033 | 13 | 9.9 |
| Last year | 107 | 5.6% | 126 | 1,033 | 13 | 9.9 |
| All time | 107 | 5.6% | 126 | 1,033 | 13 | 9.9 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 101 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

34 sessions.

**Ran to an end without a report:** 10 of 34 sessions whose last run the core recorded as `completed` — 29.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**47,517,682 tokens** over 32 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 3,887,962 | 5,948,647 | 5,948,647 | 47,517,682 |
| messages per session | 90 | 228 | 274 | 274 | 3,681 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 12 | 35.3% |
| `reviewer` | 12 | 35.3% |
| `atomaton` | 10 | 29.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 680 | 7 | 25 | 1% |
| `read` | 412 | 2 | 6 | 0.5% |
| `grep` | 219 | 1 | 0 | 0.5% |
| `edit` | 194 | 5 | 0 | 2.6% |
| `fetch` | 64 | 2 | 0 | 3.1% |
| `get_check_runs` | 40 | 3 | 0 | 7.5% |
| `get_pr` | 28 | 0 | 0 | 0% |
| `glob` | 28 | 0 | 0 | 0% |
| `commit_and_push` | 25 | 5 | 0 | 20% |
| `load_skill` | 20 | 0 | 0 | 0% |
| `get_issue_comments` | 19 | 0 | 0 | 0% |
| `get_pr_diff` | 19 | 4 | 0 | 21.1% |
| `check_merge_readiness` | 17 | 0 | 0 | 0% |
| `list` | 16 | 0 | 0 | 0% |
| `create_pr` | 15 | 1 | 0 | 6.7% |
| `get_branch` | 15 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `get_pr_reviews` | 13 | 0 | 0 | 0% |
| `write` | 11 | 0 | 0 | 0% |
| `list_pr_review_comments` | 9 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `merge_pr` | 7 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `search_issues` | 5 | 0 | 0 | 0% |
| `update_pr` | 5 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `list_prs` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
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
| `japanese` | 17 | 85% |
| `web-search` | 2 | 10% |
| `pipeline-setup` | 1 | 5% |

## Last 30 days

56 sessions.

**Ran to an end without a report:** 16 of 55 sessions whose last run the core recorded as `completed` — 29.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**64,903,538 tokens** over 52 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 795,110 | 3,042,107 | 5,948,647 | 5,948,647 | 64,903,538 |
| messages per session | 75 | 228 | 274 | 274 | 5,874 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 23 | 41.1% |
| `engineer` | 19 | 33.9% |
| `atomaton` | 14 | 25% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,189 | 19 | 30 | 1.6% |
| `read` | 642 | 3 | 6 | 0.5% |
| `grep` | 353 | 2 | 0 | 0.6% |
| `edit` | 266 | 6 | 0 | 2.3% |
| `fetch` | 95 | 2 | 0 | 2.1% |
| `get_check_runs` | 57 | 3 | 0 | 5.3% |
| `get_pr` | 50 | 0 | 0 | 0% |
| `glob` | 41 | 0 | 0 | 0% |
| `commit_and_push` | 37 | 5 | 0 | 13.5% |
| `list` | 36 | 1 | 0 | 2.8% |
| `load_skill` | 33 | 0 | 0 | 0% |
| `check_merge_readiness` | 31 | 0 | 0 | 0% |
| `get_issue_comments` | 29 | 0 | 0 | 0% |
| `get_pr_diff` | 29 | 4 | 0 | 13.8% |
| `create_pr` | 26 | 4 | 0 | 15.4% |
| `get_pr_reviews` | 25 | 0 | 0 | 0% |
| `get_issue` | 22 | 0 | 0 | 0% |
| `get_branch` | 19 | 0 | 0 | 0% |
| `list_pr_review_comments` | 19 | 0 | 0 | 0% |
| `write` | 17 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `merge_pr` | 10 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `search_issues` | 5 | 0 | 0 | 0% |
| `update_pr` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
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
| `japanese` | 25 | 75.8% |
| `environment` | 2 | 6.1% |
| `web-search` | 2 | 6.1% |
| `writing/japanese` | 2 | 6.1% |
| `delivery/pipeline-setup` | 1 | 3% |
| `pipeline-setup` | 1 | 3% |

## Last year

56 sessions.

**Ran to an end without a report:** 16 of 55 sessions whose last run the core recorded as `completed` — 29.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**64,903,538 tokens** over 52 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 795,110 | 3,042,107 | 5,948,647 | 5,948,647 | 64,903,538 |
| messages per session | 75 | 228 | 274 | 274 | 5,874 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 23 | 41.1% |
| `engineer` | 19 | 33.9% |
| `atomaton` | 14 | 25% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,189 | 19 | 30 | 1.6% |
| `read` | 642 | 3 | 6 | 0.5% |
| `grep` | 353 | 2 | 0 | 0.6% |
| `edit` | 266 | 6 | 0 | 2.3% |
| `fetch` | 95 | 2 | 0 | 2.1% |
| `get_check_runs` | 57 | 3 | 0 | 5.3% |
| `get_pr` | 50 | 0 | 0 | 0% |
| `glob` | 41 | 0 | 0 | 0% |
| `commit_and_push` | 37 | 5 | 0 | 13.5% |
| `list` | 36 | 1 | 0 | 2.8% |
| `load_skill` | 33 | 0 | 0 | 0% |
| `check_merge_readiness` | 31 | 0 | 0 | 0% |
| `get_issue_comments` | 29 | 0 | 0 | 0% |
| `get_pr_diff` | 29 | 4 | 0 | 13.8% |
| `create_pr` | 26 | 4 | 0 | 15.4% |
| `get_pr_reviews` | 25 | 0 | 0 | 0% |
| `get_issue` | 22 | 0 | 0 | 0% |
| `get_branch` | 19 | 0 | 0 | 0% |
| `list_pr_review_comments` | 19 | 0 | 0 | 0% |
| `write` | 17 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `merge_pr` | 10 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `search_issues` | 5 | 0 | 0 | 0% |
| `update_pr` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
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
| `japanese` | 25 | 75.8% |
| `environment` | 2 | 6.1% |
| `web-search` | 2 | 6.1% |
| `writing/japanese` | 2 | 6.1% |
| `delivery/pipeline-setup` | 1 | 3% |
| `pipeline-setup` | 1 | 3% |

## All time

59 sessions.

**Ran to an end without a report:** 16 of 55 sessions whose last run the core recorded as `completed` — 29.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 3 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**64,903,538 tokens** over 52 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 795,110 | 3,042,107 | 5,948,647 | 5,948,647 | 64,903,538 |
| messages per session | 74 | 228 | 274 | 274 | 5,883 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 23 | 39% |
| `engineer` | 22 | 37.3% |
| `atomaton` | 14 | 23.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,189 | 19 | 30 | 1.6% |
| `read` | 642 | 3 | 6 | 0.5% |
| `grep` | 353 | 2 | 0 | 0.6% |
| `edit` | 266 | 6 | 0 | 2.3% |
| `fetch` | 95 | 2 | 0 | 2.1% |
| `get_check_runs` | 57 | 3 | 0 | 5.3% |
| `get_pr` | 50 | 0 | 0 | 0% |
| `glob` | 41 | 0 | 0 | 0% |
| `commit_and_push` | 37 | 5 | 0 | 13.5% |
| `list` | 36 | 1 | 0 | 2.8% |
| `load_skill` | 33 | 0 | 0 | 0% |
| `check_merge_readiness` | 31 | 0 | 0 | 0% |
| `get_issue_comments` | 29 | 0 | 0 | 0% |
| `get_pr_diff` | 29 | 4 | 0 | 13.8% |
| `create_pr` | 26 | 4 | 0 | 15.4% |
| `get_pr_reviews` | 25 | 0 | 0 | 0% |
| `get_issue` | 22 | 0 | 0 | 0% |
| `get_branch` | 19 | 0 | 0 | 0% |
| `list_pr_review_comments` | 19 | 0 | 0 | 0% |
| `write` | 17 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `merge_pr` | 10 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `search_issues` | 5 | 0 | 0 | 0% |
| `update_pr` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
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
| `japanese` | 25 | 75.8% |
| `environment` | 2 | 6.1% |
| `web-search` | 2 | 6.1% |
| `writing/japanese` | 2 | 6.1% |
| `delivery/pipeline-setup` | 1 | 3% |
| `pipeline-setup` | 1 | 3% |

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
