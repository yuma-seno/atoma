# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-16.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 330 | 3.9% | 99 | 1,714 | 11 | 8.0 |
| Last 30 days | 412 | 4.6% | 104 | 1,714 | 11 | 8.9 |
| Last year | 412 | 4.6% | 104 | 1,714 | 11 | 8.9 |
| All time | 412 | 4.6% | 104 | 1,714 | 11 | 8.9 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 393 |
| `failed` | 16 |
| `stopped` | 3 |

## Last 7 days

136 sessions.

**Ran to an end without a report:** 36 of 132 sessions whose last run the core recorded as `completed` — 27.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**298,710,975 tokens** over 151 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.1% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 4,628,112 | 18,554,626 | 25,491,973 | 298,710,975 |
| messages per session | 105 | 245 | 544 | 632 | 17,704 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 46 | 33.8% |
| `engineer` | 45 | 33.1% |
| `atomaton` | 37 | 27.2% |
| `architect` | 3 | 2.2% |
| `antigravity-engineer` | 2 | 1.5% |
| `antigravity-test` | 2 | 1.5% |
| `designer` | 1 | 0.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,646 | 84 | 71 | 2.3% |
| `read` | 1,752 | 15 | 12 | 0.9% |
| `grep` | 854 | 5 | 0 | 0.6% |
| `edit` | 816 | 43 | 0 | 5.3% |
| `fetch` | 241 | 30 | 0 | 12.4% |
| `get_issue_comments` | 139 | 0 | 0 | 0% |
| `get_check_runs` | 135 | 4 | 0 | 3% |
| `get_pr` | 120 | 0 | 2 | 0% |
| `commit_and_push` | 109 | 7 | 0 | 6.4% |
| `get_issue` | 108 | 0 | 0 | 0% |
| `check_merge_readiness` | 101 | 0 | 0 | 0% |
| `get_branch` | 77 | 0 | 0 | 0% |
| `load_skill` | 77 | 0 | 0 | 0% |
| `create_pr` | 70 | 7 | 0 | 10% |
| `get_pr_diff` | 69 | 0 | 0 | 0% |
| `list` | 66 | 0 | 0 | 0% |
| `get_pr_reviews` | 54 | 0 | 0 | 0% |
| `request_close_issue` | 40 | 4 | 0 | 10% |
| `glob` | 39 | 0 | 0 | 0% |
| `update_pr` | 37 | 0 | 0 | 0% |
| `write` | 36 | 0 | 0 | 0% |
| `merge_pr` | 35 | 0 | 0 | 0% |
| `create_sub_issue` | 34 | 1 | 0 | 2.9% |
| `list_pr_review_comments` | 33 | 0 | 0 | 0% |
| `search_issues` | 25 | 0 | 1 | 0% |
| `search_code` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 17 | 0 | 2 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 11 | 2 | 0 | 18.2% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `merge_base_into_branch` | 8 | 1 | 0 | 12.5% |
| `sync_branch` | 7 | 4 | 0 | 57.1% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly` | 4 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,293 | 62.9% |
| `search` | 498 | 13.7% |
| `edit` | 485 | 13.3% |
| `verify` | 187 | 5.1% |
| `open` | 183 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 65 | 84.4% |
| `web-search` | 9 | 11.7% |
| `pipeline-setup` | 2 | 2.6% |
| `vector-design` | 1 | 1.3% |

## Last 30 days

176 sessions.

**Ran to an end without a report:** 46 of 171 sessions whose last run the core recorded as `completed` — 26.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**331,921,310 tokens** over 189 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 948,238 | 4,371,896 | 18,554,626 | 25,491,973 | 331,921,310 |
| messages per session | 90 | 241 | 544 | 632 | 21,025 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 64 | 36.4% |
| `engineer` | 56 | 31.8% |
| `atomaton` | 48 | 27.3% |
| `architect` | 3 | 1.7% |
| `antigravity-engineer` | 2 | 1.1% |
| `antigravity-test` | 2 | 1.1% |
| `designer` | 1 | 0.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,304 | 99 | 81 | 2.3% |
| `read` | 2,130 | 17 | 12 | 0.8% |
| `grep` | 1,076 | 7 | 0 | 0.7% |
| `edit` | 922 | 44 | 0 | 4.8% |
| `fetch` | 289 | 31 | 0 | 10.7% |
| `get_check_runs` | 168 | 5 | 0 | 3% |
| `get_pr` | 157 | 0 | 2 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `commit_and_push` | 130 | 9 | 0 | 6.9% |
| `check_merge_readiness` | 125 | 0 | 0 | 0% |
| `get_issue` | 120 | 0 | 0 | 0% |
| `load_skill` | 101 | 0 | 0 | 0% |
| `list` | 97 | 1 | 0 | 1% |
| `create_pr` | 88 | 11 | 0 | 12.5% |
| `get_pr_diff` | 86 | 4 | 0 | 4.7% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 74 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 52 | 4 | 0 | 7.7% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `write` | 44 | 0 | 0 | 0% |
| `merge_pr` | 41 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `create_sub_issue` | 35 | 1 | 0 | 2.9% |
| `search_code` | 34 | 0 | 0 | 0% |
| `search_issues` | 26 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 19 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_readonly` | 12 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `merge_base_into_branch` | 8 | 1 | 0 | 12.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,706 | 62.9% |
| `search` | 577 | 13.4% |
| `edit` | 535 | 12.4% |
| `open` | 273 | 6.3% |
| `verify` | 213 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 84 | 83.2% |
| `web-search` | 9 | 8.9% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

