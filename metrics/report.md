# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-12.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 109 | 2.8% | 137 | 967 | 18 | 10.9 |
| Last 30 days | 167 | 5.4% | 132 | 1,033 | 13 | 10.5 |
| Last year | 167 | 5.4% | 132 | 1,033 | 13 | 10.5 |
| All time | 167 | 5.4% | 132 | 1,033 | 13 | 10.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 158 |
| `failed` | 8 |
| `stopped` | 1 |

## Last 7 days

48 sessions.

**Ran to an end without a report:** 15 of 47 sessions whose last run the core recorded as `completed` — 31.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**84,731,620 tokens** over 43 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,449,032 | 4,257,681 | 5,948,647 | 5,948,647 | 84,731,620 |
| messages per session | 113 | 256 | 294 | 294 | 6,119 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 18 | 37.5% |
| `reviewer` | 17 | 35.4% |
| `atomaton` | 13 | 27.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,105 | 10 | 30 | 0.9% |
| `read` | 702 | 6 | 8 | 0.9% |
| `grep` | 351 | 2 | 0 | 0.6% |
| `edit` | 346 | 10 | 0 | 2.9% |
| `fetch` | 102 | 6 | 0 | 5.9% |
| `get_check_runs` | 60 | 4 | 0 | 6.7% |
| `get_pr` | 42 | 0 | 0 | 0% |
| `load_skill` | 36 | 0 | 0 | 0% |
| `commit_and_push` | 35 | 4 | 0 | 11.4% |
| `get_issue` | 34 | 0 | 0 | 0% |
| `get_issue_comments` | 34 | 0 | 0 | 0% |
| `get_branch` | 32 | 0 | 0 | 0% |
| `check_merge_readiness` | 26 | 0 | 0 | 0% |
| `create_pr` | 25 | 2 | 0 | 8% |
| `get_pr_diff` | 25 | 0 | 0 | 0% |
| `get_pr_reviews` | 20 | 0 | 0 | 0% |
| `glob` | 20 | 0 | 0 | 0% |
| `list` | 15 | 0 | 0 | 0% |
| `merge_pr` | 14 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 1 | 0 | 7.1% |
| `write` | 14 | 0 | 0 | 0% |
| `list_pr_review_comments` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `update_pr` | 9 | 0 | 0 | 0% |
| `search_code` | 7 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `sync_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 810 | 73.3% |
| `search` | 114 | 10.3% |
| `edit` | 112 | 10.1% |
| `open` | 41 | 3.7% |
| `verify` | 28 | 2.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 30 | 83.3% |
| `web-search` | 5 | 13.9% |
| `pipeline-setup` | 1 | 2.8% |

## Last 30 days

81 sessions.

**Ran to an end without a report:** 22 of 79 sessions whose last run the core recorded as `completed` — 27.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**109,067,186 tokens** over 73 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,111,215 | 3,702,669 | 5,948,647 | 5,948,647 | 109,067,186 |
| messages per session | 90 | 229 | 294 | 294 | 8,965 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 32 | 39.5% |
| `engineer` | 28 | 34.6% |
| `atomaton` | 21 | 25.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,717 | 24 | 39 | 1.4% |
| `read` | 1,014 | 8 | 8 | 0.8% |
| `grep` | 525 | 3 | 0 | 0.6% |
| `edit` | 431 | 11 | 0 | 2.6% |
| `fetch` | 149 | 7 | 0 | 4.7% |
| `get_check_runs` | 84 | 4 | 0 | 4.8% |
| `get_pr` | 74 | 0 | 0 | 0% |
| `load_skill` | 55 | 0 | 0 | 0% |
| `commit_and_push` | 53 | 6 | 0 | 11.3% |
| `glob` | 49 | 0 | 0 | 0% |
| `get_issue_comments` | 48 | 0 | 0 | 0% |
| `check_merge_readiness` | 46 | 0 | 0 | 0% |
| `list` | 44 | 1 | 0 | 2.3% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `get_pr_diff` | 41 | 4 | 0 | 9.8% |
| `create_pr` | 39 | 5 | 0 | 12.8% |
| `get_branch` | 37 | 0 | 0 | 0% |
| `get_pr_reviews` | 36 | 0 | 0 | 0% |
| `list_pr_review_comments` | 26 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 22 | 0 | 0 | 0% |
| `merge_pr` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `update_pr` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `list_prs` | 8 | 0 | 0 | 0% |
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
| `other` | 1,198 | 69.8% |
| `search` | 189 | 11% |
| `edit` | 160 | 9.3% |
| `open` | 127 | 7.4% |
| `verify` | 43 | 2.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 44 | 80% |
| `web-search` | 5 | 9.1% |
| `environment` | 2 | 3.6% |
| `writing/japanese` | 2 | 3.6% |
| `delivery/pipeline-setup` | 1 | 1.8% |
| `pipeline-setup` | 1 | 1.8% |

## Last year

81 sessions.

**Ran to an end without a report:** 22 of 79 sessions whose last run the core recorded as `completed` — 27.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**109,067,186 tokens** over 73 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,111,215 | 3,702,669 | 5,948,647 | 5,948,647 | 109,067,186 |
| messages per session | 90 | 229 | 294 | 294 | 8,965 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 32 | 39.5% |
| `engineer` | 28 | 34.6% |
| `atomaton` | 21 | 25.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,717 | 24 | 39 | 1.4% |
| `read` | 1,014 | 8 | 8 | 0.8% |
| `grep` | 525 | 3 | 0 | 0.6% |
| `edit` | 431 | 11 | 0 | 2.6% |
| `fetch` | 149 | 7 | 0 | 4.7% |
| `get_check_runs` | 84 | 4 | 0 | 4.8% |
| `get_pr` | 74 | 0 | 0 | 0% |
| `load_skill` | 55 | 0 | 0 | 0% |
| `commit_and_push` | 53 | 6 | 0 | 11.3% |
| `glob` | 49 | 0 | 0 | 0% |
| `get_issue_comments` | 48 | 0 | 0 | 0% |
| `check_merge_readiness` | 46 | 0 | 0 | 0% |
| `list` | 44 | 1 | 0 | 2.3% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `get_pr_diff` | 41 | 4 | 0 | 9.8% |
| `create_pr` | 39 | 5 | 0 | 12.8% |
| `get_branch` | 37 | 0 | 0 | 0% |
| `get_pr_reviews` | 36 | 0 | 0 | 0% |
| `list_pr_review_comments` | 26 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 22 | 0 | 0 | 0% |
| `merge_pr` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `update_pr` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `list_prs` | 8 | 0 | 0 | 0% |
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
| `other` | 1,198 | 69.8% |
| `search` | 189 | 11% |
| `edit` | 160 | 9.3% |
| `open` | 127 | 7.4% |
| `verify` | 43 | 2.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 44 | 80% |
| `web-search` | 5 | 9.1% |
| `environment` | 2 | 3.6% |
| `writing/japanese` | 2 | 3.6% |
| `delivery/pipeline-setup` | 1 | 1.8% |
| `pipeline-setup` | 1 | 1.8% |

## All time

86 sessions.

**Ran to an end without a report:** 22 of 79 sessions whose last run the core recorded as `completed` — 27.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 5 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**109,067,186 tokens** over 73 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,111,215 | 3,702,669 | 5,948,647 | 5,948,647 | 109,067,186 |
| messages per session | 80 | 229 | 294 | 294 | 8,982 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 33 | 38.4% |
| `reviewer` | 32 | 37.2% |
| `atomaton` | 21 | 24.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,717 | 24 | 39 | 1.4% |
| `read` | 1,014 | 8 | 8 | 0.8% |
| `grep` | 525 | 3 | 0 | 0.6% |
| `edit` | 431 | 11 | 0 | 2.6% |
| `fetch` | 149 | 7 | 0 | 4.7% |
| `get_check_runs` | 84 | 4 | 0 | 4.8% |
| `get_pr` | 74 | 0 | 0 | 0% |
| `load_skill` | 55 | 0 | 0 | 0% |
| `commit_and_push` | 53 | 6 | 0 | 11.3% |
| `glob` | 49 | 0 | 0 | 0% |
| `get_issue_comments` | 48 | 0 | 0 | 0% |
| `check_merge_readiness` | 46 | 0 | 0 | 0% |
| `list` | 44 | 1 | 0 | 2.3% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `get_pr_diff` | 41 | 4 | 0 | 9.8% |
| `create_pr` | 39 | 5 | 0 | 12.8% |
| `get_branch` | 37 | 0 | 0 | 0% |
| `get_pr_reviews` | 36 | 0 | 0 | 0% |
| `list_pr_review_comments` | 26 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 22 | 0 | 0 | 0% |
| `merge_pr` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `update_pr` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `list_prs` | 8 | 0 | 0 | 0% |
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
| `other` | 1,198 | 69.8% |
| `search` | 189 | 11% |
| `edit` | 160 | 9.3% |
| `open` | 127 | 7.4% |
| `verify` | 43 | 2.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 44 | 80% |
| `web-search` | 5 | 9.1% |
| `environment` | 2 | 3.6% |
| `writing/japanese` | 2 | 3.6% |
| `delivery/pipeline-setup` | 1 | 1.8% |
| `pipeline-setup` | 1 | 1.8% |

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
