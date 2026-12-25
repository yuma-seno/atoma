# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-25.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 84 | 0% | 62 | 726 | 9 | 8.0 |
| Last 30 days | 578 | 2.9% | 85 | 1,714 | 9 | 8.0 |
| Last year | 592 | 3.4% | 85 | 1,714 | 9 | 8.0 |
| All time | 592 | 3.4% | 85 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 572 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

37 sessions.

**Ran to an end without a report:** 5 of 37 sessions whose last run the core recorded as `completed` — 13.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**43,758,442 tokens** over 56 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.2% of that prompt was served from cache**, over the 55 of 56 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 519,013 | 1,868,503 | 4,624,979 | 4,624,979 | 43,758,442 |
| messages per session | 62 | 162 | 244 | 244 | 2,892 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 14 | 37.8% |
| `atomaton` | 13 | 35.1% |
| `engineer` | 9 | 24.3% |
| `architect` | 1 | 2.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 331 | 9 | 3 | 2.7% |
| `bash` | 324 | 14 | 8 | 4.3% |
| `grep` | 171 | 11 | 1 | 6.4% |
| `edit` | 89 | 1 | 0 | 1.1% |
| `fetch` | 47 | 7 | 0 | 14.9% |
| `load_skill` | 40 | 1 | 0 | 2.5% |
| `check_merge_readiness` | 34 | 0 | 0 | 0% |
| `commit_and_push` | 29 | 0 | 1 | 0% |
| `create_pr` | 21 | 5 | 0 | 23.8% |
| `get_pr` | 14 | 0 | 0 | 0% |
| `get_issue` | 13 | 0 | 0 | 0% |
| `merge_base_into_branch` | 12 | 0 | 0 | 0% |
| `merge_pr` | 12 | 1 | 0 | 8.3% |
| `update_pr` | 12 | 1 | 0 | 8.3% |
| `get_pr_diff` | 10 | 0 | 0 | 0% |
| `request_close_issue` | 9 | 2 | 0 | 22.2% |
| `get_issue_comments` | 7 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `search_code` | 4 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `list` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `read_public_thread` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `get_branch` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `glob` | 2 | 1 | 0 | 50% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 0 | 0 | 0% |
| `write` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 200 | 61.7% |
| `edit` | 64 | 19.8% |
| `search` | 28 | 8.6% |
| `open` | 22 | 6.8% |
| `verify` | 10 | 3.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 22 | 55% |
| `testing` | 13 | 32.5% |
| `object-design` | 5 | 12.5% |

## Last 30 days

245 sessions.

