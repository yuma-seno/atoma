# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2027-01-01.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 111 | 0% | 95 | 505 | 9 | 9.3 |
| Last 30 days | 662 | 2.1% | 85 | 1,714 | 9 | 8.1 |
| Last year | 705 | 2.8% | 86 | 1,714 | 9 | 8.3 |
| All time | 705 | 2.8% | 86 | 1,714 | 9 | 8.3 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 685 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

35 sessions.

**Ran to an end without a report:** 7 of 35 sessions whose last run the core recorded as `completed` — 20%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**36,442,111 tokens** over 45 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**81.4% of that prompt was served from cache**, over the 44 of 45 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 528,840 | 1,740,821 | 2,945,397 | 2,945,397 | 36,442,111 |
| messages per session | 78 | 106 | 131 | 131 | 2,653 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 17 | 48.6% |
| `engineer` | 13 | 37.1% |
| `atomaton` | 5 | 14.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 286 | 2 | 0 | 0.7% |
| `bash` | 229 | 11 | 5 | 4.8% |
| `grep` | 115 | 9 | 1 | 7.8% |
| `load_skill` | 62 | 1 | 0 | 1.6% |
| `get_job_log` | 51 | 0 | 0 | 0% |
| `check_merge_readiness` | 50 | 0 | 0 | 0% |
| `fetch` | 50 | 3 | 0 | 6% |
| `get_issue_comments` | 34 | 0 | 0 | 0% |
| `commit_and_push` | 26 | 0 | 0 | 0% |
| `get_pr` | 24 | 0 | 0 | 0% |
| `get_workflow_run` | 21 | 0 | 0 | 0% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `get_pr_reviews` | 11 | 0 | 0 | 0% |
| `get_issue` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `search_issues` | 10 | 0 | 1 | 0% |
| `edit` | 9 | 2 | 0 | 22.2% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `create_pr` | 7 | 0 | 0 | 0% |
| `search_public_issues` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 6 | 0 | 0 | 0% |
| `merge_pr` | 5 | 1 | 0 | 20% |
| `request_close_issue` | 5 | 1 | 0 | 20% |
| `delegate` | 4 | 0 | 0 | 0% |
| `search_code` | 4 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 2 | 0 | 66.7% |
| `create_root_issue` | 2 | 1 | 0 | 50% |
| `delegate_large` | 2 | 0 | 0 | 0% |
| `get_check_runs` | 2 | 0 | 0 | 0% |
| `glob` | 2 | 0 | 0 | 0% |
| `hand_off_after_ci` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `write` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 114 | 49.8% |
| `edit` | 42 | 18.3% |
| `open` | 41 | 17.9% |
| `search` | 23 | 10% |
| `verify` | 9 | 3.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 30 | 48.4% |
| `testing` | 19 | 30.6% |
| `object-design` | 11 | 17.7% |
| `agent-prompt-surface` | 1 | 1.6% |
| `pipeline-setup` | 1 | 1.6% |

## Last 30 days

265 sessions.

