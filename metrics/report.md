# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 251 | 2.8% | 121 | 1,714 | 13 | 9.2 |
| Last 30 days | 311 | 4.2% | 119 | 1,714 | 13 | 9.4 |
| Last year | 311 | 4.2% | 119 | 1,714 | 13 | 9.4 |
| All time | 311 | 4.2% | 119 | 1,714 | 13 | 9.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 298 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

113 sessions.

**Ran to an end without a report:** 31 of 110 sessions whose last run the core recorded as `completed` — 28.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**253,693,475 tokens** over 112 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,245,327 | 5,010,310 | 18,554,626 | 25,491,973 | 253,693,475 |
| messages per session | 105 | 249 | 544 | 632 | 14,621 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 37 | 32.7% |
| `atomaton` | 36 | 31.9% |
| `engineer` | 34 | 30.1% |
| `antigravity-engineer` | 2 | 1.8% |
| `antigravity-test` | 2 | 1.8% |
| `architect` | 2 | 1.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,957 | 58 | 68 | 2% |
| `read` | 1,546 | 10 | 12 | 0.6% |
| `edit` | 769 | 41 | 0 | 5.3% |
| `grep` | 731 | 4 | 0 | 0.5% |
| `fetch` | 204 | 22 | 0 | 10.8% |
| `get_issue_comments` | 118 | 0 | 0 | 0% |
| `get_check_runs` | 107 | 5 | 0 | 4.7% |
| `get_pr` | 93 | 0 | 2 | 0% |
| `get_issue` | 89 | 0 | 0 | 0% |
| `commit_and_push` | 72 | 5 | 0 | 6.9% |
| `load_skill` | 70 | 0 | 0 | 0% |
| `get_branch` | 67 | 0 | 0 | 0% |
| `check_merge_readiness` | 63 | 0 | 0 | 0% |
| `list` | 53 | 0 | 0 | 0% |
| `create_pr` | 52 | 5 | 0 | 9.6% |
| `get_pr_diff` | 52 | 0 | 0 | 0% |
| `get_pr_reviews` | 47 | 0 | 0 | 0% |
| `request_close_issue` | 35 | 4 | 0 | 11.4% |
| `glob` | 31 | 0 | 0 | 0% |
| `list_pr_review_comments` | 30 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `merge_pr` | 27 | 0 | 0 | 0% |
| `write` | 27 | 0 | 0 | 0% |
| `search_code` | 22 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 15 | 0 | 2 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `search_remote_code` | 8 | 1 | 0 | 12.5% |
| `sync_branch` | 7 | 4 | 0 | 57.1% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,742 | 58.9% |
| `search` | 485 | 16.4% |
| `edit` | 368 | 12.4% |
| `open` | 181 | 6.1% |
| `verify` | 181 | 6.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 59 | 84.3% |
| `web-search` | 9 | 12.9% |
| `pipeline-setup` | 2 | 2.9% |

## Last 30 days

148 sessions.

