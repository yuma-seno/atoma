# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-24.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 112 | 0% | 48 | 726 | 7 | 7.9 |
| Last 30 days | 576 | 3% | 85 | 1,714 | 9 | 8.0 |
| Last year | 590 | 3.4% | 85 | 1,714 | 9 | 8.0 |
| All time | 590 | 3.4% | 85 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 570 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

52 sessions.

**Ran to an end without a report:** 5 of 52 sessions whose last run the core recorded as `completed` — 9.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**45,937,804 tokens** over 68 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.9% of that prompt was served from cache**, over the 66 of 68 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 385,281 | 1,508,589 | 4,624,979 | 4,624,979 | 45,937,804 |
| messages per session | 41 | 139 | 244 | 244 | 3,252 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 18 | 34.6% |
| `atomaton` | 17 | 32.7% |
| `engineer` | 13 | 25% |
| `architect` | 4 | 7.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 358 | 14 | 10 | 3.9% |
| `read` | 350 | 10 | 4 | 2.9% |
| `grep` | 189 | 11 | 1 | 5.8% |
| `edit` | 94 | 1 | 0 | 1.1% |
| `fetch` | 40 | 6 | 0 | 15% |
| `check_merge_readiness` | 38 | 0 | 0 | 0% |
| `load_skill` | 38 | 1 | 0 | 2.6% |
| `commit_and_push` | 34 | 0 | 1 | 0% |
| `create_pr` | 31 | 7 | 0 | 22.6% |
| `merge_pr` | 18 | 1 | 0 | 5.6% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 15 | 2 | 0 | 13.3% |
| `update_pr` | 13 | 1 | 0 | 7.7% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `get_pr_diff` | 12 | 0 | 0 | 0% |
| `merge_base_into_branch` | 12 | 0 | 0 | 0% |
| `glob` | 7 | 1 | 0 | 14.3% |
| `get_issue_comments` | 6 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `delegate_readonly` | 5 | 0 | 1 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `list` | 5 | 0 | 0 | 0% |
| `search_code` | 5 | 0 | 0 | 0% |
| `search_issues` | 4 | 0 | 0 | 0% |
| `create_sub_issue` | 3 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `read_public_thread` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `get_branch` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |
| `sync_branch` | 2 | 1 | 0 | 50% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `write` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 220 | 61.5% |
| `edit` | 69 | 19.3% |
| `search` | 32 | 8.9% |
| `open` | 23 | 6.4% |
| `verify` | 14 | 3.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 23 | 60.5% |
| `testing` | 11 | 28.9% |
| `object-design` | 4 | 10.5% |

## Last 30 days

243 sessions.

**Ran to an end without a report:** 50 of 238 sessions whose last run the core recorded as `completed` — 21%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**384,101,204 tokens** over 290 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 288 of 290 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 596,583 | 3,416,656 | 12,145,033 | 25,491,973 | 384,101,204 |
| messages per session | 72 | 228 | 519 | 632 | 24,630 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 91 | 37.4% |
| `engineer` | 74 | 30.5% |
| `atomaton` | 66 | 27.2% |
| `architect` | 7 | 2.9% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,595 | 110 | 93 | 2.4% |
| `read` | 2,452 | 27 | 17 | 1.1% |
| `grep` | 1,281 | 18 | 1 | 1.4% |
| `edit` | 994 | 45 | 0 | 4.5% |
| `fetch` | 332 | 37 | 0 | 11.1% |
| `check_merge_readiness` | 184 | 0 | 0 | 0% |
| `commit_and_push` | 183 | 9 | 1 | 4.9% |
| `get_pr` | 173 | 0 | 2 | 0% |
| `get_check_runs` | 171 | 5 | 0 | 2.9% |
| `get_issue_comments` | 161 | 0 | 0 | 0% |
| `create_pr` | 137 | 22 | 0 | 16.1% |
| `load_skill` | 134 | 1 | 0 | 0.7% |
| `get_issue` | 133 | 0 | 0 | 0% |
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
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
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
| `japanese` | 106 | 79.1% |
| `testing` | 11 | 8.2% |
| `web-search` | 9 | 6.7% |
| `object-design` | 4 | 3% |
| `pipeline-setup` | 2 | 1.5% |
| `environment` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

## Last year

249 sessions.

**Ran to an end without a report:** 52 of 244 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**387,713,034 tokens** over 295 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 293 of 295 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 596,583 | 3,231,625 | 12,145,033 | 25,491,973 | 387,713,034 |
| messages per session | 72 | 229 | 519 | 632 | 25,407 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 93 | 37.3% |
| `engineer` | 77 | 30.9% |
| `atomaton` | 67 | 26.9% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,831 | 113 | 96 | 2.3% |
| `read` | 2,533 | 27 | 17 | 1.1% |
| `grep` | 1,296 | 18 | 1 | 1.4% |
| `edit` | 1,017 | 45 | 0 | 4.4% |
| `fetch` | 334 | 37 | 0 | 11.1% |
| `commit_and_push` | 187 | 9 | 1 | 4.8% |
| `check_merge_readiness` | 186 | 0 | 0 | 0% |
| `get_pr` | 178 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 162 | 0 | 0 | 0% |
| `create_pr` | 140 | 22 | 0 | 15.7% |
| `load_skill` | 139 | 1 | 0 | 0.7% |
| `get_issue` | 134 | 0 | 0 | 0% |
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
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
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
| `japanese` | 107 | 77% |
| `testing` | 11 | 7.9% |
| `web-search` | 9 | 6.5% |
| `object-design` | 4 | 2.9% |
| `environment` | 2 | 1.4% |
| `pipeline-setup` | 2 | 1.4% |
| `writing/japanese` | 2 | 1.4% |
| `delivery/pipeline-setup` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

## All time

261 sessions.