**Ran to an end without a report:** 53 of 261 sessions whose last run the core recorded as `completed` — 20.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**409,060,560 tokens** over 325 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.6% of that prompt was served from cache**, over the 322 of 325 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 568,984 | 3,042,107 | 11,157,973 | 25,491,973 | 409,060,560 |
| messages per session | 72 | 220 | 519 | 632 | 26,004 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 102 | 38.5% |
| `engineer` | 83 | 31.3% |
| `atomaton` | 68 | 25.7% |
| `architect` | 7 | 2.6% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,551 | 112 | 96 | 2.5% |
| `read` | 2,602 | 28 | 17 | 1.1% |
| `grep` | 1,292 | 26 | 2 | 2% |
| `edit` | 954 | 46 | 0 | 4.8% |
| `fetch` | 362 | 41 | 0 | 11.3% |
| `check_merge_readiness` | 226 | 0 | 0 | 0% |
| `commit_and_push` | 201 | 9 | 1 | 4.5% |
| `load_skill` | 198 | 2 | 0 | 1% |
| `get_issue_comments` | 188 | 0 | 0 | 0% |
| `get_pr` | 180 | 0 | 2 | 0% |
| `get_check_runs` | 160 | 5 | 0 | 3.1% |
| `get_issue` | 139 | 0 | 0 | 0% |
| `create_pr` | 136 | 19 | 0 | 14% |
| `get_pr_diff` | 107 | 4 | 0 | 3.7% |
| `get_branch` | 91 | 0 | 0 | 0% |
| `list` | 83 | 0 | 0 | 0% |
| `merge_pr` | 79 | 2 | 0 | 2.5% |
| `get_pr_reviews` | 74 | 0 | 0 | 0% |
| `glob` | 73 | 2 | 0 | 2.7% |
| `request_close_issue` | 73 | 7 | 0 | 9.6% |
| `update_pr` | 65 | 1 | 0 | 1.5% |
| `get_job_log` | 56 | 0 | 0 | 0% |
| `write` | 48 | 0 | 0 | 0% |
| `search_issues` | 40 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `list_pr_review_comments` | 38 | 0 | 0 | 0% |
| `search_code` | 34 | 0 | 0 | 0% |
| `get_workflow_run` | 27 | 0 | 0 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_large` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 1 | 0 | 6.7% |
| `search_remote_code` | 14 | 4 | 0 | 28.6% |
| `delegate_readonly` | 13 | 0 | 1 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `search_public_issues` | 9 | 0 | 0 | 0% |
| `delegate_readonly_large` | 6 | 0 | 0 | 0% |
| `list_issues` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `hand_off_after_ci` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,841 | 62.4% |
| `edit` | 637 | 14% |
| `search` | 566 | 12.4% |
| `open` | 279 | 6.1% |
| `verify` | 228 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 133 | 67.2% |
| `testing` | 34 | 17.2% |
| `object-design` | 17 | 8.6% |
| `web-search` | 9 | 4.5% |
| `pipeline-setup` | 3 | 1.5% |
| `agent-prompt-surface` | 1 | 0.5% |
| `vector-design` | 1 | 0.5% |

## Last year

287 sessions.

**Ran to an end without a report:** 59 of 282 sessions whose last run the core recorded as `completed` — 20.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**426,446,416 tokens** over 345 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.5% of that prompt was served from cache**, over the 342 of 345 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 578,862 | 2,889,017 | 11,157,973 | 25,491,973 | 426,446,416 |
| messages per session | 72 | 220 | 519 | 632 | 28,197 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 113 | 39.4% |
| `engineer` | 90 | 31.4% |
| `atomaton` | 72 | 25.1% |
| `architect` | 7 | 2.4% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 5,060 | 124 | 101 | 2.5% |
| `read` | 2,832 | 29 | 17 | 1% |
| `grep` | 1,426 | 27 | 2 | 1.9% |
| `edit` | 1,026 | 47 | 0 | 4.6% |
| `fetch` | 393 | 41 | 0 | 10.4% |
| `check_merge_readiness` | 240 | 0 | 0 | 0% |
| `commit_and_push` | 213 | 9 | 1 | 4.2% |
| `load_skill` | 211 | 2 | 0 | 0.9% |
| `get_pr` | 202 | 0 | 2 | 0% |
| `get_issue_comments` | 198 | 0 | 0 | 0% |
| `get_check_runs` | 177 | 5 | 0 | 2.8% |
| `create_pr` | 147 | 22 | 0 | 15% |
| `get_issue` | 146 | 0 | 0 | 0% |
| `get_pr_diff` | 117 | 4 | 0 | 3.4% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 95 | 0 | 0 | 0% |
| `get_pr_reviews` | 86 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `merge_pr` | 82 | 2 | 0 | 2.4% |
| `request_close_issue` | 81 | 7 | 0 | 8.6% |
| `update_pr` | 65 | 1 | 0 | 1.5% |
| `get_job_log` | 56 | 0 | 0 | 0% |
| `write` | 54 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 43 | 0 | 0 | 0% |
| `search_issues` | 40 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `get_workflow_run` | 27 | 0 | 0 | 0% |
| `list_prs` | 27 | 0 | 2 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `create_root_issue` | 19 | 1 | 0 | 5.3% |
| `delegate_readonly` | 19 | 0 | 1 | 0% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_large` | 18 | 0 | 0 | 0% |
| `search_remote_code` | 14 | 4 | 0 | 28.6% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `search_public_issues` | 9 | 0 | 0 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `list_issues` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `hand_off_after_ci` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,140 | 62.1% |
| `edit` | 677 | 13.4% |
| `search` | 641 | 12.7% |
| `open` | 361 | 7.1% |
| `verify` | 241 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 141 | 66.8% |
| `testing` | 34 | 16.1% |
| `object-design` | 17 | 8.1% |
| `web-search` | 9 | 4.3% |
| `pipeline-setup` | 3 | 1.4% |
| `environment` | 2 | 0.9% |
| `writing/japanese` | 2 | 0.9% |
| `agent-prompt-surface` | 1 | 0.5% |
| `delivery/pipeline-setup` | 1 | 0.5% |
| `vector-design` | 1 | 0.5% |

