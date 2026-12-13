# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 247 | 2.8% | 122 | 1,714 | 13 | 9.4 |
| Last 30 days | 307 | 4.2% | 121 | 1,714 | 13 | 9.4 |
| Last year | 307 | 4.2% | 121 | 1,714 | 13 | 9.4 |
| All time | 307 | 4.2% | 121 | 1,714 | 13 | 9.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 294 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

112 sessions.

**Ran to an end without a report:** 30 of 109 sessions whose last run the core recorded as `completed` — 27.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**246,308,762 tokens** over 109 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,225,176 | 5,010,310 | 18,554,626 | 25,491,973 | 246,308,762 |
| messages per session | 105 | 256 | 519 | 632 | 14,569 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 36 | 32.1% |
| `reviewer` | 36 | 32.1% |
| `engineer` | 34 | 30.4% |
| `antigravity-engineer` | 2 | 1.8% |
| `antigravity-test` | 2 | 1.8% |
| `architect` | 2 | 1.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,984 | 55 | 66 | 1.8% |
| `read` | 1,533 | 10 | 12 | 0.7% |
| `edit` | 785 | 41 | 0 | 5.2% |
| `grep` | 704 | 4 | 0 | 0.6% |
| `fetch` | 203 | 21 | 0 | 10.3% |
| `get_issue_comments` | 117 | 0 | 0 | 0% |
| `get_check_runs` | 104 | 5 | 0 | 4.8% |
| `get_pr` | 91 | 0 | 2 | 0% |
| `get_issue` | 87 | 0 | 0 | 0% |
| `commit_and_push` | 71 | 5 | 0 | 7% |
| `load_skill` | 70 | 0 | 0 | 0% |
| `check_merge_readiness` | 62 | 0 | 0 | 0% |
| `get_branch` | 61 | 0 | 0 | 0% |
| `create_pr` | 52 | 5 | 0 | 9.6% |
| `list` | 52 | 0 | 0 | 0% |
| `get_pr_diff` | 51 | 0 | 0 | 0% |
| `get_pr_reviews` | 45 | 0 | 0 | 0% |
| `request_close_issue` | 32 | 2 | 0 | 6.3% |
| `glob` | 31 | 0 | 0 | 0% |
| `list_pr_review_comments` | 29 | 0 | 0 | 0% |
| `write` | 28 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `merge_pr` | 27 | 0 | 0 | 0% |
| `search_code` | 22 | 0 | 0 | 0% |
| `search_issues` | 21 | 0 | 1 | 0% |
| `update_pr` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 14 | 0 | 1 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `search_remote_code` | 8 | 1 | 0 | 12.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `sync_branch` | 5 | 3 | 0 | 60% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,764 | 59.1% |
| `search` | 483 | 16.2% |
| `edit` | 375 | 12.6% |
| `open` | 181 | 6.1% |
| `verify` | 181 | 6.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 59 | 84.3% |
| `web-search` | 10 | 14.3% |
| `pipeline-setup` | 1 | 1.4% |

## Last 30 days

147 sessions.

**Ran to an end without a report:** 37 of 143 sessions whose last run the core recorded as `completed` — 25.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**272,843,239 tokens** over 141 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 4,512,469 | 18,554,626 | 25,491,973 | 272,843,239 |
| messages per session | 90 | 245 | 519 | 632 | 17,538 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 52 | 35.4% |
| `atomaton` | 45 | 30.6% |
| `engineer` | 44 | 29.9% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,605 | 69 | 75 | 1.9% |
| `read` | 1,864 | 12 | 12 | 0.6% |
| `grep` | 895 | 5 | 0 | 0.6% |
| `edit` | 871 | 42 | 0 | 4.8% |
| `fetch` | 250 | 22 | 0 | 8.8% |
| `get_issue_comments` | 132 | 0 | 0 | 0% |
| `get_check_runs` | 131 | 5 | 0 | 3.8% |
| `get_pr` | 124 | 0 | 2 | 0% |
| `get_issue` | 96 | 0 | 0 | 0% |
| `load_skill` | 91 | 0 | 0 | 0% |
| `commit_and_push` | 90 | 7 | 0 | 7.8% |
| `check_merge_readiness` | 84 | 0 | 0 | 0% |
| `list` | 82 | 1 | 0 | 1.2% |
| `get_pr_diff` | 68 | 4 | 0 | 5.9% |
| `get_branch` | 67 | 0 | 0 | 0% |
| `create_pr` | 66 | 8 | 0 | 12.1% |
| `glob` | 65 | 0 | 0 | 0% |
| `get_pr_reviews` | 62 | 0 | 0 | 0% |
| `list_pr_review_comments` | 43 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 2 | 0 | 4.8% |
| `write` | 36 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `merge_pr` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 22 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `sync_branch` | 8 | 3 | 0 | 37.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,155 | 59.8% |
| `search` | 559 | 15.5% |
| `edit` | 423 | 11.7% |
| `open` | 268 | 7.4% |
| `verify` | 200 | 5.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 75 | 82.4% |
| `web-search` | 10 | 11% |
| `environment` | 2 | 2.2% |
| `writing/japanese` | 2 | 2.2% |
| `delivery/pipeline-setup` | 1 | 1.1% |
| `pipeline-setup` | 1 | 1.1% |

