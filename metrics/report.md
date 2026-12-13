# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 201 | 3.5% | 126 | 1,714 | 14 | 9.5 |
| Last 30 days | 260 | 5% | 122 | 1,714 | 13 | 9.4 |
| Last year | 260 | 5% | 122 | 1,714 | 13 | 9.4 |
| All time | 260 | 5% | 122 | 1,714 | 13 | 9.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 247 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

91 sessions.

**Ran to an end without a report:** 26 of 88 sessions whose last run the core recorded as `completed` — 29.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**178,578,912 tokens** over 84 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,281,928 | 4,692,737 | 18,554,626 | 18,554,626 | 178,578,912 |
| messages per session | 105 | 245 | 632 | 632 | 11,433 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 31 | 34.1% |
| `atomaton` | 27 | 29.7% |
| `engineer` | 27 | 29.7% |
| `antigravity-engineer` | 2 | 2.2% |
| `antigravity-test` | 2 | 2.2% |
| `architect` | 2 | 2.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,239 | 47 | 58 | 2.1% |
| `read` | 1,232 | 10 | 10 | 0.8% |
| `grep` | 635 | 3 | 0 | 0.5% |
| `edit` | 600 | 33 | 0 | 5.5% |
| `fetch` | 153 | 13 | 0 | 8.5% |
| `get_issue_comments` | 105 | 0 | 0 | 0% |
| `get_check_runs` | 89 | 5 | 0 | 5.6% |
| `get_pr` | 77 | 0 | 2 | 0% |
| `get_issue` | 75 | 0 | 0 | 0% |
| `load_skill` | 59 | 0 | 0 | 0% |
| `commit_and_push` | 56 | 4 | 0 | 7.1% |
| `get_branch` | 54 | 0 | 0 | 0% |
| `list` | 51 | 0 | 0 | 0% |
| `check_merge_readiness` | 46 | 0 | 0 | 0% |
| `create_pr` | 43 | 5 | 0 | 11.6% |
| `get_pr_diff` | 41 | 0 | 0 | 0% |
| `get_pr_reviews` | 39 | 0 | 0 | 0% |
| `glob` | 31 | 0 | 0 | 0% |
| `list_pr_review_comments` | 25 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `merge_pr` | 22 | 0 | 0 | 0% |
| `write` | 22 | 0 | 0 | 0% |
| `search_issues` | 21 | 0 | 1 | 0% |
| `create_sub_issue` | 19 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `launch_sub_agent` | 16 | 0 | 0 | 0% |
| `update_pr` | 15 | 0 | 0 | 0% |
| `list_prs` | 11 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `search_remote_code` | 6 | 1 | 0 | 16.7% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `sync_branch` | 4 | 2 | 0 | 50% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,340 | 59.8% |
| `search` | 359 | 16% |
| `edit` | 296 | 13.2% |
| `verify` | 142 | 6.3% |
| `open` | 102 | 4.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 50 | 84.7% |
| `web-search` | 8 | 13.6% |
| `pipeline-setup` | 1 | 1.7% |

## Last 30 days

125 sessions.

**Ran to an end without a report:** 33 of 121 sessions whose last run the core recorded as `completed` — 27.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**203,656,079 tokens** over 115 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,512,469 | 11,157,973 | 18,554,626 | 203,656,079 |
| messages per session | 87 | 240 | 519 | 632 | 14,322 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 46 | 36.8% |
| `engineer` | 37 | 29.6% |
| `atomaton` | 36 | 28.8% |
| `antigravity-engineer` | 2 | 1.6% |
| `antigravity-test` | 2 | 1.6% |
| `architect` | 2 | 1.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,860 | 61 | 67 | 2.1% |
| `read` | 1,547 | 12 | 10 | 0.8% |
| `grep` | 809 | 4 | 0 | 0.5% |
| `edit` | 686 | 34 | 0 | 5% |
| `fetch` | 200 | 14 | 0 | 7% |
| `get_issue_comments` | 119 | 0 | 0 | 0% |
| `get_check_runs` | 115 | 5 | 0 | 4.3% |
| `get_pr` | 109 | 0 | 2 | 0% |
| `get_issue` | 84 | 0 | 0 | 0% |
| `list` | 80 | 1 | 0 | 1.3% |
| `load_skill` | 79 | 0 | 0 | 0% |
| `commit_and_push` | 75 | 6 | 0 | 8% |
| `check_merge_readiness` | 67 | 0 | 0 | 0% |
| `glob` | 60 | 0 | 0 | 0% |
| `get_branch` | 59 | 0 | 0 | 0% |
| `create_pr` | 57 | 8 | 0 | 14% |
| `get_pr_diff` | 57 | 4 | 0 | 7% |
| `get_pr_reviews` | 55 | 0 | 0 | 0% |
| `list_pr_review_comments` | 38 | 0 | 0 | 0% |
| `request_close_issue` | 34 | 1 | 0 | 2.9% |
| `write` | 30 | 0 | 0 | 0% |
| `search_code` | 28 | 0 | 0 | 0% |
| `merge_pr` | 26 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `create_sub_issue` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 16 | 0 | 0 | 0% |
| `update_pr` | 16 | 0 | 0 | 0% |
| `list_prs` | 14 | 0 | 0 | 0% |
| `create_root_issue` | 13 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 7 | 2 | 0 | 28.6% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,731 | 60.5% |
| `search` | 435 | 15.2% |
| `edit` | 344 | 12% |
| `open` | 189 | 6.6% |
| `verify` | 161 | 5.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 65 | 82.3% |
| `web-search` | 8 | 10.1% |
| `environment` | 2 | 2.5% |
| `writing/japanese` | 2 | 2.5% |
| `delivery/pipeline-setup` | 1 | 1.3% |
| `pipeline-setup` | 1 | 1.3% |