## All time

316 sessions.

**Ran to an end without a report:** 59 of 282 sessions whose last run the core recorded as `completed` — 20.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 29 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**426,446,416 tokens** over 345 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.5% of that prompt was served from cache**, over the 342 of 345 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 578,862 | 2,889,017 | 11,157,973 | 25,491,973 | 426,446,416 |
| messages per session | 65 | 212 | 353 | 632 | 28,320 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 130 | 41.1% |
| `engineer` | 101 | 32% |
| `atomaton` | 73 | 23.1% |
| `architect` | 7 | 2.2% |
| `antigravity-engineer` | 2 | 0.6% |
| `antigravity-test` | 2 | 0.6% |
| `designer` | 1 | 0.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 5,060 | 124 | 101 | 2.5% |
| `read` | 2,832 | 29 | 17 | 1% |
| `grep` | 1,426 | 27 | 2 | 1.9% |
| `edit` | 1,026 | 47 | 0 | 4.6% |
| `fetch` | 393 | 41 | 0 | 10.4% |
| `check_merge_readiness` | 240 | 0 | 0 | 0% |
| `commit_and_push` | 213 | 9 | 1 | 4.2% |
| `load_skill` | 211 | 2 | 0 | 0.9% |
| `get_pr` | 202 | 0 | 2 | 0% |
| `get_issue_comments` | 198 | 0 | 0 | 0% |
| `get_check_runs` | 177 | 5 | 0 | 2.8% |
| `create_pr` | 147 | 22 | 0 | 15% |
| `get_issue` | 146 | 0 | 0 | 0% |
| `get_pr_diff` | 117 | 4 | 0 | 3.4% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 95 | 0 | 0 | 0% |
| `get_pr_reviews` | 86 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `merge_pr` | 82 | 2 | 0 | 2.4% |
| `request_close_issue` | 81 | 7 | 0 | 8.6% |
| `update_pr` | 65 | 1 | 0 | 1.5% |
| `get_job_log` | 56 | 0 | 0 | 0% |
| `write` | 54 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 43 | 0 | 0 | 0% |
| `search_issues` | 40 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `get_workflow_run` | 27 | 0 | 0 | 0% |
| `list_prs` | 27 | 0 | 2 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `create_root_issue` | 19 | 1 | 0 | 5.3% |
| `delegate_readonly` | 19 | 0 | 1 | 0% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_large` | 18 | 0 | 0 | 0% |
| `search_remote_code` | 14 | 4 | 0 | 28.6% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `search_public_issues` | 9 | 0 | 0 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `list_issues` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `hand_off_after_ci` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,140 | 62.1% |
| `edit` | 677 | 13.4% |
| `search` | 641 | 12.7% |
| `open` | 361 | 7.1% |
| `verify` | 241 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 141 | 66.8% |
| `testing` | 34 | 16.1% |
| `object-design` | 17 | 8.1% |
| `web-search` | 9 | 4.3% |
| `pipeline-setup` | 3 | 1.4% |
| `environment` | 2 | 0.9% |
| `writing/japanese` | 2 | 0.9% |
| `agent-prompt-surface` | 1 | 0.5% |
| `delivery/pipeline-setup` | 1 | 0.5% |
| `vector-design` | 1 | 0.5% |

## Degraded answers

A tool can answer and report that it answered badly — a search that came back unranked, a log that went nowhere. The call succeeded, so it is neither a failure nor a refusal, and it is easy for one of these to run for months with nobody reading it. **Read `last seen` before `reports`**: an old count is a fixed fault. That date is when the session file was last written, which is the run that touched it last and not necessarily the run that reported the problem — so it errs recent.

Nothing reported a problem alongside an answer.

## Never used

Over all time, because something used once a year is still used. Each of these sits in the prompt of every run and returns nothing.

Every declared server has been called at least once.

Skills never loaded:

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
| `atomaton-github-mcp/check_merge_readiness` | 51 | 458 | 9.0 | `pr view` 55, `api repos/:repo/pulls/:n/files` 54, `api repos/:repo/actions/runs` 51, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 51, `api repos/:repo/issues/:n/comments` 51, `api repos/:repo/rules/branches/main` 51, `api graphql` 35, `api repos/:repo/collaborators/yuma-seno/permission` 8, `api repos/:repo/commits/7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8/check-runs` 4, `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` 4, `api repos/:repo/commits/c6ac53fbb53db7ee2d471df7f684081fc5b2e451/check-runs` 4, `api repos/:repo/compare/main...7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8` 4, `api repos/:repo/compare/main...b34f84d7ae26f0a576c281d5db6e48ec866e6635` 4, `api repos/:repo/compare/main...c6ac53fbb53db7ee2d471df7f684081fc5b2e451` 4, `api repos/:repo/commits/1d8d0572c6757df3649b1ca13b53f6b194a63e0a/check-runs` 3, `api repos/:repo/commits/2c32e4f0efb3049449c81e39074a5f7e82f2f2a6/check-runs` 3, `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 3, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 3, `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/check-runs` 3, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 3, `api repos/:repo/compare/main...1d8d0572c6757df3649b1ca13b53f6b194a63e0a` 3, `api repos/:repo/compare/main...2c32e4f0efb3049449c81e39074a5f7e82f2f2a6` 3, `api repos/:repo/compare/main...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` 3, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 3, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 3, `api repos/:repo/compare/main...c7aa0c98363e4967608551afbea4e6b6781c9466` 3, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 3, `api repos/:repo/commits/4e9540a4b0dd2876fc5cd14a4fb9869c3d5fb22c/check-runs` 2, `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` 2, `api repos/:repo/commits/c924d3f5883da3c2968d208b7f18bbd506b1045c/check-runs` 2, `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` 2, `api repos/:repo/compare/main...4e9540a4b0dd2876fc5cd14a4fb9869c3d5fb22c` 2, `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` 2, `api repos/:repo/compare/main...c924d3f5883da3c2968d208b7f18bbd506b1045c` 2, `api repos/:repo/compare/main...f32f8e6afc410e9366ee0658a9ec1287fbe98766` 2, `api repos/:repo/commits/29c4b88f4b5dc4dc207515acf07d9b357f881466/check-runs` 1, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` 1, `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` 1, `api repos/:repo/commits/618b3fdeebb060ee931576e5a7347cb452d2fad1/check-runs` 1, `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` 1, `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...29c4b88f4b5dc4dc207515acf07d9b357f881466` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb` 1, `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` 1, `api repos/:repo/compare/main...618b3fdeebb060ee931576e5a7347cb452d2fad1` 1, `api repos/:repo/compare/main...6359a19560ad886a1571db48b6f27726b2a27c33` 1, `api repos/:repo/compare/main...8753a97700bedd4249734fce2c8d14d7b97c16d5` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/commit_and_push` | 20 | 196 | 9.8 | `api repos/:repo/issues/:n` 51, `api repos/:repo/issues/:n/comments` 49, `api graphql` 20, `pr list` 20, `api repos/:repo/pulls/:n/files` 15, `run list` 14, `workflow run` 14, `api repos/:repo/actions/runs/:n/jobs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1 |
| `atomaton-github-mcp/get_issue_comments` | 37 | 122 | 3.3 | `api graphql` 85, `issue view` 37 |
| `atomaton-github-mcp/merge_pr` | 5 | 115 | 23.0 | `api repos/:repo/issues/:n/comments` 28, `api graphql` 18, `api repos/:repo/issues/:n` 14, `workflow run` 8, `api repos/:repo/actions/runs` 4, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 4, `api repos/:repo/pulls` 4, `api repos/:repo/pulls/:n/files` 4, `api repos/:repo/rules/branches/main` 4, `pr merge` 4, `pr view` 4, `workflow view` 4, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 1, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 1, `api repos/:repo/commits/c6ac53fbb53db7ee2d471df7f684081fc5b2e451/check-runs` 1, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 1, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 1, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 1, `api repos/:repo/compare/main...c6ac53fbb53db7ee2d471df7f684081fc5b2e451` 1, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 1, `api repos/:repo/git/refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/refs/heads/atomaton/issue-385` 1 |
| `atomaton-github-mcp/update_pr` | 11 | 94 | 8.5 | `api repos/:repo/issues/:n` 31, `api repos/:repo/issues/:n/comments` 24, `api repos/:repo/collaborators` 11, `pr edit` 11, `pr view` 11, `api graphql` 6 |
| `atomaton-github-mcp/create_pr` | 5 | 83 | 16.6 | `api repos/:repo/issues/:n/comments` 21, `api graphql` 13, `api repos/:repo/issues/:n` 13, `api repos/:repo/collaborators` 5, `api repos/:repo/issues/comments/:n` 5, `api repos/:repo/pulls/:n/files` 5, `issue comment` 5, `pr create` 5, `run list` 5, `workflow run` 5, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-search-mcp/search_issues` | 9 | 79 | 8.8 | `api repos/:repo/issues/:n/comments` 41, `api repos/:repo/issues` 21, `api repos/:repo/issues/:n` 10, `api graphql` 4, `api rate_limit` 3 |
| `atomaton-github-mcp/get_issue` | 11 | 44 | 4.0 | `api graphql` 33, `issue view` 11 |
| `atomaton-github-mcp/get_workflow_run` | 19 | 38 | 2.0 | `api repos/:repo/actions/runs/:n` 19, `api repos/:repo/actions/runs/:n/jobs` 19 |
| `atomaton-github-mcp/request_close_issue` | 5 | 38 | 7.6 | `api graphql` 12, `api repos/:repo/issues/:n` 10, `issue view` 5, `issue comment` 4, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1 |
| `atomaton-github-mcp/get_job_log` | 34 | 34 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 34 |
| `atomaton-github-mcp/create_root_issue` | 2 | 31 | 15.5 | `api repos/:repo/issues/:n/comments` 8, `api repos/:repo/issues/:n` 7, `api graphql` 5, `api repos/:repo/collaborators` 2, `issue comment` 2, `issue list` 2, `api repos/:repo/issues/:n/labels` 1, `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` 1, `issue create` 1, `label create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr` | 27 | 27 | 1.0 | `pr view` 27 |
| `atomaton-github-mcp/get_pr_diff` | 20 | 20 | 1.0 | `api repos/:repo/pulls/:n` 20 |
| `atomaton-github-public-mcp/search_public_issues` | 8 | 16 | 2.0 | `api rate_limit` 8, `api search/issues` 8 |
| `atomaton-github-public-mcp/read_public_thread` | 6 | 16 | 2.7 | `api repos/:repo/issues/:n` 6, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 15 | 5.0 | `api graphql` 5, `api repos/:repo/issues/:n/comments` 2, `pr list` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n` 1, `api repos/:repo/pulls/:n/files` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 13 | 13 | 1.0 | `pr view` 13 |
| `atomaton-github-mcp/list_workflow_runs` | 10 | 10 | 1.0 | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 7, `api repos/:repo/actions/runs` 3 |
| `atomaton-github-mcp/get_branch` | 7 | 7 | 1.0 | `api repos/:repo/branches/atomaton/issue-385` 6, `api repos/:repo/branches/atomaton/issue-386` 1 |
| `atomaton-github-mcp/search_remote_code` | 1 | 7 | 7.0 | `api rate_limit` 4, `search code` 3 |
| `atomaton-github-mcp/list_prs` | 3 | 6 | 2.0 | `api graphql` 3, `pr list` 3 |
| `atomaton-github-mcp/hand_off_after_ci` | 1 | 5 | 5.0 | `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/:n/comments` 1, `issue comment` 1, `pr view` 1 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/get_check_runs` | 1 | 1 | 1.0 | `api repos/:repo/commits/atomaton/issue-385/check-runs` 1 |
| `atomaton-files-mcp/read` | 656 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 271 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 148 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 68 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 58 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 32 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 11 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 7 | 0 | 0.0 |  |
| `atomaton-files-mcp/list@untrusted` | 6 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 5 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 4 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 4 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_large` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly_large` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 1 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 255 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 63 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 39 |
| Atomaton Runner | `run list` | 24 |
| Atomaton Runner | `pr view` | 23 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 18 |
| Atomaton Runner | `api graphql` | 14 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 10 |
| Atomaton Runner | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` | 9 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 6 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |
| Atomaton Runner | `api repos/:repo/compare/main...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` | 6 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 5 |
| Atomaton Runner | `api rate_limit` | 4 |
| Atomaton Runner | `issue view` | 4 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 3 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 3 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Runner | `api repos/:repo/collaborators` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 2 |
| Atomaton Runner | `label create` | 2 |
| Atomaton Runner | `workflow run` | 2 |
| Atomaton Runner | `api repos/:repo/commits/2f3aadc48570f46246901eb3f737fb582e2b69c8/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Runner | `issue comment` | 1 |
| Atomaton Runner | `pr list` | 1 |
| **Atomaton Validate PR** | (all) | 241 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 45 |
| Atomaton Validate PR | `release download` | 37 |
| Atomaton Validate PR | `pr view` | 27 |
| Atomaton Validate PR | `run list` | 16 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 12 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 9 |
| Atomaton Validate PR | `issue list` | 9 |
| Atomaton Validate PR | `api graphql` | 8 |
| Atomaton Validate PR | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 7 |
| Atomaton Validate PR | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` | 7 |
| Atomaton Validate PR | `workflow run` | 7 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/d930ed5b45612cff499acaf98209a6dca9e28787/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 5 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/2f3aadc48570f46246901eb3f737fb582e2b69c8/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2f3aadc48570f46246901eb3f737fb582e2b69c8` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...d930ed5b45612cff499acaf98209a6dca9e28787` | 3 |
| Atomaton Validate PR | `workflow view` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/statuses` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/2f3aadc48570f46246901eb3f737fb582e2b69c8/statuses` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/d930ed5b45612cff499acaf98209a6dca9e28787/statuses` | 1 |
| **Atomaton Patrol** | (all) | 85 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 31 |
| Atomaton Patrol | `api graphql` | 17 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/2f3aadc48570f46246901eb3f737fb582e2b69c8/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 1 |
| Atomaton Patrol | `pr view` | 1 |
| **Atomaton Manual Comment** | (all) | 24 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 5 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 5 |
| Atomaton Manual Comment | `run list` | 5 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 1 |
| Atomaton Manual Comment | `pr view` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton Check** | (all) | 22 |
| Atomaton Check | `api repos/:repo/issues/:n` | 4 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 4 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 4 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 2 |
| Atomaton Check | `pr view` | 2 |
| Atomaton Check | `run list` | 2 |
| Atomaton Check | `workflow run` | 2 |
| Atomaton Check | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/2f3aadc48570f46246901eb3f737fb582e2b69c8/check-runs` | 1 |
| **Atomaton Update** | (all) | 22 |
| Atomaton Update | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Update | `pr list` | 3 |
| Atomaton Update | `api repos/:repo/issues/:n` | 2 |
| Atomaton Update | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Update | `release download` | 2 |
| Atomaton Update | `api rate_limit` | 1 |
| Atomaton Update | `api repos/:repo` | 1 |
| Atomaton Update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |
| Atomaton Update | `api repos/:repo/releases/latest` | 1 |
| Atomaton Update | `issue comment` | 1 |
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