## Last year

147 sessions.

**Ran to an end without a report:** 37 of 143 sessions whose last run the core recorded as `completed` — 25.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**272,843,239 tokens** over 141 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 4,512,469 | 18,554,626 | 25,491,973 | 272,843,239 |
| messages per session | 90 | 245 | 519 | 632 | 17,538 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 52 | 35.4% |
| `atomaton` | 45 | 30.6% |
| `engineer` | 44 | 29.9% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,605 | 69 | 75 | 1.9% |
| `read` | 1,864 | 12 | 12 | 0.6% |
| `grep` | 895 | 5 | 0 | 0.6% |
| `edit` | 871 | 42 | 0 | 4.8% |
| `fetch` | 250 | 22 | 0 | 8.8% |
| `get_issue_comments` | 132 | 0 | 0 | 0% |
| `get_check_runs` | 131 | 5 | 0 | 3.8% |
| `get_pr` | 124 | 0 | 2 | 0% |
| `get_issue` | 96 | 0 | 0 | 0% |
| `load_skill` | 91 | 0 | 0 | 0% |
| `commit_and_push` | 90 | 7 | 0 | 7.8% |
| `check_merge_readiness` | 84 | 0 | 0 | 0% |
| `list` | 82 | 1 | 0 | 1.2% |
| `get_pr_diff` | 68 | 4 | 0 | 5.9% |
| `get_branch` | 67 | 0 | 0 | 0% |
| `create_pr` | 66 | 8 | 0 | 12.1% |
| `glob` | 65 | 0 | 0 | 0% |
| `get_pr_reviews` | 62 | 0 | 0 | 0% |
| `list_pr_review_comments` | 43 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 2 | 0 | 4.8% |
| `write` | 36 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `merge_pr` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 22 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `sync_branch` | 8 | 3 | 0 | 37.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,155 | 59.8% |
| `search` | 559 | 15.5% |
| `edit` | 423 | 11.7% |
| `open` | 268 | 7.4% |
| `verify` | 200 | 5.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 75 | 82.4% |
| `web-search` | 10 | 11% |
| `environment` | 2 | 2.2% |
| `writing/japanese` | 2 | 2.2% |
| `delivery/pipeline-setup` | 1 | 1.1% |
| `pipeline-setup` | 1 | 1.1% |

## All time

156 sessions.

**Ran to an end without a report:** 37 of 143 sessions whose last run the core recorded as `completed` — 25.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 9 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**272,843,239 tokens** over 141 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 4,512,469 | 18,554,626 | 25,491,973 | 272,843,239 |
| messages per session | 80 | 245 | 519 | 632 | 17,567 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 52 | 33.3% |
| `reviewer` | 52 | 33.3% |
| `atomaton` | 46 | 29.5% |
| `antigravity-engineer` | 2 | 1.3% |
| `antigravity-test` | 2 | 1.3% |
| `architect` | 2 | 1.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,605 | 69 | 75 | 1.9% |
| `read` | 1,864 | 12 | 12 | 0.6% |
| `grep` | 895 | 5 | 0 | 0.6% |
| `edit` | 871 | 42 | 0 | 4.8% |
| `fetch` | 250 | 22 | 0 | 8.8% |
| `get_issue_comments` | 132 | 0 | 0 | 0% |
| `get_check_runs` | 131 | 5 | 0 | 3.8% |
| `get_pr` | 124 | 0 | 2 | 0% |
| `get_issue` | 96 | 0 | 0 | 0% |
| `load_skill` | 91 | 0 | 0 | 0% |
| `commit_and_push` | 90 | 7 | 0 | 7.8% |
| `check_merge_readiness` | 84 | 0 | 0 | 0% |
| `list` | 82 | 1 | 0 | 1.2% |
| `get_pr_diff` | 68 | 4 | 0 | 5.9% |
| `get_branch` | 67 | 0 | 0 | 0% |
| `create_pr` | 66 | 8 | 0 | 12.1% |
| `glob` | 65 | 0 | 0 | 0% |
| `get_pr_reviews` | 62 | 0 | 0 | 0% |
| `list_pr_review_comments` | 43 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 2 | 0 | 4.8% |
| `write` | 36 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `merge_pr` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 22 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `sync_branch` | 8 | 3 | 0 | 37.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,155 | 59.8% |
| `search` | 559 | 15.5% |
| `edit` | 423 | 11.7% |
| `open` | 268 | 7.4% |
| `verify` | 200 | 5.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 75 | 82.4% |
| `web-search` | 10 | 11% |
| `environment` | 2 | 2.2% |
| `writing/japanese` | 2 | 2.2% |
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
