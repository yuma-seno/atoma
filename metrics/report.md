# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 208 | 3.4% | 124 | 1,714 | 13 | 9.4 |
| Last 30 days | 268 | 4.9% | 121 | 1,714 | 13 | 9.4 |
| Last year | 268 | 4.9% | 121 | 1,714 | 13 | 9.4 |
| All time | 268 | 4.9% | 121 | 1,714 | 13 | 9.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 255 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

94 sessions.

**Ran to an end without a report:** 26 of 91 sessions whose last run the core recorded as `completed` — 28.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**182,562,026 tokens** over 87 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,252,304 | 4,692,737 | 18,554,626 | 18,554,626 | 182,562,026 |
| messages per session | 105 | 245 | 632 | 632 | 11,759 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 31 | 33% |
| `engineer` | 29 | 30.9% |
| `atomaton` | 28 | 29.8% |
| `antigravity-engineer` | 2 | 2.1% |
| `antigravity-test` | 2 | 2.1% |
| `architect` | 2 | 2.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,328 | 47 | 59 | 2% |
| `read` | 1,262 | 10 | 10 | 0.8% |
| `grep` | 635 | 3 | 0 | 0.5% |
| `edit` | 609 | 33 | 0 | 5.4% |
| `fetch` | 157 | 13 | 0 | 8.3% |
| `get_issue_comments` | 105 | 0 | 0 | 0% |
| `get_check_runs` | 89 | 5 | 0 | 5.6% |
| `get_pr` | 79 | 0 | 2 | 0% |
| `get_issue` | 75 | 0 | 0 | 0% |
| `load_skill` | 60 | 0 | 0 | 0% |
| `commit_and_push` | 59 | 4 | 0 | 6.8% |
| `get_branch` | 53 | 0 | 0 | 0% |
| `list` | 50 | 0 | 0 | 0% |
| `check_merge_readiness` | 47 | 0 | 0 | 0% |
| `create_pr` | 46 | 5 | 0 | 10.9% |
| `get_pr_diff` | 42 | 0 | 0 | 0% |
| `get_pr_reviews` | 39 | 0 | 0 | 0% |
| `glob` | 27 | 0 | 0 | 0% |
| `request_close_issue` | 26 | 2 | 0 | 7.7% |
| `list_pr_review_comments` | 25 | 0 | 0 | 0% |
| `write` | 24 | 0 | 0 | 0% |
| `merge_pr` | 22 | 0 | 0 | 0% |
| `search_issues` | 21 | 0 | 1 | 0% |
| `create_sub_issue` | 20 | 1 | 0 | 5% |
| `search_code` | 18 | 0 | 0 | 0% |
| `launch_sub_agent` | 16 | 0 | 0 | 0% |
| `update_pr` | 16 | 0 | 0 | 0% |
| `list_prs` | 11 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `search_remote_code` | 6 | 1 | 0 | 16.7% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `sync_branch` | 4 | 2 | 0 | 50% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `merge_base_into_branch` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,400 | 60.1% |
| `search` | 364 | 15.6% |
| `edit` | 315 | 13.5% |
| `verify` | 142 | 6.1% |
| `open` | 107 | 4.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 51 | 85% |
| `web-search` | 8 | 13.3% |
| `pipeline-setup` | 1 | 1.7% |

## Last 30 days

129 sessions.

