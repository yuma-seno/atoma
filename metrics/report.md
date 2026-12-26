# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-26.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 94 | 0% | 62 | 726 | 8 | 8.4 |
| Last 30 days | 595 | 2.9% | 84 | 1,714 | 9 | 8.0 |
| Last year | 609 | 3.3% | 84 | 1,714 | 9 | 8.0 |
| All time | 609 | 3.3% | 84 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 589 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

37 sessions.

**Ran to an end without a report:** 5 of 37 sessions whose last run the core recorded as `completed` — 13.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**48,207,306 tokens** over 62 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.2% of that prompt was served from cache**, over the 61 of 62 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 500,952 | 1,740,821 | 4,624,979 | 4,624,979 | 48,207,306 |
| messages per session | 67 | 162 | 244 | 244 | 3,194 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 15 | 40.5% |
| `atomaton` | 13 | 35.1% |
| `engineer` | 9 | 24.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 380 | 6 | 3 | 1.6% |
| `bash` | 297 | 13 | 8 | 4.4% |
| `grep` | 199 | 12 | 2 | 6% |
| `edit` | 91 | 1 | 0 | 1.1% |
| `load_skill` | 56 | 2 | 0 | 3.6% |
| `fetch` | 50 | 7 | 0 | 14% |
| `check_merge_readiness` | 43 | 0 | 0 | 0% |
| `commit_and_push` | 31 | 0 | 1 | 0% |
| `get_pr` | 22 | 0 | 0 | 0% |
| `create_pr` | 19 | 4 | 0 | 21.1% |
| `get_issue` | 16 | 0 | 0 | 0% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `get_issue_comments` | 15 | 0 | 0 | 0% |
| `update_pr` | 15 | 1 | 0 | 6.7% |
| `merge_base_into_branch` | 14 | 2 | 0 | 14.3% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `merge_pr` | 11 | 1 | 0 | 9.1% |
| `read_public_thread` | 9 | 0 | 0 | 0% |
| `request_close_issue` | 9 | 2 | 0 | 22.2% |
| `get_job_log` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 7 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `glob` | 4 | 1 | 0 | 25% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `list` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `get_branch` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `write` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 186 | 62.6% |
| `edit` | 63 | 21.2% |
| `search` | 21 | 7.1% |
| `open` | 20 | 6.7% |
| `verify` | 7 | 2.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 28 | 50% |
| `testing` | 19 | 33.9% |
| `object-design` | 9 | 16.1% |

## Last 30 days

251 sessions.

**Ran to an end without a report:** 50 of 246 sessions whose last run the core recorded as `completed` — 20.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**390,383,117 tokens** over 303 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 300 of 303 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 568,984 | 3,101,649 | 11,157,973 | 25,491,973 | 390,383,117 |
| messages per session | 70 | 227 | 519 | 632 | 25,236 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 96 | 38.2% |
| `engineer` | 76 | 30.3% |
| `atomaton` | 67 | 26.7% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,604 | 111 | 93 | 2.4% |
| `read` | 2,530 | 27 | 17 | 1.1% |
| `grep` | 1,325 | 19 | 2 | 1.4% |
| `edit` | 996 | 45 | 0 | 4.5% |
| `fetch` | 342 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 198 | 0 | 0 | 0% |
| `commit_and_push` | 188 | 9 | 1 | 4.8% |
| `get_pr` | 181 | 0 | 2 | 0% |
| `get_check_runs` | 171 | 5 | 0 | 2.9% |
| `get_issue_comments` | 170 | 0 | 0 | 0% |
| `load_skill` | 156 | 2 | 0 | 1.3% |
| `create_pr` | 139 | 22 | 0 | 15.8% |
| `get_issue` | 137 | 0 | 0 | 0% |
| `get_pr_diff` | 104 | 4 | 0 | 3.8% |
| `list` | 100 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 84 | 2 | 0 | 2.4% |
| `merge_pr` | 79 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 76 | 0 | 0 | 0% |
| `request_close_issue` | 74 | 6 | 0 | 8.1% |
| `update_pr` | 54 | 1 | 0 | 1.9% |
| `write` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 46 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 32 | 0 | 1 | 0% |
| `list_prs` | 25 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate` | 15 | 0 | 0 | 0% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_job_log` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 7 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,879 | 62.5% |
| `edit` | 625 | 13.6% |
| `search` | 579 | 12.6% |
| `open` | 290 | 6.3% |
| `verify` | 231 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 115 | 73.7% |
| `testing` | 19 | 12.2% |
| `object-design` | 9 | 5.8% |
| `web-search` | 9 | 5.8% |
| `pipeline-setup` | 2 | 1.3% |
| `environment` | 1 | 0.6% |
| `vector-design` | 1 | 0.6% |

