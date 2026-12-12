# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-12.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 104 | 2.9% | 137 | 967 | 18 | 11.0 |
| Last 30 days | 162 | 5.6% | 132 | 1,033 | 13 | 10.8 |
| Last year | 162 | 5.6% | 132 | 1,033 | 13 | 10.8 |
| All time | 162 | 5.6% | 132 | 1,033 | 13 | 10.8 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 153 |
| `failed` | 8 |
| `stopped` | 1 |

## Last 7 days

47 sessions.

**Ran to an end without a report:** 16 of 46 sessions whose last run the core recorded as `completed` — 34.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**76,919,275 tokens** over 40 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,457,310 | 4,257,681 | 5,948,647 | 5,948,647 | 76,919,275 |
| messages per session | 106 | 245 | 294 | 294 | 5,844 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 17 | 36.2% |
| `reviewer` | 17 | 36.2% |
| `atomaton` | 13 | 27.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,056 | 7 | 28 | 0.7% |
| `read` | 678 | 2 | 8 | 0.3% |
| `grep` | 348 | 2 | 0 | 0.6% |
| `edit` | 321 | 9 | 0 | 2.8% |
| `fetch` | 102 | 6 | 0 | 5.9% |
| `get_check_runs` | 52 | 4 | 0 | 7.7% |
| `get_pr` | 37 | 0 | 0 | 0% |
| `load_skill` | 34 | 0 | 0 | 0% |
| `get_issue_comments` | 33 | 0 | 0 | 0% |
| `commit_and_push` | 32 | 4 | 0 | 12.5% |
| `get_issue` | 32 | 0 | 0 | 0% |
| `get_branch` | 27 | 0 | 0 | 0% |
| `create_pr` | 24 | 2 | 0 | 8.3% |
| `get_pr_diff` | 24 | 0 | 0 | 0% |
| `check_merge_readiness` | 23 | 0 | 0 | 0% |
| `get_pr_reviews` | 20 | 0 | 0 | 0% |
| `glob` | 20 | 0 | 0 | 0% |
| `list` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 1 | 0 | 7.1% |
| `list_pr_review_comments` | 13 | 0 | 0 | 0% |
| `merge_pr` | 13 | 0 | 0 | 0% |
| `write` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `search_code` | 7 | 0 | 0 | 0% |
| `update_pr` | 7 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `list_prs` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `sync_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 764 | 72.3% |
| `search` | 114 | 10.8% |
| `edit` | 109 | 10.3% |
| `open` | 41 | 3.9% |
| `verify` | 28 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 28 | 82.4% |
| `web-search` | 5 | 14.7% |
| `pipeline-setup` | 1 | 2.9% |

## Last 30 days

80 sessions.

**Ran to an end without a report:** 23 of 78 sessions whose last run the core recorded as `completed` — 29.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**101,254,841 tokens** over 70 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,093,991 | 3,702,669 | 5,948,647 | 5,948,647 | 101,254,841 |
| messages per session | 90 | 229 | 294 | 294 | 8,690 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 32 | 40% |
| `engineer` | 27 | 33.8% |
| `atomaton` | 21 | 26.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,668 | 21 | 37 | 1.3% |
| `read` | 990 | 4 | 8 | 0.4% |
| `grep` | 522 | 3 | 0 | 0.6% |
| `edit` | 406 | 10 | 0 | 2.5% |
| `fetch` | 149 | 7 | 0 | 4.7% |
| `get_check_runs` | 76 | 4 | 0 | 5.3% |
| `get_pr` | 69 | 0 | 0 | 0% |
| `load_skill` | 53 | 0 | 0 | 0% |
| `commit_and_push` | 50 | 6 | 0 | 12% |
| `glob` | 49 | 0 | 0 | 0% |
| `get_issue_comments` | 47 | 0 | 0 | 0% |
| `list` | 44 | 1 | 0 | 2.3% |
| `check_merge_readiness` | 43 | 0 | 0 | 0% |
| `get_issue` | 41 | 0 | 0 | 0% |
| `get_pr_diff` | 40 | 4 | 0 | 10% |
| `create_pr` | 38 | 5 | 0 | 13.2% |
| `get_pr_reviews` | 36 | 0 | 0 | 0% |
| `get_branch` | 32 | 0 | 0 | 0% |
| `list_pr_review_comments` | 26 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 21 | 0 | 0 | 0% |
| `merge_pr` | 17 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `list_prs` | 7 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `search_remote_code` | 4 | 2 | 0 | 50% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,152 | 69.1% |
| `search` | 189 | 11.3% |
| `edit` | 157 | 9.4% |
| `open` | 127 | 7.6% |
| `verify` | 43 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 42 | 79.2% |
| `web-search` | 5 | 9.4% |
| `environment` | 2 | 3.8% |
| `writing/japanese` | 2 | 3.8% |
| `delivery/pipeline-setup` | 1 | 1.9% |
| `pipeline-setup` | 1 | 1.9% |

## Last year

80 sessions.

**Ran to an end without a report:** 23 of 78 sessions whose last run the core recorded as `completed` — 29.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**101,254,841 tokens** over 70 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,093,991 | 3,702,669 | 5,948,647 | 5,948,647 | 101,254,841 |
| messages per session | 90 | 229 | 294 | 294 | 8,690 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 32 | 40% |
| `engineer` | 27 | 33.8% |
| `atomaton` | 21 | 26.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,668 | 21 | 37 | 1.3% |
| `read` | 990 | 4 | 8 | 0.4% |
| `grep` | 522 | 3 | 0 | 0.6% |
| `edit` | 406 | 10 | 0 | 2.5% |
| `fetch` | 149 | 7 | 0 | 4.7% |
| `get_check_runs` | 76 | 4 | 0 | 5.3% |
| `get_pr` | 69 | 0 | 0 | 0% |
| `load_skill` | 53 | 0 | 0 | 0% |
| `commit_and_push` | 50 | 6 | 0 | 12% |
| `glob` | 49 | 0 | 0 | 0% |
| `get_issue_comments` | 47 | 0 | 0 | 0% |
| `list` | 44 | 1 | 0 | 2.3% |
| `check_merge_readiness` | 43 | 0 | 0 | 0% |
| `get_issue` | 41 | 0 | 0 | 0% |
| `get_pr_diff` | 40 | 4 | 0 | 10% |
| `create_pr` | 38 | 5 | 0 | 13.2% |
| `get_pr_reviews` | 36 | 0 | 0 | 0% |
| `get_branch` | 32 | 0 | 0 | 0% |
| `list_pr_review_comments` | 26 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 21 | 0 | 0 | 0% |
| `merge_pr` | 17 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `list_prs` | 7 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `search_remote_code` | 4 | 2 | 0 | 50% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,152 | 69.1% |
| `search` | 189 | 11.3% |
| `edit` | 157 | 9.4% |
| `open` | 127 | 7.6% |
| `verify` | 43 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 42 | 79.2% |
| `web-search` | 5 | 9.4% |
| `environment` | 2 | 3.8% |
| `writing/japanese` | 2 | 3.8% |
| `delivery/pipeline-setup` | 1 | 1.9% |
| `pipeline-setup` | 1 | 1.9% |

## All time

85 sessions.

**Ran to an end without a report:** 23 of 78 sessions whose last run the core recorded as `completed` — 29.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 5 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**101,254,841 tokens** over 70 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,093,991 | 3,702,669 | 5,948,647 | 5,948,647 | 101,254,841 |
| messages per session | 80 | 228 | 294 | 294 | 8,707 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 32 | 37.6% |
| `reviewer` | 32 | 37.6% |
| `atomaton` | 21 | 24.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,668 | 21 | 37 | 1.3% |
| `read` | 990 | 4 | 8 | 0.4% |
| `grep` | 522 | 3 | 0 | 0.6% |
| `edit` | 406 | 10 | 0 | 2.5% |
| `fetch` | 149 | 7 | 0 | 4.7% |
| `get_check_runs` | 76 | 4 | 0 | 5.3% |
| `get_pr` | 69 | 0 | 0 | 0% |
| `load_skill` | 53 | 0 | 0 | 0% |
| `commit_and_push` | 50 | 6 | 0 | 12% |
| `glob` | 49 | 0 | 0 | 0% |
| `get_issue_comments` | 47 | 0 | 0 | 0% |
| `list` | 44 | 1 | 0 | 2.3% |
| `check_merge_readiness` | 43 | 0 | 0 | 0% |
| `get_issue` | 41 | 0 | 0 | 0% |
| `get_pr_diff` | 40 | 4 | 0 | 10% |
| `create_pr` | 38 | 5 | 0 | 13.2% |
| `get_pr_reviews` | 36 | 0 | 0 | 0% |
| `get_branch` | 32 | 0 | 0 | 0% |
| `list_pr_review_comments` | 26 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 21 | 0 | 0 | 0% |
| `merge_pr` | 17 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `list_prs` | 7 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `search_remote_code` | 4 | 2 | 0 | 50% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,152 | 69.1% |
| `search` | 189 | 11.3% |
| `edit` | 157 | 9.4% |
| `open` | 127 | 7.6% |
| `verify` | 43 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 42 | 79.2% |
| `web-search` | 5 | 9.4% |
| `environment` | 2 | 3.8% |
| `writing/japanese` | 2 | 3.8% |
| `delivery/pipeline-setup` | 1 | 1.9% |
| `pipeline-setup` | 1 | 1.9% |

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
