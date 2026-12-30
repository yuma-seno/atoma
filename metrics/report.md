# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-30.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 44 | 0% | 73 | 505 | 7 | 9.0 |
| Last 30 days | 589 | 2.4% | 84 | 1,714 | 9 | 8.0 |
| Last year | 621 | 3.2% | 85 | 1,714 | 9 | 8.0 |
| All time | 621 | 3.2% | 85 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 601 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

20 sessions.

**Ran to an end without a report:** 4 of 20 sessions whose last run the core recorded as `completed` — 20%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**15,759,499 tokens** over 31 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.4% of that prompt was served from cache**, over the 30 of 31 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 412,767 | 808,701 | 1,740,821 | 1,740,821 | 15,759,499 |
| messages per session | 67 | 120 | 131 | 131 | 1,452 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 11 | 55% |
| `engineer` | 6 | 30% |
| `atomaton` | 3 | 15% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 195 | 1 | 1 | 0.5% |
| `bash` | 102 | 4 | 3 | 3.9% |
| `grep` | 94 | 5 | 1 | 5.3% |
| `load_skill` | 38 | 2 | 0 | 5.3% |
| `check_merge_readiness` | 26 | 0 | 0 | 0% |
| `fetch` | 21 | 5 | 0 | 23.8% |
| `get_issue_comments` | 16 | 0 | 0 | 0% |
| `commit_and_push` | 14 | 0 | 1 | 0% |
| `get_pr` | 12 | 0 | 0 | 0% |
| `get_pr_diff` | 11 | 0 | 0 | 0% |
| `get_workflow_run` | 9 | 0 | 0 | 0% |
| `create_pr` | 6 | 0 | 0 | 0% |
| `edit` | 6 | 0 | 0 | 0% |
| `merge_pr` | 6 | 1 | 0 | 16.7% |
| `read_public_thread` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `get_issue` | 5 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 5 | 0 | 0 | 0% |
| `search_public_issues` | 5 | 0 | 0 | 0% |
| `glob` | 4 | 1 | 0 | 25% |
| `search_issues` | 4 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 2 | 0 | 66.7% |
| `search_code` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `write` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 46 | 45.1% |
| `edit` | 19 | 18.6% |
| `open` | 15 | 14.7% |
| `search` | 12 | 11.8% |
| `verify` | 10 | 9.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 19 | 50% |
| `testing` | 13 | 34.2% |
| `object-design` | 6 | 15.8% |

## Last 30 days

250 sessions.

**Ran to an end without a report:** 51 of 246 sessions whose last run the core recorded as `completed` — 20.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**388,002,317 tokens** over 305 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 302 of 305 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 554,359 | 3,101,649 | 11,157,973 | 25,491,973 | 388,002,317 |
| messages per session | 70 | 227 | 519 | 632 | 24,997 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 96 | 38.4% |
| `engineer` | 76 | 30.4% |
| `atomaton` | 66 | 26.4% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,525 | 109 | 91 | 2.4% |
| `read` | 2,531 | 27 | 17 | 1.1% |
| `grep` | 1,297 | 21 | 2 | 1.6% |
| `edit` | 965 | 44 | 0 | 4.6% |
| `fetch` | 340 | 39 | 0 | 11.5% |
| `check_merge_readiness` | 201 | 0 | 0 | 0% |
| `commit_and_push` | 186 | 9 | 1 | 4.8% |
| `get_issue_comments` | 174 | 0 | 0 | 0% |
| `get_pr` | 174 | 0 | 2 | 0% |
| `get_check_runs` | 166 | 5 | 0 | 3% |
| `load_skill` | 160 | 2 | 0 | 1.3% |
| `get_issue` | 137 | 0 | 0 | 0% |
| `create_pr` | 135 | 19 | 0 | 14.1% |
| `get_pr_diff` | 103 | 4 | 0 | 3.9% |
| `list` | 98 | 0 | 0 | 0% |
| `get_branch` | 84 | 0 | 0 | 0% |
| `glob` | 80 | 2 | 0 | 2.5% |
| `merge_pr` | 80 | 2 | 0 | 2.5% |
| `get_pr_reviews` | 75 | 0 | 0 | 0% |
| `request_close_issue` | 73 | 6 | 0 | 8.2% |
| `update_pr` | 55 | 1 | 0 | 1.8% |
| `write` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 44 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 34 | 0 | 1 | 0% |
| `search_code` | 33 | 0 | 0 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `create_root_issue` | 13 | 0 | 0 | 0% |
| `delegate_readonly` | 13 | 0 | 1 | 0% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `get_job_log` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 7 | 0 | 0 | 0% |
| `delegate_readonly_large` | 6 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,833 | 62.6% |
| `edit` | 622 | 13.7% |
| `search` | 572 | 12.6% |
| `open` | 265 | 5.9% |
| `verify` | 233 | 5.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 117 | 73.1% |
| `testing` | 21 | 13.1% |
| `object-design` | 10 | 6.3% |
| `web-search` | 9 | 5.6% |
| `pipeline-setup` | 2 | 1.3% |
| `vector-design` | 1 | 0.6% |

