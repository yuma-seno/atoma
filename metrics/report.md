# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-23.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 139 | 0.7% | 36 | 726 | 8 | 7.0 |
| Last 30 days | 569 | 3.3% | 85 | 1,714 | 9 | 8.0 |
| Last year | 576 | 3.5% | 86 | 1,714 | 9 | 8.0 |
| All time | 576 | 3.5% | 86 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 556 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

54 sessions.

**Ran to an end without a report:** 5 of 54 sessions whose last run the core recorded as `completed` — 9.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**47,729,739 tokens** over 87 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.2% of that prompt was served from cache**, over the 85 of 87 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 297,431 | 1,409,278 | 4,624,979 | 4,624,979 | 47,729,739 |
| messages per session | 41 | 158 | 268 | 268 | 3,450 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 18 | 33.3% |
| `reviewer` | 18 | 33.3% |
| `engineer` | 14 | 25.9% |
| `architect` | 4 | 7.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 427 | 14 | 8 | 3.3% |
| `read` | 297 | 10 | 3 | 3.4% |
| `grep` | 174 | 10 | 1 | 5.7% |
| `edit` | 90 | 1 | 0 | 1.1% |
| `check_merge_readiness` | 49 | 0 | 0 | 0% |
| `commit_and_push` | 45 | 0 | 0 | 0% |
| `create_pr` | 40 | 7 | 0 | 17.5% |
| `fetch` | 36 | 3 | 0 | 8.3% |
| `load_skill` | 30 | 0 | 0 | 0% |
| `merge_pr` | 26 | 1 | 0 | 3.8% |
| `get_pr` | 17 | 0 | 0 | 0% |
| `get_issue` | 14 | 0 | 0 | 0% |
| `request_close_issue` | 13 | 2 | 0 | 15.4% |
| `merge_base_into_branch` | 12 | 0 | 0 | 0% |
| `update_pr` | 11 | 1 | 0 | 9.1% |
| `delegate_large` | 10 | 0 | 0 | 0% |
| `get_pr_diff` | 9 | 0 | 0 | 0% |
| `get_check_runs` | 7 | 0 | 0 | 0% |
| `glob` | 7 | 1 | 0 | 14.3% |
| `get_issue_comments` | 5 | 0 | 0 | 0% |
| `list` | 5 | 0 | 0 | 0% |
| `search_code` | 5 | 0 | 0 | 0% |
| `delegate_readonly` | 4 | 0 | 1 | 0% |
| `get_workflow_run` | 4 | 0 | 0 | 0% |
| `list_prs` | 4 | 0 | 0 | 0% |
| `search_issues` | 4 | 0 | 0 | 0% |
| `create_sub_issue` | 3 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `get_job_log` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `read_public_thread` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |
| `sync_branch` | 2 | 1 | 0 | 50% |
| `get_branch` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 251 | 58.8% |
| `edit` | 86 | 20.1% |
| `open` | 40 | 9.4% |
| `search` | 36 | 8.4% |
| `verify` | 14 | 3.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 18 | 60% |
| `testing` | 8 | 26.7% |
| `object-design` | 4 | 13.3% |

## Last 30 days

240 sessions.

**Ran to an end without a report:** 50 of 235 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**380,978,712 tokens** over 284 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 282 of 284 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,416,656 | 12,145,033 | 25,491,973 | 380,978,712 |
| messages per session | 72 | 229 | 519 | 632 | 24,486 |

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
| `bash` | 4,634 | 110 | 90 | 2.4% |
| `read` | 2,425 | 27 | 16 | 1.1% |
| `grep` | 1,254 | 17 | 1 | 1.4% |
| `edit` | 997 | 45 | 0 | 4.5% |
| `fetch` | 324 | 34 | 0 | 10.5% |
| `check_merge_readiness` | 181 | 0 | 0 | 0% |
| `commit_and_push` | 180 | 9 | 0 | 5% |
| `get_check_runs` | 174 | 5 | 0 | 2.9% |
| `get_pr` | 172 | 0 | 2 | 0% |
| `get_issue_comments` | 160 | 0 | 0 | 0% |
| `create_pr` | 136 | 22 | 0 | 16.2% |
| `get_issue` | 133 | 0 | 0 | 0% |
| `load_skill` | 127 | 0 | 0 | 0% |
| `list` | 101 | 1 | 0 | 1% |
| `get_pr_diff` | 96 | 4 | 0 | 4.2% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 80 | 1 | 0 | 1.3% |
| `merge_pr` | 75 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 74 | 0 | 0 | 0% |
| `request_close_issue` | 71 | 6 | 0 | 8.5% |
| `update_pr` | 49 | 1 | 0 | 2% |
| `write` | 48 | 0 | 0 | 0% |
| `list_pr_review_comments` | 47 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 38 | 0 | 0 | 0% |
| `search_issues` | 30 | 0 | 1 | 0% |
| `list_prs` | 23 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 1 | 1 | 4.8% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `delegate` | 14 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `get_workflow_run` | 4 | 0 | 0 | 0% |
| `get_job_log` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,897 | 62.5% |
| `edit` | 626 | 13.5% |
| `search` | 584 | 12.6% |
| `open` | 301 | 6.5% |
| `verify` | 226 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 101 | 79.5% |
| `web-search` | 9 | 7.1% |
| `testing` | 8 | 6.3% |
| `object-design` | 4 | 3.1% |
| `environment` | 2 | 1.6% |
| `pipeline-setup` | 2 | 1.6% |
| `vector-design` | 1 | 0.8% |