## Last year

257 sessions.

**Ran to an end without a report:** 52 of 252 sessions whose last run the core recorded as `completed` — 20.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**393,994,947 tokens** over 308 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 305 of 308 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 573,885 | 3,101,649 | 11,157,973 | 25,491,973 | 393,994,947 |
| messages per session | 70 | 228 | 519 | 632 | 26,013 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 98 | 38.1% |
| `engineer` | 79 | 30.7% |
| `atomaton` | 68 | 26.5% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,840 | 114 | 96 | 2.4% |
| `read` | 2,611 | 27 | 17 | 1% |
| `grep` | 1,340 | 19 | 2 | 1.4% |
| `edit` | 1,019 | 45 | 0 | 4.4% |
| `fetch` | 344 | 38 | 0 | 11% |
| `check_merge_readiness` | 200 | 0 | 0 | 0% |
| `commit_and_push` | 192 | 9 | 1 | 4.7% |
| `get_pr` | 186 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 171 | 0 | 0 | 0% |
| `load_skill` | 161 | 2 | 0 | 1.2% |
| `create_pr` | 142 | 22 | 0 | 15.5% |
| `get_issue` | 138 | 0 | 0 | 0% |
| `get_pr_diff` | 106 | 4 | 0 | 3.8% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `merge_pr` | 79 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 78 | 0 | 0 | 0% |
| `request_close_issue` | 77 | 6 | 0 | 7.8% |
| `update_pr` | 54 | 1 | 0 | 1.9% |
| `write` | 53 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 40 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 32 | 0 | 1 | 0% |
| `list_prs` | 26 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 15 | 0 | 0 | 0% |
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
| `other` | 3,030 | 62.6% |
| `edit` | 640 | 13.2% |
| `search` | 618 | 12.8% |
| `open` | 320 | 6.6% |
| `verify` | 232 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 116 | 72% |
| `testing` | 19 | 11.8% |
| `object-design` | 9 | 5.6% |
| `web-search` | 9 | 5.6% |
| `environment` | 2 | 1.2% |
| `pipeline-setup` | 2 | 1.2% |
| `writing/japanese` | 2 | 1.2% |
| `delivery/pipeline-setup` | 1 | 0.6% |
| `vector-design` | 1 | 0.6% |

## All time

269 sessions.

