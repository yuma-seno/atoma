# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 239 | 2.9% | 119 | 1,714 | 13 | 9.4 |
| Last 30 days | 299 | 4.3% | 118 | 1,714 | 13 | 9.4 |
| Last year | 299 | 4.3% | 118 | 1,714 | 13 | 9.4 |
| All time | 299 | 4.3% | 118 | 1,714 | 13 | 9.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 286 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

109 sessions.

**Ran to an end without a report:** 31 of 106 sessions whose last run the core recorded as `completed` — 29.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**237,073,884 tokens** over 105 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,225,176 | 4,692,737 | 18,554,626 | 25,491,973 | 237,073,884 |
| messages per session | 100 | 246 | 519 | 632 | 13,843 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 36 | 33% |
| `reviewer` | 35 | 32.1% |
| `engineer` | 32 | 29.4% |
| `antigravity-engineer` | 2 | 1.8% |
| `antigravity-test` | 2 | 1.8% |
| `architect` | 2 | 1.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,775 | 51 | 65 | 1.8% |
| `read` | 1,484 | 10 | 11 | 0.7% |
| `edit` | 743 | 38 | 0 | 5.1% |
| `grep` | 696 | 3 | 0 | 0.4% |
| `fetch` | 194 | 20 | 0 | 10.3% |
| `get_issue_comments` | 116 | 0 | 0 | 0% |
| `get_check_runs` | 100 | 5 | 0 | 5% |
| `get_pr` | 88 | 0 | 2 | 0% |
| `get_issue` | 87 | 0 | 0 | 0% |
| `load_skill` | 66 | 0 | 0 | 0% |
| `commit_and_push` | 65 | 4 | 0 | 6.2% |
| `get_branch` | 60 | 0 | 0 | 0% |
| `check_merge_readiness` | 58 | 0 | 0 | 0% |
| `list` | 51 | 0 | 0 | 0% |
| `create_pr` | 50 | 5 | 0 | 10% |
| `get_pr_diff` | 49 | 0 | 0 | 0% |
| `get_pr_reviews` | 44 | 0 | 0 | 0% |
| `request_close_issue` | 32 | 2 | 0 | 6.3% |
| `glob` | 28 | 0 | 0 | 0% |
| `list_pr_review_comments` | 28 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `merge_pr` | 26 | 0 | 0 | 0% |
| `write` | 25 | 0 | 0 | 0% |
| `search_code` | 22 | 0 | 0 | 0% |
| `search_issues` | 21 | 0 | 1 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `update_pr` | 18 | 0 | 0 | 0% |
| `list_prs` | 14 | 0 | 1 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `search_remote_code` | 8 | 1 | 0 | 12.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `sync_branch` | 5 | 3 | 0 | 60% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,608 | 57.9% |
| `search` | 478 | 17.2% |
| `edit` | 338 | 12.2% |
| `open` | 177 | 6.4% |
| `verify` | 174 | 6.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 56 | 84.8% |
| `web-search` | 9 | 13.6% |
| `pipeline-setup` | 1 | 1.5% |

## Last 30 days

144 sessions.

**Ran to an end without a report:** 38 of 140 sessions whose last run the core recorded as `completed` — 27.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**263,608,361 tokens** over 137 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 4,512,469 | 18,554,626 | 25,491,973 | 263,608,361 |
| messages per session | 88 | 244 | 519 | 632 | 16,812 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 51 | 35.4% |
| `atomaton` | 45 | 31.3% |
| `engineer` | 42 | 29.2% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,396 | 65 | 74 | 1.9% |
| `read` | 1,815 | 12 | 11 | 0.7% |
| `grep` | 887 | 4 | 0 | 0.5% |
| `edit` | 829 | 39 | 0 | 4.7% |
| `fetch` | 241 | 21 | 0 | 8.7% |
| `get_issue_comments` | 131 | 0 | 0 | 0% |
| `get_check_runs` | 127 | 5 | 0 | 3.9% |
| `get_pr` | 121 | 0 | 2 | 0% |
| `get_issue` | 96 | 0 | 0 | 0% |
| `load_skill` | 87 | 0 | 0 | 0% |
| `commit_and_push` | 84 | 6 | 0 | 7.1% |
| `list` | 81 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 80 | 0 | 0 | 0% |
| `get_branch` | 66 | 0 | 0 | 0% |
| `get_pr_diff` | 66 | 4 | 0 | 6.1% |
| `create_pr` | 64 | 8 | 0 | 12.5% |
| `glob` | 62 | 0 | 0 | 0% |
| `get_pr_reviews` | 61 | 0 | 0 | 0% |
| `list_pr_review_comments` | 42 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 2 | 0 | 4.8% |
| `write` | 33 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `merge_pr` | 30 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `sync_branch` | 8 | 3 | 0 | 37.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,999 | 58.9% |
| `search` | 554 | 16.3% |
| `edit` | 386 | 11.4% |
| `open` | 264 | 7.8% |
| `verify` | 193 | 5.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 72 | 82.8% |
| `web-search` | 9 | 10.3% |
| `environment` | 2 | 2.3% |
| `writing/japanese` | 2 | 2.3% |
| `delivery/pipeline-setup` | 1 | 1.1% |
| `pipeline-setup` | 1 | 1.1% |