## Last year

176 sessions.

**Ran to an end without a report:** 46 of 171 sessions whose last run the core recorded as `completed` — 26.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**331,921,310 tokens** over 189 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 948,238 | 4,371,896 | 18,554,626 | 25,491,973 | 331,921,310 |
| messages per session | 90 | 241 | 544 | 632 | 21,025 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 64 | 36.4% |
| `engineer` | 56 | 31.8% |
| `atomaton` | 48 | 27.3% |
| `architect` | 3 | 1.7% |
| `antigravity-engineer` | 2 | 1.1% |
| `antigravity-test` | 2 | 1.1% |
| `designer` | 1 | 0.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,304 | 99 | 81 | 2.3% |
| `read` | 2,130 | 17 | 12 | 0.8% |
| `grep` | 1,076 | 7 | 0 | 0.7% |
| `edit` | 922 | 44 | 0 | 4.8% |
| `fetch` | 289 | 31 | 0 | 10.7% |
| `get_check_runs` | 168 | 5 | 0 | 3% |
| `get_pr` | 157 | 0 | 2 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `commit_and_push` | 130 | 9 | 0 | 6.9% |
| `check_merge_readiness` | 125 | 0 | 0 | 0% |
| `get_issue` | 120 | 0 | 0 | 0% |
| `load_skill` | 101 | 0 | 0 | 0% |
| `list` | 97 | 1 | 0 | 1% |
| `create_pr` | 88 | 11 | 0 | 12.5% |
| `get_pr_diff` | 86 | 4 | 0 | 4.7% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 74 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 52 | 4 | 0 | 7.7% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `write` | 44 | 0 | 0 | 0% |
| `merge_pr` | 41 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `create_sub_issue` | 35 | 1 | 0 | 2.9% |
| `search_code` | 34 | 0 | 0 | 0% |
| `search_issues` | 26 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 19 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_readonly` | 12 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `merge_base_into_branch` | 8 | 1 | 0 | 12.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,706 | 62.9% |
| `search` | 577 | 13.4% |
| `edit` | 535 | 12.4% |
| `open` | 273 | 6.3% |
| `verify` | 213 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 84 | 83.2% |
| `web-search` | 9 | 8.9% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

## All time

188 sessions.

**Ran to an end without a report:** 46 of 171 sessions whose last run the core recorded as `completed` — 26.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**331,921,310 tokens** over 189 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 948,238 | 4,371,896 | 18,554,626 | 25,491,973 | 331,921,310 |
| messages per session | 80 | 240 | 544 | 632 | 21,063 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 67 | 35.6% |
| `reviewer` | 64 | 34% |
| `atomaton` | 49 | 26.1% |
| `architect` | 3 | 1.6% |
| `antigravity-engineer` | 2 | 1.1% |
| `antigravity-test` | 2 | 1.1% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,304 | 99 | 81 | 2.3% |
| `read` | 2,130 | 17 | 12 | 0.8% |
| `grep` | 1,076 | 7 | 0 | 0.7% |
| `edit` | 922 | 44 | 0 | 4.8% |
| `fetch` | 289 | 31 | 0 | 10.7% |
| `get_check_runs` | 168 | 5 | 0 | 3% |
| `get_pr` | 157 | 0 | 2 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `commit_and_push` | 130 | 9 | 0 | 6.9% |
| `check_merge_readiness` | 125 | 0 | 0 | 0% |
| `get_issue` | 120 | 0 | 0 | 0% |
| `load_skill` | 101 | 0 | 0 | 0% |
| `list` | 97 | 1 | 0 | 1% |
| `create_pr` | 88 | 11 | 0 | 12.5% |
| `get_pr_diff` | 86 | 4 | 0 | 4.7% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 74 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 52 | 4 | 0 | 7.7% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `write` | 44 | 0 | 0 | 0% |
| `merge_pr` | 41 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `create_sub_issue` | 35 | 1 | 0 | 2.9% |
| `search_code` | 34 | 0 | 0 | 0% |
| `search_issues` | 26 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 19 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_readonly` | 12 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `merge_base_into_branch` | 8 | 1 | 0 | 12.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,706 | 62.9% |
| `search` | 577 | 13.4% |
| `edit` | 535 | 12.4% |
| `open` | 273 | 6.3% |
| `verify` | 213 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 84 | 83.2% |
| `web-search` | 9 | 8.9% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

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
- `visual-design`