**Ran to an end without a report:** 52 of 252 sessions whose last run the core recorded as `completed` — 20.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**393,994,947 tokens** over 308 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 305 of 308 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 573,885 | 3,101,649 | 11,157,973 | 25,491,973 | 393,994,947 |
| messages per session | 68 | 227 | 519 | 632 | 26,051 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 98 | 36.4% |
| `engineer` | 90 | 33.5% |
| `atomaton` | 69 | 25.7% |
| `architect` | 7 | 2.6% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,840 | 114 | 96 | 2.4% |
| `read` | 2,611 | 27 | 17 | 1% |
| `grep` | 1,340 | 19 | 2 | 1.4% |
| `edit` | 1,019 | 45 | 0 | 4.4% |
| `fetch` | 344 | 38 | 0 | 11% |
| `check_merge_readiness` | 200 | 0 | 0 | 0% |
| `commit_and_push` | 192 | 9 | 1 | 4.7% |
| `get_pr` | 186 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 171 | 0 | 0 | 0% |
| `load_skill` | 161 | 2 | 0 | 1.2% |
| `create_pr` | 142 | 22 | 0 | 15.5% |
| `get_issue` | 138 | 0 | 0 | 0% |
| `get_pr_diff` | 106 | 4 | 0 | 3.8% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `merge_pr` | 79 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 78 | 0 | 0 | 0% |
| `request_close_issue` | 77 | 6 | 0 | 7.8% |
| `update_pr` | 54 | 1 | 0 | 1.9% |
| `write` | 53 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 40 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 32 | 0 | 1 | 0% |
| `list_prs` | 26 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 15 | 0 | 0 | 0% |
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
| `other` | 3,030 | 62.6% |
| `edit` | 640 | 13.2% |
| `search` | 618 | 12.8% |
| `open` | 320 | 6.6% |
| `verify` | 232 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 116 | 72% |
| `testing` | 19 | 11.8% |
| `object-design` | 9 | 5.6% |
| `web-search` | 9 | 5.6% |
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
| `atomaton-github-mcp/check_merge_readiness` | 10 | 94 | 9.4 | `pr view` 14, `api repos/:repo/actions/runs` 10, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 10, `api repos/:repo/issues/:n/comments` 10, `api repos/:repo/pulls/:n/files` 10, `api repos/:repo/rules/branches/main` 10, `api graphql` 6, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 3, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 3, `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` 2, `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` 2, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/get_issue_comments` | 9 | 30 | 3.3 | `api graphql` 21, `issue view` 9 |
| `atomaton-github-mcp/merge_pr` | 1 | 26 | 26.0 | `api repos/:repo/issues/:n/comments` 6, `api graphql` 4, `api repos/:repo/issues/:n` 2, `workflow run` 2, `api repos/:repo/actions/runs` 1, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 1, `api repos/:repo/collaborators/yuma-seno/permission` 1, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 1, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 1, `api repos/:repo/git/refs/heads/atomaton/issue-362` 1, `api repos/:repo/pulls` 1, `api repos/:repo/pulls/:n/files` 1, `api repos/:repo/rules/branches/main` 1, `pr merge` 1, `pr view` 1, `workflow view` 1 |
| `atomaton-search-mcp/search_issues` | 1 | 26 | 26.0 | `api repos/:repo/issues/:n/comments` 20, `api repos/:repo/issues` 5, `api rate_limit` 1 |
| `atomaton-github-public-mcp/read_public_thread` | 6 | 16 | 2.7 | `api repos/:repo/issues/:n` 6, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/get_issue` | 4 | 16 | 4.0 | `api graphql` 12, `issue view` 4 |
| `atomaton-github-mcp/commit_and_push` | 3 | 14 | 4.7 | `pr list` 3, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/pulls/:n/files` 2, `run list` 2, `workflow run` 2, `api graphql` 1, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1 |
| `atomaton-github-mcp/get_workflow_run` | 6 | 12 | 2.0 | `api repos/:repo/actions/runs/:n` 6, `api repos/:repo/actions/runs/:n/jobs` 6 |
| `atomaton-github-mcp/create_pr` | 1 | 12 | 12.0 | `api repos/:repo/issues/:n/comments` 3, `api graphql` 1, `api repos/:repo/collaborators` 1, `api repos/:repo/issues/:n` 1, `api repos/:repo/issues/comments/:n` 1, `api repos/:repo/pulls/:n/files` 1, `issue comment` 1, `pr create` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 5 | 10 | 2.0 | `api rate_limit` 5, `api search/issues` 5 |
| `atomaton-github-mcp/update_pr` | 2 | 10 | 5.0 | `api repos/:repo/collaborators` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 2, `pr edit` 2, `pr view` 2 |
| `atomaton-github-mcp/merge_base_into_branch` | 2 | 9 | 4.5 | `api graphql` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n/comments` 1, `api repos/:repo/pulls/:n/files` 1, `pr list` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr` | 7 | 7 | 1.0 | `pr view` 7 |
| `atomaton-github-mcp/request_close_issue` | 1 | 7 | 7.0 | `api graphql` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `issue comment` 1, `issue view` 1 |
| `atomaton-github-mcp/get_pr_diff` | 4 | 4 | 1.0 | `api repos/:repo/pulls/:n` 4 |
| `atomaton-github-mcp/list_prs` | 2 | 4 | 2.0 | `api graphql` 2, `pr list` 2 |
| `atomaton-github-mcp/get_job_log` | 2 | 2 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 2 |
| `atomaton-github-mcp/get_pr_reviews` | 2 | 2 | 1.0 | `pr view` 2 |
| `atomaton-github-mcp/list_workflow_runs` | 2 | 2 | 1.0 | `api repos/:repo/actions/runs` 2 |
| `atomaton-github-mcp/list_issues` | 1 | 2 | 2.0 | `api graphql` 1, `issue list` 1 |
| `atomaton-files-mcp/read` | 60 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 37 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 10 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 7 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 1 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly_large` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 1 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Validate PR** | (all) | 187 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 34 |
| Atomaton Validate PR | `run list` | 28 |
| Atomaton Validate PR | `api graphql` | 21 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 14 |
| Atomaton Validate PR | `pr view` | 14 |
| Atomaton Validate PR | `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` | 11 |
| Atomaton Validate PR | `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` | 10 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 10 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 8 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 7 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 6 |
| Atomaton Validate PR | `workflow run` | 6 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |
| Atomaton Validate PR | `workflow view` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 1 |
| Atomaton Validate PR | `issue comment` | 1 |
| **Atomaton Patrol** | (all) | 44 |
| Atomaton Patrol | `api graphql` | 15 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 3 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Manual Comment** | (all) | 10 |
| Atomaton Manual Comment | `run list` | 4 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |
| **Atomaton Entry** | (all) | 1 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 1 |

