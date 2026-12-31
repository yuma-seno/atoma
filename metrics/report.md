# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 108 | 0% | 92 | 505 | 9 | 8.9 |
| Last 30 days | 660 | 2.1% | 85 | 1,714 | 9 | 8.0 |
| Last year | 698 | 2.9% | 86 | 1,714 | 9 | 8.1 |
| All time | 698 | 2.9% | 86 | 1,714 | 9 | 8.1 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 678 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

33 sessions.

**Ran to an end without a report:** 6 of 33 sessions whose last run the core recorded as `completed` — 18.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**28,457,644 tokens** over 44 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.6% of that prompt was served from cache**, over the 43 of 44 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 429,709 | 1,417,500 | 1,941,214 | 1,941,214 | 28,457,644 |
| messages per session | 74 | 106 | 131 | 131 | 2,442 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 17 | 51.5% |
| `engineer` | 11 | 33.3% |
| `atomaton` | 5 | 15.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 237 | 2 | 0 | 0.8% |
| `bash` | 198 | 9 | 5 | 4.5% |
| `grep` | 102 | 8 | 1 | 7.8% |
| `load_skill` | 68 | 1 | 0 | 1.5% |
| `fetch` | 57 | 4 | 0 | 7% |
| `get_job_log` | 51 | 0 | 0 | 0% |
| `check_merge_readiness` | 50 | 0 | 0 | 0% |
| `get_issue_comments` | 30 | 0 | 0 | 0% |
| `commit_and_push` | 23 | 0 | 0 | 0% |
| `get_workflow_run` | 21 | 0 | 0 | 0% |
| `get_pr` | 20 | 0 | 0 | 0% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `get_pr_reviews` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `edit` | 9 | 2 | 0 | 22.2% |
| `search_issues` | 9 | 0 | 1 | 0% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `create_pr` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 6 | 0 | 0 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `merge_pr` | 5 | 1 | 0 | 20% |
| `request_close_issue` | 5 | 1 | 0 | 20% |
| `delegate` | 4 | 0 | 0 | 0% |
| `glob` | 3 | 1 | 0 | 33.3% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 2 | 0 | 66.7% |
| `search_code` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 1 | 0 | 50% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `get_check_runs` | 1 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `write` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 87 | 43.9% |
| `open` | 40 | 20.2% |
| `edit` | 39 | 19.7% |
| `search` | 23 | 11.6% |
| `verify` | 9 | 4.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 31 | 45.6% |
| `testing` | 23 | 33.8% |
| `object-design` | 13 | 19.1% |
| `pipeline-setup` | 1 | 1.5% |

## Last 30 days

264 sessions.

**Ran to an end without a report:** 52 of 260 sessions whose last run the core recorded as `completed` — 20%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**403,820,391 tokens** over 325 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.2% of that prompt was served from cache**, over the 322 of 325 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 564,421 | 3,042,107 | 11,157,973 | 25,491,973 | 403,820,391 |
| messages per session | 72 | 220 | 519 | 632 | 25,902 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 103 | 39% |
| `engineer` | 81 | 30.7% |
| `atomaton` | 68 | 25.8% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,520 | 110 | 96 | 2.4% |
| `read` | 2,577 | 28 | 17 | 1.1% |
| `grep` | 1,310 | 25 | 2 | 1.9% |
| `edit` | 954 | 46 | 0 | 4.8% |
| `fetch` | 373 | 41 | 0 | 11% |
| `check_merge_readiness` | 227 | 0 | 0 | 0% |
| `commit_and_push` | 198 | 9 | 1 | 4.5% |
| `load_skill` | 196 | 2 | 0 | 1% |
| `get_issue_comments` | 185 | 0 | 0 | 0% |
| `get_pr` | 182 | 0 | 2 | 0% |
| `get_check_runs` | 165 | 5 | 0 | 3% |
| `get_issue` | 140 | 0 | 0 | 0% |
| `create_pr` | 136 | 19 | 0 | 14% |
| `get_pr_diff` | 109 | 4 | 0 | 3.7% |
| `list` | 97 | 0 | 0 | 0% |
| `get_branch` | 92 | 0 | 0 | 0% |
| `merge_pr` | 79 | 2 | 0 | 2.5% |
| `get_pr_reviews` | 78 | 0 | 0 | 0% |
| `glob` | 77 | 2 | 0 | 2.6% |
| `request_close_issue` | 73 | 7 | 0 | 9.6% |
| `update_pr` | 65 | 1 | 0 | 1.5% |
| `get_job_log` | 56 | 0 | 0 | 0% |
| `write` | 48 | 0 | 0 | 0% |
| `list_pr_review_comments` | 43 | 0 | 0 | 0% |
| `search_issues` | 39 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 33 | 0 | 0 | 0% |
| `get_workflow_run` | 27 | 0 | 0 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_large` | 17 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 1 | 0 | 6.7% |
| `delegate_readonly` | 13 | 0 | 1 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `search_public_issues` | 8 | 0 | 0 | 0% |
| `delegate_readonly_large` | 6 | 0 | 0 | 0% |
| `list_issues` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_issue_family` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,814 | 62.3% |
| `edit` | 634 | 14% |
| `search` | 566 | 12.5% |
| `open` | 278 | 6.2% |
| `verify` | 228 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 132 | 67.3% |
| `testing` | 34 | 17.3% |
| `object-design` | 17 | 8.7% |
| `web-search` | 9 | 4.6% |
| `pipeline-setup` | 3 | 1.5% |
| `vector-design` | 1 | 0.5% |

