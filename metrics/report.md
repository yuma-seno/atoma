# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-24.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 127 | 0% | 36 | 726 | 9 | 7.1 |
| Last 30 days | 568 | 3% | 86 | 1,714 | 9 | 8.0 |
| Last year | 582 | 3.4% | 86 | 1,714 | 9 | 8.0 |
| All time | 582 | 3.4% | 86 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 562 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

53 sessions.

**Ran to an end without a report:** 6 of 53 sessions whose last run the core recorded as `completed` — 11.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**43,871,277 tokens** over 73 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.7% of that prompt was served from cache**, over the 71 of 73 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 297,511 | 1,440,338 | 4,624,979 | 4,624,979 | 43,871,277 |
| messages per session | 41 | 158 | 268 | 268 | 3,434 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 18 | 34% |
| `atomaton` | 17 | 32.1% |
| `engineer` | 14 | 26.4% |
| `architect` | 4 | 7.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 422 | 14 | 8 | 3.3% |
| `read` | 324 | 10 | 3 | 3.1% |
| `grep` | 179 | 11 | 1 | 6.1% |
| `edit` | 92 | 1 | 0 | 1.1% |
| `check_merge_readiness` | 44 | 0 | 0 | 0% |
| `commit_and_push` | 43 | 0 | 0 | 0% |
| `create_pr` | 42 | 7 | 0 | 16.7% |
| `load_skill` | 36 | 0 | 0 | 0% |
| `fetch` | 32 | 3 | 0 | 9.4% |
| `merge_pr` | 26 | 1 | 0 | 3.8% |
| `request_close_issue` | 14 | 2 | 0 | 14.3% |
| `get_pr` | 13 | 0 | 0 | 0% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `update_pr` | 12 | 1 | 0 | 8.3% |
| `merge_base_into_branch` | 11 | 0 | 0 | 0% |
| `get_pr_diff` | 9 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `glob` | 6 | 1 | 0 | 16.7% |
| `get_issue_comments` | 5 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `list` | 5 | 0 | 0 | 0% |
| `search_code` | 5 | 0 | 0 | 0% |
| `delegate_readonly` | 4 | 0 | 1 | 0% |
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
| `other` | 241 | 57.1% |
| `edit` | 86 | 20.4% |
| `open` | 41 | 9.7% |
| `search` | 38 | 9% |
| `verify` | 16 | 3.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 21 | 58.3% |
| `testing` | 11 | 30.6% |
| `object-design` | 4 | 11.1% |

## Last 30 days

242 sessions.

**Ran to an end without a report:** 50 of 237 sessions whose last run the core recorded as `completed` — 21.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**379,067,739 tokens** over 282 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 280 of 282 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 596,583 | 3,416,656 | 12,145,033 | 25,491,973 | 379,067,739 |
| messages per session | 70 | 228 | 519 | 632 | 24,420 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 90 | 37.2% |
| `engineer` | 74 | 30.6% |
| `atomaton` | 66 | 27.3% |
| `architect` | 7 | 2.9% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,584 | 110 | 91 | 2.4% |
| `read` | 2,425 | 27 | 16 | 1.1% |
| `grep` | 1,261 | 18 | 1 | 1.4% |
| `edit` | 992 | 45 | 0 | 4.5% |
| `fetch` | 324 | 34 | 0 | 10.5% |
| `commit_and_push` | 181 | 9 | 0 | 5% |
| `check_merge_readiness` | 180 | 0 | 0 | 0% |
| `get_check_runs` | 171 | 5 | 0 | 2.9% |
| `get_pr` | 171 | 0 | 2 | 0% |
| `get_issue_comments` | 160 | 0 | 0 | 0% |
| `create_pr` | 137 | 22 | 0 | 16.1% |
| `get_issue` | 133 | 0 | 0 | 0% |
| `load_skill` | 132 | 0 | 0 | 0% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 95 | 4 | 0 | 4.2% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 80 | 1 | 0 | 1.3% |
| `merge_pr` | 75 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 71 | 6 | 0 | 8.5% |
| `update_pr` | 50 | 1 | 0 | 2% |
| `write` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 46 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 38 | 0 | 0 | 0% |
| `search_issues` | 30 | 0 | 1 | 0% |
| `list_prs` | 23 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 21 | 1 | 1 | 4.8% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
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
| `other` | 2,871 | 62.6% |
| `edit` | 619 | 13.5% |
| `search` | 577 | 12.6% |
| `open` | 289 | 6.3% |
| `verify` | 228 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 104 | 78.8% |
| `testing` | 11 | 8.3% |
| `web-search` | 9 | 6.8% |
| `object-design` | 4 | 3% |
| `pipeline-setup` | 2 | 1.5% |
| `environment` | 1 | 0.8% |
| `vector-design` | 1 | 0.8% |

