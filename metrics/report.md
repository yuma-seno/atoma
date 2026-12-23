# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-23.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 135 | 0.7% | 34 | 726 | 8 | 6.8 |
| Last 30 days | 561 | 3.4% | 85 | 1,714 | 9 | 8.0 |
| Last year | 568 | 3.5% | 85 | 1,714 | 9 | 8.0 |
| All time | 568 | 3.5% | 85 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 548 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

54 sessions.

**Ran to an end without a report:** 5 of 54 sessions whose last run the core recorded as `completed` — 9.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**43,708,269 tokens** over 83 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.2% of that prompt was served from cache**, over the 81 of 83 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 282,217 | 1,049,682 | 4,624,979 | 4,624,979 | 43,708,269 |
| messages per session | 40 | 139 | 268 | 268 | 3,301 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 18 | 33.3% |
| `reviewer` | 18 | 33.3% |
| `engineer` | 14 | 25.9% |
| `architect` | 4 | 7.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 412 | 13 | 10 | 3.2% |
| `read` | 266 | 9 | 3 | 3.4% |
| `grep` | 146 | 8 | 1 | 5.5% |
| `edit` | 84 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 48 | 0 | 0 | 0% |
| `commit_and_push` | 45 | 0 | 0 | 0% |
| `create_pr` | 43 | 9 | 0 | 20.9% |
| `fetch` | 37 | 3 | 0 | 8.1% |
| `load_skill` | 25 | 0 | 0 | 0% |
| `merge_pr` | 25 | 0 | 0 | 0% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 2 | 0 | 14.3% |
| `get_issue` | 13 | 0 | 0 | 0% |
| `merge_base_into_branch` | 12 | 0 | 1 | 0% |
| `create_sub_issue` | 10 | 1 | 0 | 10% |
| `delegate_large` | 10 | 0 | 0 | 0% |
| `glob` | 9 | 1 | 0 | 11.1% |
| `update_pr` | 9 | 1 | 0 | 11.1% |
| `get_pr_diff` | 8 | 0 | 0 | 0% |
| `get_check_runs` | 7 | 0 | 0 | 0% |
| `list` | 6 | 0 | 0 | 0% |
| `search_code` | 5 | 0 | 0 | 0% |
| `delegate_readonly` | 4 | 0 | 1 | 0% |
| `get_issue_comments` | 4 | 0 | 0 | 0% |
| `get_workflow_run` | 4 | 0 | 0 | 0% |
| `list_prs` | 4 | 0 | 0 | 0% |
| `get_job_log` | 3 | 0 | 0 | 0% |
| `launch_sub_agent` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `read_public_thread` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 1 | 0 | 33.3% |
| `write` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `get_branch` | 1 | 0 | 0 | 0% |
| `get_pr_reviews` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 238 | 57.8% |
| `edit` | 84 | 20.4% |
| `open` | 41 | 10% |
| `search` | 37 | 9% |
| `verify` | 12 | 2.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 14 | 56% |
| `testing` | 7 | 28% |
| `object-design` | 4 | 16% |

## Last 30 days

237 sessions.

**Ran to an end without a report:** 49 of 232 sessions whose last run the core recorded as `completed` — 21.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**376,756,308 tokens** over 279 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 277 of 279 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,448,809 | 12,145,033 | 25,491,973 | 376,756,308 |
| messages per session | 70 | 229 | 519 | 632 | 24,154 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 88 | 37.1% |
| `engineer` | 72 | 30.4% |
| `atomaton` | 65 | 27.4% |
| `architect` | 7 | 3% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,595 | 109 | 90 | 2.4% |
| `read` | 2,380 | 26 | 16 | 1.1% |
| `grep` | 1,224 | 15 | 1 | 1.2% |
| `edit` | 991 | 45 | 0 | 4.5% |
| `fetch` | 324 | 34 | 0 | 10.5% |
| `check_merge_readiness` | 179 | 0 | 0 | 0% |
| `commit_and_push` | 177 | 9 | 0 | 5.1% |
| `get_check_runs` | 174 | 5 | 0 | 2.9% |
| `get_pr` | 169 | 0 | 2 | 0% |
| `get_issue_comments` | 159 | 0 | 0 | 0% |
| `create_pr` | 135 | 22 | 0 | 16.3% |
| `get_issue` | 132 | 0 | 0 | 0% |
| `load_skill` | 122 | 0 | 0 | 0% |
| `list` | 101 | 1 | 0 | 1% |
| `get_pr_diff` | 95 | 4 | 0 | 4.2% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 80 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 70 | 6 | 0 | 8.6% |
| `write` | 48 | 0 | 0 | 0% |
| `list_pr_review_comments` | 47 | 0 | 0 | 0% |
| `update_pr` | 47 | 1 | 0 | 2.1% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 38 | 0 | 0 | 0% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `list_prs` | 23 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 20 | 1 | 1 | 5% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `get_workflow_run` | 4 | 0 | 0 | 0% |
| `get_job_log` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,868 | 62.4% |
| `edit` | 620 | 13.5% |
| `search` | 584 | 12.7% |
| `open` | 299 | 6.5% |
| `verify` | 224 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 97 | 79.5% |
| `web-search` | 9 | 7.4% |
| `testing` | 7 | 5.7% |
| `object-design` | 4 | 3.3% |
| `environment` | 2 | 1.6% |
| `pipeline-setup` | 2 | 1.6% |
| `vector-design` | 1 | 0.8% |