## Last year

282 sessions.

**Ran to an end without a report:** 58 of 277 sessions whose last run the core recorded as `completed` — 20.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**416,744,563 tokens** over 340 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.1% of that prompt was served from cache**, over the 337 of 340 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 573,885 | 2,889,017 | 11,157,973 | 25,491,973 | 416,744,563 |
| messages per session | 73 | 220 | 519 | 632 | 27,849 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 110 | 39% |
| `engineer` | 88 | 31.2% |
| `atomaton` | 72 | 25.5% |
| `architect` | 7 | 2.5% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 5,029 | 122 | 101 | 2.4% |
| `read` | 2,770 | 29 | 17 | 1% |
| `grep` | 1,398 | 26 | 2 | 1.9% |
| `edit` | 1,026 | 47 | 0 | 4.6% |
| `fetch` | 391 | 41 | 0 | 10.5% |
| `check_merge_readiness` | 236 | 0 | 0 | 0% |
| `commit_and_push` | 210 | 9 | 1 | 4.3% |
| `load_skill` | 207 | 2 | 0 | 1% |
| `get_pr` | 198 | 0 | 2 | 0% |
| `get_issue_comments` | 192 | 0 | 0 | 0% |
| `get_check_runs` | 176 | 5 | 0 | 2.8% |
| `create_pr` | 147 | 22 | 0 | 15% |
| `get_issue` | 146 | 0 | 0 | 0% |
| `get_pr_diff` | 116 | 4 | 0 | 3.4% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 95 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `get_pr_reviews` | 85 | 0 | 0 | 0% |
| `merge_pr` | 82 | 2 | 0 | 2.4% |
| `request_close_issue` | 81 | 7 | 0 | 8.6% |
| `update_pr` | 65 | 1 | 0 | 1.5% |
| `get_job_log` | 56 | 0 | 0 | 0% |
| `write` | 54 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 42 | 0 | 0 | 0% |
| `search_issues` | 39 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `get_workflow_run` | 27 | 0 | 0 | 0% |
| `list_prs` | 27 | 0 | 2 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `create_root_issue` | 19 | 1 | 0 | 5.3% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `delegate_large` | 17 | 0 | 0 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 8 | 0 | 0 | 0% |
| `list_issues` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_issue_family` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,113 | 61.9% |
| `edit` | 674 | 13.4% |
| `search` | 641 | 12.7% |
| `open` | 360 | 7.2% |
| `verify` | 241 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 138 | 66.7% |
| `testing` | 34 | 16.4% |
| `object-design` | 17 | 8.2% |
| `web-search` | 9 | 4.3% |
| `pipeline-setup` | 3 | 1.4% |
| `environment` | 2 | 1% |
| `writing/japanese` | 2 | 1% |
| `delivery/pipeline-setup` | 1 | 0.5% |
| `vector-design` | 1 | 0.5% |

## All time

304 sessions.

**Ran to an end without a report:** 58 of 277 sessions whose last run the core recorded as `completed` — 20.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 22 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**416,744,563 tokens** over 340 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.1% of that prompt was served from cache**, over the 337 of 340 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 573,885 | 2,889,017 | 11,157,973 | 25,491,973 | 416,744,563 |
| messages per session | 67 | 217 | 353 | 632 | 27,937 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 120 | 39.5% |
| `engineer` | 99 | 32.6% |
| `atomaton` | 73 | 24% |
| `architect` | 7 | 2.3% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 5,029 | 122 | 101 | 2.4% |
| `read` | 2,770 | 29 | 17 | 1% |
| `grep` | 1,398 | 26 | 2 | 1.9% |
| `edit` | 1,026 | 47 | 0 | 4.6% |
| `fetch` | 391 | 41 | 0 | 10.5% |
| `check_merge_readiness` | 236 | 0 | 0 | 0% |
| `commit_and_push` | 210 | 9 | 1 | 4.3% |
| `load_skill` | 207 | 2 | 0 | 1% |
| `get_pr` | 198 | 0 | 2 | 0% |
| `get_issue_comments` | 192 | 0 | 0 | 0% |
| `get_check_runs` | 176 | 5 | 0 | 2.8% |
| `create_pr` | 147 | 22 | 0 | 15% |
| `get_issue` | 146 | 0 | 0 | 0% |
| `get_pr_diff` | 116 | 4 | 0 | 3.4% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 95 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `get_pr_reviews` | 85 | 0 | 0 | 0% |
| `merge_pr` | 82 | 2 | 0 | 2.4% |
| `request_close_issue` | 81 | 7 | 0 | 8.6% |
| `update_pr` | 65 | 1 | 0 | 1.5% |
| `get_job_log` | 56 | 0 | 0 | 0% |
| `write` | 54 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 42 | 0 | 0 | 0% |
| `search_issues` | 39 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `get_workflow_run` | 27 | 0 | 0 | 0% |
| `list_prs` | 27 | 0 | 2 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `create_root_issue` | 19 | 1 | 0 | 5.3% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `delegate_large` | 17 | 0 | 0 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 8 | 0 | 0 | 0% |
| `list_issues` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_issue_family` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,113 | 61.9% |
| `edit` | 674 | 13.4% |
| `search` | 641 | 12.7% |
| `open` | 360 | 7.2% |
| `verify` | 241 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 138 | 66.7% |
| `testing` | 34 | 16.4% |
| `object-design` | 17 | 8.2% |
| `web-search` | 9 | 4.3% |
| `pipeline-setup` | 3 | 1.4% |
| `environment` | 2 | 1% |
| `writing/japanese` | 2 | 1% |
| `delivery/pipeline-setup` | 1 | 0.5% |
| `vector-design` | 1 | 0.5% |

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
| `atomaton-github-mcp/check_merge_readiness` | 43 | 391 | 9.1 | `pr view` 47, `api repos/:repo/actions/runs` 43, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 43, `api repos/:repo/issues/:n/comments` 43, `api repos/:repo/pulls/:n/files` 43, `api repos/:repo/rules/branches/main` 43, `api graphql` 35, `api repos/:repo/collaborators/yuma-seno/permission` 8, `api repos/:repo/commits/7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8/check-runs` 4, `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` 4, `api repos/:repo/commits/c6ac53fbb53db7ee2d471df7f684081fc5b2e451/check-runs` 4, `api repos/:repo/compare/main...7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8` 4, `api repos/:repo/compare/main...b34f84d7ae26f0a576c281d5db6e48ec866e6635` 4, `api repos/:repo/compare/main...c6ac53fbb53db7ee2d471df7f684081fc5b2e451` 4, `api repos/:repo/commits/1d8d0572c6757df3649b1ca13b53f6b194a63e0a/check-runs` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 3, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 3, `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/check-runs` 3, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 3, `api repos/:repo/compare/main...1d8d0572c6757df3649b1ca13b53f6b194a63e0a` 3, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 3, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 3, `api repos/:repo/compare/main...c7aa0c98363e4967608551afbea4e6b6781c9466` 3, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 3, `api repos/:repo/commits/4e9540a4b0dd2876fc5cd14a4fb9869c3d5fb22c/check-runs` 2, `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` 2, `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` 2, `api repos/:repo/compare/main...4e9540a4b0dd2876fc5cd14a4fb9869c3d5fb22c` 2, `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` 2, `api repos/:repo/compare/main...f32f8e6afc410e9366ee0658a9ec1287fbe98766` 2, `api repos/:repo/commits/29c4b88f4b5dc4dc207515acf07d9b357f881466/check-runs` 1, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` 1, `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` 1, `api repos/:repo/commits/618b3fdeebb060ee931576e5a7347cb452d2fad1/check-runs` 1, `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` 1, `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...29c4b88f4b5dc4dc207515acf07d9b357f881466` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb` 1, `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` 1, `api repos/:repo/compare/main...618b3fdeebb060ee931576e5a7347cb452d2fad1` 1, `api repos/:repo/compare/main...6359a19560ad886a1571db48b6f27726b2a27c33` 1, `api repos/:repo/compare/main...8753a97700bedd4249734fce2c8d14d7b97c16d5` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/commit_and_push` | 17 | 159 | 9.4 | `api repos/:repo/issues/:n` 39, `api repos/:repo/issues/:n/comments` 38, `api graphql` 20, `pr list` 17, `api repos/:repo/pulls/:n/files` 11, `run list` 11, `workflow run` 11, `api repos/:repo/actions/runs/:n/jobs` 5, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1 |
| `atomaton-github-mcp/merge_pr` | 5 | 115 | 23.0 | `api repos/:repo/issues/:n/comments` 28, `api graphql` 18, `api repos/:repo/issues/:n` 14, `workflow run` 8, `api repos/:repo/actions/runs` 4, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 4, `api repos/:repo/pulls` 4, `api repos/:repo/pulls/:n/files` 4, `api repos/:repo/rules/branches/main` 4, `pr merge` 4, `pr view` 4, `workflow view` 4, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 1, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 1, `api repos/:repo/commits/c6ac53fbb53db7ee2d471df7f684081fc5b2e451/check-runs` 1, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 1, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 1, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 1, `api repos/:repo/compare/main...c6ac53fbb53db7ee2d471df7f684081fc5b2e451` 1, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 1, `api repos/:repo/git/refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/refs/heads/atomaton/issue-385` 1 |
| `atomaton-github-mcp/get_issue_comments` | 26 | 89 | 3.4 | `api graphql` 63, `issue view` 26 |
| `atomaton-github-mcp/update_pr` | 10 | 86 | 8.6 | `api repos/:repo/issues/:n` 28, `api repos/:repo/issues/:n/comments` 22, `api repos/:repo/collaborators` 10, `pr edit` 10, `pr view` 10, `api graphql` 6 |
| `atomaton-github-mcp/create_pr` | 5 | 83 | 16.6 | `api repos/:repo/issues/:n/comments` 21, `api graphql` 13, `api repos/:repo/issues/:n` 13, `api repos/:repo/collaborators` 5, `api repos/:repo/issues/comments/:n` 5, `api repos/:repo/pulls/:n/files` 5, `issue comment` 5, `pr create` 5, `run list` 5, `workflow run` 5, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-search-mcp/search_issues` | 8 | 68 | 8.5 | `api repos/:repo/issues/:n/comments` 38, `api repos/:repo/issues` 16, `api repos/:repo/issues/:n` 8, `api graphql` 4, `api rate_limit` 2 |
| `atomaton-github-mcp/get_issue` | 11 | 44 | 4.0 | `api graphql` 33, `issue view` 11 |
| `atomaton-github-mcp/get_workflow_run` | 19 | 38 | 2.0 | `api repos/:repo/actions/runs/:n` 19, `api repos/:repo/actions/runs/:n/jobs` 19 |
| `atomaton-github-mcp/request_close_issue` | 5 | 38 | 7.6 | `api graphql` 12, `api repos/:repo/issues/:n` 10, `issue view` 5, `issue comment` 4, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1 |
| `atomaton-github-mcp/get_job_log` | 34 | 34 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 34 |
| `atomaton-github-mcp/create_root_issue` | 2 | 31 | 15.5 | `api repos/:repo/issues/:n/comments` 8, `api repos/:repo/issues/:n` 7, `api graphql` 5, `api repos/:repo/collaborators` 2, `issue comment` 2, `issue list` 2, `api repos/:repo/issues/:n/labels` 1, `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` 1, `issue create` 1, `label create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr` | 19 | 19 | 1.0 | `pr view` 19 |
| `atomaton-github-mcp/get_pr_diff` | 16 | 16 | 1.0 | `api repos/:repo/pulls/:n` 16 |
| `atomaton-github-public-mcp/read_public_thread` | 6 | 16 | 2.7 | `api repos/:repo/issues/:n` 6, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 15 | 5.0 | `api graphql` 5, `api repos/:repo/issues/:n/comments` 2, `pr list` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n` 1, `api repos/:repo/pulls/:n/files` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 6 | 12 | 2.0 | `api rate_limit` 6, `api search/issues` 6 |
| `atomaton-github-mcp/get_pr_reviews` | 10 | 10 | 1.0 | `pr view` 10 |
| `atomaton-github-mcp/list_workflow_runs` | 10 | 10 | 1.0 | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 7, `api repos/:repo/actions/runs` 3 |
| `atomaton-github-mcp/get_branch` | 7 | 7 | 1.0 | `api repos/:repo/branches/atomaton/issue-385` 6, `api repos/:repo/branches/atomaton/issue-386` 1 |
| `atomaton-github-mcp/list_prs` | 3 | 6 | 2.0 | `api graphql` 3, `pr list` 3 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/get_check_runs` | 1 | 1 | 1.0 | `api repos/:repo/commits/atomaton/issue-385/check-runs` 1 |
| `atomaton-files-mcp/read` | 281 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 236 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 96 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 47 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 20 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 7 | 0 | 0.0 |  |
| `atomaton-files-mcp/list@untrusted` | 6 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 4 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 4 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 3 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_large` | 1 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly_large` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 1 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Validate PR** | (all) | 115 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 21 |
| Atomaton Validate PR | `release download` | 17 |
| Atomaton Validate PR | `pr view` | 14 |
| Atomaton Validate PR | `run list` | 8 |
| Atomaton Validate PR | `api repos/:repo/commits/2c32e4f0efb3049449c81e39074a5f7e82f2f2a6/check-runs` | 7 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 7 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 5 |
| Atomaton Validate PR | `issue list` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/950350b53c5850364c4aa2845eef807ad08f6bb1/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/compare/8fa18af28096a3d130b838a9a0f449e51a5a8d10...2c32e4f0efb3049449c81e39074a5f7e82f2f2a6` | 3 |
| Atomaton Validate PR | `api repos/:repo/compare/8fa18af28096a3d130b838a9a0f449e51a5a8d10...950350b53c5850364c4aa2845eef807ad08f6bb1` | 3 |
| Atomaton Validate PR | `workflow run` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `workflow view` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/950350b53c5850364c4aa2845eef807ad08f6bb1/statuses` | 1 |
| **Atomaton Patrol** | (all) | 48 |
| Atomaton Patrol | `api graphql` | 16 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 6 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Update** | (all) | 21 |
| Atomaton Update | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Update | `pr list` | 3 |
| Atomaton Update | `api repos/:repo/issues/:n` | 2 |
| Atomaton Update | `release download` | 2 |
| Atomaton Update | `api rate_limit` | 1 |
| Atomaton Update | `api repos/:repo` | 1 |
| Atomaton Update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |
| Atomaton Update | `api repos/:repo/pulls/:n/files` | 1 |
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