**Ran to an end without a report:** 38 of 144 sessions whose last run the core recorded as `completed` — 26.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**280,227,952 tokens** over 144 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,523,894 | 18,554,626 | 25,491,973 | 280,227,952 |
| messages per session | 90 | 245 | 544 | 632 | 17,590 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 53 | 35.8% |
| `atomaton` | 45 | 30.4% |
| `engineer` | 44 | 29.7% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,578 | 72 | 77 | 2% |
| `read` | 1,877 | 12 | 12 | 0.6% |
| `grep` | 922 | 5 | 0 | 0.5% |
| `edit` | 855 | 42 | 0 | 4.9% |
| `fetch` | 251 | 23 | 0 | 9.2% |
| `get_check_runs` | 134 | 5 | 0 | 3.7% |
| `get_issue_comments` | 133 | 0 | 0 | 0% |
| `get_pr` | 126 | 0 | 2 | 0% |
| `get_issue` | 98 | 0 | 0 | 0% |
| `commit_and_push` | 91 | 7 | 0 | 7.7% |
| `load_skill` | 91 | 0 | 0 | 0% |
| `check_merge_readiness` | 85 | 0 | 0 | 0% |
| `list` | 83 | 1 | 0 | 1.2% |
| `get_branch` | 73 | 0 | 0 | 0% |
| `get_pr_diff` | 69 | 4 | 0 | 5.8% |
| `create_pr` | 66 | 8 | 0 | 12.1% |
| `glob` | 65 | 0 | 0 | 0% |
| `get_pr_reviews` | 64 | 0 | 0 | 0% |
| `request_close_issue` | 45 | 4 | 0 | 8.9% |
| `list_pr_review_comments` | 44 | 0 | 0 | 0% |
| `write` | 35 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `merge_pr` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_issues` | 23 | 0 | 1 | 0% |
| `update_pr` | 22 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 18 | 0 | 2 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,133 | 59.6% |
| `search` | 561 | 15.7% |
| `edit` | 416 | 11.6% |
| `open` | 268 | 7.5% |
| `verify` | 200 | 5.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 75 | 82.4% |
| `web-search` | 9 | 9.9% |
| `environment` | 2 | 2.2% |
| `pipeline-setup` | 2 | 2.2% |
| `writing/japanese` | 2 | 2.2% |
| `delivery/pipeline-setup` | 1 | 1.1% |

## Last year

148 sessions.

**Ran to an end without a report:** 38 of 144 sessions whose last run the core recorded as `completed` — 26.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**280,227,952 tokens** over 144 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,523,894 | 18,554,626 | 25,491,973 | 280,227,952 |
| messages per session | 90 | 245 | 544 | 632 | 17,590 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 53 | 35.8% |
| `atomaton` | 45 | 30.4% |
| `engineer` | 44 | 29.7% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,578 | 72 | 77 | 2% |
| `read` | 1,877 | 12 | 12 | 0.6% |
| `grep` | 922 | 5 | 0 | 0.5% |
| `edit` | 855 | 42 | 0 | 4.9% |
| `fetch` | 251 | 23 | 0 | 9.2% |
| `get_check_runs` | 134 | 5 | 0 | 3.7% |
| `get_issue_comments` | 133 | 0 | 0 | 0% |
| `get_pr` | 126 | 0 | 2 | 0% |
| `get_issue` | 98 | 0 | 0 | 0% |
| `commit_and_push` | 91 | 7 | 0 | 7.7% |
| `load_skill` | 91 | 0 | 0 | 0% |
| `check_merge_readiness` | 85 | 0 | 0 | 0% |
| `list` | 83 | 1 | 0 | 1.2% |
| `get_branch` | 73 | 0 | 0 | 0% |
| `get_pr_diff` | 69 | 4 | 0 | 5.8% |
| `create_pr` | 66 | 8 | 0 | 12.1% |
| `glob` | 65 | 0 | 0 | 0% |
| `get_pr_reviews` | 64 | 0 | 0 | 0% |
| `request_close_issue` | 45 | 4 | 0 | 8.9% |
| `list_pr_review_comments` | 44 | 0 | 0 | 0% |
| `write` | 35 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `merge_pr` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_issues` | 23 | 0 | 1 | 0% |
| `update_pr` | 22 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 18 | 0 | 2 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,133 | 59.6% |
| `search` | 561 | 15.7% |
| `edit` | 416 | 11.6% |
| `open` | 268 | 7.5% |
| `verify` | 200 | 5.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 75 | 82.4% |
| `web-search` | 9 | 9.9% |
| `environment` | 2 | 2.2% |
| `pipeline-setup` | 2 | 2.2% |
| `writing/japanese` | 2 | 2.2% |
| `delivery/pipeline-setup` | 1 | 1.1% |

## All time

157 sessions.

**Ran to an end without a report:** 38 of 144 sessions whose last run the core recorded as `completed` — 26.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 9 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**280,227,952 tokens** over 144 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,523,894 | 18,554,626 | 25,491,973 | 280,227,952 |
| messages per session | 80 | 244 | 544 | 632 | 17,619 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 53 | 33.8% |
| `engineer` | 52 | 33.1% |
| `atomaton` | 46 | 29.3% |
| `antigravity-engineer` | 2 | 1.3% |
| `antigravity-test` | 2 | 1.3% |
| `architect` | 2 | 1.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,578 | 72 | 77 | 2% |
| `read` | 1,877 | 12 | 12 | 0.6% |
| `grep` | 922 | 5 | 0 | 0.5% |
| `edit` | 855 | 42 | 0 | 4.9% |
| `fetch` | 251 | 23 | 0 | 9.2% |
| `get_check_runs` | 134 | 5 | 0 | 3.7% |
| `get_issue_comments` | 133 | 0 | 0 | 0% |
| `get_pr` | 126 | 0 | 2 | 0% |
| `get_issue` | 98 | 0 | 0 | 0% |
| `commit_and_push` | 91 | 7 | 0 | 7.7% |
| `load_skill` | 91 | 0 | 0 | 0% |
| `check_merge_readiness` | 85 | 0 | 0 | 0% |
| `list` | 83 | 1 | 0 | 1.2% |
| `get_branch` | 73 | 0 | 0 | 0% |
| `get_pr_diff` | 69 | 4 | 0 | 5.8% |
| `create_pr` | 66 | 8 | 0 | 12.1% |
| `glob` | 65 | 0 | 0 | 0% |
| `get_pr_reviews` | 64 | 0 | 0 | 0% |
| `request_close_issue` | 45 | 4 | 0 | 8.9% |
| `list_pr_review_comments` | 44 | 0 | 0 | 0% |
| `write` | 35 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `merge_pr` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_issues` | 23 | 0 | 1 | 0% |
| `update_pr` | 22 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 18 | 0 | 2 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,133 | 59.6% |
| `search` | 561 | 15.7% |
| `edit` | 416 | 11.6% |
| `open` | 268 | 7.5% |
| `verify` | 200 | 5.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 75 | 82.4% |
| `web-search` | 9 | 9.9% |
| `environment` | 2 | 2.2% |
| `pipeline-setup` | 2 | 2.2% |
| `writing/japanese` | 2 | 2.2% |
| `delivery/pipeline-setup` | 1 | 1.1% |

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