Total: 244 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-26 04:00 | 41 | 1331 | 251 | Atomaton Validate PR: 246, Atomaton Check: 37, Atomaton New Release: 2, Atomaton Runner: 764, Atomaton Patrol: 215, Atomaton Manual Comment: 3, Atomaton Sub-Issue Closed: 24, Atomaton Deploy: 14, Atomaton Update: 18, Atomaton Deploy Entry: 1, Atomaton PR Closed: 7 |
| 2026-12-26 05:00 | 3 | 73 | 0 | Atomaton Patrol: 71, Atomaton New Release: 2 |
| 2026-12-26 06:00 | 3 | 55 | 0 | Atomaton New Release: 2, Atomaton Patrol: 53 |
| 2026-12-26 07:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-26 08:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-26 09:00 | 14 | 225 | 41 | Atomaton Entry: 1, Atomaton Manual Comment: 10, Atomaton New Release: 2, Atomaton Patrol: 25, Atomaton Validate PR: 187 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-26 04:00 | 4730 / 5000 | 4849 / 5000 | 29 / 30 | 10 / 10 | 4966 / 5000 | 4930 / 5000 |
| 2026-12-26 05:00 | 4680 / 5000 | 4978 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 06:00 | 4988 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 07:00 | 4983 / 5000 | 4991 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 08:00 | 4985 / 5000 | 4996 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 09:00 | 4974 / 5000 | 4976 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51913352787#1** |  |  | 2 | 0 |  |  |
| 51913352787 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51913352787 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51913476465#1** |  |  | 35 | 0 | 6 | 8 |
| 51913476465 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51913476465 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51913476465 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51913476465 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51913476465 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51913476465 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51913476465 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51913476465 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51913476465 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51913476465 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51913476465 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51916235340#1** |  |  | 19 | 0 | 6 | 4 |
| 51916235340 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51916235340 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51916235340 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51916235340 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51916235340 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51916235340 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51916235340 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51916235340 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51916235340 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51916235340 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51919703889#1** |  |  | 2 | 0 |  |  |
| 51919703889 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51919703889 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51919868395#1** |  |  | 35 | 0 | 5 | 3 |
| 51919868395 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51919868395 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51919868395 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51919868395 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51919868395 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51919868395 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51919868395 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51919868395 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51919868395 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51919868395 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51919868395 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51922512639#1** |  |  | 19 | 0 | 3 | 1 |
| 51922512639 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51922512639 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51922512639 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51922512639 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51922512639 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51922512639 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51922512639 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51922512639 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51922512639 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51922512639 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51925480996#1** |  |  | 1 | 0 |  |  |
| 51925480996 | Atomaton Entry / route | `api repos/:repo/issues/:n` | 1 |  |  |  |
| **51925483750#1** |  |  | 10 | 2 |  |  |
| 51925483750 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 51925483750 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51925483750 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51925483750 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51925483750 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **51925952486#1** |  |  | 2 | 0 |  |  |
| 51925952486 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51925952486 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51926072540#1** |  |  | 25 | 0 | 7 | 6 |
| 51926072540 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51926072540 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51926072540 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51926072540 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51926072540 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51926072540 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51926072540 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51926095831#1** |  |  | 8 | 1 |  |  |
| 51926095831 | Atomaton Validate PR / validate | `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` | 2 |  |  |  |
| 51926095831 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51926095831 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51926095831 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51926095831 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51926095831 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51926095831 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51926473513#1** |  |  | 40 | 8 |  |  |
| 51926473513 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 51926473513 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51926473513 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51926473513 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51926473513 | Atomaton Validate PR / validate | `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` | 2 |  |  |  |
| 51926473513 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51926473513 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51926473513 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51926473513 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51926473513 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51926473513 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51926473513 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51926473513 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51926684998#1** |  |  | 8 | 1 |  |  |
| 51926684998 | Atomaton Validate PR / validate | `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` | 2 |  |  |  |
| 51926684998 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51926684998 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51926684998 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51926684998 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51926684998 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51926684998 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51926904601#1** |  |  | 7 | 1 |  |  |
| 51926904601 | Atomaton Validate PR / validate | `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` | 2 |  |  |  |
| 51926904601 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51926904601 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51926904601 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51926904601 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51926904601 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51927046344#1** |  |  | 24 | 7 |  |  |
| 51927046344 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51927046344 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 51927046344 | Atomaton Validate PR / validate | `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` | 3 |  |  |  |
| 51927046344 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 2 |  |  |  |
| 51927046344 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51927046344 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51927046344 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51927046344 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51927046344 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51927046344 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 51927046344 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51927351966#1** |  |  | 8 | 1 |  |  |
| 51927351966 | Atomaton Validate PR / validate | `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` | 2 |  |  |  |
| 51927351966 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51927351966 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51927351966 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51927351966 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51927351966 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51927351966 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51927460832#1** |  |  | 7 | 1 |  |  |
| 51927460832 | Atomaton Validate PR / validate | `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` | 2 |  |  |  |
| 51927460832 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51927460832 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51927460832 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51927460832 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51927460832 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51927608547#1** |  |  | 7 | 1 |  |  |
| 51927608547 | Atomaton Validate PR / validate | `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` | 2 |  |  |  |
| 51927608547 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51927608547 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51927608547 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51927608547 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51927608547 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51927743713#1** |  |  | 40 | 10 |  |  |
| 51927743713 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 51927743713 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51927743713 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51927743713 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51927743713 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51927743713 | Atomaton Validate PR / validate | `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` | 2 |  |  |  |
| 51927743713 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51927743713 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51927743713 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51927743713 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51927743713 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51927743713 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51927840804#1** |  |  | 38 | 8 |  |  |
| 51927840804 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 51927840804 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51927840804 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51927840804 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51927840804 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 51927840804 | Atomaton Validate PR / validate | `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` | 2 |  |  |  |
| 51927840804 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51927840804 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51927840804 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51927840804 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51927840804 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
