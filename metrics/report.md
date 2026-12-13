# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 232 | 3% | 118 | 1,714 | 13 | 9.5 |
| Last 30 days | 292 | 4.5% | 117 | 1,714 | 13 | 9.5 |
| Last year | 292 | 4.5% | 117 | 1,714 | 13 | 9.5 |
| All time | 292 | 4.5% | 117 | 1,714 | 13 | 9.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 279 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

104 sessions.

**Ran to an end without a report:** 29 of 101 sessions whose last run the core recorded as `completed` — 28.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**206,111,520 tokens** over 101 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 4,628,112 | 12,145,033 | 18,554,626 | 206,111,520 |
| messages per session | 100 | 245 | 519 | 632 | 12,764 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 34 | 32.7% |
| `reviewer` | 33 | 31.7% |
| `engineer` | 31 | 29.8% |
| `antigravity-engineer` | 2 | 1.9% |
| `antigravity-test` | 2 | 1.9% |
| `architect` | 2 | 1.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,518 | 47 | 62 | 1.9% |
| `read` | 1,387 | 10 | 11 | 0.7% |
| `grep` | 666 | 3 | 0 | 0.5% |
| `edit` | 658 | 34 | 0 | 5.2% |
| `fetch` | 161 | 13 | 0 | 8.1% |
| `get_issue_comments` | 111 | 0 | 0 | 0% |
| `get_check_runs` | 97 | 5 | 0 | 5.2% |
| `get_pr` | 85 | 0 | 2 | 0% |
| `get_issue` | 83 | 0 | 0 | 0% |
| `load_skill` | 63 | 0 | 0 | 0% |
| `commit_and_push` | 62 | 4 | 0 | 6.5% |
| `get_branch` | 57 | 0 | 0 | 0% |
| `check_merge_readiness` | 56 | 0 | 0 | 0% |
| `list` | 51 | 0 | 0 | 0% |
| `create_pr` | 48 | 5 | 0 | 10.4% |
| `get_pr_diff` | 47 | 0 | 0 | 0% |
| `get_pr_reviews` | 42 | 0 | 0 | 0% |
| `request_close_issue` | 31 | 2 | 0 | 6.5% |
| `glob` | 28 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `list_pr_review_comments` | 27 | 0 | 0 | 0% |
| `merge_pr` | 25 | 0 | 0 | 0% |
| `write` | 24 | 0 | 0 | 0% |
| `search_code` | 22 | 0 | 0 | 0% |
| `search_issues` | 21 | 0 | 1 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `update_pr` | 18 | 0 | 0 | 0% |
| `list_prs` | 13 | 0 | 1 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `search_remote_code` | 7 | 1 | 0 | 14.3% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `sync_branch` | 4 | 2 | 0 | 50% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,530 | 60.8% |
| `search` | 398 | 15.8% |
| `edit` | 325 | 12.9% |
| `verify` | 143 | 5.7% |
| `open` | 122 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 54 | 85.7% |
| `web-search` | 8 | 12.7% |
| `pipeline-setup` | 1 | 1.6% |

## Last 30 days

139 sessions.

**Ran to an end without a report:** 36 of 135 sessions whose last run the core recorded as `completed` — 26.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**232,645,997 tokens** over 133 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 999,268 | 4,257,681 | 12,145,033 | 18,554,626 | 232,645,997 |
| messages per session | 87 | 240 | 519 | 632 | 15,733 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 35.3% |
| `atomaton` | 43 | 30.9% |
| `engineer` | 41 | 29.5% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,139 | 61 | 71 | 1.9% |
| `read` | 1,718 | 12 | 11 | 0.7% |
| `grep` | 857 | 4 | 0 | 0.5% |
| `edit` | 744 | 35 | 0 | 4.7% |
| `fetch` | 208 | 14 | 0 | 6.7% |
| `get_issue_comments` | 126 | 0 | 0 | 0% |
| `get_check_runs` | 124 | 5 | 0 | 4% |
| `get_pr` | 118 | 0 | 2 | 0% |
| `get_issue` | 92 | 0 | 0 | 0% |
| `load_skill` | 84 | 0 | 0 | 0% |
| `commit_and_push` | 81 | 6 | 0 | 7.4% |
| `list` | 81 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 78 | 0 | 0 | 0% |
| `get_pr_diff` | 64 | 4 | 0 | 6.3% |
| `get_branch` | 63 | 0 | 0 | 0% |
| `create_pr` | 62 | 8 | 0 | 12.9% |
| `glob` | 62 | 0 | 0 | 0% |
| `get_pr_reviews` | 59 | 0 | 0 | 0% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
| `request_close_issue` | 41 | 2 | 0 | 4.9% |
| `search_code` | 32 | 0 | 0 | 0% |
| `write` | 32 | 0 | 0 | 0% |
| `merge_pr` | 29 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 8 | 2 | 0 | 25% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,921 | 61.2% |
| `search` | 474 | 15.1% |
| `edit` | 373 | 11.9% |
| `open` | 209 | 6.7% |
| `verify` | 162 | 5.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 70 | 83.3% |
| `web-search` | 8 | 9.5% |
| `environment` | 2 | 2.4% |
| `writing/japanese` | 2 | 2.4% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## Last year

