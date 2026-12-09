# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-09.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 54 | 0% | 135 | 1,033 | 15 | 10.8 |
| Last 30 days | 97 | 6.2% | 129 | 1,033 | 13 | 9.9 |
| Last year | 97 | 6.2% | 129 | 1,033 | 13 | 9.9 |
| All time | 97 | 6.2% | 129 | 1,033 | 13 | 9.9 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 91 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

31 sessions.

**Ran to an end without a report:** 9 of 31 sessions whose last run the core recorded as `completed` — 29%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**36,141,227 tokens** over 28 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,093,991 | 3,887,962 | 4,257,681 | 4,257,681 | 36,141,227 |
| messages per session | 75 | 199 | 269 | 269 | 3,006 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 11 | 35.5% |
| `atomaton` | 10 | 32.3% |
| `engineer` | 10 | 32.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 519 | 6 | 19 | 1.2% |
| `read` | 363 | 1 | 6 | 0.3% |
| `grep` | 189 | 1 | 0 | 0.5% |
| `edit` | 142 | 3 | 0 | 2.1% |
| `fetch` | 60 | 2 | 0 | 3.3% |
| `get_check_runs` | 35 | 3 | 0 | 8.6% |
| `glob` | 27 | 0 | 0 | 0% |
| `get_pr` | 25 | 0 | 0 | 0% |
| `commit_and_push` | 20 | 4 | 0 | 20% |
| `get_issue_comments` | 18 | 0 | 0 | 0% |
| `load_skill` | 17 | 0 | 0 | 0% |
| `list` | 16 | 0 | 0 | 0% |
| `get_pr_diff` | 15 | 4 | 0 | 26.7% |
| `check_merge_readiness` | 14 | 0 | 0 | 0% |
| `get_issue` | 14 | 0 | 0 | 0% |
| `create_pr` | 13 | 1 | 0 | 7.7% |
| `get_branch` | 13 | 0 | 0 | 0% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `write` | 10 | 0 | 0 | 0% |
| `list_pr_review_comments` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `merge_pr` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 4 | 0 | 0 | 0% |
| `update_pr` | 4 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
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
| `other` | 352 | 67.8% |
| `search` | 57 | 11% |
| `edit` | 53 | 10.2% |
| `open` | 30 | 5.8% |
| `verify` | 27 | 5.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 14 | 82.4% |
| `web-search` | 2 | 11.8% |
| `pipeline-setup` | 1 | 5.9% |

## Last 30 days

53 sessions.

**Ran to an end without a report:** 15 of 52 sessions whose last run the core recorded as `completed` — 28.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**53,527,083 tokens** over 48 runs that reported them, **98.5% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 2,259,342 | 4,257,681 | 4,257,681 | 53,527,083 |
| messages per session | 74 | 208 | 269 | 269 | 5,199 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 22 | 41.5% |
| `engineer` | 17 | 32.1% |
| `atomaton` | 14 | 26.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,028 | 18 | 24 | 1.8% |
| `read` | 593 | 2 | 6 | 0.3% |
| `grep` | 323 | 2 | 0 | 0.6% |
| `edit` | 214 | 4 | 0 | 1.9% |
| `fetch` | 91 | 2 | 0 | 2.2% |
| `get_check_runs` | 52 | 3 | 0 | 5.8% |
| `get_pr` | 47 | 0 | 0 | 0% |
| `glob` | 40 | 0 | 0 | 0% |
| `list` | 36 | 1 | 0 | 2.8% |
| `commit_and_push` | 32 | 4 | 0 | 12.5% |
| `load_skill` | 30 | 0 | 0 | 0% |
| `check_merge_readiness` | 28 | 0 | 0 | 0% |
| `get_issue_comments` | 28 | 0 | 0 | 0% |
| `get_pr_diff` | 25 | 4 | 0 | 16% |
| `create_pr` | 24 | 4 | 0 | 16.7% |
| `get_pr_reviews` | 24 | 0 | 0 | 0% |
| `get_issue` | 21 | 0 | 0 | 0% |
| `list_pr_review_comments` | 18 | 0 | 0 | 0% |
| `get_branch` | 17 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `merge_pr` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 7 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 4 | 0 | 0 | 0% |
| `update_pr` | 4 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 651 | 63.3% |
| `search` | 132 | 12.8% |
| `open` | 112 | 10.9% |
| `edit` | 93 | 9% |
| `verify` | 40 | 3.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 22 | 73.3% |
| `environment` | 2 | 6.7% |
| `web-search` | 2 | 6.7% |
| `writing/japanese` | 2 | 6.7% |
| `delivery/pipeline-setup` | 1 | 3.3% |
| `pipeline-setup` | 1 | 3.3% |

