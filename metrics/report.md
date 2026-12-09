# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-09.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 71 | 0% | 135 | 1,033 | 15 | 10.8 |
| Last 30 days | 114 | 5.3% | 129 | 1,033 | 13 | 10.4 |
| Last year | 114 | 5.3% | 129 | 1,033 | 13 | 10.4 |
| All time | 114 | 5.3% | 129 | 1,033 | 13 | 10.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 108 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

38 sessions.

**Ran to an end without a report:** 11 of 38 sessions whose last run the core recorded as `completed` — 28.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**54,209,654 tokens** over 36 runs that reported them, **98.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,225,176 | 3,887,962 | 5,948,647 | 5,948,647 | 54,209,654 |
| messages per session | 80 | 245 | 283 | 283 | 4,118 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 13 | 34.2% |
| `reviewer` | 13 | 34.2% |
| `atomaton` | 12 | 31.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 765 | 7 | 25 | 0.9% |
| `read` | 448 | 3 | 6 | 0.7% |
| `edit` | 227 | 6 | 0 | 2.6% |
| `grep` | 227 | 1 | 0 | 0.4% |
| `fetch` | 70 | 2 | 0 | 2.9% |
| `get_check_runs` | 44 | 3 | 0 | 6.8% |
| `get_pr` | 32 | 0 | 0 | 0% |
| `glob` | 29 | 0 | 0 | 0% |
| `commit_and_push` | 28 | 6 | 0 | 21.4% |
| `load_skill` | 24 | 0 | 0 | 0% |
| `get_issue_comments` | 20 | 0 | 0 | 0% |
| `get_pr_diff` | 20 | 4 | 0 | 20% |
| `check_merge_readiness` | 19 | 0 | 0 | 0% |
| `get_issue` | 18 | 0 | 0 | 0% |
| `list` | 18 | 0 | 0 | 0% |
| `create_pr` | 17 | 1 | 0 | 5.9% |
| `get_branch` | 16 | 0 | 0 | 0% |
| `get_pr_reviews` | 14 | 0 | 0 | 0% |
| `write` | 12 | 0 | 0 | 0% |
| `list_pr_review_comments` | 10 | 0 | 0 | 0% |
| `request_close_issue` | 10 | 1 | 0 | 10% |
| `merge_pr` | 8 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `sync_branch` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `list_prs` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 2 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 551 | 72% |
| `edit` | 84 | 11% |
| `search` | 67 | 8.8% |
| `open` | 34 | 4.4% |
| `verify` | 29 | 3.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 21 | 87.5% |
| `web-search` | 2 | 8.3% |
| `pipeline-setup` | 1 | 4.2% |

## Last 30 days

60 sessions.

**Ran to an end without a report:** 17 of 59 sessions whose last run the core recorded as `completed` — 28.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**71,595,510 tokens** over 56 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 848,209 | 3,448,809 | 5,948,647 | 5,948,647 | 71,595,510 |
| messages per session | 75 | 240 | 283 | 283 | 6,311 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 24 | 40% |
| `engineer` | 20 | 33.3% |
| `atomaton` | 16 | 26.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,274 | 19 | 30 | 1.5% |
| `read` | 678 | 4 | 6 | 0.6% |
| `grep` | 361 | 2 | 0 | 0.6% |
| `edit` | 299 | 7 | 0 | 2.3% |
| `fetch` | 101 | 2 | 0 | 2% |
| `get_check_runs` | 61 | 3 | 0 | 4.9% |
| `get_pr` | 54 | 0 | 0 | 0% |
| `glob` | 42 | 0 | 0 | 0% |
| `commit_and_push` | 40 | 6 | 0 | 15% |
| `list` | 38 | 1 | 0 | 2.6% |
| `load_skill` | 37 | 0 | 0 | 0% |
| `check_merge_readiness` | 33 | 0 | 0 | 0% |
| `get_issue_comments` | 30 | 0 | 0 | 0% |
| `get_pr_diff` | 30 | 4 | 0 | 13.3% |
| `create_pr` | 28 | 4 | 0 | 14.3% |
| `get_pr_reviews` | 26 | 0 | 0 | 0% |
| `get_issue` | 25 | 0 | 0 | 0% |
| `get_branch` | 20 | 0 | 0 | 0% |
| `list_pr_review_comments` | 20 | 0 | 0 | 0% |
| `request_close_issue` | 18 | 1 | 0 | 5.6% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `merge_pr` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `sync_branch` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 2 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 850 | 66.7% |
| `search` | 142 | 11.1% |
| `edit` | 124 | 9.7% |
| `open` | 116 | 9.1% |
| `verify` | 42 | 3.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 29 | 78.4% |
| `environment` | 2 | 5.4% |
| `web-search` | 2 | 5.4% |
| `writing/japanese` | 2 | 5.4% |
| `delivery/pipeline-setup` | 1 | 2.7% |
| `pipeline-setup` | 1 | 2.7% |