Total: 653 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2027-01-01 07:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2027-01-01 08:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2027-01-01 09:00 | 3 | 58 | 0 | Atomaton New Release: 2, Atomaton Patrol: 56 |
| 2027-01-01 10:00 | 3 | 56 | 0 | Atomaton Patrol: 54, Atomaton New Release: 2 |
| 2027-01-01 11:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2027-01-01 12:00 | 19 | 653 | 117 | Atomaton Validate PR: 241, Atomaton Check: 22, Atomaton New Release: 4, Atomaton Update: 22, Atomaton Deploy Entry: 0, Atomaton Patrol: 85, Atomaton Runner: 255, Atomaton Manual Comment: 24 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2027-01-01 07:00 | 4980 / 5000 | 4986 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 08:00 | 4992 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 09:00 | 4984 / 5000 | 4998 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 10:00 | 4989 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 11:00 | 4989 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 12:00 | 4798 / 5000 | 4964 / 5000 | 30 / 30 | 10 / 10 | 4983 / 5000 | 4964 / 5000 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **53132758052#1** |  |  | 19 | 0 | 3 | -5 |
| 53132758052 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53132758052 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53132758052 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53132758052 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53132758052 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53132758052 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53132758052 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53132758052 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53132758052 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| 53132758052 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| **53136476025#1** |  |  | 4 | 0 |  |  |
| 53136476025 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 53136476025 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53136476025 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 53136476025 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **53136523400#1** |  |  | 0 | 0 |  |  |
| **53136491156#1** |  |  | 22 | 1 |  |  |
| 53136491156 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 53136491156 | Atomaton Update / update | `pr list` | 3 |  |  |  |
| 53136491156 | Atomaton Update / update | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53136491156 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 2 |  |  |  |
| 53136491156 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 53136491156 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 53136491156 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 53136491156 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 53136491156 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53136491156 | Atomaton Update / update | `issue comment` | 1 |  |  |  |
| 53136491156 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 53136491156 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 53136491156 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 53136491156 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 53136491156 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **53136537719#1** |  |  | 19 | 1 |  |  |
| 53136537719 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53136537719 | Atomaton Validate PR / machinery | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2f3aadc48570f46246901eb3f737fb582e2b69c8` | 1 |  |  |  |
| 53136537719 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53136537719 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53136537719 | Atomaton Validate PR / validate | `api repos/:repo/commits/2f3aadc48570f46246901eb3f737fb582e2b69c8/check-runs` | 2 |  |  |  |
| 53136537719 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53136537719 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53136537719 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53136537719 | Atomaton Validate PR / validate | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2f3aadc48570f46246901eb3f737fb582e2b69c8` | 1 |  |  |  |
| 53136537719 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53136537719 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53136537719 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53136537719 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53136537719 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53136644537#1** |  |  | 11 | 1 |  |  |
| 53136644537 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53136644537 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53136644537 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53136644537 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 2 |  |  |  |
| 53136644537 | Atomaton Check / signal-validation | `api repos/:repo/commits/2f3aadc48570f46246901eb3f737fb582e2b69c8/check-runs` | 1 |  |  |  |
| 53136644537 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53136644537 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53136644537 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53136672340#1** |  |  | 54 | 2 | 10 | 4 |
| 53136672340 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53136672340 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 8 |  |  |  |
| 53136672340 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53136672340 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53136672340 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53136672340 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53136672340 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53136672340 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53136672340 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 53136672340 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53136672340 | Atomaton Patrol / patrol | `api graphql` | 1 |  |  |  |
| 53136672340 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53136672340 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53136672340 | Atomaton Patrol / patrol | `api repos/:repo/commits/2f3aadc48570f46246901eb3f737fb582e2b69c8/check-runs` | 1 |  |  |  |
| 53136672340 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 53136672340 | Atomaton Patrol / patrol | `pr view` | 1 |  |  |  |
| 53136672340 | Atomaton Patrol / dashboard | `api graphql` | 16 |  |  |  |
| 53136672340 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53136948414#1** |  |  | 33 | 8 |  |  |
| 53136948414 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53136948414 | Atomaton Validate PR / machinery | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2f3aadc48570f46246901eb3f737fb582e2b69c8` | 1 |  |  |  |
| 53136948414 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `api repos/:repo/commits/2f3aadc48570f46246901eb3f737fb582e2b69c8/check-runs` | 2 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `api repos/:repo/commits/2f3aadc48570f46246901eb3f737fb582e2b69c8/statuses` | 1 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2f3aadc48570f46246901eb3f737fb582e2b69c8` | 1 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53136948414 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53137471446#1** |  |  | 19 | 1 |  |  |
| 53137471446 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53137471446 | Atomaton Validate PR / machinery | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` | 1 |  |  |  |
| 53137471446 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53137471446 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53137471446 | Atomaton Validate PR / validate | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` | 2 |  |  |  |
| 53137471446 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53137471446 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53137471446 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53137471446 | Atomaton Validate PR / validate | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` | 1 |  |  |  |
| 53137471446 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53137471446 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53137471446 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53137471446 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53137471446 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53137086891#1** |  |  | 117 | 26 | 43 | 12 |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 24 |  |  |  |
| 53137086891 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 53137086891 | Atomaton Runner / run | `pr view` | 9 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 8 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api graphql` | 5 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 3 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` | 2 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 53137086891 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/commits/2f3aadc48570f46246901eb3f737fb582e2b69c8/check-runs` | 1 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/compare/main...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` | 1 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 53137086891 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 53137086891 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 53137086891 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 53137086891 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 53137086891 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **53137607597#1** |  |  | 18 | 1 |  |  |
| 53137607597 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53137607597 | Atomaton Validate PR / machinery | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` | 1 |  |  |  |
| 53137607597 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53137607597 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53137607597 | Atomaton Validate PR / validate | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` | 2 |  |  |  |
| 53137607597 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53137607597 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53137607597 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53137607597 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53137607597 | Atomaton Validate PR / validate | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` | 1 |  |  |  |
| 53137607597 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53137607597 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53137607597 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **53137634460#1** |  |  | 11 | 1 |  |  |
| 53137634460 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53137634460 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53137634460 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53137634460 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 2 |  |  |  |
| 53137634460 | Atomaton Check / signal-validation | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` | 1 |  |  |  |
| 53137634460 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53137634460 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53137634460 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53138077867#1** |  |  | 48 | 13 |  |  |
| 53138077867 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53138077867 | Atomaton Validate PR / machinery | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` | 1 |  |  |  |
| 53138077867 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `api graphql` | 4 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` | 2 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/statuses` | 1 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` | 1 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53138077867 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53138217524#1** |  |  | 138 | 26 | 25 | -32 |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 33 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 15 |  |  |  |
| 53138217524 | Atomaton Runner / run | `pr view` | 14 |  |  |  |
| 53138217524 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 10 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api graphql` | 9 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` | 7 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 7 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 5 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/compare/main...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` | 5 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 53138217524 | Atomaton Runner / run | `issue view` | 3 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 53138217524 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 53138217524 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| **53139460456#1** |  |  | 31 | 0 | 27 | 4 |
| 53139460456 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53139460456 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 23 |  |  |  |
| 53139460456 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53139460456 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53139460456 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53139460456 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53139478611#1** |  |  | 24 | 10 |  |  |
| 53139478611 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 53139478611 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 53139478611 | Atomaton Manual Comment / parse | `run list` | 5 |  |  |  |
| 53139478611 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |  |  |  |
| 53139478611 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 2 |  |  |  |
| 53139478611 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53139478611 | Atomaton Manual Comment / parse | `pr view` | 1 |  |  |  |
| 53139478611 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |  |  |
| **53139515753#1** |  |  | 27 | 10 |  |  |
| 53139515753 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53139515753 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53139515753 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53139515753 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53139515753 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 53139515753 | Atomaton Validate PR / validate | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` | 2 |  |  |  |
| 53139515753 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53139515753 | Atomaton Validate PR / validate | `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/statuses` | 1 |  |  |  |
| 53139515753 | Atomaton Validate PR / validate | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` | 1 |  |  |  |
| 53139515753 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53139515753 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53139515753 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53139846981#1** |  |  | 16 | 1 |  |  |
| 53139846981 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53139846981 | Atomaton Validate PR / validate | `api repos/:repo/commits/d930ed5b45612cff499acaf98209a6dca9e28787/check-runs` | 2 |  |  |  |
| 53139846981 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53139846981 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53139846981 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53139846981 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53139846981 | Atomaton Validate PR / validate | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...d930ed5b45612cff499acaf98209a6dca9e28787` | 1 |  |  |  |
| 53139846981 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53139846981 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53139846981 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53139846981 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53139846981 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53139942422#1** |  |  | 15 | 1 |  |  |
| 53139942422 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53139942422 | Atomaton Validate PR / validate | `api repos/:repo/commits/d930ed5b45612cff499acaf98209a6dca9e28787/check-runs` | 2 |  |  |  |
| 53139942422 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53139942422 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53139942422 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53139942422 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53139942422 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53139942422 | Atomaton Validate PR / validate | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...d930ed5b45612cff499acaf98209a6dca9e28787` | 1 |  |  |  |
| 53139942422 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53139942422 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53139942422 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **53140276968#1** |  |  | 46 | 14 |  |  |
| 53140276968 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `api graphql` | 4 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `api repos/:repo/commits/d930ed5b45612cff499acaf98209a6dca9e28787/check-runs` | 2 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `api repos/:repo/commits/d930ed5b45612cff499acaf98209a6dca9e28787/statuses` | 1 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `api repos/:repo/compare/3a341362b63186a0ed6858593ae0bc093f631912...d930ed5b45612cff499acaf98209a6dca9e28787` | 1 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53140276968 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