## Last year

125 sessions.

**Ran to an end without a report:** 33 of 121 sessions whose last run the core recorded as `completed` — 27.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**203,656,079 tokens** over 115 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,512,469 | 11,157,973 | 18,554,626 | 203,656,079 |
| messages per session | 87 | 240 | 519 | 632 | 14,322 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 46 | 36.8% |
| `engineer` | 37 | 29.6% |
| `atomaton` | 36 | 28.8% |
| `antigravity-engineer` | 2 | 1.6% |
| `antigravity-test` | 2 | 1.6% |
| `architect` | 2 | 1.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,860 | 61 | 67 | 2.1% |
| `read` | 1,547 | 12 | 10 | 0.8% |
| `grep` | 809 | 4 | 0 | 0.5% |
| `edit` | 686 | 34 | 0 | 5% |
| `fetch` | 200 | 14 | 0 | 7% |
| `get_issue_comments` | 119 | 0 | 0 | 0% |
| `get_check_runs` | 115 | 5 | 0 | 4.3% |
| `get_pr` | 109 | 0 | 2 | 0% |
| `get_issue` | 84 | 0 | 0 | 0% |
| `list` | 80 | 1 | 0 | 1.3% |
| `load_skill` | 79 | 0 | 0 | 0% |
| `commit_and_push` | 75 | 6 | 0 | 8% |
| `check_merge_readiness` | 67 | 0 | 0 | 0% |
| `glob` | 60 | 0 | 0 | 0% |
| `get_branch` | 59 | 0 | 0 | 0% |
| `create_pr` | 57 | 8 | 0 | 14% |
| `get_pr_diff` | 57 | 4 | 0 | 7% |
| `get_pr_reviews` | 55 | 0 | 0 | 0% |
| `list_pr_review_comments` | 38 | 0 | 0 | 0% |
| `request_close_issue` | 34 | 1 | 0 | 2.9% |
| `write` | 30 | 0 | 0 | 0% |
| `search_code` | 28 | 0 | 0 | 0% |
| `merge_pr` | 26 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `create_sub_issue` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 16 | 0 | 0 | 0% |
| `update_pr` | 16 | 0 | 0 | 0% |
| `list_prs` | 14 | 0 | 0 | 0% |
| `create_root_issue` | 13 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 7 | 2 | 0 | 28.6% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,731 | 60.5% |
| `search` | 435 | 15.2% |
| `edit` | 344 | 12% |
| `open` | 189 | 6.6% |
| `verify` | 161 | 5.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 65 | 82.3% |
| `web-search` | 8 | 10.1% |
| `environment` | 2 | 2.5% |
| `writing/japanese` | 2 | 2.5% |
| `delivery/pipeline-setup` | 1 | 1.3% |
| `pipeline-setup` | 1 | 1.3% |

## All time

131 sessions.

**Ran to an end without a report:** 33 of 121 sessions whose last run the core recorded as `completed` — 27.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 6 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**203,656,079 tokens** over 115 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,512,469 | 11,157,973 | 18,554,626 | 203,656,079 |
| messages per session | 80 | 229 | 519 | 632 | 14,342 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 46 | 35.1% |
| `engineer` | 43 | 32.8% |
| `atomaton` | 36 | 27.5% |
| `antigravity-engineer` | 2 | 1.5% |
| `antigravity-test` | 2 | 1.5% |
| `architect` | 2 | 1.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,860 | 61 | 67 | 2.1% |
| `read` | 1,547 | 12 | 10 | 0.8% |
| `grep` | 809 | 4 | 0 | 0.5% |
| `edit` | 686 | 34 | 0 | 5% |
| `fetch` | 200 | 14 | 0 | 7% |
| `get_issue_comments` | 119 | 0 | 0 | 0% |
| `get_check_runs` | 115 | 5 | 0 | 4.3% |
| `get_pr` | 109 | 0 | 2 | 0% |
| `get_issue` | 84 | 0 | 0 | 0% |
| `list` | 80 | 1 | 0 | 1.3% |
| `load_skill` | 79 | 0 | 0 | 0% |
| `commit_and_push` | 75 | 6 | 0 | 8% |
| `check_merge_readiness` | 67 | 0 | 0 | 0% |
| `glob` | 60 | 0 | 0 | 0% |
| `get_branch` | 59 | 0 | 0 | 0% |
| `create_pr` | 57 | 8 | 0 | 14% |
| `get_pr_diff` | 57 | 4 | 0 | 7% |
| `get_pr_reviews` | 55 | 0 | 0 | 0% |
| `list_pr_review_comments` | 38 | 0 | 0 | 0% |
| `request_close_issue` | 34 | 1 | 0 | 2.9% |
| `write` | 30 | 0 | 0 | 0% |
| `search_code` | 28 | 0 | 0 | 0% |
| `merge_pr` | 26 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `create_sub_issue` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 16 | 0 | 0 | 0% |
| `update_pr` | 16 | 0 | 0 | 0% |
| `list_prs` | 14 | 0 | 0 | 0% |
| `create_root_issue` | 13 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 7 | 2 | 0 | 28.6% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,731 | 60.5% |
| `search` | 435 | 15.2% |
| `edit` | 344 | 12% |
| `open` | 189 | 6.6% |
| `verify` | 161 | 5.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 65 | 82.3% |
| `web-search` | 8 | 10.1% |
| `environment` | 2 | 2.5% |
| `writing/japanese` | 2 | 2.5% |
| `delivery/pipeline-setup` | 1 | 1.3% |
| `pipeline-setup` | 1 | 1.3% |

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