**Ran to an end without a report:** 33 of 125 sessions whose last run the core recorded as `completed` — 26.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**209,096,503 tokens** over 119 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,512,469 | 11,157,973 | 18,554,626 | 209,096,503 |
| messages per session | 87 | 240 | 519 | 632 | 14,728 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 47 | 36.4% |
| `engineer` | 39 | 30.2% |
| `atomaton` | 37 | 28.7% |
| `antigravity-engineer` | 2 | 1.6% |
| `antigravity-test` | 2 | 1.6% |
| `architect` | 2 | 1.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,949 | 61 | 68 | 2.1% |
| `read` | 1,593 | 12 | 10 | 0.8% |
| `grep` | 826 | 4 | 0 | 0.5% |
| `edit` | 695 | 34 | 0 | 4.9% |
| `fetch` | 204 | 14 | 0 | 6.9% |
| `get_issue_comments` | 120 | 0 | 0 | 0% |
| `get_check_runs` | 116 | 5 | 0 | 4.3% |
| `get_pr` | 112 | 0 | 2 | 0% |
| `get_issue` | 84 | 0 | 0 | 0% |
| `load_skill` | 81 | 0 | 0 | 0% |
| `list` | 80 | 1 | 0 | 1.3% |
| `commit_and_push` | 78 | 6 | 0 | 7.7% |
| `check_merge_readiness` | 69 | 0 | 0 | 0% |
| `glob` | 61 | 0 | 0 | 0% |
| `create_pr` | 60 | 8 | 0 | 13.3% |
| `get_branch` | 59 | 0 | 0 | 0% |
| `get_pr_diff` | 59 | 4 | 0 | 6.8% |
| `get_pr_reviews` | 56 | 0 | 0 | 0% |
| `list_pr_review_comments` | 39 | 0 | 0 | 0% |
| `request_close_issue` | 36 | 2 | 0 | 5.6% |
| `write` | 32 | 0 | 0 | 0% |
| `search_code` | 28 | 0 | 0 | 0% |
| `merge_pr` | 26 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `create_sub_issue` | 20 | 1 | 0 | 5% |
| `update_pr` | 17 | 0 | 0 | 0% |
| `launch_sub_agent` | 16 | 0 | 0 | 0% |
| `list_prs` | 14 | 0 | 0 | 0% |
| `create_root_issue` | 13 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 7 | 2 | 0 | 28.6% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,791 | 60.7% |
| `search` | 440 | 14.9% |
| `edit` | 363 | 12.3% |
| `open` | 194 | 6.6% |
| `verify` | 161 | 5.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 67 | 82.7% |
| `web-search` | 8 | 9.9% |
| `environment` | 2 | 2.5% |
| `writing/japanese` | 2 | 2.5% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## Last year

129 sessions.

**Ran to an end without a report:** 33 of 125 sessions whose last run the core recorded as `completed` — 26.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**209,096,503 tokens** over 119 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,512,469 | 11,157,973 | 18,554,626 | 209,096,503 |
| messages per session | 87 | 240 | 519 | 632 | 14,728 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 47 | 36.4% |
| `engineer` | 39 | 30.2% |
| `atomaton` | 37 | 28.7% |
| `antigravity-engineer` | 2 | 1.6% |
| `antigravity-test` | 2 | 1.6% |
| `architect` | 2 | 1.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,949 | 61 | 68 | 2.1% |
| `read` | 1,593 | 12 | 10 | 0.8% |
| `grep` | 826 | 4 | 0 | 0.5% |
| `edit` | 695 | 34 | 0 | 4.9% |
| `fetch` | 204 | 14 | 0 | 6.9% |
| `get_issue_comments` | 120 | 0 | 0 | 0% |
| `get_check_runs` | 116 | 5 | 0 | 4.3% |
| `get_pr` | 112 | 0 | 2 | 0% |
| `get_issue` | 84 | 0 | 0 | 0% |
| `load_skill` | 81 | 0 | 0 | 0% |
| `list` | 80 | 1 | 0 | 1.3% |
| `commit_and_push` | 78 | 6 | 0 | 7.7% |
| `check_merge_readiness` | 69 | 0 | 0 | 0% |
| `glob` | 61 | 0 | 0 | 0% |
| `create_pr` | 60 | 8 | 0 | 13.3% |
| `get_branch` | 59 | 0 | 0 | 0% |
| `get_pr_diff` | 59 | 4 | 0 | 6.8% |
| `get_pr_reviews` | 56 | 0 | 0 | 0% |
| `list_pr_review_comments` | 39 | 0 | 0 | 0% |
| `request_close_issue` | 36 | 2 | 0 | 5.6% |
| `write` | 32 | 0 | 0 | 0% |
| `search_code` | 28 | 0 | 0 | 0% |
| `merge_pr` | 26 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `create_sub_issue` | 20 | 1 | 0 | 5% |
| `update_pr` | 17 | 0 | 0 | 0% |
| `launch_sub_agent` | 16 | 0 | 0 | 0% |
| `list_prs` | 14 | 0 | 0 | 0% |
| `create_root_issue` | 13 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 7 | 2 | 0 | 28.6% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,791 | 60.7% |
| `search` | 440 | 14.9% |
| `edit` | 363 | 12.3% |
| `open` | 194 | 6.6% |
| `verify` | 161 | 5.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 67 | 82.7% |
| `web-search` | 8 | 9.9% |
| `environment` | 2 | 2.5% |
| `writing/japanese` | 2 | 2.5% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## All time