## Last year

264 sessions.

**Ran to an end without a report:** 55 of 259 sessions whose last run the core recorded as `completed` — 21.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**398,439,068 tokens** over 318 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.4% of that prompt was served from cache**, over the 315 of 318 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 564,383 | 3,044,838 | 11,157,973 | 25,491,973 | 398,439,068 |
| messages per session | 70 | 227 | 519 | 632 | 26,459 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 101 | 38.3% |
| `engineer` | 81 | 30.7% |
| `atomaton` | 70 | 26.5% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,904 | 117 | 96 | 2.4% |
| `read` | 2,670 | 28 | 17 | 1% |
| `grep` | 1,358 | 22 | 2 | 1.6% |
| `edit` | 1,019 | 45 | 0 | 4.4% |
| `fetch` | 347 | 39 | 0 | 11.2% |
| `check_merge_readiness` | 208 | 0 | 0 | 0% |
| `commit_and_push` | 196 | 9 | 1 | 4.6% |
| `get_pr` | 188 | 0 | 2 | 0% |
| `get_issue_comments` | 177 | 0 | 0 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `load_skill` | 169 | 2 | 0 | 1.2% |
| `create_pr` | 144 | 22 | 0 | 15.3% |
| `get_issue` | 139 | 0 | 0 | 0% |
| `get_pr_diff` | 108 | 4 | 0 | 3.7% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `merge_pr` | 81 | 2 | 0 | 2.5% |
| `get_pr_reviews` | 80 | 0 | 0 | 0% |
| `request_close_issue` | 79 | 6 | 0 | 7.6% |
| `update_pr` | 55 | 1 | 0 | 1.8% |
| `write` | 53 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 42 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 34 | 0 | 1 | 0% |
| `list_prs` | 27 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_job_log` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 7 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `list_issues` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,060 | 62.4% |
| `edit` | 650 | 13.3% |
| `search` | 625 | 12.7% |
| `open` | 332 | 6.8% |
| `verify` | 237 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 121 | 71.6% |
| `testing` | 21 | 12.4% |
| `object-design` | 10 | 5.9% |
| `web-search` | 9 | 5.3% |
| `environment` | 2 | 1.2% |
| `pipeline-setup` | 2 | 1.2% |
| `writing/japanese` | 2 | 1.2% |
| `delivery/pipeline-setup` | 1 | 0.6% |
| `vector-design` | 1 | 0.6% |

## All time

279 sessions.

**Ran to an end without a report:** 55 of 259 sessions whose last run the core recorded as `completed` — 21.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 15 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**398,439,068 tokens** over 318 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.4% of that prompt was served from cache**, over the 315 of 318 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 564,383 | 3,044,838 | 11,157,973 | 25,491,973 | 398,439,068 |
| messages per session | 67 | 224 | 519 | 632 | 26,512 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 104 | 37.3% |
| `engineer` | 92 | 33% |
| `atomaton` | 71 | 25.4% |
| `architect` | 7 | 2.5% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,904 | 117 | 96 | 2.4% |
| `read` | 2,670 | 28 | 17 | 1% |
| `grep` | 1,358 | 22 | 2 | 1.6% |
| `edit` | 1,019 | 45 | 0 | 4.4% |
| `fetch` | 347 | 39 | 0 | 11.2% |
| `check_merge_readiness` | 208 | 0 | 0 | 0% |
| `commit_and_push` | 196 | 9 | 1 | 4.6% |
| `get_pr` | 188 | 0 | 2 | 0% |
| `get_issue_comments` | 177 | 0 | 0 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `load_skill` | 169 | 2 | 0 | 1.2% |
| `create_pr` | 144 | 22 | 0 | 15.3% |
| `get_issue` | 139 | 0 | 0 | 0% |
| `get_pr_diff` | 108 | 4 | 0 | 3.7% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `merge_pr` | 81 | 2 | 0 | 2.5% |
| `get_pr_reviews` | 80 | 0 | 0 | 0% |
| `request_close_issue` | 79 | 6 | 0 | 7.6% |
| `update_pr` | 55 | 1 | 0 | 1.8% |
| `write` | 53 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 42 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 34 | 0 | 1 | 0% |
| `list_prs` | 27 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_job_log` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 7 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `list_issues` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,060 | 62.4% |
| `edit` | 650 | 13.3% |
| `search` | 625 | 12.7% |
| `open` | 332 | 6.8% |
| `verify` | 237 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 121 | 71.6% |
| `testing` | 21 | 12.4% |
| `object-design` | 10 | 5.9% |
| `web-search` | 9 | 5.3% |
| `environment` | 2 | 1.2% |
| `pipeline-setup` | 2 | 1.2% |
| `writing/japanese` | 2 | 1.2% |
| `delivery/pipeline-setup` | 1 | 0.6% |
| `vector-design` | 1 | 0.6% |