## Last year

241 sessions.

**Ran to an end without a report:** 50 of 236 sessions whose last run the core recorded as `completed` — 21.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**377,956,213 tokens** over 281 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 279 of 281 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,416,656 | 12,145,033 | 25,491,973 | 377,956,213 |
| messages per session | 70 | 229 | 519 | 632 | 24,666 |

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
| `read` | 2,430 | 26 | 16 | 1.1% |
| `grep` | 1,234 | 15 | 1 | 1.2% |
| `edit` | 1,007 | 45 | 0 | 4.5% |
| `fetch` | 326 | 34 | 0 | 10.4% |
| `check_merge_readiness` | 180 | 0 | 0 | 0% |
| `commit_and_push` | 179 | 9 | 0 | 5% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_pr` | 172 | 0 | 2 | 0% |
| `get_issue_comments` | 160 | 0 | 0 | 0% |
| `create_pr` | 137 | 22 | 0 | 16.1% |
| `get_issue` | 133 | 0 | 0 | 0% |
| `load_skill` | 126 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 96 | 4 | 0 | 4.2% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 74 | 0 | 0 | 0% |
| `merge_pr` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 72 | 6 | 0 | 8.3% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 47 | 1 | 0 | 2.1% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 20 | 1 | 1 | 5% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `get_workflow_run` | 4 | 0 | 0 | 0% |
| `get_job_log` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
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
| messages per session | 68 | 228 | 519 | 632 | 24,704 |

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
| `read` | 2,430 | 26 | 16 | 1.1% |
| `grep` | 1,234 | 15 | 1 | 1.2% |
| `edit` | 1,007 | 45 | 0 | 4.5% |
| `fetch` | 326 | 34 | 0 | 10.4% |
| `check_merge_readiness` | 180 | 0 | 0 | 0% |
| `commit_and_push` | 179 | 9 | 0 | 5% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_pr` | 172 | 0 | 2 | 0% |
| `get_issue_comments` | 160 | 0 | 0 | 0% |
| `create_pr` | 137 | 22 | 0 | 16.1% |
| `get_issue` | 133 | 0 | 0 | 0% |
| `load_skill` | 126 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 96 | 4 | 0 | 4.2% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 74 | 0 | 0 | 0% |
| `merge_pr` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 72 | 6 | 0 | 8.3% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 47 | 1 | 0 | 2.1% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 20 | 1 | 1 | 5% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `get_workflow_run` | 4 | 0 | 0 | 0% |
| `get_job_log` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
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
| **Atomaton Validate PR** | (all) | 77 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 34 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 12 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 8 |
| Atomaton Validate PR | `pr view` | 5 |
| Atomaton Validate PR | `api graphql` | 4 |
| Atomaton Validate PR | `run list` | 4 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton Validate PR | `workflow run` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/576afc371866d1e4f93c0a6890912769b07c630e/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/compare/c9781375de81d8f95d155d6017e26182431d8c42...d9cdf1ffac91eac67416fafb7a0707cf6523f80e` | 1 |
| Atomaton Validate PR | `release download` | 1 |
| **Atomaton Patrol** | (all) | 72 |
| Atomaton Patrol | `api graphql` | 16 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 13 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 3 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 3 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `pr view` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/compare/main...d9cdf1ffac91eac67416fafb7a0707cf6523f80e` | 1 |
| Atomaton Patrol | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Patrol | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton Run Watch** | (all) | 25 |
| Atomaton Run Watch | `run list` | 8 |
| Atomaton Run Watch | `api repos/:repo/issues/:n` | 4 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Run Watch | `api graphql` | 2 |
| Atomaton Run Watch | `api rate_limit` | 2 |
| Atomaton Run Watch | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Run Watch | `api repos/:repo/rules/branches/main` | 1 |
| Atomaton Run Watch | `label create` | 1 |
| Atomaton Run Watch | `pr view` | 1 |
| **Atomaton Manual Comment** | (all) | 16 |
| Atomaton Manual Comment | `run list` | 5 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 3 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Manual Comment | `pr view` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 192 calls.

