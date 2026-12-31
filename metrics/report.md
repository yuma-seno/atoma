# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 85 | 0% | 95 | 505 | 9 | 11.0 |
| Last 30 days | 636 | 2.2% | 85 | 1,714 | 9 | 8.2 |
| Last year | 674 | 3% | 87 | 1,714 | 9 | 8.3 |
| All time | 674 | 3% | 87 | 1,714 | 9 | 8.3 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 654 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

30 sessions.

**Ran to an end without a report:** 5 of 30 sessions whose last run the core recorded as `completed` — 16.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**24,496,684 tokens** over 40 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**86.4% of that prompt was served from cache**, over the 39 of 40 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 414,718 | 1,417,500 | 1,941,214 | 1,941,214 | 24,496,684 |
| messages per session | 72 | 106 | 131 | 131 | 2,195 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 15 | 50% |
| `engineer` | 10 | 33.3% |
| `atomaton` | 5 | 16.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 217 | 2 | 0 | 0.9% |
| `bash` | 183 | 7 | 5 | 3.8% |
| `grep` | 97 | 7 | 1 | 7.2% |
| `load_skill` | 60 | 1 | 0 | 1.7% |
| `fetch` | 58 | 4 | 0 | 6.9% |
| `get_job_log` | 46 | 0 | 0 | 0% |
| `check_merge_readiness` | 42 | 0 | 0 | 0% |
| `get_issue_comments` | 25 | 0 | 0 | 0% |
| `commit_and_push` | 21 | 0 | 0 | 0% |
| `get_workflow_run` | 18 | 0 | 0 | 0% |
| `get_pr` | 17 | 0 | 0 | 0% |
| `get_pr_diff` | 13 | 0 | 0 | 0% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `update_pr` | 12 | 0 | 0 | 0% |
| `edit` | 9 | 2 | 0 | 22.2% |
| `search_issues` | 9 | 0 | 1 | 0% |
| `get_pr_reviews` | 8 | 0 | 0 | 0% |
| `list_workflow_runs` | 8 | 0 | 0 | 0% |
| `create_pr` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 6 | 0 | 0 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `get_branch` | 4 | 0 | 0 | 0% |
| `glob` | 4 | 1 | 0 | 25% |
| `merge_pr` | 4 | 1 | 0 | 25% |
| `request_close_issue` | 4 | 1 | 0 | 25% |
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
| `other` | 79 | 43.2% |
| `edit` | 37 | 20.2% |
| `open` | 36 | 19.7% |
| `search` | 22 | 12% |
| `verify` | 9 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 28 | 46.7% |
| `testing` | 20 | 33.3% |
| `object-design` | 11 | 18.3% |
| `pipeline-setup` | 1 | 1.7% |

## Last 30 days

260 sessions.