139 sessions.

**Ran to an end without a report:** 36 of 135 sessions whose last run the core recorded as `completed` — 26.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**232,645,997 tokens** over 133 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 999,268 | 4,257,681 | 12,145,033 | 18,554,626 | 232,645,997 |
| messages per session | 87 | 240 | 519 | 632 | 15,733 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 35.3% |
| `atomaton` | 43 | 30.9% |
| `engineer` | 41 | 29.5% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,139 | 61 | 71 | 1.9% |
| `read` | 1,718 | 12 | 11 | 0.7% |
| `grep` | 857 | 4 | 0 | 0.5% |
| `edit` | 744 | 35 | 0 | 4.7% |
| `fetch` | 208 | 14 | 0 | 6.7% |
| `get_issue_comments` | 126 | 0 | 0 | 0% |
| `get_check_runs` | 124 | 5 | 0 | 4% |
| `get_pr` | 118 | 0 | 2 | 0% |
| `get_issue` | 92 | 0 | 0 | 0% |
| `load_skill` | 84 | 0 | 0 | 0% |
| `commit_and_push` | 81 | 6 | 0 | 7.4% |
| `list` | 81 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 78 | 0 | 0 | 0% |
| `get_pr_diff` | 64 | 4 | 0 | 6.3% |
| `get_branch` | 63 | 0 | 0 | 0% |
| `create_pr` | 62 | 8 | 0 | 12.9% |
| `glob` | 62 | 0 | 0 | 0% |
| `get_pr_reviews` | 59 | 0 | 0 | 0% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
| `request_close_issue` | 41 | 2 | 0 | 4.9% |
| `search_code` | 32 | 0 | 0 | 0% |
| `write` | 32 | 0 | 0 | 0% |
| `merge_pr` | 29 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 8 | 2 | 0 | 25% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,921 | 61.2% |
| `search` | 474 | 15.1% |
| `edit` | 373 | 11.9% |
| `open` | 209 | 6.7% |
| `verify` | 162 | 5.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 70 | 83.3% |
| `web-search` | 8 | 9.5% |
| `environment` | 2 | 2.4% |
| `writing/japanese` | 2 | 2.4% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## All time

146 sessions.

**Ran to an end without a report:** 36 of 135 sessions whose last run the core recorded as `completed` — 26.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 7 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**232,645,997 tokens** over 133 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 999,268 | 4,257,681 | 12,145,033 | 18,554,626 | 232,645,997 |
| messages per session | 80 | 229 | 519 | 632 | 15,756 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 33.6% |
| `engineer` | 48 | 32.9% |
| `atomaton` | 43 | 29.5% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,139 | 61 | 71 | 1.9% |
| `read` | 1,718 | 12 | 11 | 0.7% |
| `grep` | 857 | 4 | 0 | 0.5% |
| `edit` | 744 | 35 | 0 | 4.7% |
| `fetch` | 208 | 14 | 0 | 6.7% |
| `get_issue_comments` | 126 | 0 | 0 | 0% |
| `get_check_runs` | 124 | 5 | 0 | 4% |
| `get_pr` | 118 | 0 | 2 | 0% |
| `get_issue` | 92 | 0 | 0 | 0% |
| `load_skill` | 84 | 0 | 0 | 0% |
| `commit_and_push` | 81 | 6 | 0 | 7.4% |
| `list` | 81 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 78 | 0 | 0 | 0% |
| `get_pr_diff` | 64 | 4 | 0 | 6.3% |
| `get_branch` | 63 | 0 | 0 | 0% |
| `create_pr` | 62 | 8 | 0 | 12.9% |
| `glob` | 62 | 0 | 0 | 0% |
| `get_pr_reviews` | 59 | 0 | 0 | 0% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
| `request_close_issue` | 41 | 2 | 0 | 4.9% |
| `search_code` | 32 | 0 | 0 | 0% |
| `write` | 32 | 0 | 0 | 0% |
| `merge_pr` | 29 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 8 | 2 | 0 | 25% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,921 | 61.2% |
| `search` | 474 | 15.1% |
| `edit` | 373 | 11.9% |
| `open` | 209 | 6.7% |
| `verify` | 162 | 5.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 70 | 83.3% |
| `web-search` | 8 | 9.5% |
| `environment` | 2 | 2.4% |
| `writing/japanese` | 2 | 2.4% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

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
