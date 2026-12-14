# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-14.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 321 | 3.1% | 100 | 1,714 | 11 | 8.7 |
| Last 30 days | 388 | 4.1% | 106 | 1,714 | 11 | 8.9 |
| Last year | 388 | 4.1% | 106 | 1,714 | 11 | 8.9 |
| All time | 388 | 4.1% | 106 | 1,714 | 11 | 8.9 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 372 |
| `failed` | 14 |
| `stopped` | 2 |

## Last 7 days

123 sessions.

**Ran to an end without a report:** 32 of 119 sessions whose last run the core recorded as `completed` — 26.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**298,790,139 tokens** over 144 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 4,692,737 | 18,554,626 | 25,491,973 | 298,790,139 |
| messages per session | 112 | 255 | 544 | 632 | 16,975 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 41 | 33.3% |
| `engineer` | 40 | 32.5% |
| `atomaton` | 36 | 29.3% |
| `antigravity-engineer` | 2 | 1.6% |
| `antigravity-test` | 2 | 1.6% |
| `architect` | 2 | 1.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,529 | 80 | 70 | 2.3% |
| `read` | 1,676 | 10 | 12 | 0.6% |
| `grep` | 801 | 4 | 0 | 0.5% |
| `edit` | 795 | 42 | 0 | 5.3% |
| `fetch` | 236 | 28 | 0 | 11.9% |
| `get_issue_comments` | 136 | 0 | 0 | 0% |
| `get_check_runs` | 133 | 4 | 0 | 3% |
| `get_pr` | 116 | 0 | 2 | 0% |
| `get_issue` | 105 | 0 | 0 | 0% |
| `commit_and_push` | 102 | 6 | 0 | 5.9% |
| `check_merge_readiness` | 96 | 0 | 0 | 0% |
| `get_branch` | 76 | 0 | 0 | 0% |
| `load_skill` | 74 | 0 | 0 | 0% |
| `get_pr_diff` | 66 | 0 | 0 | 0% |
| `create_pr` | 64 | 5 | 0 | 7.8% |
| `list` | 61 | 0 | 0 | 0% |
| `get_pr_reviews` | 52 | 0 | 0 | 0% |
| `request_close_issue` | 37 | 4 | 0 | 10.8% |
| `update_pr` | 37 | 0 | 0 | 0% |
| `glob` | 36 | 0 | 0 | 0% |
| `merge_pr` | 34 | 0 | 0 | 0% |
| `list_pr_review_comments` | 33 | 0 | 0 | 0% |
| `write` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 23 | 0 | 1 | 0% |
| `search_code` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 17 | 0 | 0 | 0% |
| `list_prs` | 17 | 0 | 2 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 11 | 2 | 0 | 18.2% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `merge_base_into_branch` | 8 | 1 | 0 | 12.5% |
| `sync_branch` | 7 | 4 | 0 | 57.1% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,202 | 62.4% |
| `search` | 492 | 13.9% |
| `edit` | 470 | 13.3% |
| `verify` | 183 | 5.2% |
| `open` | 182 | 5.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 63 | 85.1% |
| `web-search` | 9 | 12.2% |
| `pipeline-setup` | 2 | 2.7% |

## Last 30 days

162 sessions.