135 sessions.

**Ran to an end without a report:** 33 of 125 sessions whose last run the core recorded as `completed` — 26.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 6 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**209,096,503 tokens** over 119 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,512,469 | 11,157,973 | 18,554,626 | 209,096,503 |
| messages per session | 80 | 229 | 519 | 632 | 14,748 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 47 | 34.8% |
| `engineer` | 45 | 33.3% |
| `atomaton` | 37 | 27.4% |
| `antigravity-engineer` | 2 | 1.5% |
| `antigravity-test` | 2 | 1.5% |
| `architect` | 2 | 1.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,949 | 61 | 68 | 2.1% |
| `read` | 1,593 | 12 | 10 | 0.8% |
| `grep` | 826 | 4 | 0 | 0.5% |
| `edit` | 695 | 34 | 0 | 4.9% |
| `fetch` | 204 | 14 | 0 | 6.9% |
| `get_issue_comments` | 120 | 0 | 0 | 0% |
| `get_check_runs` | 116 | 5 | 0 | 4.3% |
| `get_pr` | 112 | 0 | 2 | 0% |
| `get_issue` | 84 | 0 | 0 | 0% |
| `load_skill` | 81 | 0 | 0 | 0% |
| `list` | 80 | 1 | 0 | 1.3% |
| `commit_and_push` | 78 | 6 | 0 | 7.7% |
| `check_merge_readiness` | 69 | 0 | 0 | 0% |
| `glob` | 61 | 0 | 0 | 0% |
| `create_pr` | 60 | 8 | 0 | 13.3% |
| `get_branch` | 59 | 0 | 0 | 0% |
| `get_pr_diff` | 59 | 4 | 0 | 6.8% |
| `get_pr_reviews` | 56 | 0 | 0 | 0% |
| `list_pr_review_comments` | 39 | 0 | 0 | 0% |
| `request_close_issue` | 36 | 2 | 0 | 5.6% |
| `write` | 32 | 0 | 0 | 0% |
| `search_code` | 28 | 0 | 0 | 0% |
| `merge_pr` | 26 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `create_sub_issue` | 20 | 1 | 0 | 5% |
| `update_pr` | 17 | 0 | 0 | 0% |
| `launch_sub_agent` | 16 | 0 | 0 | 0% |
| `list_prs` | 14 | 0 | 0 | 0% |
| `create_root_issue` | 13 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 7 | 2 | 0 | 28.6% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,791 | 60.7% |
| `search` | 440 | 14.9% |
| `edit` | 363 | 12.3% |
| `open` | 194 | 6.6% |
| `verify` | 161 | 5.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 67 | 82.7% |
| `web-search` | 8 | 9.9% |
| `environment` | 2 | 2.5% |
| `writing/japanese` | 2 | 2.5% |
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
