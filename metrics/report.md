# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-12.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 106 | 2.8% | 137 | 967 | 18 | 11.0 |
| Last 30 days | 164 | 5.5% | 132 | 1,033 | 13 | 10.7 |
| Last year | 164 | 5.5% | 132 | 1,033 | 13 | 10.7 |
| All time | 164 | 5.5% | 132 | 1,033 | 13 | 10.7 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 155 |
| `failed` | 8 |
| `stopped` | 1 |

## Last 7 days

47 sessions.

**Ran to an end without a report:** 15 of 46 sessions whose last run the core recorded as `completed` — 32.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**83,620,405 tokens** over 42 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.6% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,457,310 | 4,257,681 | 5,948,647 | 5,948,647 | 83,620,405 |
| messages per session | 106 | 256 | 294 | 294 | 5,945 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 17 | 36.2% |
| `reviewer` | 17 | 36.2% |
| `atomaton` | 13 | 27.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,068 | 8 | 28 | 0.7% |
| `read` | 691 | 4 | 8 | 0.6% |
| `grep` | 351 | 2 | 0 | 0.6% |
| `edit` | 329 | 9 | 0 | 2.7% |
| `fetch` | 102 | 6 | 0 | 5.9% |
| `get_check_runs` | 56 | 4 | 0 | 7.1% |
| `get_pr` | 39 | 0 | 0 | 0% |
| `load_skill` | 35 | 0 | 0 | 0% |
| `commit_and_push` | 33 | 4 | 0 | 12.1% |
| `get_issue_comments` | 33 | 0 | 0 | 0% |
| `get_issue` | 32 | 0 | 0 | 0% |
| `get_branch` | 29 | 0 | 0 | 0% |
| `check_merge_readiness` | 25 | 0 | 0 | 0% |
| `get_pr_diff` | 25 | 0 | 0 | 0% |
| `create_pr` | 24 | 2 | 0 | 8.3% |
| `get_pr_reviews` | 20 | 0 | 0 | 0% |
| `glob` | 20 | 0 | 0 | 0% |
| `list` | 15 | 0 | 0 | 0% |
| `merge_pr` | 14 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 1 | 0 | 7.1% |
| `list_pr_review_comments` | 13 | 0 | 0 | 0% |
| `write` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `search_code` | 7 | 0 | 0 | 0% |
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
| `other` | 776 | 72.7% |
| `search` | 114 | 10.7% |
| `edit` | 109 | 10.2% |
| `open` | 41 | 3.8% |
| `verify` | 28 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 29 | 82.9% |
| `web-search` | 5 | 14.3% |
| `pipeline-setup` | 1 | 2.9% |

## Last 30 days

80 sessions.

**Ran to an end without a report:** 22 of 78 sessions whose last run the core recorded as `completed` — 28.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**107,955,971 tokens** over 72 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 3,702,669 | 5,948,647 | 5,948,647 | 107,955,971 |
| messages per session | 90 | 240 | 294 | 294 | 8,791 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 32 | 40% |
| `engineer` | 27 | 33.8% |
| `atomaton` | 21 | 26.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,680 | 22 | 37 | 1.3% |
| `read` | 1,003 | 6 | 8 | 0.6% |
| `grep` | 525 | 3 | 0 | 0.6% |
| `edit` | 414 | 10 | 0 | 2.4% |
| `fetch` | 149 | 7 | 0 | 4.7% |
| `get_check_runs` | 80 | 4 | 0 | 5% |
| `get_pr` | 71 | 0 | 0 | 0% |
| `load_skill` | 54 | 0 | 0 | 0% |
| `commit_and_push` | 51 | 6 | 0 | 11.8% |
| `glob` | 49 | 0 | 0 | 0% |
| `get_issue_comments` | 47 | 0 | 0 | 0% |
| `check_merge_readiness` | 45 | 0 | 0 | 0% |
| `list` | 44 | 1 | 0 | 2.3% |
| `get_issue` | 41 | 0 | 0 | 0% |
| `get_pr_diff` | 41 | 4 | 0 | 9.8% |
| `create_pr` | 38 | 5 | 0 | 13.2% |
| `get_pr_reviews` | 36 | 0 | 0 | 0% |
| `get_branch` | 34 | 0 | 0 | 0% |
| `list_pr_review_comments` | 26 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 21 | 0 | 0 | 0% |
| `merge_pr` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 9 | 0 | 0 | 0% |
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
| `other` | 1,164 | 69.3% |
| `search` | 189 | 11.3% |
| `edit` | 157 | 9.3% |
| `open` | 127 | 7.6% |
| `verify` | 43 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 43 | 79.6% |
| `web-search` | 5 | 9.3% |
| `environment` | 2 | 3.7% |
| `writing/japanese` | 2 | 3.7% |
| `delivery/pipeline-setup` | 1 | 1.9% |
| `pipeline-setup` | 1 | 1.9% |