## Last year

60 sessions.

**Ran to an end without a report:** 17 of 59 sessions whose last run the core recorded as `completed` — 28.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**71,595,510 tokens** over 56 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 848,209 | 3,448,809 | 5,948,647 | 5,948,647 | 71,595,510 |
| messages per session | 75 | 240 | 283 | 283 | 6,311 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 24 | 40% |
| `engineer` | 20 | 33.3% |
| `atomaton` | 16 | 26.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,274 | 19 | 30 | 1.5% |
| `read` | 678 | 4 | 6 | 0.6% |
| `grep` | 361 | 2 | 0 | 0.6% |
| `edit` | 299 | 7 | 0 | 2.3% |
| `fetch` | 101 | 2 | 0 | 2% |
| `get_check_runs` | 61 | 3 | 0 | 4.9% |
| `get_pr` | 54 | 0 | 0 | 0% |
| `glob` | 42 | 0 | 0 | 0% |
| `commit_and_push` | 40 | 6 | 0 | 15% |
| `list` | 38 | 1 | 0 | 2.6% |
| `load_skill` | 37 | 0 | 0 | 0% |
| `check_merge_readiness` | 33 | 0 | 0 | 0% |
| `get_issue_comments` | 30 | 0 | 0 | 0% |
| `get_pr_diff` | 30 | 4 | 0 | 13.3% |
| `create_pr` | 28 | 4 | 0 | 14.3% |
| `get_pr_reviews` | 26 | 0 | 0 | 0% |
| `get_issue` | 25 | 0 | 0 | 0% |
| `get_branch` | 20 | 0 | 0 | 0% |
| `list_pr_review_comments` | 20 | 0 | 0 | 0% |
| `request_close_issue` | 18 | 1 | 0 | 5.6% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `merge_pr` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `sync_branch` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 2 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 850 | 66.7% |
| `search` | 142 | 11.1% |
| `edit` | 124 | 9.7% |
| `open` | 116 | 9.1% |
| `verify` | 42 | 3.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 29 | 78.4% |
| `environment` | 2 | 5.4% |
| `web-search` | 2 | 5.4% |
| `writing/japanese` | 2 | 5.4% |
| `delivery/pipeline-setup` | 1 | 2.7% |
| `pipeline-setup` | 1 | 2.7% |

## All time

63 sessions.

**Ran to an end without a report:** 17 of 59 sessions whose last run the core recorded as `completed` — 28.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 3 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**71,595,510 tokens** over 56 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 848,209 | 3,448,809 | 5,948,647 | 5,948,647 | 71,595,510 |
| messages per session | 74 | 228 | 283 | 283 | 6,320 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 24 | 38.1% |
| `engineer` | 23 | 36.5% |
| `atomaton` | 16 | 25.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,274 | 19 | 30 | 1.5% |
| `read` | 678 | 4 | 6 | 0.6% |
| `grep` | 361 | 2 | 0 | 0.6% |
| `edit` | 299 | 7 | 0 | 2.3% |
| `fetch` | 101 | 2 | 0 | 2% |
| `get_check_runs` | 61 | 3 | 0 | 4.9% |
| `get_pr` | 54 | 0 | 0 | 0% |
| `glob` | 42 | 0 | 0 | 0% |
| `commit_and_push` | 40 | 6 | 0 | 15% |
| `list` | 38 | 1 | 0 | 2.6% |
| `load_skill` | 37 | 0 | 0 | 0% |
| `check_merge_readiness` | 33 | 0 | 0 | 0% |
| `get_issue_comments` | 30 | 0 | 0 | 0% |
| `get_pr_diff` | 30 | 4 | 0 | 13.3% |
| `create_pr` | 28 | 4 | 0 | 14.3% |
| `get_pr_reviews` | 26 | 0 | 0 | 0% |
| `get_issue` | 25 | 0 | 0 | 0% |
| `get_branch` | 20 | 0 | 0 | 0% |
| `list_pr_review_comments` | 20 | 0 | 0 | 0% |
| `request_close_issue` | 18 | 1 | 0 | 5.6% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `merge_pr` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `sync_branch` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 2 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 850 | 66.7% |
| `search` | 142 | 11.1% |
| `edit` | 124 | 9.7% |
| `open` | 116 | 9.1% |
| `verify` | 42 | 3.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 29 | 78.4% |
| `environment` | 2 | 5.4% |
| `web-search` | 2 | 5.4% |
| `writing/japanese` | 2 | 5.4% |
| `delivery/pipeline-setup` | 1 | 2.7% |
| `pipeline-setup` | 1 | 2.7% |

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