### By hour

| hour (UTC) | runs | calls | by workflow |
| --- | --- | --- | --- |
| 2026-12-23 09:00 | 3 | 126 | Atomaton New Release: 2, Atomaton Patrol: 124 |
| 2026-12-23 10:00 | 3 | 119 | Atomaton New Release: 2, Atomaton Patrol: 117 |
| 2026-12-23 11:00 | 10 | 222 | Atomaton Deploy Entry: 1, Atomaton Validate PR: 53, Atomaton Update: 17, Atomaton New Release: 3, Atomaton Patrol: 135, Atomaton PR Closed: 8, Atomaton Deploy: 4, Atomaton Check: 1 |
| 2026-12-23 12:00 | 3 | 119 | Atomaton New Release: 2, Atomaton Patrol: 117 |
| 2026-12-23 13:00 | 3 | 119 | Atomaton New Release: 2, Atomaton Patrol: 117 |
| 2026-12-23 14:00 | 7 | 139 | Atomaton New Release: 2, Atomaton Patrol: 19, Atomaton Manual Comment: 16, Atomaton Validate PR: 77, Atomaton Run Watch: 25 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | core.used Δ |
| --- | --- | --- | --- | --- |
| **51316975055#1** |  |  | 53 |  |
| 51316975055 | Atomaton Validate PR / machinery | `release download` | 2 |  |
| 51316975055 | Atomaton Validate PR / machinery | `api repos/:repo/compare/f76bd333872549aed77c27c86c8bf6d30fa4ad0a...bb4c21bb6a96475d331ac5f8b0d134566a45cbac` | 1 |  |
| 51316975055 | Atomaton Validate PR / machinery | `pr view` | 1 |  |
| 51316975055 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 20 |  |
| 51316975055 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51316975055 | Atomaton Validate PR / validate | `pr view` | 3 |  |
| 51316975055 | Atomaton Validate PR / validate | `release download` | 3 |  |
| 51316975055 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |
| 51316975055 | Atomaton Validate PR / validate | `api repos/:repo/commits/bb4c21bb6a96475d331ac5f8b0d134566a45cbac/check-runs` | 1 |  |
| 51316975055 | Atomaton Validate PR / validate | `api repos/:repo/compare/f76bd333872549aed77c27c86c8bf6d30fa4ad0a...bb4c21bb6a96475d331ac5f8b0d134566a45cbac` | 1 |  |
| 51316975055 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |
| 51316975055 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |
| 51316975055 | Atomaton Validate PR / validate | `issue list` | 1 |  |
| 51316975055 | Atomaton Validate PR / validate | `workflow run` | 1 |  |
| 51316975055 | Atomaton Validate PR / validate | `workflow view` | 1 |  |
| 51316975055 | Atomaton Validate PR / auto-merge | `pr view` | 3 |  |
| 51316975055 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |
| 51316975055 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51316975055 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/bb4c21bb6a96475d331ac5f8b0d134566a45cbac/check-runs` | 1 |  |
| 51316975055 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/bb4c21bb6a96475d331ac5f8b0d134566a45cbac/statuses` | 1 |  |
| 51316975055 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...bb4c21bb6a96475d331ac5f8b0d134566a45cbac` | 1 |  |
| 51316975055 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51316975055 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51316975055 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |
| 51316975055 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |
| **51317069478#1** |  |  | 72 | 14 |
| 51317069478 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 4 |  |
| 51317069478 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |
| 51317069478 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |
| 51317069478 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |
| 51317069478 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 16 |  |
| 51317069478 | Atomaton Patrol / patrol | `api graphql` | 7 |  |
| 51317069478 | Atomaton Patrol / patrol | `run list` | 5 |  |
| 51317069478 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51317069478 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 4 |  |
| 51317069478 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51317069478 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 2 |  |
| 51317069478 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51317069478 | Atomaton Patrol / patrol | `pr view` | 2 |  |
| 51317069478 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51317069478 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51317069478 | Atomaton Patrol / patrol | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |  |
| 51317069478 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...d9cdf1ffac91eac67416fafb7a0707cf6523f80e` | 1 |  |
| 51317069478 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51317069478 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 1 |  |
| 51317069478 | Atomaton Patrol / dashboard | `api graphql` | 10 |  |
| 51317069478 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |
| **51317264491#1** |  |  | 1 |  |
| 51317264491 | Atomaton Check / checks-w1 | `api repos/:repo/releases/latest` | 1 |  |
| **51318248816#1** |  |  | 8 |  |
| 51318248816 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51318248816 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |
| 51318248816 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |
| 51318248816 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/bb4c21bb6a96475d331ac5f8b0d134566a45cbac/check-runs` | 1 |  |
| 51318248816 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |
| 51318248816 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |
| 51318248816 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |
| **51318249211#1** |  |  | 1 |  |
| 51318249211 | Atomaton Deploy Entry / hand-off | `workflow run` | 1 |  |
| **51318514982#1** |  |  | 4 |  |
| 51318514982 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/f76bd333872549aed77c27c86c8bf6d30fa4ad0a...318ab2689192093cf283353aa98de0312cc13ed5` | 1 |  |
| 51318514982 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| 51318514982 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |
| 51318514982 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| **51322283162#1** |  |  | 63 | 27 |
| 51322283162 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51322283162 | Atomaton Patrol / patrol | `api graphql` | 6 |  |
| 51322283162 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51322283162 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51322283162 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51322283162 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 3 |  |
| 51322283162 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 2 |  |
| 51322283162 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51322283162 | Atomaton Patrol / patrol | `pr view` | 2 |  |
| 51322283162 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51322283162 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51322283162 | Atomaton Patrol / patrol | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |  |
| 51322283162 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...d9cdf1ffac91eac67416fafb7a0707cf6523f80e` | 1 |  |
| 51322283162 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51322283162 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 1 |  |
| 51322283162 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 11 |  |
| 51322283162 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |
| 51322283162 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |
| 51322283162 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |
| 51322283162 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |
| **51328750945#1** |  |  | 2 |  |
| 51328750945 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51328750945 | Atomaton New Release / notify | `issue list` | 1 |  |
| **51329117491#1** |  |  | 64 | 5 |
| 51329117491 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |
| 51329117491 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |
| 51329117491 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |
| 51329117491 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |
| 51329117491 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51329117491 | Atomaton Patrol / patrol | `api graphql` | 6 |  |
| 51329117491 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51329117491 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51329117491 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51329117491 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 3 |  |
| 51329117491 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 2 |  |
| 51329117491 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51329117491 | Atomaton Patrol / patrol | `pr view` | 2 |  |
| 51329117491 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51329117491 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51329117491 | Atomaton Patrol / patrol | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |  |
| 51329117491 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...d9cdf1ffac91eac67416fafb7a0707cf6523f80e` | 1 |  |
| 51329117491 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51329117491 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 1 |  |
| 51329117491 | Atomaton Patrol / dashboard | `api graphql` | 10 |  |
| 51329117491 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |
| **51334192428#1** |  |  | 53 | 7 |
| 51334192428 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |
| 51334192428 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |
| 51334192428 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |
| 51334192428 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |
| 51334192428 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51334192428 | Atomaton Patrol / patrol | `api graphql` | 6 |  |
| 51334192428 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51334192428 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51334192428 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51334192428 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 3 |  |
| 51334192428 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 2 |  |
| 51334192428 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51334192428 | Atomaton Patrol / patrol | `pr view` | 2 |  |
| 51334192428 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51334192428 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51334192428 | Atomaton Patrol / patrol | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |  |
| 51334192428 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...d9cdf1ffac91eac67416fafb7a0707cf6523f80e` | 1 |  |
| 51334192428 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51334192428 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 1 |  |
| 51334192428 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |
| **51339784234#1** |  |  | 2 |  |
| 51339784234 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51339784234 | Atomaton New Release / notify | `issue list` | 1 |  |
| **51339985485#1** |  |  | 64 | 5 |
| 51339985485 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |
| 51339985485 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |
| 51339985485 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |
| 51339985485 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |
| 51339985485 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51339985485 | Atomaton Patrol / patrol | `api graphql` | 6 |  |
| 51339985485 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51339985485 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51339985485 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51339985485 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 3 |  |
| 51339985485 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 2 |  |
| 51339985485 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51339985485 | Atomaton Patrol / patrol | `pr view` | 2 |  |
| 51339985485 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51339985485 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51339985485 | Atomaton Patrol / patrol | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |  |
| 51339985485 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...d9cdf1ffac91eac67416fafb7a0707cf6523f80e` | 1 |  |
| 51339985485 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51339985485 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 1 |  |
| 51339985485 | Atomaton Patrol / dashboard | `api graphql` | 10 |  |
| 51339985485 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |
| **51345301606#1** |  |  | 53 | 7 |
| 51345301606 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |
| 51345301606 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |
| 51345301606 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |
| 51345301606 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |
| 51345301606 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51345301606 | Atomaton Patrol / patrol | `api graphql` | 6 |  |
| 51345301606 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51345301606 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51345301606 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51345301606 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 3 |  |
| 51345301606 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 2 |  |
| 51345301606 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51345301606 | Atomaton Patrol / patrol | `pr view` | 2 |  |
| 51345301606 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51345301606 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51345301606 | Atomaton Patrol / patrol | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |  |
| 51345301606 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...d9cdf1ffac91eac67416fafb7a0707cf6523f80e` | 1 |  |
| 51345301606 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51345301606 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 1 |  |
| 51345301606 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |
| **51351795185#1** |  |  | 2 |  |
| 51351795185 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51351795185 | Atomaton New Release / notify | `issue list` | 1 |  |
| **51352048025#1** |  |  | 19 | 4 |
| 51352048025 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |
| 51352048025 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |
| 51352048025 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |
| 51352048025 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |
| 51352048025 | Atomaton Patrol / dashboard | `api graphql` | 10 |  |
| 51352048025 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |
| **51352782241#1** |  |  | 16 |  |
| 51352782241 | Atomaton Manual Comment / parse | `run list` | 5 |  |
| 51352782241 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 3 |  |
| 51352782241 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |
| 51352782241 | Atomaton Manual Comment / parse | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |
| 51352782241 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |
| 51352782241 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |
| 51352782241 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51352782241 | Atomaton Manual Comment / parse | `pr view` | 1 |  |
| 51352782241 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |
| **51353019277#1** |  |  | 25 | 4 |
| 51353019277 | Atomaton Run Watch / watch | `run list` | 8 |  |
| 51353019277 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n` | 4 |  |
| 51353019277 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51353019277 | Atomaton Run Watch / watch | `api graphql` | 2 |  |
| 51353019277 | Atomaton Run Watch / watch | `api rate_limit` | 2 |  |
| 51353019277 | Atomaton Run Watch / watch | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |  |
| 51353019277 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51353019277 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |
| 51353019277 | Atomaton Run Watch / watch | `api repos/:repo/rules/branches/main` | 1 |  |
| 51353019277 | Atomaton Run Watch / watch | `label create` | 1 |  |
| 51353019277 | Atomaton Run Watch / watch | `pr view` | 1 |  |
| **51352952187#1** |  |  | 20 |  |
| 51352952187 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |
| 51352952187 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |
| 51352952187 | Atomaton Validate PR / validate | `pr view` | 3 |  |
| 51352952187 | Atomaton Validate PR / validate | `api graphql` | 1 |  |
| 51352952187 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51352952187 | Atomaton Validate PR / validate | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |  |
| 51352952187 | Atomaton Validate PR / validate | `api repos/:repo/compare/c9781375de81d8f95d155d6017e26182431d8c42...d9cdf1ffac91eac67416fafb7a0707cf6523f80e` | 1 |  |
| 51352952187 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |
| 51352952187 | Atomaton Validate PR / validate | `release download` | 1 |  |
| 51352952187 | Atomaton Validate PR / validate | `workflow run` | 1 |  |
| **51354966674#1** |  |  | 0 |  |
| **51355211792#1** |  |  | 57 |  |
| 51355211792 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 33 |  |
| 51355211792 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |
| 51355211792 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |
| 51355211792 | Atomaton Validate PR / validate | `run list` | 4 |  |
| 51355211792 | Atomaton Validate PR / validate | `api graphql` | 3 |  |
| 51355211792 | Atomaton Validate PR / validate | `pr view` | 2 |  |
| 51355211792 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51355211792 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |
| 51355211792 | Atomaton Validate PR / validate | `api repos/:repo/commits/576afc371866d1e4f93c0a6890912769b07c630e/check-runs` | 1 |  |
| 51355211792 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |
| 51355211792 | Atomaton Validate PR / validate | `workflow run` | 1 |  |