**Ran to an end without a report:** 51 of 256 sessions whose last run the core recorded as `completed` — 19.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**399,285,546 tokens** over 320 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.3% of that prompt was served from cache**, over the 317 of 320 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 556,550 | 3,044,838 | 11,157,973 | 25,491,973 | 399,285,546 |
| messages per session | 72 | 224 | 519 | 632 | 25,593 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 100 | 38.5% |
| `engineer` | 80 | 30.8% |
| `atomaton` | 68 | 26.2% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,505 | 108 | 96 | 2.4% |
| `read` | 2,539 | 28 | 17 | 1.1% |
| `grep` | 1,300 | 24 | 2 | 1.8% |
| `edit` | 954 | 46 | 0 | 4.8% |
| `fetch` | 372 | 41 | 0 | 11% |
| `check_merge_readiness` | 218 | 0 | 0 | 0% |
| `commit_and_push` | 196 | 9 | 1 | 4.6% |
| `load_skill` | 187 | 2 | 0 | 1.1% |
| `get_issue_comments` | 180 | 0 | 0 | 0% |
| `get_pr` | 179 | 0 | 2 | 0% |
| `get_check_runs` | 165 | 5 | 0 | 3% |
| `get_issue` | 140 | 0 | 0 | 0% |
| `create_pr` | 136 | 19 | 0 | 14% |
| `get_pr_diff` | 106 | 4 | 0 | 3.8% |
| `list` | 97 | 0 | 0 | 0% |
| `get_branch` | 88 | 0 | 0 | 0% |
| `merge_pr` | 78 | 2 | 0 | 2.6% |
| `glob` | 77 | 2 | 0 | 2.6% |
| `get_pr_reviews` | 76 | 0 | 0 | 0% |
| `request_close_issue` | 72 | 7 | 0 | 9.7% |
| `update_pr` | 63 | 1 | 0 | 1.6% |
| `get_job_log` | 51 | 0 | 0 | 0% |
| `write` | 48 | 0 | 0 | 0% |
| `list_pr_review_comments` | 43 | 0 | 0 | 0% |
| `search_issues` | 39 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 33 | 0 | 0 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `get_workflow_run` | 24 | 0 | 0 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_large` | 17 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 1 | 0 | 6.7% |
| `delegate_readonly` | 13 | 0 | 1 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `list_workflow_runs` | 11 | 0 | 0 | 0% |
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
| `other` | 2,806 | 62.3% |
| `edit` | 632 | 14% |
| `search` | 565 | 12.5% |
| `open` | 274 | 6.1% |
| `verify` | 228 | 5.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 128 | 68.4% |
| `testing` | 31 | 16.6% |
| `object-design` | 15 | 8% |
| `web-search` | 9 | 4.8% |
| `pipeline-setup` | 3 | 1.6% |
| `vector-design` | 1 | 0.5% |

## Last year

278 sessions.

**Ran to an end without a report:** 57 of 273 sessions whose last run the core recorded as `completed` — 20.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**412,209,718 tokens** over 335 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.1% of that prompt was served from cache**, over the 332 of 335 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 564,421 | 2,889,017 | 11,157,973 | 25,491,973 | 412,209,718 |
| messages per session | 72 | 224 | 519 | 632 | 27,540 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 107 | 38.5% |
| `engineer` | 87 | 31.3% |
| `atomaton` | 72 | 25.9% |
| `architect` | 7 | 2.5% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 5,014 | 120 | 101 | 2.4% |
| `read` | 2,732 | 29 | 17 | 1.1% |
| `grep` | 1,388 | 25 | 2 | 1.8% |
| `edit` | 1,026 | 47 | 0 | 4.6% |
| `fetch` | 390 | 41 | 0 | 10.5% |
| `check_merge_readiness` | 227 | 0 | 0 | 0% |
| `commit_and_push` | 208 | 9 | 1 | 4.3% |
| `load_skill` | 198 | 2 | 0 | 1% |
| `get_pr` | 195 | 0 | 2 | 0% |
| `get_issue_comments` | 187 | 0 | 0 | 0% |
| `get_check_runs` | 176 | 5 | 0 | 2.8% |
| `create_pr` | 147 | 22 | 0 | 15% |
| `get_issue` | 146 | 0 | 0 | 0% |
| `get_pr_diff` | 113 | 4 | 0 | 3.5% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 91 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `get_pr_reviews` | 83 | 0 | 0 | 0% |
| `merge_pr` | 81 | 2 | 0 | 2.5% |
| `request_close_issue` | 80 | 7 | 0 | 8.8% |
| `update_pr` | 63 | 1 | 0 | 1.6% |
| `write` | 54 | 0 | 0 | 0% |
| `get_job_log` | 51 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 42 | 0 | 0 | 0% |
| `search_issues` | 39 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `list_prs` | 27 | 0 | 2 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `get_workflow_run` | 24 | 0 | 0 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `create_root_issue` | 19 | 1 | 0 | 5.3% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `delegate_large` | 17 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `list_workflow_runs` | 11 | 0 | 0 | 0% |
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
| `other` | 3,105 | 61.9% |
| `edit` | 672 | 13.4% |
| `search` | 640 | 12.8% |
| `open` | 356 | 7.1% |
| `verify` | 241 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 134 | 67.7% |
| `testing` | 31 | 15.7% |
| `object-design` | 15 | 7.6% |
| `web-search` | 9 | 4.5% |
| `pipeline-setup` | 3 | 1.5% |
| `environment` | 2 | 1% |
| `writing/japanese` | 2 | 1% |
| `delivery/pipeline-setup` | 1 | 0.5% |
| `vector-design` | 1 | 0.5% |

## All time

293 sessions.

**Ran to an end without a report:** 57 of 273 sessions whose last run the core recorded as `completed` — 20.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 15 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**412,209,718 tokens** over 335 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.1% of that prompt was served from cache**, over the 332 of 335 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 564,421 | 2,889,017 | 11,157,973 | 25,491,973 | 412,209,718 |
| messages per session | 68 | 220 | 519 | 632 | 27,593 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 110 | 37.5% |
| `engineer` | 98 | 33.4% |
| `atomaton` | 73 | 24.9% |
| `architect` | 7 | 2.4% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 5,014 | 120 | 101 | 2.4% |
| `read` | 2,732 | 29 | 17 | 1.1% |
| `grep` | 1,388 | 25 | 2 | 1.8% |
| `edit` | 1,026 | 47 | 0 | 4.6% |
| `fetch` | 390 | 41 | 0 | 10.5% |
| `check_merge_readiness` | 227 | 0 | 0 | 0% |
| `commit_and_push` | 208 | 9 | 1 | 4.3% |
| `load_skill` | 198 | 2 | 0 | 1% |
| `get_pr` | 195 | 0 | 2 | 0% |
| `get_issue_comments` | 187 | 0 | 0 | 0% |
| `get_check_runs` | 176 | 5 | 0 | 2.8% |
| `create_pr` | 147 | 22 | 0 | 15% |
| `get_issue` | 146 | 0 | 0 | 0% |
| `get_pr_diff` | 113 | 4 | 0 | 3.5% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 91 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `get_pr_reviews` | 83 | 0 | 0 | 0% |
| `merge_pr` | 81 | 2 | 0 | 2.5% |
| `request_close_issue` | 80 | 7 | 0 | 8.8% |
| `update_pr` | 63 | 1 | 0 | 1.6% |
| `write` | 54 | 0 | 0 | 0% |
| `get_job_log` | 51 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 42 | 0 | 0 | 0% |
| `search_issues` | 39 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `list_prs` | 27 | 0 | 2 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `get_workflow_run` | 24 | 0 | 0 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `create_root_issue` | 19 | 1 | 0 | 5.3% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `delegate_large` | 17 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `list_workflow_runs` | 11 | 0 | 0 | 0% |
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
| `other` | 3,105 | 61.9% |
| `edit` | 672 | 13.4% |
| `search` | 640 | 12.8% |
| `open` | 356 | 7.1% |
| `verify` | 241 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 134 | 67.7% |
| `testing` | 31 | 15.7% |
| `object-design` | 15 | 7.6% |
| `web-search` | 9 | 4.5% |
| `pipeline-setup` | 3 | 1.5% |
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
| `atomaton-github-mcp/check_merge_readiness` | 38 | 343 | 9.0 | `pr view` 42, `api repos/:repo/actions/runs` 38, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 38, `api repos/:repo/issues/:n/comments` 38, `api repos/:repo/pulls/:n/files` 38, `api repos/:repo/rules/branches/main` 38, `api graphql` 30, `api repos/:repo/collaborators/yuma-seno/permission` 5, `api repos/:repo/commits/7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8/check-runs` 4, `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` 4, `api repos/:repo/compare/main...7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8` 4, `api repos/:repo/compare/main...b34f84d7ae26f0a576c281d5db6e48ec866e6635` 4, `api repos/:repo/commits/1d8d0572c6757df3649b1ca13b53f6b194a63e0a/check-runs` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 3, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 3, `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/check-runs` 3, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 3, `api repos/:repo/compare/main...1d8d0572c6757df3649b1ca13b53f6b194a63e0a` 3, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 3, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 3, `api repos/:repo/compare/main...c7aa0c98363e4967608551afbea4e6b6781c9466` 3, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 3, `api repos/:repo/commits/4e9540a4b0dd2876fc5cd14a4fb9869c3d5fb22c/check-runs` 2, `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` 2, `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` 2, `api repos/:repo/compare/main...4e9540a4b0dd2876fc5cd14a4fb9869c3d5fb22c` 2, `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` 2, `api repos/:repo/compare/main...f32f8e6afc410e9366ee0658a9ec1287fbe98766` 2, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` 1, `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` 1, `api repos/:repo/commits/618b3fdeebb060ee931576e5a7347cb452d2fad1/check-runs` 1, `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` 1, `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb` 1, `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` 1, `api repos/:repo/compare/main...618b3fdeebb060ee931576e5a7347cb452d2fad1` 1, `api repos/:repo/compare/main...6359a19560ad886a1571db48b6f27726b2a27c33` 1, `api repos/:repo/compare/main...8753a97700bedd4249734fce2c8d14d7b97c16d5` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/commit_and_push` | 15 | 122 | 8.1 | `api repos/:repo/issues/:n/comments` 28, `api repos/:repo/issues/:n` 27, `api graphql` 16, `pr list` 15, `api repos/:repo/pulls/:n/files` 9, `run list` 9, `workflow run` 9, `api repos/:repo/actions/runs/:n/jobs` 4, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1 |
| `atomaton-github-mcp/get_issue_comments` | 25 | 86 | 3.4 | `api graphql` 61, `issue view` 25 |
| `atomaton-github-mcp/create_pr` | 5 | 83 | 16.6 | `api repos/:repo/issues/:n/comments` 21, `api graphql` 13, `api repos/:repo/issues/:n` 13, `api repos/:repo/collaborators` 5, `api repos/:repo/issues/comments/:n` 5, `api repos/:repo/pulls/:n/files` 5, `issue comment` 5, `pr create` 5, `run list` 5, `workflow run` 5, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/merge_pr` | 4 | 78 | 19.5 | `api repos/:repo/issues/:n/comments` 18, `api graphql` 12, `api repos/:repo/issues/:n` 6, `workflow run` 6, `api repos/:repo/actions/runs` 3, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 3, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/pulls` 3, `api repos/:repo/pulls/:n/files` 3, `api repos/:repo/rules/branches/main` 3, `pr merge` 3, `pr view` 3, `workflow view` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 1, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 1, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 1, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 1, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 1, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 1, `api repos/:repo/git/refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/refs/heads/atomaton/issue-376` 1 |
| `atomaton-search-mcp/search_issues` | 8 | 68 | 8.5 | `api repos/:repo/issues/:n/comments` 38, `api repos/:repo/issues` 16, `api repos/:repo/issues/:n` 8, `api graphql` 4, `api rate_limit` 2 |
| `atomaton-github-mcp/update_pr` | 8 | 64 | 8.0 | `api repos/:repo/issues/:n` 20, `api repos/:repo/issues/:n/comments` 16, `api repos/:repo/collaborators` 8, `pr edit` 8, `pr view` 8, `api graphql` 4 |
| `atomaton-github-mcp/get_issue` | 11 | 44 | 4.0 | `api graphql` 33, `issue view` 11 |
| `atomaton-github-mcp/get_workflow_run` | 16 | 32 | 2.0 | `api repos/:repo/actions/runs/:n` 16, `api repos/:repo/actions/runs/:n/jobs` 16 |
| `atomaton-github-mcp/get_job_log` | 31 | 31 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 31 |
| `atomaton-github-mcp/create_root_issue` | 2 | 31 | 15.5 | `api repos/:repo/issues/:n/comments` 8, `api repos/:repo/issues/:n` 7, `api graphql` 5, `api repos/:repo/collaborators` 2, `issue comment` 2, `issue list` 2, `api repos/:repo/issues/:n/labels` 1, `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` 1, `issue create` 1, `label create` 1, `workflow run` 1 |
| `atomaton-github-mcp/request_close_issue` | 4 | 28 | 7.0 | `api graphql` 9, `api repos/:repo/issues/:n` 7, `issue view` 4, `issue comment` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1, `api repos/:repo/issues/:n/comments` 1 |
| `atomaton-github-mcp/get_pr` | 16 | 16 | 1.0 | `pr view` 16 |
| `atomaton-github-public-mcp/read_public_thread` | 6 | 16 | 2.7 | `api repos/:repo/issues/:n` 6, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 15 | 5.0 | `api graphql` 5, `api repos/:repo/issues/:n/comments` 2, `pr list` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n` 1, `api repos/:repo/pulls/:n/files` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_diff` | 14 | 14 | 1.0 | `api repos/:repo/pulls/:n` 14 |
| `atomaton-github-public-mcp/search_public_issues` | 6 | 12 | 2.0 | `api rate_limit` 6, `api search/issues` 6 |
| `atomaton-github-mcp/get_pr_reviews` | 9 | 9 | 1.0 | `pr view` 9 |
| `atomaton-github-mcp/list_workflow_runs` | 8 | 8 | 1.0 | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 5, `api repos/:repo/actions/runs` 3 |
| `atomaton-github-mcp/list_prs` | 3 | 6 | 2.0 | `api graphql` 3, `pr list` 3 |
| `atomaton-github-mcp/get_branch` | 4 | 4 | 1.0 | `api repos/:repo/branches/atomaton/issue-385` 3, `api repos/:repo/branches/atomaton/issue-386` 1 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/get_check_runs` | 1 | 1 | 1.0 | `api repos/:repo/commits/atomaton/issue-385/check-runs` 1 |
| `atomaton-files-mcp/read` | 261 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 218 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 90 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 46 | 0 | 0.0 |  |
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
| **Atomaton Runner** | (all) | 999 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 226 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 175 |
| Atomaton Runner | `api graphql` | 114 |
| Atomaton Runner | `run list` | 101 |
| Atomaton Runner | `pr view` | 59 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 39 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 35 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 26 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 24 |
| Atomaton Runner | `workflow run` | 18 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 17 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 17 |
| Atomaton Runner | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 15 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 15 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 14 |
| Atomaton Runner | `api rate_limit` | 12 |
| Atomaton Runner | `api repos/:repo/commits/7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8/check-runs` | 12 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 12 |
| Atomaton Runner | `api repos/:repo/compare/main...b34f84d7ae26f0a576c281d5db6e48ec866e6635` | 10 |
| Atomaton Runner | `api repos/:repo/collaborators` | 8 |
| Atomaton Runner | `api repos/:repo/commits/1d8d0572c6757df3649b1ca13b53f6b194a63e0a/check-runs` | 8 |
| Atomaton Runner | `api repos/:repo/compare/main...7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8` | 8 |
| Atomaton Runner | `pr list` | 8 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 6 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 6 |
| Atomaton Runner | `api repos/:repo/compare/main...1d8d0572c6757df3649b1ca13b53f6b194a63e0a` | 5 |
| Atomaton Runner | `api repos/:repo/branches/atomaton/issue-385` | 3 |
| Atomaton Runner | `issue view` | 2 |
| Atomaton Runner | `pr edit` | 2 |
| Atomaton Runner | `api repos/:repo/commits/atomaton/issue-385/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/issues` | 1 |
| **Atomaton Validate PR** | (all) | 339 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 61 |
| Atomaton Validate PR | `pr view` | 33 |
| Atomaton Validate PR | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 29 |
| Atomaton Validate PR | `run list` | 28 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 24 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 24 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 23 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 21 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 16 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 14 |
| Atomaton Validate PR | `workflow run` | 11 |
| Atomaton Validate PR | `api graphql` | 10 |
| Atomaton Validate PR | `api repos/:repo/commits/7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8/check-runs` | 10 |
| Atomaton Validate PR | `workflow view` | 9 |
| Atomaton Validate PR | `api repos/:repo/commits/1d8d0572c6757df3649b1ca13b53f6b194a63e0a/check-runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 6 |
| Atomaton Validate PR | `issue comment` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/29c4b88f4b5dc4dc207515acf07d9b357f881466/check-runs` | 2 |
| **Atomaton Patrol** | (all) | 196 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 106 |
| Atomaton Patrol | `api graphql` | 25 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 23 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 6 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 6 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8/check-runs` | 1 |
| Atomaton Patrol | `pr view` | 1 |
| **Atomaton Check** | (all) | 56 |
| Atomaton Check | `api repos/:repo/issues/:n` | 12 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 12 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 5 |
| Atomaton Check | `pr view` | 5 |
| Atomaton Check | `api graphql` | 4 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 4 |
| Atomaton Check | `run list` | 4 |
| Atomaton Check | `workflow run` | 4 |
| Atomaton Check | `api repos/:repo/commits/7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8/check-runs` | 2 |
| Atomaton Check | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 2 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Check | `api repos/:repo/commits/1d8d0572c6757df3649b1ca13b53f6b194a63e0a/check-runs` | 1 |
| **Atomaton Manual Comment** | (all) | 38 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 10 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 9 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 5 |
| Atomaton Manual Comment | `run list` | 5 |
| Atomaton Manual Comment | `api graphql` | 3 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Manual Comment | `issue comment` | 1 |
| Atomaton Manual Comment | `pr view` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 1630 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 04:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-31 05:00 | 3 | 56 | 0 | Atomaton Patrol: 54, Atomaton New Release: 2 |
| 2026-12-31 06:00 | 11 | 187 | 9 | Atomaton Deploy Entry: 1, Atomaton Validate PR: 57, Atomaton New Release: 4, Atomaton Update: 19, Atomaton Patrol: 82, Atomaton PR Closed: 13, Atomaton Check: 7, Atomaton Deploy: 4 |
| 2026-12-31 07:00 | 6 | 376 | 72 | Atomaton New Release: 2, Atomaton Patrol: 55, Atomaton Entry: 100, Atomaton Runner: 219 |
| 2026-12-31 08:00 | 43 | 1860 | 441 | Atomaton Validate PR: 261, Atomaton Check: 80, Atomaton New Release: 2, Atomaton Runner: 1175, Atomaton Patrol: 218, Atomaton PR Closed: 33, Atomaton Manual Comment: 23, Atomaton Sub-Issue Closed: 63, Atomaton Deploy: 4, Atomaton Deploy Entry: 1 |
| 2026-12-31 09:00 | 40 | 1607 | 368 | Atomaton Validate PR: 316, Atomaton Patrol: 196, Atomaton Check: 56, Atomaton Runner: 999, Atomaton New Release: 2, Atomaton Manual Comment: 38 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 04:00 | 4987 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 05:00 | 4981 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 06:00 | 4927 / 5000 | 4972 / 5000 | 30 / 30 | 10 / 10 | 4976 / 5000 | 4927 / 5000 |
| 2026-12-31 07:00 | 4922 / 5000 | 4963 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 08:00 | 4703 / 5000 | 4841 / 5000 | 29 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 09:00 | 4509 / 5000 | 4853 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52938655456#1** |  |  | 7 | 1 |  |  |
| 52938655456 | Atomaton Validate PR / validate | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 2 |  |  |  |
| 52938655456 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52938655456 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52938655456 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52938655456 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52938655456 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **52938921597#1** |  |  | 42 | 9 |  |  |
| 52938921597 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 52938921597 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52938921597 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 52938921597 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52938921597 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52938921597 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52938921597 | Atomaton Validate PR / validate | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 2 |  |  |  |
| 52938921597 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52938921597 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52938921597 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52938921597 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 52938921597 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52939126508#1** |  |  | 8 | 1 |  |  |
| 52939126508 | Atomaton Validate PR / validate | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 2 |  |  |  |
| 52939126508 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52939126508 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52939126508 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52939126508 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52939126508 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52939126508 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52938434075#1** |  |  | 166 | 45 | 34 | 14 |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 31 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 25 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api graphql` | 17 |  |  |  |
| 52938434075 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 52938434075 | Atomaton Runner / run | `pr view` | 11 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 8 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 7 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 7 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 6 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 5 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 5 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/compare/main...b34f84d7ae26f0a576c281d5db6e48ec866e6635` | 5 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 3 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52938434075 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/branches/atomaton/issue-385` | 1 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52938434075 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52938434075 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **52939220412#1** |  |  | 14 | 0 |  |  |
| 52939220412 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52939220412 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52939220412 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52939220412 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 52939220412 | Atomaton Check / signal-validation | `api graphql` | 1 |  |  |  |
| 52939220412 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52939220412 | Atomaton Check / signal-validation | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 1 |  |  |  |
| 52939220412 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52939220412 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52939220412 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52939220412 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52939320451#1** |  |  | 7 | 1 |  |  |
| 52939320451 | Atomaton Validate PR / validate | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 2 |  |  |  |
| 52939320451 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52939320451 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52939320451 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52939320451 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52939320451 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **52939624394#1** |  |  | 0 | 0 |  |  |
| **52939675017#1** |  |  | 29 | 6 |  |  |
| 52939675017 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 52939675017 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 52939675017 | Atomaton Validate PR / validate | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 3 |  |  |  |
| 52939675017 | Atomaton Validate PR / validate | `api graphql` | 2 |  |  |  |
| 52939675017 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52939675017 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 2 |  |  |  |
| 52939675017 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52939675017 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52939675017 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52939675017 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52939675017 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52939675017 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **52939107944#1** |  |  | 143 | 47 | 31 | 8 |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 29 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 27 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api graphql` | 17 |  |  |  |
| 52939107944 | Atomaton Runner / run | `run list` | 17 |  |  |  |
| 52939107944 | Atomaton Runner / run | `pr view` | 8 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 6 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 5 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/compare/main...b34f84d7ae26f0a576c281d5db6e48ec866e6635` | 3 |  |  |  |
| 52939107944 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/branches/atomaton/issue-385` | 1 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 52939107944 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 52939107944 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 52939107944 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **52939764693#1** |  |  | 17 | 6 |  |  |
| 52939764693 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 52939764693 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52939764693 | Atomaton Validate PR / validate | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 2 |  |  |  |
| 52939764693 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52939764693 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52939764693 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52939764693 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52939764693 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **52940681091#1** |  |  | 51 | 0 | 45 | 4 |
| 52940681091 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52940681091 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 42 |  |  |  |
| 52940681091 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 3 |  |  |  |
| 52940681091 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52940681091 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52940681091 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52940792830#1** |  |  | 8 | 1 |  |  |
| 52940792830 | Atomaton Validate PR / validate | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 2 |  |  |  |
| 52940792830 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52940792830 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52940792830 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52940792830 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52940792830 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52940792830 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52941380010#1** |  |  | 18 | 6 |  |  |
| 52941380010 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 52941380010 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52941380010 | Atomaton Validate PR / validate | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 2 |  |  |  |
| 52941380010 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52941380010 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52941380010 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52941380010 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52941380010 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52941380010 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **52941988646#1** |  |  | 10 | 1 |  |  |
| 52941988646 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52941988646 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52941988646 | Atomaton Manual Comment / parse | `api graphql` | 1 |  |  |  |
| 52941988646 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52941988646 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52941988646 | Atomaton Manual Comment / parse | `issue comment` | 1 |  |  |  |
| **52942169501#1** |  |  | 28 | 11 |  |  |
| 52942169501 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 7 |  |  |  |
| 52942169501 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 52942169501 | Atomaton Manual Comment / parse | `run list` | 5 |  |  |  |
| 52942169501 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |  |  |  |
| 52942169501 | Atomaton Manual Comment / parse | `api graphql` | 2 |  |  |  |
| 52942169501 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52942169501 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52942169501 | Atomaton Manual Comment / parse | `pr view` | 1 |  |  |  |
| 52942169501 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |  |  |
| **52942225069#1** |  |  | 9 | 1 |  |  |
| 52942225069 | Atomaton Validate PR / validate | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 2 |  |  |  |
| 52942225069 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52942225069 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52942225069 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52942225069 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 52942225069 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52942225069 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52942225069 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52942851570#1** |  |  | 25 | 7 |  |  |
| 52942851570 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 7 |  |  |  |
| 52942851570 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52942851570 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52942851570 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 52942851570 | Atomaton Validate PR / validate | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 2 |  |  |  |
| 52942851570 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52942851570 | Atomaton Validate PR / validate | `api graphql` | 1 |  |  |  |
| 52942851570 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52942851570 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52942851570 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52942851570 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52942851570 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52943106970#1** |  |  | 8 | 1 |  |  |
| 52943106970 | Atomaton Validate PR / validate | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 2 |  |  |  |
| 52943106970 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52943106970 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52943106970 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52943106970 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52943106970 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52943106970 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52943712839#1** |  |  | 25 | 5 |  |  |
| 52943712839 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 7 |  |  |  |
| 52943712839 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 52943712839 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52943712839 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 52943712839 | Atomaton Validate PR / validate | `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` | 2 |  |  |  |
| 52943712839 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52943712839 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52943712839 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52943712839 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52943712839 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52943712839 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **52943792145#1** |  |  | 8 | 1 |  |  |
| 52943792145 | Atomaton Validate PR / validate | `api repos/:repo/commits/29c4b88f4b5dc4dc207515acf07d9b357f881466/check-runs` | 2 |  |  |  |
| 52943792145 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52943792145 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52943792145 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52943792145 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52943792145 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52943792145 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