**Ran to an end without a report:** 52 of 244 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**387,713,034 tokens** over 295 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 293 of 295 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 596,583 | 3,231,625 | 12,145,033 | 25,491,973 | 387,713,034 |
| messages per session | 68 | 227 | 519 | 632 | 25,445 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 93 | 35.6% |
| `engineer` | 88 | 33.7% |
| `atomaton` | 68 | 26.1% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,831 | 113 | 96 | 2.3% |
| `read` | 2,533 | 27 | 17 | 1.1% |
| `grep` | 1,296 | 18 | 1 | 1.4% |
| `edit` | 1,017 | 45 | 0 | 4.4% |
| `fetch` | 334 | 37 | 0 | 11.1% |
| `commit_and_push` | 187 | 9 | 1 | 4.8% |
| `check_merge_readiness` | 186 | 0 | 0 | 0% |
| `get_pr` | 178 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 162 | 0 | 0 | 0% |
| `create_pr` | 140 | 22 | 0 | 15.7% |
| `load_skill` | 139 | 1 | 0 | 0.7% |
| `get_issue` | 134 | 0 | 0 | 0% |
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
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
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
| `japanese` | 107 | 77% |
| `testing` | 11 | 7.9% |
| `web-search` | 9 | 6.5% |
| `object-design` | 4 | 2.9% |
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

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Validate PR** | (all) | 147 |
| Atomaton Validate PR | `pr view` | 25 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 13 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 12 |
| Atomaton Validate PR | `release download` | 12 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 10 |
| Atomaton Validate PR | `api repos/:repo/commits/2009443e4d7f05bdbadcb091bd0fc4a55fd8286e/check-runs` | 9 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 7 |
| Atomaton Validate PR | `api repos/:repo/commits/4261fde0a509b008040fa5b5b5c1e3592cc1109f/check-runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/f7b28f36fe327bc4624e1b8dcf7fdd3b5db1dfc5/check-runs` | 5 |
| Atomaton Validate PR | `workflow run` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/compare/e56b98bff804d9ed81878f04f039e52b2328eb75...2009443e4d7f05bdbadcb091bd0fc4a55fd8286e` | 4 |
| Atomaton Validate PR | `workflow view` | 4 |
| Atomaton Validate PR | `api repos/:repo/compare/e56b98bff804d9ed81878f04f039e52b2328eb75...4261fde0a509b008040fa5b5b5c1e3592cc1109f` | 3 |
| Atomaton Validate PR | `issue comment` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/4261fde0a509b008040fa5b5b5c1e3592cc1109f/statuses` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/8415e72ba444db3505a8d76395c8728c120a1d5f/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Validate PR | `issue list` | 2 |
| Atomaton Validate PR | `label create` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/compare/main...4261fde0a509b008040fa5b5b5c1e3592cc1109f` | 1 |
| Atomaton Validate PR | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Validate PR | `pr merge` | 1 |
| **Atomaton Patrol** | (all) | 136 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 30 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 26 |
| Atomaton Patrol | `api graphql` | 22 |
| Atomaton Patrol | `api rate_limit` | 14 |
| Atomaton Patrol | `run list` | 10 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 7 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 2 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `pr view` | 2 |
| Atomaton Patrol | `api repos/:repo/commits/4261fde0a509b008040fa5b5b5c1e3592cc1109f/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/f7b28f36fe327bc4624e1b8dcf7fdd3b5db1dfc5/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| **Atomaton Update** | (all) | 15 |
| Atomaton Update | `pr list` | 2 |
| Atomaton Update | `release download` | 2 |
| Atomaton Update | `api repos/:repo` | 1 |
| Atomaton Update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |
| Atomaton Update | `api repos/:repo/issues/:n/comments` | 1 |
| Atomaton Update | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Update | `api repos/:repo/releases/latest` | 1 |
| Atomaton Update | `api repos/:repo/statuses/4261fde0a509b008040fa5b5b5c1e3592cc1109f` | 1 |
| Atomaton Update | `issue list` | 1 |
| Atomaton Update | `pr create` | 1 |
| Atomaton Update | `pr view` | 1 |
| Atomaton Update | `run list` | 1 |
| Atomaton Update | `workflow run` | 1 |
| **Atomaton Manual Comment** | (all) | 13 |
| Atomaton Manual Comment | `run list` | 5 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Manual Comment | `pr view` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton PR Closed** | (all) | 7 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/4261fde0a509b008040fa5b5b5c1e3592cc1109f/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton Check** | (all) | 6 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |
| Atomaton Check | `api repos/:repo/commits/f7b28f36fe327bc4624e1b8dcf7fdd3b5db1dfc5/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Check | `pr view` | 1 |
| Atomaton Check | `run list` | 1 |
| Atomaton Check | `workflow run` | 1 |
| **Atomaton PR Entry** | (all) | 4 |
| Atomaton PR Entry | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton PR Entry | `pr view` | 1 |
| Atomaton PR Entry | `run list` | 1 |
| Atomaton PR Entry | `workflow run` | 1 |
| **Atomaton New Release** | (all) | 3 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `pr list` | 1 |
| Atomaton New Release | `workflow run` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 331 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-24 05:00 | 57 | 2030 | 361 | Atomaton Validate PR: 403, Atomaton Runner: 1193, Atomaton Check: 55, Atomaton Update: 18, Atomaton Deploy Entry: 1, Atomaton Manual Comment: 82, Atomaton New Release: 3, Atomaton Patrol: 248, Atomaton PR Closed: 9, Atomaton Deploy: 18 |
| 2026-12-24 06:00 | 11 | 174 | 15 | Atomaton Validate PR: 20, Atomaton PR Closed: 7, Atomaton New Release: 2, Atomaton Check: 8, Atomaton Deploy Entry: 1, Atomaton Deploy: 4, Atomaton PR Entry: 6, Atomaton Patrol: 126 |
| 2026-12-24 07:00 | 3 | 89 | 12 | Atomaton New Release: 2, Atomaton Patrol: 87 |
| 2026-12-24 08:00 | 11 | 204 | 20 | Atomaton Patrol: 113, Atomaton Update: 17, Atomaton Validate PR: 52, Atomaton Deploy Entry: 1, Atomaton New Release: 3, Atomaton PR Closed: 7, Atomaton Deploy: 4, Atomaton Check: 7 |
| 2026-12-24 09:00 | 16 | 246 | 27 | Atomaton New Release: 3, Atomaton Update: 18, Atomaton Validate PR: 80, Atomaton Deploy Entry: 1, Atomaton Patrol: 116, Atomaton PR Closed: 7, Atomaton Check: 13, Atomaton Deploy: 4, Atomaton PR Entry: 4 |
| 2026-12-24 10:00 | 13 | 243 | 30 | Atomaton Patrol: 85, Atomaton Deploy Entry: 0, Atomaton New Release: 3, Atomaton Validate PR: 120, Atomaton Update: 15, Atomaton PR Closed: 7, Atomaton Manual Comment: 13 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51553384633#1** |  |  | 4 | 0 |  |  |
| 51553384633 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/6d0c597a0dfc412dfc562f4c883e2945e9365b2b...e56b98bff804d9ed81878f04f039e52b2328eb75` | 1 |  |  |  |
| 51553384633 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 51553384633 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51553384633 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| **51556939710#1** |  |  | 51 | 8 | 24 | 0 |
| 51556939710 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51556939710 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 51556939710 | Atomaton Patrol / patrol | `api graphql` | 4 |  |  |  |
| 51556939710 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51556939710 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51556939710 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51556939710 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51556939710 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51556939710 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51556939710 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 13 |  |  |  |
| 51556939710 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51556939710 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51556939710 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51556939710 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51559971731#1** |  |  | 0 | 0 |  |  |
| **51559985188#1** |  |  | 4 | 0 |  |  |
| 51559985188 | Atomaton PR Entry / hand-off | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51559985188 | Atomaton PR Entry / hand-off | `pr view` | 1 |  |  |  |
| 51559985188 | Atomaton PR Entry / hand-off | `run list` | 1 |  |  |  |
| 51559985188 | Atomaton PR Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51560022356#1** |  |  | 9 | 1 |  |  |
| 51560022356 | Atomaton Validate PR / validate | `api repos/:repo/commits/f7b28f36fe327bc4624e1b8dcf7fdd3b5db1dfc5/check-runs` | 2 |  |  |  |
| 51560022356 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51560022356 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51560022356 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51560022356 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51560022356 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51560022356 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51560022356 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51560165516#1** |  |  | 6 | 0 |  |  |
| 51560165516 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51560165516 | Atomaton Check / signal-validation | `api repos/:repo/commits/f7b28f36fe327bc4624e1b8dcf7fdd3b5db1dfc5/check-runs` | 1 |  |  |  |
| 51560165516 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51560165516 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51560165516 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51560165516 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51560656693#1** |  |  | 18 | 3 |  |  |
| 51560656693 | Atomaton Validate PR / validate | `api repos/:repo/commits/f7b28f36fe327bc4624e1b8dcf7fdd3b5db1dfc5/check-runs` | 3 |  |  |  |
| 51560656693 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 51560656693 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51560656693 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51560656693 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 2 |  |  |  |
| 51560656693 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51560656693 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51560656693 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51560656693 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51560656693 | Atomaton Validate PR / validate | `label create` | 1 |  |  |  |
| **51562238237#1** |  |  | 3 | 0 |  |  |
| 51562238237 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51562238237 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 51562238237 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **51562317083#1** |  |  | 0 | 0 |  |  |
| **51562273946#1** |  |  | 15 | 0 |  |  |
| 51562273946 | Atomaton Update / update | `pr list` | 2 |  |  |  |
| 51562273946 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 51562273946 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 51562273946 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 51562273946 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51562273946 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51562273946 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51562273946 | Atomaton Update / update | `api repos/:repo/statuses/4261fde0a509b008040fa5b5b5c1e3592cc1109f` | 1 |  |  |  |
| 51562273946 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 51562273946 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 51562273946 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 51562273946 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 51562273946 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **51562326315#1** |  |  | 18 | 1 |  |  |
| 51562326315 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51562326315 | Atomaton Validate PR / machinery | `api repos/:repo/compare/e56b98bff804d9ed81878f04f039e52b2328eb75...4261fde0a509b008040fa5b5b5c1e3592cc1109f` | 1 |  |  |  |
| 51562326315 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51562326315 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51562326315 | Atomaton Validate PR / validate | `api repos/:repo/commits/4261fde0a509b008040fa5b5b5c1e3592cc1109f/check-runs` | 2 |  |  |  |
| 51562326315 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51562326315 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51562326315 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51562326315 | Atomaton Validate PR / validate | `api repos/:repo/compare/e56b98bff804d9ed81878f04f039e52b2328eb75...4261fde0a509b008040fa5b5b5c1e3592cc1109f` | 1 |  |  |  |
| 51562326315 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51562326315 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51562326315 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51562326315 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51562399636#1** |  |  | 85 | 13 | 34 | 10 |
| 51562399636 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51562399636 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 16 |  |  |  |
| 51562399636 | Atomaton Patrol / patrol | `run list` | 6 |  |  |  |
| 51562399636 | Atomaton Patrol / patrol | `api graphql` | 5 |  |  |  |
| 51562399636 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 51562399636 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51562399636 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51562399636 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51562399636 | Atomaton Patrol / patrol | `pr view` | 2 |  |  |  |
| 51562399636 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51562399636 | Atomaton Patrol / patrol | `api repos/:repo/commits/4261fde0a509b008040fa5b5b5c1e3592cc1109f/check-runs` | 1 |  |  |  |
| 51562399636 | Atomaton Patrol / patrol | `api repos/:repo/commits/f7b28f36fe327bc4624e1b8dcf7fdd3b5db1dfc5/check-runs` | 1 |  |  |  |
| 51562399636 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 51562399636 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 17 |  |  |  |
| 51562399636 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51562399636 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51562399636 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51562399636 | Atomaton Patrol / dashboard | `api graphql` | 13 |  |  |  |
| 51562399636 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51563155398#1** |  |  | 31 | 3 |  |  |
| 51563155398 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51563155398 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51563155398 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51563155398 | Atomaton Validate PR / validate | `api repos/:repo/commits/4261fde0a509b008040fa5b5b5c1e3592cc1109f/check-runs` | 2 |  |  |  |
| 51563155398 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / validate | `api repos/:repo/commits/4261fde0a509b008040fa5b5b5c1e3592cc1109f/statuses` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / validate | `api repos/:repo/compare/e56b98bff804d9ed81878f04f039e52b2328eb75...4261fde0a509b008040fa5b5b5c1e3592cc1109f` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / auto-merge | `pr view` | 3 |  |  |  |
| 51563155398 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/4261fde0a509b008040fa5b5b5c1e3592cc1109f/check-runs` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/4261fde0a509b008040fa5b5b5c1e3592cc1109f/statuses` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...4261fde0a509b008040fa5b5b5c1e3592cc1109f` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51563155398 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| **51563313691#1** |  |  | 9 | 1 |  |  |
| 51563313691 | Atomaton Validate PR / validate | `api repos/:repo/commits/8415e72ba444db3505a8d76395c8728c120a1d5f/check-runs` | 2 |  |  |  |
| 51563313691 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51563313691 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51563313691 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51563313691 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51563313691 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51563313691 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51563313691 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51563611606#1** |  |  | 7 | 0 |  |  |
| 51563611606 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51563611606 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51563611606 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/4261fde0a509b008040fa5b5b5c1e3592cc1109f/check-runs` | 1 |  |  |  |
| 51563611606 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51563611606 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51563611606 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 51563611606 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| **51564574530#1** |  |  | 13 | 1 |  |  |
| 51564574530 | Atomaton Validate PR / validate | `api repos/:repo/commits/2009443e4d7f05bdbadcb091bd0fc4a55fd8286e/check-runs` | 2 |  |  |  |
| 51564574530 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51564574530 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51564574530 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51564574530 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51564574530 | Atomaton Validate PR / validate | `api repos/:repo/compare/e56b98bff804d9ed81878f04f039e52b2328eb75...2009443e4d7f05bdbadcb091bd0fc4a55fd8286e` | 1 |  |  |  |
| 51564574530 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51564574530 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51564574530 | Atomaton Validate PR / validate | `release download` | 1 |  |  |  |
| 51564574530 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51564574530 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51564696318#1** |  |  | 10 | 1 |  |  |
| 51564696318 | Atomaton Validate PR / validate | `api repos/:repo/commits/2009443e4d7f05bdbadcb091bd0fc4a55fd8286e/check-runs` | 2 |  |  |  |
| 51564696318 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51564696318 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51564696318 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51564696318 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51564696318 | Atomaton Validate PR / validate | `api repos/:repo/compare/e56b98bff804d9ed81878f04f039e52b2328eb75...2009443e4d7f05bdbadcb091bd0fc4a55fd8286e` | 1 |  |  |  |
| 51564696318 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51564696318 | Atomaton Validate PR / validate | `release download` | 1 |  |  |  |
| **51565323187#1** |  |  | 21 | 3 |  |  |
| 51565323187 | Atomaton Validate PR / validate | `pr view` | 4 |  |  |  |
| 51565323187 | Atomaton Validate PR / validate | `api repos/:repo/commits/2009443e4d7f05bdbadcb091bd0fc4a55fd8286e/check-runs` | 3 |  |  |  |
| 51565323187 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 51565323187 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51565323187 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 2 |  |  |  |
| 51565323187 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51565323187 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51565323187 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51565323187 | Atomaton Validate PR / validate | `api repos/:repo/compare/e56b98bff804d9ed81878f04f039e52b2328eb75...2009443e4d7f05bdbadcb091bd0fc4a55fd8286e` | 1 |  |  |  |
| 51565323187 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51565323187 | Atomaton Validate PR / validate | `label create` | 1 |  |  |  |
| 51565323187 | Atomaton Validate PR / validate | `release download` | 1 |  |  |  |
| **51565799513#1** |  |  | 13 | 1 |  |  |
| 51565799513 | Atomaton Manual Comment / parse | `run list` | 5 |  |  |  |
| 51565799513 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51565799513 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51565799513 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51565799513 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 51565799513 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51565799513 | Atomaton Manual Comment / parse | `pr view` | 1 |  |  |  |
| 51565799513 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |  |  |
| **51565853259#1** |  |  | 18 | 6 |  |  |
| 51565853259 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51565853259 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 51565853259 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51565853259 | Atomaton Validate PR / validate | `api repos/:repo/commits/2009443e4d7f05bdbadcb091bd0fc4a55fd8286e/check-runs` | 2 |  |  |  |
| 51565853259 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51565853259 | Atomaton Validate PR / validate | `api repos/:repo/compare/e56b98bff804d9ed81878f04f039e52b2328eb75...2009443e4d7f05bdbadcb091bd0fc4a55fd8286e` | 1 |  |  |  |
| 51565853259 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51565853259 | Atomaton Validate PR / validate | `release download` | 1 |  |  |  |
| 51565853259 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
