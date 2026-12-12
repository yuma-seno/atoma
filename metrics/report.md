# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-12.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 114 | 2.6% | 139 | 967 | 18 | 10.8 |
| Last 30 days | 172 | 5.2% | 132 | 1,033 | 13 | 10.5 |
| Last year | 172 | 5.2% | 132 | 1,033 | 13 | 10.5 |
| All time | 172 | 5.2% | 132 | 1,033 | 13 | 10.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 163 |
| `failed` | 8 |
| `stopped` | 1 |

## Last 7 days

49 sessions.

**Ran to an end without a report:** 16 of 48 sessions whose last run the core recorded as `completed` — 33.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**93,559,338 tokens** over 46 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,511,012 | 4,628,112 | 5,948,647 | 5,948,647 | 93,559,338 |
| messages per session | 113 | 256 | 294 | 294 | 6,435 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 18 | 36.7% |
| `reviewer` | 18 | 36.7% |
| `atomaton` | 13 | 26.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,155 | 13 | 32 | 1.1% |
| `read` | 745 | 6 | 8 | 0.8% |
| `grep` | 376 | 2 | 0 | 0.5% |
| `edit` | 355 | 10 | 0 | 2.8% |
| `fetch` | 108 | 7 | 0 | 6.5% |
| `get_check_runs` | 62 | 4 | 0 | 6.5% |
| `get_pr` | 44 | 0 | 0 | 0% |
| `get_issue_comments` | 40 | 0 | 0 | 0% |
| `get_issue` | 37 | 0 | 0 | 0% |
| `load_skill` | 37 | 0 | 0 | 0% |
| `commit_and_push` | 36 | 4 | 0 | 11.1% |
| `get_branch` | 34 | 0 | 0 | 0% |
| `check_merge_readiness` | 27 | 0 | 0 | 0% |
| `get_pr_diff` | 27 | 0 | 0 | 0% |
| `create_pr` | 26 | 2 | 0 | 7.7% |
| `get_pr_reviews` | 22 | 0 | 0 | 0% |
| `glob` | 20 | 0 | 0 | 0% |
| `list` | 19 | 0 | 0 | 0% |
| `list_pr_review_comments` | 14 | 0 | 0 | 0% |
| `merge_pr` | 14 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 1 | 0 | 7.1% |
| `write` | 14 | 0 | 0 | 0% |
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
| `other` | 841 | 72.8% |
| `edit` | 126 | 10.9% |
| `search` | 116 | 10% |
| `open` | 44 | 3.8% |
| `verify` | 28 | 2.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 31 | 83.8% |
| `web-search` | 5 | 13.5% |
| `pipeline-setup` | 1 | 2.7% |

## Last 30 days

82 sessions.

**Ran to an end without a report:** 23 of 80 sessions whose last run the core recorded as `completed` — 28.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**117,894,904 tokens** over 76 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,152,247 | 3,887,962 | 5,948,647 | 5,948,647 | 117,894,904 |
| messages per session | 90 | 240 | 294 | 294 | 9,281 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 33 | 40.2% |
| `engineer` | 28 | 34.1% |
| `atomaton` | 21 | 25.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,767 | 27 | 41 | 1.5% |
| `read` | 1,057 | 8 | 8 | 0.8% |
| `grep` | 550 | 3 | 0 | 0.5% |
| `edit` | 440 | 11 | 0 | 2.5% |
| `fetch` | 155 | 8 | 0 | 5.2% |
| `get_check_runs` | 86 | 4 | 0 | 4.7% |
| `get_pr` | 76 | 0 | 0 | 0% |
| `load_skill` | 56 | 0 | 0 | 0% |
| `commit_and_push` | 54 | 6 | 0 | 11.1% |
| `get_issue_comments` | 54 | 0 | 0 | 0% |
| `glob` | 49 | 0 | 0 | 0% |
| `list` | 48 | 1 | 0 | 2.1% |
| `check_merge_readiness` | 47 | 0 | 0 | 0% |
| `get_issue` | 46 | 0 | 0 | 0% |
| `get_pr_diff` | 43 | 4 | 0 | 9.3% |
| `create_pr` | 40 | 5 | 0 | 12.5% |
| `get_branch` | 39 | 0 | 0 | 0% |
| `get_pr_reviews` | 38 | 0 | 0 | 0% |
| `list_pr_review_comments` | 27 | 0 | 0 | 0% |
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
| `other` | 1,229 | 69.6% |
| `search` | 191 | 10.8% |
| `edit` | 174 | 9.8% |
| `open` | 130 | 7.4% |
| `verify` | 43 | 2.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 45 | 80.4% |
| `web-search` | 5 | 8.9% |
| `environment` | 2 | 3.6% |
| `writing/japanese` | 2 | 3.6% |
| `delivery/pipeline-setup` | 1 | 1.8% |
| `pipeline-setup` | 1 | 1.8% |

