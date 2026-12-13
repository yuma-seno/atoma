# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 258 | 2.7% | 121 | 1,714 | 13 | 8.9 |
| Last 30 days | 318 | 4.1% | 119 | 1,714 | 13 | 9.0 |
| Last year | 318 | 4.1% | 119 | 1,714 | 13 | 9.0 |
| All time | 318 | 4.1% | 119 | 1,714 | 13 | 9.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 305 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

116 sessions.

**Ran to an end without a report:** 31 of 113 sessions whose last run the core recorded as `completed` — 27.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**261,293,066 tokens** over 117 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,183,116 | 5,010,310 | 18,554,626 | 25,491,973 | 261,293,066 |
| messages per session | 105 | 255 | 544 | 632 | 15,013 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 39 | 33.6% |
| `atomaton` | 36 | 31% |
| `engineer` | 35 | 30.2% |
| `antigravity-engineer` | 2 | 1.7% |
| `antigravity-test` | 2 | 1.7% |
| `architect` | 2 | 1.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,036 | 62 | 69 | 2% |
| `read` | 1,576 | 10 | 12 | 0.6% |
| `edit` | 769 | 41 | 0 | 5.3% |
| `grep` | 757 | 4 | 0 | 0.5% |
| `fetch` | 215 | 24 | 0 | 11.2% |
| `get_issue_comments` | 122 | 0 | 0 | 0% |
| `get_check_runs` | 112 | 5 | 0 | 4.5% |
| `get_pr` | 102 | 0 | 2 | 0% |
| `get_issue` | 97 | 0 | 0 | 0% |
| `commit_and_push` | 75 | 6 | 0 | 8% |
| `get_branch` | 70 | 0 | 0 | 0% |
| `load_skill` | 70 | 0 | 0 | 0% |
| `check_merge_readiness` | 68 | 0 | 0 | 0% |
| `list` | 57 | 0 | 0 | 0% |
| `get_pr_diff` | 55 | 0 | 0 | 0% |
| `create_pr` | 53 | 5 | 0 | 9.4% |
| `get_pr_reviews` | 49 | 0 | 0 | 0% |
| `request_close_issue` | 36 | 4 | 0 | 11.1% |
| `list_pr_review_comments` | 32 | 0 | 0 | 0% |
| `glob` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `merge_pr` | 28 | 0 | 0 | 0% |
| `write` | 28 | 0 | 0 | 0% |
| `update_pr` | 23 | 0 | 0 | 0% |
| `search_code` | 22 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 17 | 0 | 2 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `sync_branch` | 7 | 4 | 0 | 57.1% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,808 | 59.6% |
| `search` | 485 | 16% |
| `edit` | 381 | 12.5% |
| `open` | 181 | 6% |
| `verify` | 181 | 6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 59 | 84.3% |
| `web-search` | 9 | 12.9% |
| `pipeline-setup` | 2 | 2.9% |

## Last 30 days

151 sessions.

**Ran to an end without a report:** 38 of 147 sessions whose last run the core recorded as `completed` — 25.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**287,827,543 tokens** over 149 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 4,523,894 | 18,554,626 | 25,491,973 | 287,827,543 |
| messages per session | 90 | 244 | 544 | 632 | 17,982 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 55 | 36.4% |
| `atomaton` | 45 | 29.8% |
| `engineer` | 45 | 29.8% |
| `antigravity-engineer` | 2 | 1.3% |
| `antigravity-test` | 2 | 1.3% |
| `architect` | 2 | 1.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,657 | 76 | 78 | 2.1% |
| `read` | 1,907 | 12 | 12 | 0.6% |
| `grep` | 948 | 5 | 0 | 0.5% |
| `edit` | 855 | 42 | 0 | 4.9% |
| `fetch` | 262 | 25 | 0 | 9.5% |
| `get_check_runs` | 139 | 5 | 0 | 3.6% |
| `get_issue_comments` | 137 | 0 | 0 | 0% |
| `get_pr` | 135 | 0 | 2 | 0% |
| `get_issue` | 106 | 0 | 0 | 0% |
| `commit_and_push` | 94 | 8 | 0 | 8.5% |
| `load_skill` | 91 | 0 | 0 | 0% |
| `check_merge_readiness` | 90 | 0 | 0 | 0% |
| `list` | 87 | 1 | 0 | 1.1% |
| `get_branch` | 76 | 0 | 0 | 0% |
| `get_pr_diff` | 72 | 4 | 0 | 5.6% |
| `create_pr` | 67 | 8 | 0 | 11.9% |
| `get_pr_reviews` | 66 | 0 | 0 | 0% |
| `glob` | 65 | 0 | 0 | 0% |
| `list_pr_review_comments` | 46 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 4 | 0 | 8.7% |
| `write` | 36 | 0 | 0 | 0% |
| `merge_pr` | 32 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `update_pr` | 24 | 0 | 0 | 0% |
| `search_issues` | 23 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 10 | 3 | 0 | 30% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,199 | 60.1% |
| `search` | 561 | 15.3% |
| `edit` | 429 | 11.7% |
| `open` | 268 | 7.3% |
| `verify` | 200 | 5.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 75 | 82.4% |
| `web-search` | 9 | 9.9% |
| `environment` | 2 | 2.2% |
| `pipeline-setup` | 2 | 2.2% |
| `writing/japanese` | 2 | 2.2% |
| `delivery/pipeline-setup` | 1 | 1.1% |