## Last year

248 sessions.

**Ran to an end without a report:** 52 of 243 sessions whose last run the core recorded as `completed` — 21.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**382,679,569 tokens** over 287 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 285 of 287 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 596,583 | 3,416,656 | 12,145,033 | 25,491,973 | 382,679,569 |
| messages per session | 70 | 229 | 519 | 632 | 25,197 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 92 | 37.1% |
| `engineer` | 77 | 31% |
| `atomaton` | 67 | 27% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,820 | 113 | 94 | 2.3% |
| `read` | 2,506 | 27 | 16 | 1.1% |
| `grep` | 1,276 | 18 | 1 | 1.4% |
| `edit` | 1,015 | 45 | 0 | 4.4% |
| `fetch` | 326 | 34 | 0 | 10.4% |
| `commit_and_push` | 185 | 9 | 0 | 4.9% |
| `check_merge_readiness` | 182 | 0 | 0 | 0% |
| `get_pr` | 176 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 161 | 0 | 0 | 0% |
| `create_pr` | 140 | 22 | 0 | 15.7% |
| `load_skill` | 137 | 0 | 0 | 0% |
| `get_issue` | 134 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 97 | 4 | 0 | 4.1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 75 | 0 | 0 | 0% |
| `merge_pr` | 75 | 1 | 0 | 1.3% |
| `request_close_issue` | 74 | 6 | 0 | 8.1% |
| `write` | 53 | 0 | 0 | 0% |
| `update_pr` | 50 | 1 | 0 | 2% |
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
| `other` | 3,022 | 62.7% |
| `edit` | 634 | 13.2% |
| `search` | 616 | 12.8% |
| `open` | 319 | 6.6% |
| `verify` | 229 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 105 | 76.6% |
| `testing` | 11 | 8% |
| `web-search` | 9 | 6.6% |
| `object-design` | 4 | 2.9% |
| `environment` | 2 | 1.5% |
| `pipeline-setup` | 2 | 1.5% |
| `writing/japanese` | 2 | 1.5% |
| `delivery/pipeline-setup` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

## All time

260 sessions.

**Ran to an end without a report:** 52 of 243 sessions whose last run the core recorded as `completed` — 21.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**382,679,569 tokens** over 287 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 285 of 287 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 596,583 | 3,416,656 | 12,145,033 | 25,491,973 | 382,679,569 |
| messages per session | 67 | 228 | 519 | 632 | 25,235 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 92 | 35.4% |
| `engineer` | 88 | 33.8% |
| `atomaton` | 68 | 26.2% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,820 | 113 | 94 | 2.3% |
| `read` | 2,506 | 27 | 16 | 1.1% |
| `grep` | 1,276 | 18 | 1 | 1.4% |
| `edit` | 1,015 | 45 | 0 | 4.4% |
| `fetch` | 326 | 34 | 0 | 10.4% |
| `commit_and_push` | 185 | 9 | 0 | 4.9% |
| `check_merge_readiness` | 182 | 0 | 0 | 0% |
| `get_pr` | 176 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 161 | 0 | 0 | 0% |
| `create_pr` | 140 | 22 | 0 | 15.7% |
| `load_skill` | 137 | 0 | 0 | 0% |
| `get_issue` | 134 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 97 | 4 | 0 | 4.1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 75 | 0 | 0 | 0% |
| `merge_pr` | 75 | 1 | 0 | 1.3% |
| `request_close_issue` | 74 | 6 | 0 | 8.1% |
| `write` | 53 | 0 | 0 | 0% |
| `update_pr` | 50 | 1 | 0 | 2% |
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
| `other` | 3,022 | 62.7% |
| `edit` | 634 | 13.2% |
| `search` | 616 | 12.8% |
| `open` | 319 | 6.6% |
| `verify` | 229 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 105 | 76.6% |
| `testing` | 11 | 8% |
| `web-search` | 9 | 6.6% |
| `object-design` | 4 | 2.9% |
| `environment` | 2 | 1.5% |
| `pipeline-setup` | 2 | 1.5% |
| `writing/japanese` | 2 | 1.5% |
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
| **Atomaton Validate PR** | (all) | 115 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 15 |
| Atomaton Validate PR | `api repos/:repo/commits/df87e3db6b69d5b690c279d27359a81f60e76816/check-runs` | 12 |
| Atomaton Validate PR | `pr view` | 12 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 11 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 9 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 7 |
| Atomaton Validate PR | `workflow run` | 7 |
| Atomaton Validate PR | `api graphql` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/f5901ca8bd38bf64b97feb5a1576582b46c2f435/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 5 |
| Atomaton Validate PR | `workflow view` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 4 |
| Atomaton Validate PR | `run list` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Validate PR | `issue comment` | 2 |
| **Atomaton Sub-Issue Closed** | (all) | 55 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/comments` | 41 |
| Atomaton Sub-Issue Closed | `api graphql` | 7 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n` | 4 |
| Atomaton Sub-Issue Closed | `api repos/:repo/git/matching-refs/heads/atomaton/issue-297` | 1 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Sub-Issue Closed | `pr list` | 1 |
| **Atomaton Patrol** | (all) | 50 |
| Atomaton Patrol | `api graphql` | 14 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 3 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 1 |
| **Atomaton Manual Comment** | (all) | 20 |
| Atomaton Manual Comment | `run list` | 8 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 5 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 3 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 2 |
| **Atomaton Entry** | (all) | 2 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 2 |