## Last year

144 sessions.

**Ran to an end without a report:** 38 of 140 sessions whose last run the core recorded as `completed` — 27.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**263,608,361 tokens** over 137 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 4,512,469 | 18,554,626 | 25,491,973 | 263,608,361 |
| messages per session | 88 | 244 | 519 | 632 | 16,812 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 51 | 35.4% |
| `atomaton` | 45 | 31.3% |
| `engineer` | 42 | 29.2% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,396 | 65 | 74 | 1.9% |
| `read` | 1,815 | 12 | 11 | 0.7% |
| `grep` | 887 | 4 | 0 | 0.5% |
| `edit` | 829 | 39 | 0 | 4.7% |
| `fetch` | 241 | 21 | 0 | 8.7% |
| `get_issue_comments` | 131 | 0 | 0 | 0% |
| `get_check_runs` | 127 | 5 | 0 | 3.9% |
| `get_pr` | 121 | 0 | 2 | 0% |
| `get_issue` | 96 | 0 | 0 | 0% |
| `load_skill` | 87 | 0 | 0 | 0% |
| `commit_and_push` | 84 | 6 | 0 | 7.1% |
| `list` | 81 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 80 | 0 | 0 | 0% |
| `get_branch` | 66 | 0 | 0 | 0% |
| `get_pr_diff` | 66 | 4 | 0 | 6.1% |
| `create_pr` | 64 | 8 | 0 | 12.5% |
| `glob` | 62 | 0 | 0 | 0% |
| `get_pr_reviews` | 61 | 0 | 0 | 0% |
| `list_pr_review_comments` | 42 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 2 | 0 | 4.8% |
| `write` | 33 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `merge_pr` | 30 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `sync_branch` | 8 | 3 | 0 | 37.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,999 | 58.9% |
| `search` | 554 | 16.3% |
| `edit` | 386 | 11.4% |
| `open` | 264 | 7.8% |
| `verify` | 193 | 5.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 72 | 82.8% |
| `web-search` | 9 | 10.3% |
| `environment` | 2 | 2.3% |
| `writing/japanese` | 2 | 2.3% |
| `delivery/pipeline-setup` | 1 | 1.1% |
| `pipeline-setup` | 1 | 1.1% |

## All time

152 sessions.

**Ran to an end without a report:** 38 of 140 sessions whose last run the core recorded as `completed` — 27.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 8 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**263,608,361 tokens** over 137 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 4,512,469 | 18,554,626 | 25,491,973 | 263,608,361 |
| messages per session | 80 | 241 | 519 | 632 | 16,838 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 51 | 33.6% |
| `engineer` | 49 | 32.2% |
| `atomaton` | 46 | 30.3% |
| `antigravity-engineer` | 2 | 1.3% |
| `antigravity-test` | 2 | 1.3% |
| `architect` | 2 | 1.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,396 | 65 | 74 | 1.9% |
| `read` | 1,815 | 12 | 11 | 0.7% |
| `grep` | 887 | 4 | 0 | 0.5% |
| `edit` | 829 | 39 | 0 | 4.7% |
| `fetch` | 241 | 21 | 0 | 8.7% |
| `get_issue_comments` | 131 | 0 | 0 | 0% |
| `get_check_runs` | 127 | 5 | 0 | 3.9% |
| `get_pr` | 121 | 0 | 2 | 0% |
| `get_issue` | 96 | 0 | 0 | 0% |
| `load_skill` | 87 | 0 | 0 | 0% |
| `commit_and_push` | 84 | 6 | 0 | 7.1% |
| `list` | 81 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 80 | 0 | 0 | 0% |
| `get_branch` | 66 | 0 | 0 | 0% |
| `get_pr_diff` | 66 | 4 | 0 | 6.1% |
| `create_pr` | 64 | 8 | 0 | 12.5% |
| `glob` | 62 | 0 | 0 | 0% |
| `get_pr_reviews` | 61 | 0 | 0 | 0% |
| `list_pr_review_comments` | 42 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 2 | 0 | 4.8% |
| `write` | 33 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `merge_pr` | 30 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `sync_branch` | 8 | 3 | 0 | 37.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,999 | 58.9% |
| `search` | 554 | 16.3% |
| `edit` | 386 | 11.4% |
| `open` | 264 | 7.8% |
| `verify` | 193 | 5.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 72 | 82.8% |
| `web-search` | 9 | 10.3% |
| `environment` | 2 | 2.3% |
| `writing/japanese` | 2 | 2.3% |
| `delivery/pipeline-setup` | 1 | 1.1% |
| `pipeline-setup` | 1 | 1.1% |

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