**Ran to an end without a report:** 50 of 240 sessions whose last run the core recorded as `completed` — 20.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**384,901,662 tokens** over 292 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 290 of 292 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 588,000 | 3,231,625 | 12,145,033 | 25,491,973 | 384,901,662 |
| messages per session | 70 | 228 | 519 | 632 | 24,712 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 93 | 38% |
| `engineer` | 74 | 30.2% |
| `atomaton` | 66 | 26.9% |
| `architect` | 7 | 2.9% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,595 | 110 | 93 | 2.4% |
| `read` | 2,460 | 27 | 17 | 1.1% |
| `grep` | 1,291 | 18 | 1 | 1.4% |
| `edit` | 994 | 45 | 0 | 4.5% |
| `fetch` | 339 | 38 | 0 | 11.2% |
| `check_merge_readiness` | 186 | 0 | 0 | 0% |
| `commit_and_push` | 183 | 9 | 1 | 4.9% |
| `get_pr` | 173 | 0 | 2 | 0% |
| `get_check_runs` | 171 | 5 | 0 | 2.9% |
| `get_issue_comments` | 162 | 0 | 0 | 0% |
| `load_skill` | 139 | 1 | 0 | 0.7% |
| `create_pr` | 137 | 22 | 0 | 16.1% |
| `get_issue` | 134 | 0 | 0 | 0% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 98 | 4 | 0 | 4.1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 81 | 1 | 0 | 1.2% |
| `merge_pr` | 77 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 73 | 6 | 0 | 8.2% |
| `update_pr` | 51 | 1 | 0 | 2% |
| `write` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 46 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 38 | 0 | 0 | 0% |
| `search_issues` | 30 | 0 | 1 | 0% |
| `list_prs` | 23 | 0 | 2 | 0% |
| `merge_base_into_branch` | 22 | 1 | 1 | 4.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate` | 14 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,875 | 62.6% |
| `edit` | 620 | 13.5% |
| `search` | 579 | 12.6% |
| `open` | 290 | 6.3% |
| `verify` | 231 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 108 | 77.7% |
| `testing` | 13 | 9.4% |
| `web-search` | 9 | 6.5% |
| `object-design` | 5 | 3.6% |
| `pipeline-setup` | 2 | 1.4% |
| `environment` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

## Last year

251 sessions.

**Ran to an end without a report:** 52 of 246 sessions whose last run the core recorded as `completed` — 21.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**388,513,492 tokens** over 297 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 295 of 297 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 588,000 | 3,231,625 | 12,145,033 | 25,491,973 | 388,513,492 |
| messages per session | 70 | 228 | 519 | 632 | 25,489 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 95 | 37.8% |
| `engineer` | 77 | 30.7% |
| `atomaton` | 67 | 26.7% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,831 | 113 | 96 | 2.3% |
| `read` | 2,541 | 27 | 17 | 1.1% |
| `grep` | 1,306 | 18 | 1 | 1.4% |
| `edit` | 1,017 | 45 | 0 | 4.4% |
| `fetch` | 341 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 188 | 0 | 0 | 0% |
| `commit_and_push` | 187 | 9 | 1 | 4.8% |
| `get_pr` | 178 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 163 | 0 | 0 | 0% |
| `load_skill` | 144 | 1 | 0 | 0.7% |
| `create_pr` | 140 | 22 | 0 | 15.7% |
| `get_issue` | 135 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 100 | 4 | 0 | 4% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 83 | 1 | 0 | 1.2% |
| `merge_pr` | 77 | 1 | 0 | 1.3% |
| `request_close_issue` | 76 | 6 | 0 | 7.9% |
| `get_pr_reviews` | 75 | 0 | 0 | 0% |
| `write` | 53 | 0 | 0 | 0% |
| `update_pr` | 51 | 1 | 0 | 2% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 30 | 0 | 1 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `merge_base_into_branch` | 22 | 1 | 1 | 4.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 14 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,026 | 62.6% |
| `edit` | 635 | 13.1% |
| `search` | 618 | 12.8% |
| `open` | 320 | 6.6% |
| `verify` | 232 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 109 | 75.7% |
| `testing` | 13 | 9% |
| `web-search` | 9 | 6.3% |
| `object-design` | 5 | 3.5% |
| `environment` | 2 | 1.4% |
| `pipeline-setup` | 2 | 1.4% |
| `writing/japanese` | 2 | 1.4% |
| `delivery/pipeline-setup` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

## All time

263 sessions.

**Ran to an end without a report:** 52 of 246 sessions whose last run the core recorded as `completed` — 21.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**388,513,492 tokens** over 297 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 295 of 297 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 588,000 | 3,231,625 | 12,145,033 | 25,491,973 | 388,513,492 |
| messages per session | 68 | 227 | 519 | 632 | 25,527 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 95 | 36.1% |
| `engineer` | 88 | 33.5% |
| `atomaton` | 68 | 25.9% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,831 | 113 | 96 | 2.3% |
| `read` | 2,541 | 27 | 17 | 1.1% |
| `grep` | 1,306 | 18 | 1 | 1.4% |
| `edit` | 1,017 | 45 | 0 | 4.4% |
| `fetch` | 341 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 188 | 0 | 0 | 0% |
| `commit_and_push` | 187 | 9 | 1 | 4.8% |
| `get_pr` | 178 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 163 | 0 | 0 | 0% |
| `load_skill` | 144 | 1 | 0 | 0.7% |
| `create_pr` | 140 | 22 | 0 | 15.7% |
| `get_issue` | 135 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 100 | 4 | 0 | 4% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 83 | 1 | 0 | 1.2% |
| `merge_pr` | 77 | 1 | 0 | 1.3% |
| `request_close_issue` | 76 | 6 | 0 | 7.9% |
| `get_pr_reviews` | 75 | 0 | 0 | 0% |
| `write` | 53 | 0 | 0 | 0% |
| `update_pr` | 51 | 1 | 0 | 2% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 30 | 0 | 1 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `merge_base_into_branch` | 22 | 1 | 1 | 4.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 14 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,026 | 62.6% |
| `edit` | 635 | 13.1% |
| `search` | 618 | 12.8% |
| `open` | 320 | 6.6% |
| `verify` | 232 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 109 | 75.7% |
| `testing` | 13 | 9% |
| `web-search` | 9 | 6.3% |
| `object-design` | 5 | 3.5% |
| `environment` | 2 | 1.4% |
| `pipeline-setup` | 2 | 1.4% |
| `writing/japanese` | 2 | 1.4% |
| `delivery/pipeline-setup` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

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
| `atomaton-github-mcp/check_merge_readiness` | 1 | 10 | 10.0 | `pr view` 2, `api repos/:repo/actions/runs` 1, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1, `api repos/:repo/issues/:n/comments` 1, `api repos/:repo/pulls/:n/files` 1, `api repos/:repo/rules/branches/main` 1 |
| `atomaton-files-mcp/read` | 5 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 3 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Patrol** | (all) | 112 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 32 |
| Atomaton Patrol | `api graphql` | 30 |
| Atomaton Patrol | `api rate_limit` | 18 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 6 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 6 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 3 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 3 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 2 |
| **Atomaton Runner** | (all) | 102 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 16 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 14 |
| Atomaton Runner | `run list` | 12 |
| Atomaton Runner | `pr view` | 11 |
| Atomaton Runner | `api repos/:repo/collaborators/yuma-seno/permission` | 8 |
| Atomaton Runner | `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` | 5 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 5 |
| Atomaton Runner | `api graphql` | 4 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 3 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |
| Atomaton Runner | `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 3 |
| Atomaton Runner | `api rate_limit` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 2 |
| Atomaton Runner | `label create` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Runner | `api repos/:repo/collaborators` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 1 |
| **Atomaton Validate PR** | (all) | 96 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 16 |
| Atomaton Validate PR | `pr view` | 13 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 10 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 7 |
| Atomaton Validate PR | `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |
| Atomaton Validate PR | `release download` | 5 |
| Atomaton Validate PR | `workflow run` | 5 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 3 |
| Atomaton Validate PR | `workflow view` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/34bbd9018157643465bd126ba5ff8221c62a5496/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/compare/95d254049512f3035dd93781dcebe5569725f54d...34bbd9018157643465bd126ba5ff8221c62a5496` | 2 |
| Atomaton Validate PR | `issue comment` | 2 |
| Atomaton Validate PR | `issue list` | 1 |
| **Atomaton Manual Comment** | (all) | 28 |
| Atomaton Manual Comment | `run list` | 10 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 4 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Manual Comment | `pr view` | 2 |
| Atomaton Manual Comment | `workflow run` | 2 |
| **Atomaton Update** | (all) | 18 |
| Atomaton Update | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Update | `pr list` | 2 |
| Atomaton Update | `release download` | 2 |
| Atomaton Update | `api rate_limit` | 1 |
| Atomaton Update | `api repos/:repo` | 1 |
| Atomaton Update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |
| Atomaton Update | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Update | `api repos/:repo/releases/latest` | 1 |
| Atomaton Update | `api repos/:repo/statuses/34bbd9018157643465bd126ba5ff8221c62a5496` | 1 |
| Atomaton Update | `issue comment` | 1 |
| Atomaton Update | `issue list` | 1 |
| Atomaton Update | `pr create` | 1 |
| Atomaton Update | `pr view` | 1 |
| Atomaton Update | `run list` | 1 |
| Atomaton Update | `workflow run` | 1 |
| **Atomaton Check** | (all) | 12 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 2 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Check | `pr view` | 2 |
| Atomaton Check | `run list` | 2 |
| Atomaton Check | `workflow run` | 2 |
| Atomaton Check | `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` | 1 |
| **Atomaton PR Entry** | (all) | 9 |
| Atomaton PR Entry | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton PR Entry | `pr view` | 2 |
| Atomaton PR Entry | `run list` | 2 |
| Atomaton PR Entry | `workflow run` | 2 |
| Atomaton PR Entry | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| **Atomaton New Release** | (all) | 4 |
| Atomaton New Release | `api rate_limit` | 1 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `pr list` | 1 |
| Atomaton New Release | `workflow run` | 1 |
| **Atomaton Entry** | (all) | 1 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 382 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-25 04:00 | 10 | 84 | 5 | Atomaton Entry: 2, Atomaton New Release: 2, Atomaton Patrol: 60, Atomaton Validate PR: 9, Atomaton Check: 6, Atomaton PR Entry: 5, Atomaton Deploy Entry: 0 |
| 2026-12-25 05:00 | 14 | 176 | 19 | Atomaton Validate PR: 31, Atomaton New Release: 2, Atomaton Patrol: 109, Atomaton PR Closed: 7, Atomaton Sub-Issue Closed: 17, Atomaton Check: 1, Atomaton Deploy Entry: 1, Atomaton Deploy: 4, Atomaton PR Entry: 4 |
| 2026-12-25 06:00 | 19 | 265 | 16 | Atomaton Validate PR: 78, Atomaton Entry: 1, Atomaton PR Closed: 7, Atomaton Sub-Issue Closed: 17, Atomaton Patrol: 124, Atomaton Check: 17, Atomaton Deploy: 18, Atomaton New Release: 2, Atomaton Deploy Entry: 1 |
| 2026-12-25 07:00 | 11 | 187 | 13 | Atomaton Patrol: 89, Atomaton Validate PR: 57, Atomaton Deploy Entry: 1, Atomaton New Release: 4, Atomaton Update: 18, Atomaton PR Closed: 7, Atomaton Deploy: 4, Atomaton Check: 7 |
| 2026-12-25 08:00 | 13 | 115 | 9 | Atomaton New Release: 2, Atomaton Patrol: 60, Atomaton Entry: 1, Atomaton Validate PR: 31, Atomaton Check: 12, Atomaton PR Entry: 9, Atomaton Deploy Entry: 0 |
| 2026-12-25 09:00 | 11 | 269 | 52 | Atomaton Validate PR: 65, Atomaton Manual Comment: 28, Atomaton Patrol: 52, Atomaton New Release: 4, Atomaton Update: 18, Atomaton Runner: 102, Atomaton Deploy Entry: 0 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-25 04:00 | 4988 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 05:00 | 4978 / 5000 | 4985 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 06:00 | 4893 / 5000 | 4971 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 07:00 | 4945 / 5000 | 4981 / 5000 | 30 / 30 | 10 / 10 | 4907 / 5000 | 4965 / 5000 |
| 2026-12-25 08:00 | 4989 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 09:00 | 4855 / 5000 | 4952 / 5000 | 30 / 30 | 10 / 10 | 4952 / 5000 | 4970 / 5000 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51757683375#1** |  |  | 0 | 0 |  |  |
| **51757688966#1** |  |  | 4 | 0 |  |  |
| 51757688966 | Atomaton PR Entry / hand-off | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51757688966 | Atomaton PR Entry / hand-off | `pr view` | 1 |  |  |  |
| 51757688966 | Atomaton PR Entry / hand-off | `run list` | 1 |  |  |  |
| 51757688966 | Atomaton PR Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51757718826#1** |  |  | 9 | 1 |  |  |
| 51757718826 | Atomaton Validate PR / validate | `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` | 2 |  |  |  |
| 51757718826 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51757718826 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51757718826 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51757718826 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51757718826 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51757718826 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51757718826 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51757816649#1** |  |  | 6 | 0 |  |  |
| 51757816649 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51757816649 | Atomaton Check / signal-validation | `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` | 1 |  |  |  |
| 51757816649 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51757816649 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51757816649 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51757816649 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51758295698#1** |  |  | 0 | 0 |  |  |
| **51758300689#1** |  |  | 5 | 0 |  |  |
| 51758300689 | Atomaton PR Entry / hand-off | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51758300689 | Atomaton PR Entry / hand-off | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51758300689 | Atomaton PR Entry / hand-off | `pr view` | 1 |  |  |  |
| 51758300689 | Atomaton PR Entry / hand-off | `run list` | 1 |  |  |  |
| 51758300689 | Atomaton PR Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51758330761#1** |  |  | 9 | 1 |  |  |
| 51758330761 | Atomaton Validate PR / validate | `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` | 2 |  |  |  |
| 51758330761 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51758330761 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51758330761 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51758330761 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51758330761 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51758330761 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51758330761 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51758442826#1** |  |  | 6 | 0 |  |  |
| 51758442826 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51758442826 | Atomaton Check / signal-validation | `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` | 1 |  |  |  |
| 51758442826 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51758442826 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51758442826 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51758442826 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51758787512#1** |  |  | 13 | 3 |  |  |
| 51758787512 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51758787512 | Atomaton Validate PR / validate | `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` | 2 |  |  |  |
| 51758787512 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51758787512 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51758787512 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51758787512 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51758787512 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51758787512 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51758192626#1** |  |  | 13 | 3 |  |  |
| 51758192626 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51758192626 | Atomaton Validate PR / validate | `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` | 2 |  |  |  |
| 51758192626 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51758192626 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51758192626 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51758192626 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51758192626 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51758192626 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51759627127#1** |  |  | 14 | 2 |  |  |
| 51759627127 | Atomaton Manual Comment / parse | `run list` | 5 |  |  |  |
| 51759627127 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51759627127 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51759627127 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51759627127 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 51759627127 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51759627127 | Atomaton Manual Comment / parse | `pr view` | 1 |  |  |  |
| 51759627127 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |  |  |
| **51759662980#1** |  |  | 17 | 7 |  |  |
| 51759662980 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51759662980 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 51759662980 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51759662980 | Atomaton Validate PR / validate | `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` | 2 |  |  |  |
| 51759662980 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51759662980 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51759662980 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51759662980 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51759799628#1** |  |  | 102 | 30 | 24 | 6 |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 16 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 14 |  |  |  |
| 51759799628 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 51759799628 | Atomaton Runner / run | `pr view` | 11 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 8 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` | 5 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api graphql` | 4 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` | 3 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51759799628 | Atomaton Runner / run | `label create` | 2 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51759799628 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| **51760152063#1** |  |  | 14 | 2 |  |  |
| 51760152063 | Atomaton Manual Comment / parse | `run list` | 5 |  |  |  |
| 51760152063 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51760152063 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51760152063 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51760152063 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 51760152063 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51760152063 | Atomaton Manual Comment / parse | `pr view` | 1 |  |  |  |
| 51760152063 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |  |  |
| **51760192750#1** |  |  | 17 | 7 |  |  |
| 51760192750 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51760192750 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 51760192750 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51760192750 | Atomaton Validate PR / validate | `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` | 2 |  |  |  |
| 51760192750 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51760192750 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51760192750 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51760192750 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51760380614#1** |  |  | 4 | 0 |  |  |
| 51760380614 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 51760380614 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51760380614 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 51760380614 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **51760486667#1** |  |  | 0 | 0 |  |  |
| **51760447027#1** |  |  | 18 | 0 |  |  |
| 51760447027 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51760447027 | Atomaton Update / update | `pr list` | 2 |  |  |  |
| 51760447027 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 51760447027 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 51760447027 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 51760447027 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 51760447027 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51760447027 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51760447027 | Atomaton Update / update | `api repos/:repo/statuses/34bbd9018157643465bd126ba5ff8221c62a5496` | 1 |  |  |  |
| 51760447027 | Atomaton Update / update | `issue comment` | 1 |  |  |  |
| 51760447027 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 51760447027 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 51760447027 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 51760447027 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 51760447027 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **51760494744#1** |  |  | 18 | 1 |  |  |
| 51760494744 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51760494744 | Atomaton Validate PR / machinery | `api repos/:repo/compare/95d254049512f3035dd93781dcebe5569725f54d...34bbd9018157643465bd126ba5ff8221c62a5496` | 1 |  |  |  |
| 51760494744 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51760494744 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51760494744 | Atomaton Validate PR / validate | `api repos/:repo/commits/34bbd9018157643465bd126ba5ff8221c62a5496/check-runs` | 2 |  |  |  |
| 51760494744 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51760494744 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51760494744 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51760494744 | Atomaton Validate PR / validate | `api repos/:repo/compare/95d254049512f3035dd93781dcebe5569725f54d...34bbd9018157643465bd126ba5ff8221c62a5496` | 1 |  |  |  |
| 51760494744 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51760494744 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51760494744 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51760494744 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51760572896#1** |  |  | 52 | 0 | 51 | 13 |
| 51760572896 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51760572896 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 29 |  |  |  |
| 51760572896 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51760572896 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51760572896 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51760572896 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51760572896 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