## Last year

244 sessions.

**Ran to an end without a report:** 51 of 239 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**382,178,617 tokens** over 286 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 284 of 286 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,416,656 | 12,145,033 | 25,491,973 | 382,178,617 |
| messages per session | 72 | 229 | 519 | 632 | 24,998 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 90 | 36.9% |
| `engineer` | 75 | 30.7% |
| `atomaton` | 67 | 27.5% |
| `architect` | 7 | 2.9% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,802 | 113 | 93 | 2.4% |
| `read` | 2,475 | 27 | 16 | 1.1% |
| `grep` | 1,264 | 17 | 1 | 1.3% |
| `edit` | 1,013 | 45 | 0 | 4.4% |
| `fetch` | 326 | 34 | 0 | 10.4% |
| `check_merge_readiness` | 182 | 0 | 0 | 0% |
| `commit_and_push` | 182 | 9 | 0 | 4.9% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_pr` | 175 | 0 | 2 | 0% |
| `get_issue_comments` | 161 | 0 | 0 | 0% |
| `create_pr` | 138 | 22 | 0 | 15.9% |
| `get_issue` | 134 | 0 | 0 | 0% |
| `load_skill` | 131 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 97 | 4 | 0 | 4.1% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 75 | 0 | 0 | 0% |
| `merge_pr` | 75 | 1 | 0 | 1.3% |
| `request_close_issue` | 73 | 6 | 0 | 8.2% |
| `write` | 52 | 0 | 0 | 0% |
| `update_pr` | 49 | 1 | 0 | 2% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 30 | 0 | 1 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 1 | 1 | 4.8% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 14 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `get_workflow_run` | 4 | 0 | 0 | 0% |
| `get_job_log` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,014 | 62.8% |
| `edit` | 631 | 13.1% |
| `search` | 613 | 12.8% |
| `open` | 317 | 6.6% |
| `verify` | 227 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 102 | 77.9% |
| `web-search` | 9 | 6.9% |
| `testing` | 8 | 6.1% |
| `object-design` | 4 | 3.1% |
| `environment` | 2 | 1.5% |
| `pipeline-setup` | 2 | 1.5% |
| `writing/japanese` | 2 | 1.5% |
| `delivery/pipeline-setup` | 1 | 0.8% |
| `vector-design` | 1 | 0.8% |

## All time

256 sessions.

**Ran to an end without a report:** 51 of 239 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**382,178,617 tokens** over 286 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 284 of 286 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,416,656 | 12,145,033 | 25,491,973 | 382,178,617 |
| messages per session | 68 | 228 | 519 | 632 | 25,036 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 90 | 35.2% |
| `engineer` | 86 | 33.6% |
| `atomaton` | 68 | 26.6% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,802 | 113 | 93 | 2.4% |
| `read` | 2,475 | 27 | 16 | 1.1% |
| `grep` | 1,264 | 17 | 1 | 1.3% |
| `edit` | 1,013 | 45 | 0 | 4.4% |
| `fetch` | 326 | 34 | 0 | 10.4% |
| `check_merge_readiness` | 182 | 0 | 0 | 0% |
| `commit_and_push` | 182 | 9 | 0 | 4.9% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_pr` | 175 | 0 | 2 | 0% |
| `get_issue_comments` | 161 | 0 | 0 | 0% |
| `create_pr` | 138 | 22 | 0 | 15.9% |
| `get_issue` | 134 | 0 | 0 | 0% |
| `load_skill` | 131 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 97 | 4 | 0 | 4.1% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 75 | 0 | 0 | 0% |
| `merge_pr` | 75 | 1 | 0 | 1.3% |
| `request_close_issue` | 73 | 6 | 0 | 8.2% |
| `write` | 52 | 0 | 0 | 0% |
| `update_pr` | 49 | 1 | 0 | 2% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 30 | 0 | 1 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 1 | 1 | 4.8% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 14 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `get_workflow_run` | 4 | 0 | 0 | 0% |
| `get_job_log` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,014 | 62.8% |
| `edit` | 631 | 13.1% |
| `search` | 613 | 12.8% |
| `open` | 317 | 6.6% |
| `verify` | 227 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 102 | 77.9% |
| `web-search` | 9 | 6.9% |
| `testing` | 8 | 6.1% |
| `object-design` | 4 | 3.1% |
| `environment` | 2 | 1.5% |
| `pipeline-setup` | 2 | 1.5% |
| `writing/japanese` | 2 | 1.5% |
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
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 120 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 111 |
| Atomaton Runner | `api graphql` | 95 |
| Atomaton Runner | `run list` | 83 |
| Atomaton Runner | `pr view` | 56 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 26 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 22 |
| Atomaton Runner | `api rate_limit` | 14 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 14 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 13 |
| Atomaton Runner | `label create` | 13 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 12 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 11 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 10 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 10 |
| Atomaton Runner | `api repos/:repo/commits/576afc371866d1e4f93c0a6890912769b07c630e/check-runs` | 10 |
| Atomaton Runner | `api repos/:repo/collaborators` | 7 |
| Atomaton Runner | `pr list` | 7 |
| Atomaton Runner | `api repos/:repo/commits/5dcf92089c9118ca48b71174c52f1044548f7a66/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 6 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 6 |
| Atomaton Runner | `api repos/:repo/commits/d6147d4a4d1618405e67ed70602d092373e09c02/check-runs` | 4 |
| Atomaton Runner | `api repos/:repo/compare/main...576afc371866d1e4f93c0a6890912769b07c630e` | 4 |
| Atomaton Runner | `workflow run` | 4 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...5dcf92089c9118ca48b71174c52f1044548f7a66` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...d6147d4a4d1618405e67ed70602d092373e09c02` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...d9cdf1ffac91eac67416fafb7a0707cf6523f80e` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-297` | 1 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-318` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| **Atomaton Validate PR** | (all) | 143 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 56 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 22 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 17 |
| Atomaton Validate PR | `pr view` | 10 |
| Atomaton Validate PR | `api graphql` | 8 |
| Atomaton Validate PR | `run list` | 8 |
| Atomaton Validate PR | `workflow run` | 5 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/compare/c9781375de81d8f95d155d6017e26182431d8c42...d9cdf1ffac91eac67416fafb7a0707cf6523f80e` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/576afc371866d1e4f93c0a6890912769b07c630e/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/5dcf92089c9118ca48b71174c52f1044548f7a66/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/d6147d4a4d1618405e67ed70602d092373e09c02/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |
| Atomaton Validate PR | `release download` | 1 |
| Atomaton Validate PR | `workflow view` | 1 |
| **Atomaton Patrol** | (all) | 141 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 36 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 23 |
| Atomaton Patrol | `api graphql` | 20 |
| Atomaton Patrol | `api rate_limit` | 16 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `run list` | 8 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 6 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 5 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 3 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 3 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Patrol | `pr view` | 2 |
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
| **Atomaton Check** | (all) | 3 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 3 |
| **Atomaton Deploy** | (all) | 3 |
| Atomaton Deploy | `api repos/:repo/git/matching-refs/tags` | 2 |
| Atomaton Deploy | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 1016 calls.

### By hour

| hour (UTC) | runs | calls | by workflow |
| --- | --- | --- | --- |
| 2026-12-23 10:00 | 3 | 119 | Atomaton New Release: 2, Atomaton Patrol: 117 |
| 2026-12-23 11:00 | 10 | 222 | Atomaton Deploy Entry: 1, Atomaton Validate PR: 53, Atomaton Update: 17, Atomaton New Release: 3, Atomaton Patrol: 135, Atomaton PR Closed: 8, Atomaton Deploy: 4, Atomaton Check: 1 |
| 2026-12-23 12:00 | 3 | 119 | Atomaton New Release: 2, Atomaton Patrol: 117 |
| 2026-12-23 13:00 | 3 | 119 | Atomaton New Release: 2, Atomaton Patrol: 117 |
| 2026-12-23 14:00 | 18 | 850 | Atomaton New Release: 2, Atomaton Patrol: 117, Atomaton Manual Comment: 16, Atomaton Validate PR: 111, Atomaton Run Watch: 25, Atomaton Deploy: 3, Atomaton Runner: 574, Atomaton Check: 2 |
| 2026-12-23 15:00 | 6 | 168 | Atomaton Validate PR: 32, Atomaton Check: 1, Atomaton New Release: 2, Atomaton Runner: 109, Atomaton Patrol: 24 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | core.used Δ |
| --- | --- | --- | --- | --- |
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
| **51353380693#1** |  |  | 109 | 36 |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 21 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 19 |  |
| 51353380693 | Atomaton Runner / run | `api graphql` | 12 |  |
| 51353380693 | Atomaton Runner / run | `run list` | 12 |  |
| 51353380693 | Atomaton Runner / run | `pr view` | 11 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 5 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |
| 51353380693 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/compare/main...d9cdf1ffac91eac67416fafb7a0707cf6523f80e` | 2 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51353380693 | Atomaton Runner / run | `label create` | 2 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51353380693 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51353380693 | Atomaton Runner / run | `pr list` | 1 |  |
| 51353380693 | Atomaton Runner / run | `workflow run` | 1 |  |
| **51354966674#1** |  |  | 0 |  |
| **51354315634#1** |  |  | 113 | 23 |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 19 |  |
| 51354315634 | Atomaton Runner / run | `run list` | 16 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 15 |  |
| 51354315634 | Atomaton Runner / run | `api graphql` | 11 |  |
| 51354315634 | Atomaton Runner / run | `pr view` | 11 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/commits/576afc371866d1e4f93c0a6890912769b07c630e/check-runs` | 4 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |
| 51354315634 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/compare/main...576afc371866d1e4f93c0a6890912769b07c630e` | 2 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51354315634 | Atomaton Runner / run | `label create` | 2 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/commits/d9cdf1ffac91eac67416fafb7a0707cf6523f80e/check-runs` | 1 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51354315634 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51354315634 | Atomaton Runner / run | `pr list` | 1 |  |
| 51354315634 | Atomaton Runner / run | `workflow run` | 1 |  |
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
| **51355321713#1** |  |  | 1 |  |
| 51355321713 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |
| **51356909585#1** |  |  | 102 | 35 |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 17 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 16 |  |
| 51356909585 | Atomaton Runner / run | `pr view` | 12 |  |
| 51356909585 | Atomaton Runner / run | `run list` | 12 |  |
| 51356909585 | Atomaton Runner / run | `api graphql` | 11 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/commits/576afc371866d1e4f93c0a6890912769b07c630e/check-runs` | 6 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 6 |  |
| 51356909585 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/compare/main...576afc371866d1e4f93c0a6890912769b07c630e` | 2 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51356909585 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51356909585 | Atomaton Runner / run | `label create` | 1 |  |
| 51356909585 | Atomaton Runner / run | `pr list` | 1 |  |
| **51357315955#1** |  |  | 3 |  |
| 51357315955 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| 51357315955 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |
| 51357315955 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| **51357645634#1** |  |  | 53 | 18 |
| 51357645634 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 15 |  |
| 51357645634 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |
| 51357645634 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |
| 51357645634 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |
| 51357645634 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 10 |  |
| 51357645634 | Atomaton Patrol / patrol | `api graphql` | 4 |  |
| 51357645634 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51357645634 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51357645634 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51357645634 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 2 |  |
| 51357645634 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51357645634 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51357645634 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51357645634 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |
| **51357335717#1** |  |  | 72 | 49 |
| 51357335717 | Atomaton Runner / run | `api graphql` | 19 |  |
| 51357335717 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 13 |  |
| 51357335717 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51357335717 | Atomaton Runner / run | `run list` | 8 |  |
| 51357335717 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |
| 51357335717 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51357335717 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51357335717 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51357335717 | Atomaton Runner / run | `label create` | 2 |  |
| 51357335717 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51357335717 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-297` | 1 |  |
| 51357335717 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |
| 51357335717 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |
| 51357335717 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51357335717 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51357335717 | Atomaton Runner / run | `pr list` | 1 |  |
| **51360207947#1** |  |  | 32 |  |
| 51360207947 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 14 |  |
| 51360207947 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |
| 51360207947 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 4 |  |
| 51360207947 | Atomaton Validate PR / validate | `pr view` | 2 |  |
| 51360207947 | Atomaton Validate PR / validate | `workflow run` | 2 |  |
| 51360207947 | Atomaton Validate PR / validate | `api graphql` | 1 |  |
| 51360207947 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |
| 51360207947 | Atomaton Validate PR / validate | `api repos/:repo/commits/5dcf92089c9118ca48b71174c52f1044548f7a66/check-runs` | 1 |  |
| 51360207947 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |
| 51360207947 | Atomaton Validate PR / validate | `workflow view` | 1 |  |
| **51359108545#1** |  |  | 67 | 34 |
| 51359108545 | Atomaton Runner / run | `api graphql` | 19 |  |
| 51359108545 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 13 |  |
| 51359108545 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 12 |  |
| 51359108545 | Atomaton Runner / run | `run list` | 8 |  |
| 51359108545 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |
| 51359108545 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51359108545 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51359108545 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51359108545 | Atomaton Runner / run | `label create` | 2 |  |
| 51359108545 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51359108545 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-318` | 1 |  |
| 51359108545 | Atomaton Runner / run | `pr list` | 1 |  |
| **51360834421#1** |  |  | 1 |  |
| 51360834421 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |
| **51361403608#1** |  |  | 111 | 23 |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 22 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 19 |  |
| 51361403608 | Atomaton Runner / run | `api graphql` | 12 |  |
| 51361403608 | Atomaton Runner / run | `run list` | 12 |  |
| 51361403608 | Atomaton Runner / run | `pr view` | 11 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/commits/5dcf92089c9118ca48b71174c52f1044548f7a66/check-runs` | 5 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |
| 51361403608 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/compare/main...5dcf92089c9118ca48b71174c52f1044548f7a66` | 2 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51361403608 | Atomaton Runner / run | `label create` | 2 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51361403608 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51361403608 | Atomaton Runner / run | `pr list` | 1 |  |
| 51361403608 | Atomaton Runner / run | `workflow run` | 1 |  |
| **51363265172#1** |  |  | 0 |  |
| **51363407247#1** |  |  | 1 |  |
| 51363407247 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |
| **51362140451#1** |  |  | 109 | 25 |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 17 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 15 |  |
| 51362140451 | Atomaton Runner / run | `run list` | 15 |  |
| 51362140451 | Atomaton Runner / run | `api graphql` | 11 |  |
| 51362140451 | Atomaton Runner / run | `pr view` | 11 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/commits/d6147d4a4d1618405e67ed70602d092373e09c02/check-runs` | 4 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |
| 51362140451 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/compare/main...d6147d4a4d1618405e67ed70602d092373e09c02` | 2 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51362140451 | Atomaton Runner / run | `label create` | 2 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/commits/5dcf92089c9118ca48b71174c52f1044548f7a66/check-runs` | 1 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51362140451 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51362140451 | Atomaton Runner / run | `pr list` | 1 |  |
| 51362140451 | Atomaton Runner / run | `workflow run` | 1 |  |
| **51363558676#1** |  |  | 32 |  |
| 51363558676 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 8 |  |
| 51363558676 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |
| 51363558676 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |
| 51363558676 | Atomaton Validate PR / validate | `run list` | 4 |  |
| 51363558676 | Atomaton Validate PR / validate | `api graphql` | 3 |  |
| 51363558676 | Atomaton Validate PR / validate | `pr view` | 2 |  |
| 51363558676 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51363558676 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |
| 51363558676 | Atomaton Validate PR / validate | `api repos/:repo/commits/d6147d4a4d1618405e67ed70602d092373e09c02/check-runs` | 1 |  |
| 51363558676 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |
| 51363558676 | Atomaton Validate PR / validate | `workflow run` | 1 |  |
| **51364320624#1** |  |  | 2 |  |
| 51364320624 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51364320624 | Atomaton New Release / notify | `issue list` | 1 |  |
| **51364563946#1** |  |  | 24 | 25 |
| 51364563946 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 19 |  |
| 51364563946 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |
| 51364563946 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |
| 51364563946 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |
