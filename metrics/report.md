# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-23.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 146 | 0.7% | 34 | 726 | 7 | 6.8 |
| Last 30 days | 563 | 3.6% | 85 | 1,714 | 9 | 8.0 |
| Last year | 565 | 3.5% | 85 | 1,714 | 9 | 8.0 |
| All time | 565 | 3.5% | 85 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 545 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

66 sessions.

**Ran to an end without a report:** 7 of 66 sessions whose last run the core recorded as `completed` — 10.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**45,859,786 tokens** over 91 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92% of that prompt was served from cache**, over the 89 of 91 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 269,218 | 822,834 | 4,624,979 | 4,624,979 | 45,859,786 |
| messages per session | 37 | 137 | 268 | 268 | 3,629 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 24 | 36.4% |
| `atomaton` | 19 | 28.8% |
| `engineer` | 18 | 27.3% |
| `architect` | 4 | 6.1% |
| `designer` | 1 | 1.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 467 | 13 | 12 | 2.8% |
| `read` | 297 | 10 | 4 | 3.4% |
| `grep` | 153 | 7 | 1 | 4.6% |
| `edit` | 85 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 52 | 0 | 0 | 0% |
| `create_pr` | 51 | 12 | 0 | 23.5% |
| `commit_and_push` | 50 | 0 | 0 | 0% |
| `fetch` | 37 | 3 | 0 | 8.1% |
| `merge_pr` | 30 | 0 | 0 | 0% |
| `load_skill` | 26 | 0 | 0 | 0% |
| `request_close_issue` | 19 | 2 | 0 | 10.5% |
| `get_pr` | 14 | 0 | 0 | 0% |
| `get_issue` | 13 | 0 | 0 | 0% |
| `merge_base_into_branch` | 11 | 0 | 1 | 0% |
| `write` | 11 | 0 | 0 | 0% |
| `create_sub_issue` | 10 | 1 | 0 | 10% |
| `delegate_large` | 10 | 0 | 0 | 0% |
| `glob` | 9 | 1 | 0 | 11.1% |
| `update_pr` | 9 | 1 | 0 | 11.1% |
| `get_pr_diff` | 8 | 0 | 0 | 0% |
| `get_check_runs` | 7 | 0 | 0 | 0% |
| `list` | 7 | 0 | 0 | 0% |
| `delegate_readonly` | 5 | 0 | 1 | 0% |
| `search_code` | 5 | 0 | 0 | 0% |
| `get_issue_comments` | 4 | 0 | 0 | 0% |
| `list_prs` | 4 | 0 | 0 | 0% |
| `get_workflow_run` | 3 | 0 | 0 | 0% |
| `launch_sub_agent` | 3 | 0 | 0 | 0% |
| `read_public_thread` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 1 | 0 | 33.3% |
| `delegate` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `get_job_log` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `get_branch` | 1 | 0 | 0 | 0% |
| `get_pr_reviews` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 285 | 61% |
| `edit` | 90 | 19.3% |
| `open` | 42 | 9% |
| `search` | 37 | 7.9% |
| `verify` | 13 | 2.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 14 | 53.8% |
| `testing` | 7 | 26.9% |
| `object-design` | 4 | 15.4% |
| `vector-design` | 1 | 3.8% |

## Last 30 days

240 sessions.

**Ran to an end without a report:** 50 of 235 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**377,956,213 tokens** over 281 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 279 of 281 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,416,656 | 12,145,033 | 25,491,973 | 377,956,213 |
| messages per session | 70 | 229 | 519 | 632 | 24,442 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 89 | 37.1% |
| `engineer` | 73 | 30.4% |
| `atomaton` | 66 | 27.5% |
| `architect` | 7 | 2.9% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,707 | 111 | 90 | 2.4% |
| `read` | 2,402 | 24 | 16 | 1% |
| `grep` | 1,230 | 14 | 1 | 1.1% |
| `edit` | 1,003 | 45 | 0 | 4.5% |
| `fetch` | 326 | 34 | 0 | 10.4% |
| `check_merge_readiness` | 178 | 0 | 0 | 0% |
| `commit_and_push` | 178 | 9 | 0 | 5.1% |
| `get_check_runs` | 174 | 5 | 0 | 2.9% |
| `get_pr` | 169 | 0 | 2 | 0% |
| `get_issue_comments` | 160 | 0 | 0 | 0% |
| `create_pr` | 136 | 22 | 0 | 16.2% |
| `get_issue` | 133 | 0 | 0 | 0% |
| `load_skill` | 124 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 94 | 4 | 0 | 4.3% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 74 | 0 | 0 | 0% |
| `merge_pr` | 72 | 0 | 0 | 0% |
| `request_close_issue` | 71 | 6 | 0 | 8.5% |
| `write` | 50 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 47 | 1 | 0 | 2.1% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `list_prs` | 23 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 19 | 1 | 1 | 5.3% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `get_workflow_run` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_job_log` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,931 | 62.3% |
| `edit` | 623 | 13.2% |
| `search` | 613 | 13% |
| `open` | 315 | 6.7% |
| `verify` | 225 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 98 | 79% |
| `web-search` | 9 | 7.3% |
| `testing` | 7 | 5.6% |
| `object-design` | 4 | 3.2% |
| `environment` | 2 | 1.6% |
| `pipeline-setup` | 2 | 1.6% |
| `vector-design` | 1 | 0.8% |
| `writing/japanese` | 1 | 0.8% |

## Last year

241 sessions.

**Ran to an end without a report:** 50 of 236 sessions whose last run the core recorded as `completed` — 21.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**377,956,213 tokens** over 281 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 279 of 281 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,416,656 | 12,145,033 | 25,491,973 | 377,956,213 |
| messages per session | 70 | 228 | 519 | 632 | 24,596 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 89 | 36.9% |
| `engineer` | 74 | 30.7% |
| `atomaton` | 66 | 27.4% |
| `architect` | 7 | 2.9% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,763 | 112 | 93 | 2.4% |
| `read` | 2,416 | 24 | 16 | 1% |
| `grep` | 1,231 | 14 | 1 | 1.1% |
| `edit` | 1,007 | 45 | 0 | 4.5% |
| `fetch` | 326 | 34 | 0 | 10.4% |
| `commit_and_push` | 179 | 9 | 0 | 5% |
| `check_merge_readiness` | 178 | 0 | 0 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_pr` | 171 | 0 | 2 | 0% |
| `get_issue_comments` | 160 | 0 | 0 | 0% |
| `create_pr` | 137 | 22 | 0 | 16.1% |
| `get_issue` | 133 | 0 | 0 | 0% |
| `load_skill` | 126 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 94 | 4 | 0 | 4.3% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 74 | 0 | 0 | 0% |
| `merge_pr` | 72 | 0 | 0 | 0% |
| `request_close_issue` | 72 | 6 | 0 | 8.3% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 47 | 1 | 0 | 2.1% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 19 | 1 | 1 | 5.3% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `get_workflow_run` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_job_log` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,985 | 62.7% |
| `edit` | 625 | 13.1% |
| `search` | 613 | 12.9% |
| `open` | 315 | 6.6% |
| `verify` | 225 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 98 | 77.8% |
| `web-search` | 9 | 7.1% |
| `testing` | 7 | 5.6% |
| `object-design` | 4 | 3.2% |
| `environment` | 2 | 1.6% |
| `pipeline-setup` | 2 | 1.6% |
| `writing/japanese` | 2 | 1.6% |
| `delivery/pipeline-setup` | 1 | 0.8% |
| `vector-design` | 1 | 0.8% |

## All time

253 sessions.

**Ran to an end without a report:** 50 of 236 sessions whose last run the core recorded as `completed` — 21.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**377,956,213 tokens** over 281 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 279 of 281 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,416,656 | 12,145,033 | 25,491,973 | 377,956,213 |
| messages per session | 67 | 227 | 519 | 632 | 24,634 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 89 | 35.2% |
| `engineer` | 85 | 33.6% |
| `atomaton` | 67 | 26.5% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,763 | 112 | 93 | 2.4% |
| `read` | 2,416 | 24 | 16 | 1% |
| `grep` | 1,231 | 14 | 1 | 1.1% |
| `edit` | 1,007 | 45 | 0 | 4.5% |
| `fetch` | 326 | 34 | 0 | 10.4% |
| `commit_and_push` | 179 | 9 | 0 | 5% |
| `check_merge_readiness` | 178 | 0 | 0 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_pr` | 171 | 0 | 2 | 0% |
| `get_issue_comments` | 160 | 0 | 0 | 0% |
| `create_pr` | 137 | 22 | 0 | 16.1% |
| `get_issue` | 133 | 0 | 0 | 0% |
| `load_skill` | 126 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 94 | 4 | 0 | 4.3% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 74 | 0 | 0 | 0% |
| `merge_pr` | 72 | 0 | 0 | 0% |
| `request_close_issue` | 72 | 6 | 0 | 8.3% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 47 | 1 | 0 | 2.1% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 19 | 1 | 1 | 5.3% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `get_workflow_run` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_job_log` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,985 | 62.7% |
| `edit` | 625 | 13.1% |
| `search` | 613 | 12.9% |
| `open` | 315 | 6.6% |
| `verify` | 225 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 98 | 77.8% |
| `web-search` | 9 | 7.1% |
| `testing` | 7 | 5.6% |
| `object-design` | 4 | 3.2% |
| `environment` | 2 | 1.6% |
| `pipeline-setup` | 2 | 1.6% |
| `writing/japanese` | 2 | 1.6% |
| `delivery/pipeline-setup` | 1 | 0.8% |
| `vector-design` | 1 | 0.8% |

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
| **Atomaton Runner** | (all) | 683 |
| Atomaton Runner | `api graphql` | 156 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 92 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 85 |
| Atomaton Runner | `api repos/:repo/actions/artifacts/:n/zip` | 68 |
| Atomaton Runner | `run list` | 63 |
| Atomaton Runner | `pr view` | 45 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 21 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 14 |
| Atomaton Runner | `api rate_limit` | 10 |
| Atomaton Runner | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 10 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 10 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 10 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 9 |
| Atomaton Runner | `label create` | 9 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 8 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 8 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 7 |
| Atomaton Runner | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/actions/artifacts` | 5 |
| Atomaton Runner | `api repos/:repo/collaborators` | 5 |
| Atomaton Runner | `api repos/:repo/commits/87480b6d43f03215bb08c9533803ac6ce3ba2de5/check-runs` | 5 |
| Atomaton Runner | `api repos/:repo/issues/comments` | 5 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 5 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 5 |
| Atomaton Runner | `pr list` | 5 |
| Atomaton Runner | `api repos/:repo/compare/main...84471e4095ccfbcdc3b5e5c6ae7884f0da27187b` | 4 |
| Atomaton Runner | `workflow run` | 3 |
| Atomaton Runner | `api repos/:repo/compare/main...87480b6d43f03215bb08c9533803ac6ce3ba2de5` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-309` | 1 |
| **Atomaton Validate PR** | (all) | 187 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 73 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 27 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 18 |
| Atomaton Validate PR | `pr view` | 13 |
| Atomaton Validate PR | `run list` | 12 |
| Atomaton Validate PR | `api graphql` | 8 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 6 |
| Atomaton Validate PR | `workflow run` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/compare/f39b8a4a9757c2a5aff29d98600d939a725450af...e19ec7c088cf9b8863fd93d16e180983981da433` | 2 |
| Atomaton Validate PR | `issue comment` | 2 |
| Atomaton Validate PR | `workflow view` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/87480b6d43f03215bb08c9533803ac6ce3ba2de5/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/b7cb9ffd5be9508140db0fd7bf1f38b23043bf26/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Validate PR | `label create` | 1 |
| Atomaton Validate PR | `release download` | 1 |
| **Atomaton Manual Comment** | (all) | 159 |
| Atomaton Manual Comment | `api graphql` | 40 |
| Atomaton Manual Comment | `run list` | 22 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 21 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 19 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 14 |
| Atomaton Manual Comment | `api repos/:repo/actions/artifacts/:n/zip` | 11 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n` | 3 |
| Atomaton Manual Comment | `workflow run` | 3 |
| Atomaton Manual Comment | `api rate_limit` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Manual Comment | `label create` | 2 |
| Atomaton Manual Comment | `pr list` | 2 |
| Atomaton Manual Comment | `pr view` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/artifacts` | 1 |
| Atomaton Manual Comment | `api repos/:repo/collaborators` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-297` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-299` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/refs/heads/atomaton/issue-299` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments` | 1 |
| Atomaton Manual Comment | `issue comment` | 1 |
| **Atomaton Patrol** | (all) | 101 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 35 |
| Atomaton Patrol | `api graphql` | 11 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 11 |
| Atomaton Patrol | `run list` | 9 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `api rate_limit` | 6 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Patrol | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton Patrol | `label create` | 2 |
| Atomaton Patrol | `pr view` | 2 |
| Atomaton Patrol | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/87480b6d43f03215bb08c9533803ac6ce3ba2de5/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| **Atomaton Run Watch** | (all) | 90 |
| Atomaton Run Watch | `run list` | 28 |
| Atomaton Run Watch | `api repos/:repo/issues/:n` | 16 |
| Atomaton Run Watch | `api graphql` | 12 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/comments` | 11 |
| Atomaton Run Watch | `api rate_limit` | 8 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels` | 3 |
| Atomaton Run Watch | `label create` | 3 |
| Atomaton Run Watch | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Run Watch | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton Run Watch | `pr view` | 2 |
| Atomaton Run Watch | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 1 |
| Atomaton Run Watch | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| **Atomaton Sub-Issue Closed** | (all) | 39 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/comments` | 17 |
| Atomaton Sub-Issue Closed | `api graphql` | 14 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n` | 4 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues` | 2 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Sub-Issue Closed | `pr list` | 1 |
| **Atomaton PR Closed** | (all) | 8 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 2 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton Deploy** | (all) | 7 |
| Atomaton Deploy | `api repos/:repo/git/matching-refs/tags` | 4 |
| Atomaton Deploy | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton Deploy | `api repos/:repo/compare/f39b8a4a9757c2a5aff29d98600d939a725450af...72e0056397f091f477f70a920a8d91c354124916` | 1 |
| **Atomaton Check** | (all) | 6 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Check | `api repos/:repo/releases/latest` | 3 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |
| **Atomaton Deploy Entry** | (all) | 1 |
| Atomaton Deploy Entry | `workflow run` | 1 |
| **Atomaton Release** | (all) | 0 |

Total: 1283 calls.

### By hour

| hour (UTC) | runs | calls | by workflow |
| --- | --- | --- | --- |
| 2026-12-22 21:00 | 3 | 112 | Atomaton Patrol: 110, Atomaton New Release: 2 |
| 2026-12-22 22:00 | 7 | 553 | Atomaton Patrol: 126, Atomaton Validate PR: 231, Atomaton Check: 1, Atomaton New Release: 3, Atomaton Update: 192, Atomaton Deploy Entry: 0 |
| 2026-12-22 23:00 | 3 | 138 | Atomaton Patrol: 136, Atomaton New Release: 2 |
| 2026-12-23 00:00 | 3 | 138 | Atomaton Patrol: 136, Atomaton New Release: 2 |
| 2026-12-23 01:00 | 10 | 394 | Atomaton Run Watch: 25, Atomaton Validate PR: 29, Atomaton PR Closed: 8, Atomaton Deploy: 4, Atomaton Deploy Entry: 1, Atomaton Patrol: 136, Atomaton Manual Comment: 18, Atomaton New Release: 2, Atomaton Runner: 171 |
| 2026-12-23 02:00 | 26 | 1027 | Atomaton Validate PR: 158, Atomaton Check: 6, Atomaton Runner: 512, Atomaton Manual Comment: 141, Atomaton Sub-Issue Closed: 39, Atomaton Patrol: 101, Atomaton Run Watch: 65, Atomaton New Release: 2, Atomaton Deploy: 3, Atomaton Release: 0 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | core.used Δ |
| --- | --- | --- | --- | --- |
| **51225323048#1** |  |  | 17 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api graphql` | 3 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 3 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 2 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api repos/:repo/git/matching-refs/heads/atomaton/issue-299` | 1 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api repos/:repo/git/refs/heads/atomaton/issue-299` | 1 |  |
| 51225323048 | Atomaton Manual Comment / parse | `issue comment` | 1 |  |
| 51225323048 | Atomaton Manual Comment / parse | `pr list` | 1 |  |
| 51225323048 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |
| **51225326481#1** |  |  | 2 |  |
| 51225326481 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51225326481 | Atomaton New Release / notify | `issue list` | 1 |  |
| **51225586917#1** |  |  | 39 |  |
| 51225586917 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |
| 51225586917 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |
| 51225586917 | Atomaton Sub-Issue Closed / stop-run | `api graphql` | 3 |  |
| 51225586917 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51225586917 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n` | 1 |  |
| 51225586917 | Atomaton Sub-Issue Closed / stop-run | `pr list` | 1 |  |
| 51225586917 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n` | 1 |  |
| 51225586917 | Atomaton Sub-Issue Closed / check | `api graphql` | 1 |  |
| 51225586917 | Atomaton Sub-Issue Closed / dashboard | `api graphql` | 10 |  |
| 51225586917 | Atomaton Sub-Issue Closed / prune | `api repos/:repo/issues/:n/comments` | 14 |  |
| 51225586917 | Atomaton Sub-Issue Closed / prune | `api repos/:repo/issues` | 2 |  |
| **51225629418#1** |  |  | 2 |  |
| 51225629418 | Atomaton Check / checks-w1 | `api repos/:repo/releases/latest` | 1 |  |
| 51225629418 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |
| **51225542130#1** |  |  | 25 | 8 |
| 51225542130 | Atomaton Run Watch / watch | `run list` | 8 |  |
| 51225542130 | Atomaton Run Watch / watch | `api graphql` | 4 |  |
| 51225542130 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n` | 4 |  |
| 51225542130 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51225542130 | Atomaton Run Watch / watch | `api rate_limit` | 2 |  |
| 51225542130 | Atomaton Run Watch / watch | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51225542130 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51225542130 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |
| 51225542130 | Atomaton Run Watch / watch | `label create` | 1 |  |
| **51225602515#1** |  |  | 16 | 0 |
| 51225602515 | Atomaton Run Watch / watch | `api graphql` | 4 |  |
| 51225602515 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n` | 4 |  |
| 51225602515 | Atomaton Run Watch / watch | `run list` | 4 |  |
| 51225602515 | Atomaton Run Watch / watch | `api rate_limit` | 2 |  |
| 51225602515 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/comments` | 2 |  |
| **51225617923#1** |  |  | 63 | 7 |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 21 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 8 |  |
| 51225617923 | Atomaton Patrol / patrol | `api graphql` | 6 |  |
| 51225617923 | Atomaton Patrol / patrol | `run list` | 5 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51225617923 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 2 |  |
| 51225617923 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51225617923 | Atomaton Patrol / patrol | `label create` | 2 |  |
| 51225617923 | Atomaton Patrol / patrol | `pr view` | 2 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 1 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/commits/87480b6d43f03215bb08c9533803ac6ce3ba2de5/check-runs` | 1 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |
| **51225794121#1** |  |  | 16 |  |
| 51225794121 | Atomaton Manual Comment / parse | `run list` | 5 |  |
| 51225794121 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 3 |  |
| 51225794121 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |
| 51225794121 | Atomaton Manual Comment / parse | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |
| 51225794121 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |
| 51225794121 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |
| 51225794121 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51225794121 | Atomaton Manual Comment / parse | `pr view` | 1 |  |
| 51225794121 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |
| **51226651718#1** |  |  | 17 |  |
| 51226651718 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |
| 51226651718 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |
| 51226651718 | Atomaton Validate PR / validate | `pr view` | 2 |  |
| 51226651718 | Atomaton Validate PR / validate | `api graphql` | 1 |  |
| 51226651718 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51226651718 | Atomaton Validate PR / validate | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 1 |  |
| 51226651718 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |
| 51226651718 | Atomaton Validate PR / validate | `workflow run` | 1 |  |
| **51226697883#1** |  |  | 24 | 3 |
| 51226697883 | Atomaton Run Watch / watch | `run list` | 8 |  |
| 51226697883 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n` | 4 |  |
| 51226697883 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51226697883 | Atomaton Run Watch / watch | `api graphql` | 2 |  |
| 51226697883 | Atomaton Run Watch / watch | `api rate_limit` | 2 |  |
| 51226697883 | Atomaton Run Watch / watch | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 1 |  |
| 51226697883 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51226697883 | Atomaton Run Watch / watch | `api repos/:repo/rules/branches/main` | 1 |  |
| 51226697883 | Atomaton Run Watch / watch | `label create` | 1 |  |
| 51226697883 | Atomaton Run Watch / watch | `pr view` | 1 |  |
| **51227459900#1** |  |  | 3 |  |
| 51227459900 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| 51227459900 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |
| 51227459900 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| **51227112558#1** |  |  | 145 | 72 |
| 51227112558 | Atomaton Runner / run | `api graphql` | 29 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/actions/artifacts/:n/zip` | 23 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 17 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 16 |  |
| 51227112558 | Atomaton Runner / run | `pr view` | 12 |  |
| 51227112558 | Atomaton Runner / run | `run list` | 12 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 6 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 6 |  |
| 51227112558 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/compare/main...84471e4095ccfbcdc3b5e5c6ae7884f0da27187b` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/actions/artifacts` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/issues/comments` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51227112558 | Atomaton Runner / run | `label create` | 1 |  |
| 51227112558 | Atomaton Runner / run | `pr list` | 1 |  |
| **51227321142#1** |  |  | 133 | 95 |
| 51227321142 | Atomaton Runner / run | `api graphql` | 30 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 22 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 19 |  |
| 51227321142 | Atomaton Runner / run | `run list` | 12 |  |
| 51227321142 | Atomaton Runner / run | `pr view` | 11 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/commits/87480b6d43f03215bb08c9533803ac6ce3ba2de5/check-runs` | 5 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |
| 51227321142 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/compare/main...87480b6d43f03215bb08c9533803ac6ce3ba2de5` | 2 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51227321142 | Atomaton Runner / run | `label create` | 2 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/actions/artifacts` | 1 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/issues/comments` | 1 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51227321142 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51227321142 | Atomaton Runner / run | `pr list` | 1 |  |
| 51227321142 | Atomaton Runner / run | `workflow run` | 1 |  |
| **51227477487#1** |  |  | 101 | 47 |
| 51227477487 | Atomaton Runner / run | `api graphql` | 38 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 15 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 15 |  |
| 51227477487 | Atomaton Runner / run | `run list` | 12 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |
| 51227477487 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51227477487 | Atomaton Runner / run | `label create` | 2 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/actions/artifacts` | 1 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-309` | 1 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/issues/comments` | 1 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51227477487 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51227477487 | Atomaton Runner / run | `pr list` | 1 |  |
| **51228347391#1** |  |  | 0 |  |
| **51228531352#1** |  |  | 35 |  |
| 51228531352 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 14 |  |
| 51228531352 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |
| 51228531352 | Atomaton Validate PR / validate | `run list` | 4 |  |
| 51228531352 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 2 |  |
| 51228531352 | Atomaton Validate PR / validate | `pr view` | 2 |  |
| 51228531352 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51228531352 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |
| 51228531352 | Atomaton Validate PR / validate | `api repos/:repo/commits/b7cb9ffd5be9508140db0fd7bf1f38b23043bf26/check-runs` | 1 |  |
| 51228531352 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |
| 51228531352 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |
| 51228531352 | Atomaton Validate PR / validate | `issue comment` | 1 |  |
| 51228531352 | Atomaton Validate PR / validate | `workflow run` | 1 |  |
| 51228531352 | Atomaton Validate PR / validate | `workflow view` | 1 |  |
| **51228827174#1** |  |  | 2 |  |
| 51228827174 | Atomaton Check / checks-w1 | `api repos/:repo/releases/latest` | 1 |  |
| 51228827174 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |
| **51229469813#1** |  |  | 38 | 0 |
| 51229469813 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 14 |  |
| 51229469813 | Atomaton Patrol / patrol | `api graphql` | 5 |  |
| 51229469813 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51229469813 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51229469813 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51229469813 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 3 |  |
| 51229469813 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51229469813 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51229469813 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| **51230264754#1** |  |  | 0 |  |
| **51230369071#1** |  |  | 0 |  |