## Last year

80 sessions.

**Ran to an end without a report:** 22 of 78 sessions whose last run the core recorded as `completed` — 28.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**107,955,971 tokens** over 72 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 3,702,669 | 5,948,647 | 5,948,647 | 107,955,971 |
| messages per session | 90 | 240 | 294 | 294 | 8,791 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 32 | 40% |
| `engineer` | 27 | 33.8% |
| `atomaton` | 21 | 26.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,680 | 22 | 37 | 1.3% |
| `read` | 1,003 | 6 | 8 | 0.6% |
| `grep` | 525 | 3 | 0 | 0.6% |
| `edit` | 414 | 10 | 0 | 2.4% |
| `fetch` | 149 | 7 | 0 | 4.7% |
| `get_check_runs` | 80 | 4 | 0 | 5% |
| `get_pr` | 71 | 0 | 0 | 0% |
| `load_skill` | 54 | 0 | 0 | 0% |
| `commit_and_push` | 51 | 6 | 0 | 11.8% |
| `glob` | 49 | 0 | 0 | 0% |
| `get_issue_comments` | 47 | 0 | 0 | 0% |
| `check_merge_readiness` | 45 | 0 | 0 | 0% |
| `list` | 44 | 1 | 0 | 2.3% |
| `get_issue` | 41 | 0 | 0 | 0% |
| `get_pr_diff` | 41 | 4 | 0 | 9.8% |
| `create_pr` | 38 | 5 | 0 | 13.2% |
| `get_pr_reviews` | 36 | 0 | 0 | 0% |
| `get_branch` | 34 | 0 | 0 | 0% |
| `list_pr_review_comments` | 26 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 21 | 0 | 0 | 0% |
| `merge_pr` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 9 | 0 | 0 | 0% |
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
| `other` | 1,164 | 69.3% |
| `search` | 189 | 11.3% |
| `edit` | 157 | 9.3% |
| `open` | 127 | 7.6% |
| `verify` | 43 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 43 | 79.6% |
| `web-search` | 5 | 9.3% |
| `environment` | 2 | 3.7% |
| `writing/japanese` | 2 | 3.7% |
| `delivery/pipeline-setup` | 1 | 1.9% |
| `pipeline-setup` | 1 | 1.9% |

## All time

85 sessions.

**Ran to an end without a report:** 22 of 78 sessions whose last run the core recorded as `completed` — 28.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 5 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**107,955,971 tokens** over 72 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 3,702,669 | 5,948,647 | 5,948,647 | 107,955,971 |
| messages per session | 80 | 229 | 294 | 294 | 8,808 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 32 | 37.6% |
| `reviewer` | 32 | 37.6% |
| `atomaton` | 21 | 24.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,680 | 22 | 37 | 1.3% |
| `read` | 1,003 | 6 | 8 | 0.6% |
| `grep` | 525 | 3 | 0 | 0.6% |
| `edit` | 414 | 10 | 0 | 2.4% |
| `fetch` | 149 | 7 | 0 | 4.7% |
| `get_check_runs` | 80 | 4 | 0 | 5% |
| `get_pr` | 71 | 0 | 0 | 0% |
| `load_skill` | 54 | 0 | 0 | 0% |
| `commit_and_push` | 51 | 6 | 0 | 11.8% |
| `glob` | 49 | 0 | 0 | 0% |
| `get_issue_comments` | 47 | 0 | 0 | 0% |
| `check_merge_readiness` | 45 | 0 | 0 | 0% |
| `list` | 44 | 1 | 0 | 2.3% |
| `get_issue` | 41 | 0 | 0 | 0% |
| `get_pr_diff` | 41 | 4 | 0 | 9.8% |
| `create_pr` | 38 | 5 | 0 | 13.2% |
| `get_pr_reviews` | 36 | 0 | 0 | 0% |
| `get_branch` | 34 | 0 | 0 | 0% |
| `list_pr_review_comments` | 26 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 21 | 0 | 0 | 0% |
| `merge_pr` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 9 | 0 | 0 | 0% |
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
| `other` | 1,164 | 69.3% |
| `search` | 189 | 11.3% |
| `edit` | 157 | 9.3% |
| `open` | 127 | 7.6% |
| `verify` | 43 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 43 | 79.6% |
| `web-search` | 5 | 9.3% |
| `environment` | 2 | 3.7% |
| `writing/japanese` | 2 | 3.7% |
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