Total: 188 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 12:00 | 3 | 58 | 0 | Atomaton New Release: 2, Atomaton Patrol: 56 |
| 2026-12-31 13:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-31 14:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2026-12-31 15:00 | 3 | 57 | 0 | Atomaton Patrol: 55, Atomaton New Release: 2 |
| 2026-12-31 16:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2026-12-31 17:00 | 9 | 169 | 22 | Atomaton Validate PR: 115, Atomaton Deploy Entry: 0, Atomaton Update: 21, Atomaton New Release: 4, Atomaton Patrol: 29 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 12:00 | 4986 / 5000 | 4992 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 13:00 | 4981 / 5000 | 4985 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 14:00 | 4992 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 15:00 | 4985 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 16:00 | 4987 / 5000 | 4995 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 17:00 | 4966 / 5000 | 4986 / 5000 | 30 / 30 | 10 / 10 | 4980 / 5000 | 4950 / 5000 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52970247158#1** |  |  | 35 | 0 | 4 | 6 |
| 52970247158 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52970247158 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52970247158 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52970247158 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52970247158 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52970247158 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52970247158 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52970247158 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52970247158 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52970247158 | Atomaton Patrol / dashboard | `api graphql` | 16 |  |  |  |
| 52970247158 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52974131692#1** |  |  | 19 | 0 | 3 | 1 |
| 52974131692 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52974131692 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52974131692 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52974131692 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52974131692 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52974131692 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52974131692 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52974131692 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52974131692 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52974131692 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52978749415#1** |  |  | 2 | 0 |  |  |
| 52978749415 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52978749415 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52978937213#1** |  |  | 36 | 0 | 4 | 5 |
| 52978937213 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52978937213 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52978937213 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52978937213 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52978937213 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52978937213 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52978937213 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52978937213 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 52978937213 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52978937213 | Atomaton Patrol / dashboard | `api graphql` | 16 |  |  |  |
| 52978937213 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52982877628#1** |  |  | 19 | 0 | 6 | 0 |
| 52982877628 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52982877628 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52982877628 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52982877628 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52982877628 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52982877628 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52982877628 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52982877628 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52982877628 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52982877628 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52987440789#1** |  |  | 2 | 0 |  |  |
| 52987440789 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52987440789 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52987632302#1** |  |  | 37 | 0 | 5 | 5 |
| 52987632302 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52987632302 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52987632302 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52987632302 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52987632302 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 3 |  |  |  |
| 52987632302 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52987632302 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52987632302 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52987632302 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52987632302 | Atomaton Patrol / dashboard | `api graphql` | 16 |  |  |  |
| 52987632302 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52991686567#1** |  |  | 18 | 0 | 2 | 0 |
| 52991686567 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52991686567 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52991686567 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52991686567 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52991686567 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52991686567 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52991686567 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52991686567 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52991686567 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52996581422#1** |  |  | 2 | 0 |  |  |
| 52996581422 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52996581422 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52996803939#1** |  |  | 36 | 0 | 5 | 4 |
| 52996803939 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52996803939 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52996803939 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 52996803939 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52996803939 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52996803939 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52996803939 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52996803939 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52996803939 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52996803939 | Atomaton Patrol / dashboard | `api graphql` | 16 |  |  |  |
| 52996803939 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53000598612#1** |  |  | 19 | 0 | 4 | 0 |
| 53000598612 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53000598612 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53000598612 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53000598612 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53000598612 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53000598612 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53000598612 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53000598612 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53000598612 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53000598612 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53005240437#1** |  |  | 4 | 0 |  |  |
| 53005240437 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 53005240437 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53005240437 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 53005240437 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **53005321477#1** |  |  | 0 | 0 |  |  |
| **53005263393#1** |  |  | 21 | 1 |  |  |
| 53005263393 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 53005263393 | Atomaton Update / update | `pr list` | 3 |  |  |  |
| 53005263393 | Atomaton Update / update | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53005263393 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 53005263393 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 53005263393 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 53005263393 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 53005263393 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53005263393 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53005263393 | Atomaton Update / update | `issue comment` | 1 |  |  |  |
| 53005263393 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 53005263393 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 53005263393 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 53005263393 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 53005263393 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **53005340647#1** |  |  | 18 | 1 |  |  |
| 53005340647 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53005340647 | Atomaton Validate PR / machinery | `api repos/:repo/compare/8fa18af28096a3d130b838a9a0f449e51a5a8d10...950350b53c5850364c4aa2845eef807ad08f6bb1` | 1 |  |  |  |
| 53005340647 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53005340647 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53005340647 | Atomaton Validate PR / validate | `api repos/:repo/commits/950350b53c5850364c4aa2845eef807ad08f6bb1/check-runs` | 2 |  |  |  |
| 53005340647 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53005340647 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53005340647 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53005340647 | Atomaton Validate PR / validate | `api repos/:repo/compare/8fa18af28096a3d130b838a9a0f449e51a5a8d10...950350b53c5850364c4aa2845eef807ad08f6bb1` | 1 |  |  |  |
| 53005340647 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53005340647 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53005340647 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53005340647 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53005440639#1** |  |  | 29 | 0 | 7 | 8 |
| 53005440639 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 5 |  |  |  |
| 53005440639 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53005440639 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53005440639 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53005440639 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53005440639 | Atomaton Patrol / dashboard | `api graphql` | 16 |  |  |  |
| 53005440639 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53006049162#1** |  |  | 28 | 7 |  |  |
| 53006049162 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 53006049162 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53006049162 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53006049162 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53006049162 | Atomaton Validate PR / validate | `api repos/:repo/commits/950350b53c5850364c4aa2845eef807ad08f6bb1/check-runs` | 2 |  |  |  |
| 53006049162 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53006049162 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53006049162 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53006049162 | Atomaton Validate PR / validate | `api repos/:repo/commits/950350b53c5850364c4aa2845eef807ad08f6bb1/statuses` | 1 |  |  |  |
| 53006049162 | Atomaton Validate PR / validate | `api repos/:repo/compare/8fa18af28096a3d130b838a9a0f449e51a5a8d10...950350b53c5850364c4aa2845eef807ad08f6bb1` | 1 |  |  |  |
| 53006049162 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53006049162 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53006049162 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53006831182#1** |  |  | 14 | 1 |  |  |
| 53006831182 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53006831182 | Atomaton Validate PR / validate | `api repos/:repo/commits/2c32e4f0efb3049449c81e39074a5f7e82f2f2a6/check-runs` | 2 |  |  |  |
| 53006831182 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53006831182 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53006831182 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53006831182 | Atomaton Validate PR / validate | `api repos/:repo/compare/8fa18af28096a3d130b838a9a0f449e51a5a8d10...2c32e4f0efb3049449c81e39074a5f7e82f2f2a6` | 1 |  |  |  |
| 53006831182 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53006831182 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53006831182 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53006831182 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53007214539#1** |  |  | 29 | 6 |  |  |
| 53007214539 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 53007214539 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 53007214539 | Atomaton Validate PR / validate | `api repos/:repo/commits/2c32e4f0efb3049449c81e39074a5f7e82f2f2a6/check-runs` | 3 |  |  |  |
| 53007214539 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53007214539 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53007214539 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 2 |  |  |  |
| 53007214539 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53007214539 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53007214539 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53007214539 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53007214539 | Atomaton Validate PR / validate | `api repos/:repo/compare/8fa18af28096a3d130b838a9a0f449e51a5a8d10...2c32e4f0efb3049449c81e39074a5f7e82f2f2a6` | 1 |  |  |  |
| 53007214539 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53007214539 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **53007497434#1** |  |  | 26 | 6 |  |  |
| 53007497434 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 53007497434 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 53007497434 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53007497434 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53007497434 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53007497434 | Atomaton Validate PR / validate | `api repos/:repo/commits/2c32e4f0efb3049449c81e39074a5f7e82f2f2a6/check-runs` | 2 |  |  |  |
| 53007497434 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53007497434 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53007497434 | Atomaton Validate PR / validate | `api repos/:repo/compare/8fa18af28096a3d130b838a9a0f449e51a5a8d10...2c32e4f0efb3049449c81e39074a5f7e82f2f2a6` | 1 |  |  |  |
| 53007497434 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53007497434 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