## Last year

53 sessions.

**Ran to an end without a report:** 15 of 52 sessions whose last run the core recorded as `completed` — 28.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**53,527,083 tokens** over 48 runs that reported them, **98.5% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 2,259,342 | 4,257,681 | 4,257,681 | 53,527,083 |
| messages per session | 74 | 208 | 269 | 269 | 5,199 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 22 | 41.5% |
| `engineer` | 17 | 32.1% |
| `atomaton` | 14 | 26.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,028 | 18 | 24 | 1.8% |
| `read` | 593 | 2 | 6 | 0.3% |
| `grep` | 323 | 2 | 0 | 0.6% |
| `edit` | 214 | 4 | 0 | 1.9% |
| `fetch` | 91 | 2 | 0 | 2.2% |
| `get_check_runs` | 52 | 3 | 0 | 5.8% |
| `get_pr` | 47 | 0 | 0 | 0% |
| `glob` | 40 | 0 | 0 | 0% |
| `list` | 36 | 1 | 0 | 2.8% |
| `commit_and_push` | 32 | 4 | 0 | 12.5% |
| `load_skill` | 30 | 0 | 0 | 0% |
| `check_merge_readiness` | 28 | 0 | 0 | 0% |
| `get_issue_comments` | 28 | 0 | 0 | 0% |
| `get_pr_diff` | 25 | 4 | 0 | 16% |
| `create_pr` | 24 | 4 | 0 | 16.7% |
| `get_pr_reviews` | 24 | 0 | 0 | 0% |
| `get_issue` | 21 | 0 | 0 | 0% |
| `list_pr_review_comments` | 18 | 0 | 0 | 0% |
| `get_branch` | 17 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `merge_pr` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 7 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 4 | 0 | 0 | 0% |
| `update_pr` | 4 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 651 | 63.3% |
| `search` | 132 | 12.8% |
| `open` | 112 | 10.9% |
| `edit` | 93 | 9% |
| `verify` | 40 | 3.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 22 | 73.3% |
| `environment` | 2 | 6.7% |
| `web-search` | 2 | 6.7% |
| `writing/japanese` | 2 | 6.7% |
| `delivery/pipeline-setup` | 1 | 3.3% |
| `pipeline-setup` | 1 | 3.3% |

## All time

55 sessions.

**Ran to an end without a report:** 15 of 52 sessions whose last run the core recorded as `completed` — 28.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 2 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**53,527,083 tokens** over 48 runs that reported them, **98.5% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 2,259,342 | 4,257,681 | 4,257,681 | 53,527,083 |
| messages per session | 73 | 208 | 269 | 269 | 5,205 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 22 | 40% |
| `engineer` | 19 | 34.5% |
| `atomaton` | 14 | 25.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,028 | 18 | 24 | 1.8% |
| `read` | 593 | 2 | 6 | 0.3% |
| `grep` | 323 | 2 | 0 | 0.6% |
| `edit` | 214 | 4 | 0 | 1.9% |
| `fetch` | 91 | 2 | 0 | 2.2% |
| `get_check_runs` | 52 | 3 | 0 | 5.8% |
| `get_pr` | 47 | 0 | 0 | 0% |
| `glob` | 40 | 0 | 0 | 0% |
| `list` | 36 | 1 | 0 | 2.8% |
| `commit_and_push` | 32 | 4 | 0 | 12.5% |
| `load_skill` | 30 | 0 | 0 | 0% |
| `check_merge_readiness` | 28 | 0 | 0 | 0% |
| `get_issue_comments` | 28 | 0 | 0 | 0% |
| `get_pr_diff` | 25 | 4 | 0 | 16% |
| `create_pr` | 24 | 4 | 0 | 16.7% |
| `get_pr_reviews` | 24 | 0 | 0 | 0% |
| `get_issue` | 21 | 0 | 0 | 0% |
| `list_pr_review_comments` | 18 | 0 | 0 | 0% |
| `get_branch` | 17 | 0 | 0 | 0% |
| `write` | 16 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `merge_pr` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 7 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 4 | 0 | 0 | 0% |
| `update_pr` | 4 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 651 | 63.3% |
| `search` | 132 | 12.8% |
| `open` | 112 | 10.9% |
| `edit` | 93 | 9% |
| `verify` | 40 | 3.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 22 | 73.3% |
| `environment` | 2 | 6.7% |
| `web-search` | 2 | 6.7% |
| `writing/japanese` | 2 | 6.7% |
| `delivery/pipeline-setup` | 1 | 3.3% |
| `pipeline-setup` | 1 | 3.3% |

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