## Last year

151 sessions.

**Ran to an end without a report:** 38 of 147 sessions whose last run the core recorded as `completed` — 25.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**287,827,543 tokens** over 149 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 4,523,894 | 18,554,626 | 25,491,973 | 287,827,543 |
| messages per session | 90 | 244 | 544 | 632 | 17,982 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 55 | 36.4% |
| `atomaton` | 45 | 29.8% |
| `engineer` | 45 | 29.8% |
| `antigravity-engineer` | 2 | 1.3% |
| `antigravity-test` | 2 | 1.3% |
| `architect` | 2 | 1.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,657 | 76 | 78 | 2.1% |
| `read` | 1,907 | 12 | 12 | 0.6% |
| `grep` | 948 | 5 | 0 | 0.5% |
| `edit` | 855 | 42 | 0 | 4.9% |
| `fetch` | 262 | 25 | 0 | 9.5% |
| `get_check_runs` | 139 | 5 | 0 | 3.6% |
| `get_issue_comments` | 137 | 0 | 0 | 0% |
| `get_pr` | 135 | 0 | 2 | 0% |
| `get_issue` | 106 | 0 | 0 | 0% |
| `commit_and_push` | 94 | 8 | 0 | 8.5% |
| `load_skill` | 91 | 0 | 0 | 0% |
| `check_merge_readiness` | 90 | 0 | 0 | 0% |
| `list` | 87 | 1 | 0 | 1.1% |
| `get_branch` | 76 | 0 | 0 | 0% |
| `get_pr_diff` | 72 | 4 | 0 | 5.6% |
| `create_pr` | 67 | 8 | 0 | 11.9% |
| `get_pr_reviews` | 66 | 0 | 0 | 0% |
| `glob` | 65 | 0 | 0 | 0% |
| `list_pr_review_comments` | 46 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 4 | 0 | 8.7% |
| `write` | 36 | 0 | 0 | 0% |
| `merge_pr` | 32 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `update_pr` | 24 | 0 | 0 | 0% |
| `search_issues` | 23 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 10 | 3 | 0 | 30% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,199 | 60.1% |
| `search` | 561 | 15.3% |
| `edit` | 429 | 11.7% |
| `open` | 268 | 7.3% |
| `verify` | 200 | 5.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 75 | 82.4% |
| `web-search` | 9 | 9.9% |
| `environment` | 2 | 2.2% |
| `pipeline-setup` | 2 | 2.2% |
| `writing/japanese` | 2 | 2.2% |
| `delivery/pipeline-setup` | 1 | 1.1% |

## All time

160 sessions.

**Ran to an end without a report:** 38 of 147 sessions whose last run the core recorded as `completed` — 25.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 9 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**287,827,543 tokens** over 149 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 4,523,894 | 18,554,626 | 25,491,973 | 287,827,543 |
| messages per session | 80 | 244 | 544 | 632 | 18,011 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 55 | 34.4% |
| `engineer` | 53 | 33.1% |
| `atomaton` | 46 | 28.8% |
| `antigravity-engineer` | 2 | 1.3% |
| `antigravity-test` | 2 | 1.3% |
| `architect` | 2 | 1.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,657 | 76 | 78 | 2.1% |
| `read` | 1,907 | 12 | 12 | 0.6% |
| `grep` | 948 | 5 | 0 | 0.5% |
| `edit` | 855 | 42 | 0 | 4.9% |
| `fetch` | 262 | 25 | 0 | 9.5% |
| `get_check_runs` | 139 | 5 | 0 | 3.6% |
| `get_issue_comments` | 137 | 0 | 0 | 0% |
| `get_pr` | 135 | 0 | 2 | 0% |
| `get_issue` | 106 | 0 | 0 | 0% |
| `commit_and_push` | 94 | 8 | 0 | 8.5% |
| `load_skill` | 91 | 0 | 0 | 0% |
| `check_merge_readiness` | 90 | 0 | 0 | 0% |
| `list` | 87 | 1 | 0 | 1.1% |
| `get_branch` | 76 | 0 | 0 | 0% |
| `get_pr_diff` | 72 | 4 | 0 | 5.6% |
| `create_pr` | 67 | 8 | 0 | 11.9% |
| `get_pr_reviews` | 66 | 0 | 0 | 0% |
| `glob` | 65 | 0 | 0 | 0% |
| `list_pr_review_comments` | 46 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 4 | 0 | 8.7% |
| `write` | 36 | 0 | 0 | 0% |
| `merge_pr` | 32 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `update_pr` | 24 | 0 | 0 | 0% |
| `search_issues` | 23 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 10 | 3 | 0 | 30% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `merge_base_into_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,199 | 60.1% |
| `search` | 561 | 15.3% |
| `edit` | 429 | 11.7% |
| `open` | 268 | 7.3% |
| `verify` | 200 | 5.5% |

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