## Last year

82 sessions.

**Ran to an end without a report:** 23 of 80 sessions whose last run the core recorded as `completed` — 28.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**117,894,904 tokens** over 76 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,152,247 | 3,887,962 | 5,948,647 | 5,948,647 | 117,894,904 |
| messages per session | 90 | 240 | 294 | 294 | 9,281 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 33 | 40.2% |
| `engineer` | 28 | 34.1% |
| `atomaton` | 21 | 25.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,767 | 27 | 41 | 1.5% |
| `read` | 1,057 | 8 | 8 | 0.8% |
| `grep` | 550 | 3 | 0 | 0.5% |
| `edit` | 440 | 11 | 0 | 2.5% |
| `fetch` | 155 | 8 | 0 | 5.2% |
| `get_check_runs` | 86 | 4 | 0 | 4.7% |
| `get_pr` | 76 | 0 | 0 | 0% |
| `load_skill` | 56 | 0 | 0 | 0% |
| `commit_and_push` | 54 | 6 | 0 | 11.1% |
| `get_issue_comments` | 54 | 0 | 0 | 0% |
| `glob` | 49 | 0 | 0 | 0% |
| `list` | 48 | 1 | 0 | 2.1% |
| `check_merge_readiness` | 47 | 0 | 0 | 0% |
| `get_issue` | 46 | 0 | 0 | 0% |
| `get_pr_diff` | 43 | 4 | 0 | 9.3% |
| `create_pr` | 40 | 5 | 0 | 12.5% |
| `get_branch` | 39 | 0 | 0 | 0% |
| `get_pr_reviews` | 38 | 0 | 0 | 0% |
| `list_pr_review_comments` | 27 | 0 | 0 | 0% |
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
| `other` | 1,229 | 69.6% |
| `search` | 191 | 10.8% |
| `edit` | 174 | 9.8% |
| `open` | 130 | 7.4% |
| `verify` | 43 | 2.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 45 | 80.4% |
| `web-search` | 5 | 8.9% |
| `environment` | 2 | 3.6% |
| `writing/japanese` | 2 | 3.6% |
| `delivery/pipeline-setup` | 1 | 1.8% |
| `pipeline-setup` | 1 | 1.8% |

## All time

87 sessions.

**Ran to an end without a report:** 23 of 80 sessions whose last run the core recorded as `completed` — 28.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 5 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**117,894,904 tokens** over 76 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,152,247 | 3,887,962 | 5,948,647 | 5,948,647 | 117,894,904 |
| messages per session | 80 | 240 | 294 | 294 | 9,298 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 33 | 37.9% |
| `reviewer` | 33 | 37.9% |
| `atomaton` | 21 | 24.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,767 | 27 | 41 | 1.5% |
| `read` | 1,057 | 8 | 8 | 0.8% |
| `grep` | 550 | 3 | 0 | 0.5% |
| `edit` | 440 | 11 | 0 | 2.5% |
| `fetch` | 155 | 8 | 0 | 5.2% |
| `get_check_runs` | 86 | 4 | 0 | 4.7% |
| `get_pr` | 76 | 0 | 0 | 0% |
| `load_skill` | 56 | 0 | 0 | 0% |
| `commit_and_push` | 54 | 6 | 0 | 11.1% |
| `get_issue_comments` | 54 | 0 | 0 | 0% |
| `glob` | 49 | 0 | 0 | 0% |
| `list` | 48 | 1 | 0 | 2.1% |
| `check_merge_readiness` | 47 | 0 | 0 | 0% |
| `get_issue` | 46 | 0 | 0 | 0% |
| `get_pr_diff` | 43 | 4 | 0 | 9.3% |
| `create_pr` | 40 | 5 | 0 | 12.5% |
| `get_branch` | 39 | 0 | 0 | 0% |
| `get_pr_reviews` | 38 | 0 | 0 | 0% |
| `list_pr_review_comments` | 27 | 0 | 0 | 0% |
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
| `other` | 1,229 | 69.6% |
| `search` | 191 | 10.8% |
| `edit` | 174 | 9.8% |
| `open` | 130 | 7.4% |
| `verify` | 43 | 2.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 45 | 80.4% |
| `web-search` | 5 | 8.9% |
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