## Degraded answers

A tool can answer and report that it answered badly — a search that came back unranked, a log that went nowhere. The call succeeded, so it is neither a failure nor a refusal, and it is easy for one of these to run for months with nobody reading it. **Read `last seen` before `reports`**: an old count is a fixed fault. That date is when the session file was last written, which is the run that touched it last and not necessarily the run that reported the problem — so it errs recent.

Nothing reported a problem alongside an answer.

## Never used

Over all time, because something used once a year is still used. Each of these sits in the prompt of every run and returns nothing.

Every declared server has been called at least once.

Skills never loaded:

- `agent-prompt-surface`
- `customer-doc`
- `diagram`
- `explainer-video`
- `gh-actions-surface`
- `invariant-shape`
- `on-demand-audit`
- `project-bootstrap`
- `reference-repos`
- `screenshot`
- `secrets-in-a-check`
- `visual-design`

## GitHub API calls

### By MCP tool, all records

A `@untrusted` row is counted from a file the run's shell commands can write.

| tool | times called | API calls | per call | by endpoint |
| --- | --- | --- | --- | --- |
| `atomaton-github-mcp/check_merge_readiness` | 20 | 184 | 9.2 | `pr view` 24, `api repos/:repo/actions/runs` 20, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 20, `api repos/:repo/issues/:n/comments` 20, `api repos/:repo/pulls/:n/files` 20, `api repos/:repo/rules/branches/main` 20, `api graphql` 15, `api repos/:repo/collaborators/yuma-seno/permission` 5, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 3, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 3, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 3, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 3, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 3, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 3, `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` 2, `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` 2, `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` 2, `api repos/:repo/compare/main...f32f8e6afc410e9366ee0658a9ec1287fbe98766` 2, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` 1, `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` 1, `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` 1, `api repos/:repo/compare/main...6359a19560ad886a1571db48b6f27726b2a27c33` 1, `api repos/:repo/compare/main...8753a97700bedd4249734fce2c8d14d7b97c16d5` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/merge_pr` | 4 | 78 | 19.5 | `api repos/:repo/issues/:n/comments` 18, `api graphql` 12, `api repos/:repo/issues/:n` 6, `workflow run` 6, `api repos/:repo/actions/runs` 3, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 3, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/pulls` 3, `api repos/:repo/pulls/:n/files` 3, `api repos/:repo/rules/branches/main` 3, `pr merge` 3, `pr view` 3, `workflow view` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 1, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 1, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 1, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 1, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 1, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 1, `api repos/:repo/git/refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/refs/heads/atomaton/issue-376` 1 |
| `atomaton-github-mcp/get_issue_comments` | 12 | 40 | 3.3 | `api graphql` 28, `issue view` 12 |
| `atomaton-github-mcp/create_pr` | 3 | 37 | 12.3 | `api repos/:repo/issues/:n/comments` 9, `api graphql` 3, `api repos/:repo/collaborators` 3, `api repos/:repo/issues/:n` 3, `api repos/:repo/issues/comments/:n` 3, `api repos/:repo/pulls/:n/files` 3, `issue comment` 3, `pr create` 3, `run list` 3, `workflow run` 3, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-search-mcp/search_issues` | 3 | 32 | 10.7 | `api repos/:repo/issues/:n/comments` 24, `api repos/:repo/issues` 7, `api rate_limit` 1 |
| `atomaton-github-mcp/commit_and_push` | 7 | 31 | 4.4 | `pr list` 7, `api repos/:repo/issues/:n/comments` 4, `api repos/:repo/pulls/:n/files` 4, `run list` 4, `workflow run` 4, `api graphql` 3, `api repos/:repo/actions/runs/:n/jobs` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1 |
| `atomaton-github-mcp/request_close_issue` | 3 | 21 | 7.0 | `api graphql` 6, `api repos/:repo/issues/:n` 6, `issue comment` 3, `issue view` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1 |
| `atomaton-github-mcp/get_issue` | 5 | 20 | 4.0 | `api graphql` 15, `issue view` 5 |
| `atomaton-github-mcp/update_pr` | 4 | 20 | 5.0 | `api repos/:repo/collaborators` 4, `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4, `pr edit` 4, `pr view` 4 |
| `atomaton-github-public-mcp/read_public_thread` | 6 | 16 | 2.7 | `api repos/:repo/issues/:n` 6, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/get_workflow_run` | 7 | 14 | 2.0 | `api repos/:repo/actions/runs/:n` 7, `api repos/:repo/actions/runs/:n/jobs` 7 |
| `atomaton-github-mcp/get_pr` | 10 | 10 | 1.0 | `pr view` 10 |
| `atomaton-github-public-mcp/search_public_issues` | 5 | 10 | 2.0 | `api rate_limit` 5, `api search/issues` 5 |
| `atomaton-github-mcp/get_pr_diff` | 9 | 9 | 1.0 | `api repos/:repo/pulls/:n` 9 |
| `atomaton-github-mcp/merge_base_into_branch` | 2 | 9 | 4.5 | `api graphql` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n/comments` 1, `api repos/:repo/pulls/:n/files` 1, `pr list` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 6 | 6 | 1.0 | `pr view` 6 |
| `atomaton-github-mcp/list_prs` | 2 | 4 | 2.0 | `api graphql` 2, `pr list` 2 |
| `atomaton-github-mcp/get_job_log` | 3 | 3 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 3 |
| `atomaton-github-mcp/list_workflow_runs` | 2 | 2 | 1.0 | `api repos/:repo/actions/runs` 2 |
| `atomaton-github-mcp/list_issues` | 1 | 2 | 2.0 | `api graphql` 1, `issue list` 1 |
| `atomaton-files-mcp/read` | 126 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 91 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 66 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 13 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 7 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 3 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 3 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly_large` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Validate PR** | (all) | 101 |
| Atomaton Validate PR | `release download` | 17 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 15 |
| Atomaton Validate PR | `pr view` | 13 |
| Atomaton Validate PR | `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 5 |
| Atomaton Validate PR | `issue list` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/b37dfa397bb48aa6d18f4d6e0ed3b57108fc3e90/check-runs` | 4 |
| Atomaton Validate PR | `run list` | 4 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/compare/82b9b1155d61b85eacc783e1badc08bf99eeb49f...b37dfa397bb48aa6d18f4d6e0ed3b57108fc3e90` | 3 |
| Atomaton Validate PR | `api repos/:repo/compare/82b9b1155d61b85eacc783e1badc08bf99eeb49f...c7aa0c98363e4967608551afbea4e6b6781c9466` | 3 |
| Atomaton Validate PR | `workflow run` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `workflow view` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/b37dfa397bb48aa6d18f4d6e0ed3b57108fc3e90/statuses` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/statuses` | 1 |
| **Atomaton Patrol** | (all) | 63 |
| Atomaton Patrol | `api graphql` | 15 |
| Atomaton Patrol | `api rate_limit` | 14 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 7 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 2 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `api repos/:repo/commits/b37dfa397bb48aa6d18f4d6e0ed3b57108fc3e90/check-runs` | 1 |
| Atomaton Patrol | `pr view` | 1 |
| Atomaton Patrol | `run list` | 1 |
| **Atomaton Update** | (all) | 17 |
| Atomaton Update | `pr list` | 3 |
| Atomaton Update | `release download` | 2 |
| Atomaton Update | `api rate_limit` | 1 |
| Atomaton Update | `api repos/:repo` | 1 |
| Atomaton Update | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |
| Atomaton Update | `api repos/:repo/issues/:n/comments` | 1 |
| Atomaton Update | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Update | `api repos/:repo/releases/latest` | 1 |
| Atomaton Update | `issue list` | 1 |
| Atomaton Update | `pr create` | 1 |
| Atomaton Update | `pr view` | 1 |
| Atomaton Update | `run list` | 1 |
| Atomaton Update | `workflow run` | 1 |
| **Atomaton New Release** | (all) | 4 |
| Atomaton New Release | `api rate_limit` | 1 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `pr list` | 1 |
| Atomaton New Release | `workflow run` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 185 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-30 13:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-30 14:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2026-12-30 15:00 | 3 | 55 | 0 | Atomaton New Release: 2, Atomaton Patrol: 53 |
| 2026-12-30 16:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2026-12-30 17:00 | 3 | 55 | 0 | Atomaton New Release: 2, Atomaton Patrol: 53 |
| 2026-12-30 18:00 | 9 | 166 | 17 | Atomaton Patrol: 44, Atomaton Deploy Entry: 0, Atomaton Validate PR: 101, Atomaton New Release: 4, Atomaton Update: 17 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-30 13:00 | 4925 / 5000 | 4979 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-30 14:00 | 4984 / 5000 | 4992 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-30 15:00 | 4989 / 5000 | 4992 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-30 16:00 | 4987 / 5000 | 4997 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-30 17:00 | 4983 / 5000 | 4990 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-30 18:00 | 4975 / 5000 | 4989 / 5000 | 30 / 30 | 10 / 10 | 4992 / 5000 | 4969 / 5000 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52766768124#1** |  |  | 35 | 0 | 4 | 6 |
| 52766768124 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52766768124 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52766768124 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52766768124 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 52766768124 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52766768124 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52766768124 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52766768124 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52766768124 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52766768124 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 52766768124 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52771238438#1** |  |  | 20 | 0 | 4 | 2 |
| 52771238438 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52771238438 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52771238438 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52771238438 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52771238438 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52771238438 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52771238438 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52771238438 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 52771238438 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52771238438 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52776955576#1** |  |  | 2 | 0 |  |  |
| 52776955576 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52776955576 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52777199278#1** |  |  | 34 | 0 | 6 | 7 |
| 52777199278 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52777199278 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52777199278 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52777199278 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52777199278 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52777199278 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52777199278 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52777199278 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52777199278 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52777199278 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 52777199278 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52782139512#1** |  |  | 19 | 0 | 3 | 1 |
| 52782139512 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52782139512 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52782139512 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52782139512 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52782139512 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52782139512 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52782139512 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52782139512 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52782139512 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52782139512 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52788028790#1** |  |  | 2 | 0 |  |  |
| 52788028790 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52788028790 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52788287488#1** |  |  | 35 | 0 | 4 | 2 |
| 52788287488 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52788287488 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52788287488 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52788287488 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 52788287488 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52788287488 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52788287488 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52788287488 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52788287488 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52788287488 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 52788287488 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52793071988#1** |  |  | 20 | 0 | 4 | 2 |
| 52793071988 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52793071988 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52793071988 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52793071988 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52793071988 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52793071988 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| 52793071988 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52793071988 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52793071988 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 52793071988 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| **52798633158#1** |  |  | 2 | 0 |  |  |
| 52798633158 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52798633158 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52798876876#1** |  |  | 34 | 0 | 6 | 9 |
| 52798876876 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52798876876 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52798876876 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52798876876 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52798876876 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52798876876 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52798876876 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52798876876 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52798876876 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52798876876 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 52798876876 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52803858736#1** |  |  | 19 | 0 | 6 | 2 |
| 52803858736 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52803858736 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52803858736 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52803858736 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52803858736 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52803858736 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52803858736 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52803858736 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52803858736 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52803858736 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52809629720#1** |  |  | 4 | 0 |  |  |
| 52809629720 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 52809629720 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52809629720 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 52809629720 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **52809733185#1** |  |  | 0 | 0 |  |  |
| **52809676150#1** |  |  | 17 | 0 |  |  |
| 52809676150 | Atomaton Update / update | `pr list` | 3 |  |  |  |
| 52809676150 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 52809676150 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 52809676150 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 52809676150 | Atomaton Update / update | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52809676150 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 52809676150 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52809676150 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52809676150 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52809676150 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 52809676150 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 52809676150 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 52809676150 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 52809676150 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **52809746729#1** |  |  | 18 | 1 |  |  |
| 52809746729 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 52809746729 | Atomaton Validate PR / machinery | `api repos/:repo/compare/82b9b1155d61b85eacc783e1badc08bf99eeb49f...b37dfa397bb48aa6d18f4d6e0ed3b57108fc3e90` | 1 |  |  |  |
| 52809746729 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 52809746729 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52809746729 | Atomaton Validate PR / validate | `api repos/:repo/commits/b37dfa397bb48aa6d18f4d6e0ed3b57108fc3e90/check-runs` | 2 |  |  |  |
| 52809746729 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52809746729 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52809746729 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52809746729 | Atomaton Validate PR / validate | `api repos/:repo/compare/82b9b1155d61b85eacc783e1badc08bf99eeb49f...b37dfa397bb48aa6d18f4d6e0ed3b57108fc3e90` | 1 |  |  |  |
| 52809746729 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52809746729 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 52809746729 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52809746729 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52809903478#1** |  |  | 44 | 1 | 20 | 7 |
| 52809903478 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52809903478 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52809903478 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52809903478 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 52809903478 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52809903478 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52809903478 | Atomaton Patrol / patrol | `api repos/:repo/commits/b37dfa397bb48aa6d18f4d6e0ed3b57108fc3e90/check-runs` | 1 |  |  |  |
| 52809903478 | Atomaton Patrol / patrol | `pr view` | 1 |  |  |  |
| 52809903478 | Atomaton Patrol / patrol | `run list` | 1 |  |  |  |
| 52809903478 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 6 |  |  |  |
| 52809903478 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52809903478 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52809903478 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52809903478 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 52809903478 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52810554061#1** |  |  | 28 | 7 |  |  |
| 52810554061 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 52810554061 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52810554061 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 52810554061 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52810554061 | Atomaton Validate PR / validate | `api repos/:repo/commits/b37dfa397bb48aa6d18f4d6e0ed3b57108fc3e90/check-runs` | 2 |  |  |  |
| 52810554061 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52810554061 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52810554061 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52810554061 | Atomaton Validate PR / validate | `api repos/:repo/commits/b37dfa397bb48aa6d18f4d6e0ed3b57108fc3e90/statuses` | 1 |  |  |  |
| 52810554061 | Atomaton Validate PR / validate | `api repos/:repo/compare/82b9b1155d61b85eacc783e1badc08bf99eeb49f...b37dfa397bb48aa6d18f4d6e0ed3b57108fc3e90` | 1 |  |  |  |
| 52810554061 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52810554061 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 52810554061 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52811543720#1** |  |  | 14 | 1 |  |  |
| 52811543720 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52811543720 | Atomaton Validate PR / validate | `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/check-runs` | 2 |  |  |  |
| 52811543720 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52811543720 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52811543720 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52811543720 | Atomaton Validate PR / validate | `api repos/:repo/compare/82b9b1155d61b85eacc783e1badc08bf99eeb49f...c7aa0c98363e4967608551afbea4e6b6781c9466` | 1 |  |  |  |
| 52811543720 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52811543720 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 52811543720 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52811543720 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52811979592#1** |  |  | 13 | 1 |  |  |
| 52811979592 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52811979592 | Atomaton Validate PR / validate | `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/check-runs` | 2 |  |  |  |
| 52811979592 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52811979592 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52811979592 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52811979592 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52811979592 | Atomaton Validate PR / validate | `api repos/:repo/compare/82b9b1155d61b85eacc783e1badc08bf99eeb49f...c7aa0c98363e4967608551afbea4e6b6781c9466` | 1 |  |  |  |
| 52811979592 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52811979592 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **52812399742#1** |  |  | 28 | 6 |  |  |
| 52812399742 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 52812399742 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 52812399742 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 52812399742 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52812399742 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52812399742 | Atomaton Validate PR / validate | `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/check-runs` | 2 |  |  |  |
| 52812399742 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52812399742 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52812399742 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52812399742 | Atomaton Validate PR / validate | `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/statuses` | 1 |  |  |  |
| 52812399742 | Atomaton Validate PR / validate | `api repos/:repo/compare/82b9b1155d61b85eacc783e1badc08bf99eeb49f...c7aa0c98363e4967608551afbea4e6b6781c9466` | 1 |  |  |  |
| 52812399742 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52812399742 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