**Ran to an end without a report:** 41 of 157 sessions whose last run the core recorded as `completed` — 26.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**326,979,530 tokens** over 178 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 4,512,469 | 18,554,626 | 25,491,973 | 326,979,530 |
| messages per session | 98 | 244 | 544 | 632 | 20,278 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 59 | 36.4% |
| `engineer` | 51 | 31.5% |
| `atomaton` | 46 | 28.4% |
| `antigravity-engineer` | 2 | 1.2% |
| `antigravity-test` | 2 | 1.2% |
| `architect` | 2 | 1.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,185 | 95 | 80 | 2.3% |
| `read` | 2,053 | 12 | 12 | 0.6% |
| `grep` | 1,023 | 6 | 0 | 0.6% |
| `edit` | 900 | 43 | 0 | 4.8% |
| `fetch` | 284 | 29 | 0 | 10.2% |
| `get_check_runs` | 166 | 5 | 0 | 3% |
| `get_issue_comments` | 153 | 0 | 0 | 0% |
| `get_pr` | 153 | 0 | 2 | 0% |
| `commit_and_push` | 122 | 8 | 0 | 6.6% |
| `check_merge_readiness` | 120 | 0 | 0 | 0% |
| `get_issue` | 117 | 0 | 0 | 0% |
| `load_skill` | 98 | 0 | 0 | 0% |
| `list` | 92 | 1 | 0 | 1.1% |
| `get_branch` | 84 | 0 | 0 | 0% |
| `get_pr_diff` | 83 | 4 | 0 | 4.8% |
| `create_pr` | 80 | 8 | 0 | 10% |
| `get_pr_reviews` | 71 | 0 | 0 | 0% |
| `glob` | 71 | 0 | 0 | 0% |
| `request_close_issue` | 49 | 4 | 0 | 8.2% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `merge_pr` | 40 | 0 | 0 | 0% |
| `write` | 39 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_issues` | 24 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `merge_base_into_branch` | 8 | 1 | 0 | 12.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,613 | 62.4% |
| `search` | 571 | 13.6% |
| `edit` | 520 | 12.4% |
| `open` | 272 | 6.5% |
| `verify` | 209 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 82 | 83.7% |
| `web-search` | 9 | 9.2% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |

## Last year

162 sessions.

**Ran to an end without a report:** 41 of 157 sessions whose last run the core recorded as `completed` — 26.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**326,979,530 tokens** over 178 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 4,512,469 | 18,554,626 | 25,491,973 | 326,979,530 |
| messages per session | 98 | 244 | 544 | 632 | 20,278 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 59 | 36.4% |
| `engineer` | 51 | 31.5% |
| `atomaton` | 46 | 28.4% |
| `antigravity-engineer` | 2 | 1.2% |
| `antigravity-test` | 2 | 1.2% |
| `architect` | 2 | 1.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,185 | 95 | 80 | 2.3% |
| `read` | 2,053 | 12 | 12 | 0.6% |
| `grep` | 1,023 | 6 | 0 | 0.6% |
| `edit` | 900 | 43 | 0 | 4.8% |
| `fetch` | 284 | 29 | 0 | 10.2% |
| `get_check_runs` | 166 | 5 | 0 | 3% |
| `get_issue_comments` | 153 | 0 | 0 | 0% |
| `get_pr` | 153 | 0 | 2 | 0% |
| `commit_and_push` | 122 | 8 | 0 | 6.6% |
| `check_merge_readiness` | 120 | 0 | 0 | 0% |
| `get_issue` | 117 | 0 | 0 | 0% |
| `load_skill` | 98 | 0 | 0 | 0% |
| `list` | 92 | 1 | 0 | 1.1% |
| `get_branch` | 84 | 0 | 0 | 0% |
| `get_pr_diff` | 83 | 4 | 0 | 4.8% |
| `create_pr` | 80 | 8 | 0 | 10% |
| `get_pr_reviews` | 71 | 0 | 0 | 0% |
| `glob` | 71 | 0 | 0 | 0% |
| `request_close_issue` | 49 | 4 | 0 | 8.2% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `merge_pr` | 40 | 0 | 0 | 0% |
| `write` | 39 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_issues` | 24 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `merge_base_into_branch` | 8 | 1 | 0 | 12.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,613 | 62.4% |
| `search` | 571 | 13.6% |
| `edit` | 520 | 12.4% |
| `open` | 272 | 6.5% |
| `verify` | 209 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 82 | 83.7% |
| `web-search` | 9 | 9.2% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |

## All time

174 sessions.

**Ran to an end without a report:** 41 of 157 sessions whose last run the core recorded as `completed` — 26.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**326,979,530 tokens** over 178 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 4,512,469 | 18,554,626 | 25,491,973 | 326,979,530 |
| messages per session | 90 | 241 | 544 | 632 | 20,316 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 62 | 35.6% |
| `reviewer` | 59 | 33.9% |
| `atomaton` | 47 | 27% |
| `antigravity-engineer` | 2 | 1.1% |
| `antigravity-test` | 2 | 1.1% |
| `architect` | 2 | 1.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,185 | 95 | 80 | 2.3% |
| `read` | 2,053 | 12 | 12 | 0.6% |
| `grep` | 1,023 | 6 | 0 | 0.6% |
| `edit` | 900 | 43 | 0 | 4.8% |
| `fetch` | 284 | 29 | 0 | 10.2% |
| `get_check_runs` | 166 | 5 | 0 | 3% |
| `get_issue_comments` | 153 | 0 | 0 | 0% |
| `get_pr` | 153 | 0 | 2 | 0% |
| `commit_and_push` | 122 | 8 | 0 | 6.6% |
| `check_merge_readiness` | 120 | 0 | 0 | 0% |
| `get_issue` | 117 | 0 | 0 | 0% |
| `load_skill` | 98 | 0 | 0 | 0% |
| `list` | 92 | 1 | 0 | 1.1% |
| `get_branch` | 84 | 0 | 0 | 0% |
| `get_pr_diff` | 83 | 4 | 0 | 4.8% |
| `create_pr` | 80 | 8 | 0 | 10% |
| `get_pr_reviews` | 71 | 0 | 0 | 0% |
| `glob` | 71 | 0 | 0 | 0% |
| `request_close_issue` | 49 | 4 | 0 | 8.2% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `merge_pr` | 40 | 0 | 0 | 0% |
| `write` | 39 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_issues` | 24 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `merge_base_into_branch` | 8 | 1 | 0 | 12.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,613 | 62.4% |
| `search` | 571 | 13.6% |
| `edit` | 520 | 12.4% |
| `open` | 272 | 6.5% |
| `verify` | 209 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 82 | 83.7% |
| `web-search` | 9 | 9.2% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |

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
- `reference-repos`
- `secrets-in-a-check`
- `vector-design`
- `visual-design`