Total: 242 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-24 00:00 | 12 | 181 | 10 | Atomaton Manual Comment: 2, Atomaton Validate PR: 52, Atomaton Check: 6, Atomaton Deploy Entry: 1, Atomaton New Release: 3, Atomaton Update: 15, Atomaton Patrol: 91, Atomaton PR Closed: 7, Atomaton Deploy: 4 |
| 2026-12-24 01:00 | 3 | 73 | 6 | Atomaton New Release: 2, Atomaton Patrol: 71 |
| 2026-12-24 02:00 | 3 | 73 | 6 | Atomaton Patrol: 71, Atomaton New Release: 2 |
| 2026-12-24 03:00 | 11 | 186 | 12 | Atomaton Update: 17, Atomaton Validate PR: 52, Atomaton New Release: 3, Atomaton Deploy Entry: 1, Atomaton Patrol: 95, Atomaton PR Closed: 7, Atomaton Deploy: 4, Atomaton Check: 7 |
| 2026-12-24 04:00 | 10 | 137 | 42 | Atomaton New Release: 2, Atomaton Patrol: 50, Atomaton Entry: 2, Atomaton Manual Comment: 20, Atomaton Sub-Issue Closed: 55, Atomaton Validate PR: 8 |
| 2026-12-24 05:00 | 8 | 107 | 18 | Atomaton Validate PR: 107 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51498844246#1** |  |  | 4 | 0 |  |  |
| 51498844246 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/65797440c88450b9260f793586d04f7fb3782b51...7d698ad8fafc20886731037bff5c05c3f0cb92b0` | 1 |  |  |  |
| 51498844246 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 51498844246 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51498844246 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| **51501638643#1** |  |  | 41 | 3 | 30 | 2 |
| 51501638643 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51501638643 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 4 |  |  |  |
| 51501638643 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51501638643 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51501638643 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51501638643 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51501638643 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51501638643 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51501638643 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 13 |  |  |  |
| 51501638643 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51501638643 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51501638643 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51501638643 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51506437299#1** |  |  | 2 | 0 |  |  |
| 51506437299 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51506437299 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51506663767#1** |  |  | 42 | 3 | 8 | 5 |
| 51506663767 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51506663767 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 4 |  |  |  |
| 51506663767 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51506663767 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51506663767 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51506663767 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51506663767 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51506663767 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51506663767 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51506663767 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51506663767 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51506663767 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51506663767 | Atomaton Patrol / dashboard | `api graphql` | 12 |  |  |  |
| 51506663767 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51507617416#1** |  |  | 1 | 0 |  |  |
| 51507617416 | Atomaton Entry / route | `api repos/:repo/issues/:n` | 1 |  |  |  |
| **51507614151#1** |  |  | 1 | 0 |  |  |
| 51507614151 | Atomaton Entry / route | `api repos/:repo/issues/:n` | 1 |  |  |  |
| **51507778465#1** |  |  | 2 | 0 |  |  |
| 51507778465 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51507778465 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **51507779692#1** |  |  | 55 | 36 |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/git/matching-refs/heads/atomaton/issue-297` | 1 |  |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / stop-run | `api graphql` | 3 |  |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / stop-run | `pr list` | 1 |  |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / check | `api graphql` | 1 |  |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / dashboard | `api graphql` | 2 |  |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / prune | `api repos/:repo/issues/:n/comments` | 38 |  |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / prune | `api graphql` | 1 |  |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51507779692 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| **51510257227#1** |  |  | 8 | 0 | 3 | 0 |
| 51510257227 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51510257227 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51510257227 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51510257227 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51510257227 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51512557778#1** |  |  | 9 | 1 |  |  |
| 51512557778 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 51512557778 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51512557778 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51512557778 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51512557778 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **51513259486#1** |  |  | 9 | 1 |  |  |
| 51513259486 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 51513259486 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51513259486 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51513259486 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51513259486 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **51513205338#1** |  |  | 8 | 1 |  |  |
| 51513205338 | Atomaton Validate PR / validate | `api repos/:repo/commits/df87e3db6b69d5b690c279d27359a81f60e76816/check-runs` | 2 |  |  |  |
| 51513205338 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51513205338 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51513205338 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51513205338 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51513205338 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51513205338 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51513675592#1** |  |  | 23 | 4 |  |  |
| 51513675592 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 51513675592 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51513675592 | Atomaton Validate PR / validate | `api graphql` | 3 |  |  |  |
| 51513675592 | Atomaton Validate PR / validate | `api repos/:repo/commits/df87e3db6b69d5b690c279d27359a81f60e76816/check-runs` | 2 |  |  |  |
| 51513675592 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51513675592 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51513675592 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51513675592 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51513675592 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51513675592 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51513675592 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51513904758#1** |  |  | 8 | 1 |  |  |
| 51513904758 | Atomaton Validate PR / validate | `api repos/:repo/commits/f5901ca8bd38bf64b97feb5a1576582b46c2f435/check-runs` | 2 |  |  |  |
| 51513904758 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51513904758 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51513904758 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51513904758 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51513904758 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51513904758 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51513978232#1** |  |  | 8 | 1 |  |  |
| 51513978232 | Atomaton Validate PR / validate | `api repos/:repo/commits/df87e3db6b69d5b690c279d27359a81f60e76816/check-runs` | 2 |  |  |  |
| 51513978232 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51513978232 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51513978232 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51513978232 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51513978232 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51513978232 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51514262966#1** |  |  | 7 | 1 |  |  |
| 51514262966 | Atomaton Validate PR / validate | `api repos/:repo/commits/df87e3db6b69d5b690c279d27359a81f60e76816/check-runs` | 2 |  |  |  |
| 51514262966 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51514262966 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51514262966 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51514262966 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51514262966 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51514452202#1** |  |  | 8 | 1 |  |  |
| 51514452202 | Atomaton Validate PR / validate | `api repos/:repo/commits/df87e3db6b69d5b690c279d27359a81f60e76816/check-runs` | 2 |  |  |  |
| 51514452202 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51514452202 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51514452202 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51514452202 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51514452202 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51514452202 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51514466226#1** |  |  | 23 | 4 |  |  |
| 51514466226 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 51514466226 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51514466226 | Atomaton Validate PR / validate | `api graphql` | 3 |  |  |  |
| 51514466226 | Atomaton Validate PR / validate | `api repos/:repo/commits/f5901ca8bd38bf64b97feb5a1576582b46c2f435/check-runs` | 2 |  |  |  |
| 51514466226 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51514466226 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51514466226 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51514466226 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51514466226 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51514466226 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51514466226 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51514504579#1** |  |  | 22 | 5 |  |  |
| 51514504579 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51514504579 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 51514504579 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51514504579 | Atomaton Validate PR / validate | `api repos/:repo/commits/df87e3db6b69d5b690c279d27359a81f60e76816/check-runs` | 2 |  |  |  |
| 51514504579 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 51514504579 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51514504579 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51514504579 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51514504579 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51514504579 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51514707502#1** |  |  | 8 | 1 |  |  |
| 51514707502 | Atomaton Validate PR / validate | `api repos/:repo/commits/f5901ca8bd38bf64b97feb5a1576582b46c2f435/check-runs` | 2 |  |  |  |
| 51514707502 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51514707502 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51514707502 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51514707502 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51514707502 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51514707502 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
