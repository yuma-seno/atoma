# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-26.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 82 | 0% | 63 | 726 | 9 | 8.0 |
| Last 30 days | 583 | 2.9% | 84 | 1,714 | 9 | 8.0 |
| Last year | 597 | 3.4% | 84 | 1,714 | 9 | 8.0 |
| All time | 597 | 3.4% | 84 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 577 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

34 sessions.

**Ran to an end without a report:** 6 of 34 sessions whose last run the core recorded as `completed` — 17.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**44,216,664 tokens** over 54 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 541,651 | 1,868,503 | 4,624,979 | 4,624,979 | 44,216,664 |
| messages per session | 74 | 162 | 244 | 244 | 2,930 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 13 | 38.2% |
| `reviewer` | 13 | 38.2% |
| `engineer` | 8 | 23.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 354 | 6 | 3 | 1.7% |
| `bash` | 288 | 12 | 8 | 4.2% |
| `grep` | 189 | 11 | 2 | 5.8% |
| `edit` | 91 | 1 | 0 | 1.1% |
| `fetch` | 49 | 7 | 0 | 14.3% |
| `load_skill` | 48 | 1 | 0 | 2.1% |
| `check_merge_readiness` | 33 | 0 | 0 | 0% |
| `commit_and_push` | 27 | 0 | 1 | 0% |
| `create_pr` | 18 | 4 | 0 | 22.2% |
| `get_pr` | 18 | 0 | 0 | 0% |
| `get_issue` | 16 | 0 | 0 | 0% |
| `get_issue_comments` | 13 | 0 | 0 | 0% |
| `get_pr_diff` | 12 | 0 | 0 | 0% |
| `merge_base_into_branch` | 12 | 0 | 0 | 0% |
| `update_pr` | 12 | 1 | 0 | 8.3% |
| `merge_pr` | 9 | 1 | 0 | 11.1% |
| `read_public_thread` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 2 | 0 | 25% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `glob` | 4 | 1 | 0 | 25% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `get_pr_reviews` | 3 | 0 | 0 | 0% |
| `list` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `get_branch` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `write` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 182 | 63.2% |
| `edit` | 58 | 20.1% |
| `search` | 21 | 7.3% |
| `open` | 20 | 6.9% |
| `verify` | 7 | 2.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 25 | 52.1% |
| `testing` | 16 | 33.3% |
| `object-design` | 7 | 14.6% |

## Last 30 days

248 sessions.

**Ran to an end without a report:** 51 of 243 sessions whose last run the core recorded as `completed` — 21%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**386,392,475 tokens** over 295 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 293 of 295 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 578,862 | 3,231,625 | 12,145,033 | 25,491,973 | 386,392,475 |
| messages per session | 72 | 228 | 519 | 632 | 24,972 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 94 | 37.9% |
| `engineer` | 75 | 30.2% |
| `atomaton` | 67 | 27% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,595 | 110 | 93 | 2.4% |
| `read` | 2,504 | 27 | 17 | 1.1% |
| `grep` | 1,315 | 18 | 2 | 1.4% |
| `edit` | 996 | 45 | 0 | 4.5% |
| `fetch` | 341 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 188 | 0 | 0 | 0% |
| `commit_and_push` | 184 | 9 | 1 | 4.9% |
| `get_pr` | 177 | 0 | 2 | 0% |
| `get_check_runs` | 171 | 5 | 0 | 2.9% |
| `get_issue_comments` | 168 | 0 | 0 | 0% |
| `load_skill` | 148 | 1 | 0 | 0.7% |
| `create_pr` | 138 | 22 | 0 | 15.9% |
| `get_issue` | 137 | 0 | 0 | 0% |
| `get_pr_diff` | 100 | 4 | 0 | 4% |
| `list` | 100 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 84 | 2 | 0 | 2.4% |
| `merge_pr` | 77 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 74 | 0 | 0 | 0% |
| `request_close_issue` | 73 | 6 | 0 | 8.2% |
| `update_pr` | 51 | 1 | 0 | 2% |
| `write` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 46 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 31 | 0 | 1 | 0% |
| `list_prs` | 25 | 0 | 2 | 0% |
| `merge_base_into_branch` | 22 | 1 | 1 | 4.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 10 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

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
| `japanese` | 112 | 75.7% |
| `testing` | 16 | 10.8% |
| `web-search` | 9 | 6.1% |
| `object-design` | 7 | 4.7% |
| `pipeline-setup` | 2 | 1.4% |
| `environment` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

## Last year

254 sessions.

**Ran to an end without a report:** 53 of 249 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**390,004,305 tokens** over 300 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 298 of 300 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 588,000 | 3,231,625 | 12,145,033 | 25,491,973 | 390,004,305 |
| messages per session | 72 | 228 | 519 | 632 | 25,749 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 96 | 37.8% |
| `engineer` | 78 | 30.7% |
| `atomaton` | 68 | 26.8% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,831 | 113 | 96 | 2.3% |
| `read` | 2,585 | 27 | 17 | 1% |
| `grep` | 1,330 | 18 | 2 | 1.4% |
| `edit` | 1,019 | 45 | 0 | 4.4% |
| `fetch` | 343 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 190 | 0 | 0 | 0% |
| `commit_and_push` | 188 | 9 | 1 | 4.8% |
| `get_pr` | 182 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 169 | 0 | 0 | 0% |
| `load_skill` | 153 | 1 | 0 | 0.7% |
| `create_pr` | 141 | 22 | 0 | 15.6% |
| `get_issue` | 138 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 102 | 4 | 0 | 3.9% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `merge_pr` | 77 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 76 | 0 | 0 | 0% |
| `request_close_issue` | 76 | 6 | 0 | 7.9% |
| `write` | 53 | 0 | 0 | 0% |
| `update_pr` | 51 | 1 | 0 | 2% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 40 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 31 | 0 | 1 | 0% |
| `list_prs` | 26 | 0 | 2 | 0% |
| `merge_base_into_branch` | 22 | 1 | 1 | 4.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 10 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `list_issues` | 4 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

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
| `japanese` | 113 | 73.9% |
| `testing` | 16 | 10.5% |
| `web-search` | 9 | 5.9% |
| `object-design` | 7 | 4.6% |
| `environment` | 2 | 1.3% |
| `pipeline-setup` | 2 | 1.3% |
| `writing/japanese` | 2 | 1.3% |
| `delivery/pipeline-setup` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

## All time

266 sessions.

**Ran to an end without a report:** 53 of 249 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**390,004,305 tokens** over 300 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 298 of 300 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 588,000 | 3,231,625 | 12,145,033 | 25,491,973 | 390,004,305 |
| messages per session | 68 | 227 | 519 | 632 | 25,787 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 96 | 36.1% |
| `engineer` | 89 | 33.5% |
| `atomaton` | 69 | 25.9% |
| `architect` | 7 | 2.6% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,831 | 113 | 96 | 2.3% |
| `read` | 2,585 | 27 | 17 | 1% |
| `grep` | 1,330 | 18 | 2 | 1.4% |
| `edit` | 1,019 | 45 | 0 | 4.4% |
| `fetch` | 343 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 190 | 0 | 0 | 0% |
| `commit_and_push` | 188 | 9 | 1 | 4.8% |
| `get_pr` | 182 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 169 | 0 | 0 | 0% |
| `load_skill` | 153 | 1 | 0 | 0.7% |
| `create_pr` | 141 | 22 | 0 | 15.6% |
| `get_issue` | 138 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 102 | 4 | 0 | 3.9% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `merge_pr` | 77 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 76 | 0 | 0 | 0% |
| `request_close_issue` | 76 | 6 | 0 | 7.9% |
| `write` | 53 | 0 | 0 | 0% |
| `update_pr` | 51 | 1 | 0 | 2% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 40 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 31 | 0 | 1 | 0% |
| `list_prs` | 26 | 0 | 2 | 0% |
| `merge_base_into_branch` | 22 | 1 | 1 | 4.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 10 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `list_issues` | 4 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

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
| `japanese` | 113 | 73.9% |
| `testing` | 16 | 10.5% |
| `web-search` | 9 | 5.9% |
| `object-design` | 7 | 4.6% |
| `environment` | 2 | 1.3% |
| `pipeline-setup` | 2 | 1.3% |
| `writing/japanese` | 2 | 1.3% |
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
| `atomaton-github-mcp/check_merge_readiness` | 4 | 40 | 10.0 | `pr view` 8, `api repos/:repo/actions/runs` 4, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 4, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api repos/:repo/issues/:n/comments` 4, `api repos/:repo/pulls/:n/files` 4, `api repos/:repo/rules/branches/main` 4, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/get_issue` | 2 | 8 | 4.0 | `api graphql` 6, `issue view` 2 |
| `atomaton-github-mcp/get_issue_comments` | 2 | 8 | 4.0 | `api graphql` 6, `issue view` 2 |
| `atomaton-github-mcp/get_pr_diff` | 1 | 1 | 1.0 | `api repos/:repo/pulls/:n` 1 |
| `atomaton-files-mcp/grep` | 15 | 0 | 0.0 |  |
| `atomaton-files-mcp/read` | 13 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 7 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly_large` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Patrol** | (all) | 76 |
| Atomaton Patrol | `api graphql` | 17 |
| Atomaton Patrol | `api rate_limit` | 14 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 11 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 4 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 3 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 2 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 1 |
| **Atomaton Validate PR** | (all) | 22 |
| Atomaton Validate PR | `api repos/:repo/commits/d42387dc8a8a233d86056f80576b2d08f39ae0b6/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Validate PR | `pr view` | 3 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 1 |
| Atomaton Validate PR | `issue comment` | 1 |
| Atomaton Validate PR | `workflow run` | 1 |
| Atomaton Validate PR | `workflow view` | 1 |
| **Atomaton Manual Comment** | (all) | 10 |
| Atomaton Manual Comment | `run list` | 4 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 1 |
| **Atomaton PR Closed** | (all) | 7 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/d42387dc8a8a233d86056f80576b2d08f39ae0b6/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton Entry** | (all) | 3 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 2 |
| Atomaton Entry | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 120 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-25 22:00 | 11 | 149 | 6 | Atomaton Patrol: 54, Atomaton New Release: 2, Atomaton Validate PR: 57, Atomaton PR Closed: 7, Atomaton Check: 7, Atomaton Deploy: 4, Atomaton Deploy Entry: 1, Atomaton Update: 17 |
| 2026-12-25 23:00 | 3 | 72 | 0 | Atomaton Patrol: 70, Atomaton New Release: 2 |
| 2026-12-26 00:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-26 01:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2026-12-26 02:00 | 3 | 55 | 0 | Atomaton New Release: 2, Atomaton Patrol: 53 |
| 2026-12-26 03:00 | 8 | 120 | 18 | Atomaton New Release: 2, Atomaton Patrol: 76, Atomaton Entry: 3, Atomaton Manual Comment: 10, Atomaton Validate PR: 22, Atomaton PR Closed: 7 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-25 22:00 | 4985 / 5000 | 4996 / 5000 | 30 / 30 | 10 / 10 | 4892 / 5000 | 4940 / 5000 |
| 2026-12-25 23:00 | 4930 / 5000 | 4988 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 00:00 | 4987 / 5000 | 4996 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 01:00 | 4982 / 5000 | 4991 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 02:00 | 4984 / 5000 | 4991 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 03:00 | 4967 / 5000 | 4985 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51861791351#1** |  |  | 2 | 0 |  |  |
| 51861791351 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51861791351 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51861912998#1** |  |  | 52 | 0 | 23 | -10 |
| 51861912998 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51861912998 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51861912998 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51861912998 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51861912998 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51861912998 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 19 |  |  |  |
| 51861912998 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51861912998 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51861912998 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51861912998 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51861912998 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51864986678#1** |  |  | 18 | 0 | 4 | 0 |
| 51864986678 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51864986678 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51864986678 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51864986678 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51864986678 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51864986678 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51864986678 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51864986678 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51864986678 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51869786158#1** |  |  | 2 | 0 |  |  |
| 51869786158 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51869786158 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51870147224#1** |  |  | 35 | 0 | 8 | 2 |
| 51870147224 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51870147224 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51870147224 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51870147224 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51870147224 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51870147224 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51870147224 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51870147224 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51870147224 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51870147224 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51870147224 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51872735823#1** |  |  | 19 | 0 | 3 | 3 |
| 51872735823 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51872735823 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51872735823 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51872735823 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51872735823 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51872735823 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51872735823 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51872735823 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51872735823 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51872735823 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51875269314#1** |  |  | 2 | 0 |  |  |
| 51875269314 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51875269314 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51875431854#1** |  |  | 35 | 0 | 4 | 4 |
| 51875431854 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51875431854 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51875431854 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51875431854 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51875431854 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51875431854 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51875431854 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51875431854 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51875431854 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51875431854 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51875431854 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51878546525#1** |  |  | 20 | 0 | 4 | 0 |
| 51878546525 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51878546525 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51878546525 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51878546525 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51878546525 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51878546525 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51878546525 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51878546525 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51878546525 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51878546525 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51881963137#1** |  |  | 2 | 0 |  |  |
| 51881963137 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51881963137 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51882153066#1** |  |  | 34 | 0 | 6 | 9 |
| 51882153066 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51882153066 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51882153066 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51882153066 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51882153066 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51882153066 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51882153066 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51882153066 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51882153066 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51882153066 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51882153066 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51884763639#1** |  |  | 19 | 0 | 4 | 1 |
| 51884763639 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51884763639 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51884763639 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51884763639 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 51884763639 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51884763639 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51884763639 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51884763639 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51884763639 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51884763639 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51888262973#1** |  |  | 2 | 0 |  |  |
| 51888262973 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51888262973 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51888419606#1** |  |  | 35 | 0 | 4 | 6 |
| 51888419606 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51888419606 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51888419606 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51888419606 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51888419606 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51888419606 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51888419606 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51888419606 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51888419606 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51888419606 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51888419606 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51890867858#1** |  |  | 3 | 0 |  |  |
| 51890867858 | Atomaton Entry / route | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51890867858 | Atomaton Entry / route | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| **51891222624#1** |  |  | 41 | 12 | 4 | 0 |
| 51891222624 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51891222624 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 51891222624 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51891222624 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51891222624 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51891222624 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51891222624 | Atomaton Patrol / patrol | `api graphql` | 2 |  |  |  |
| 51891222624 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51891222624 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51891222624 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51891222624 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51891222624 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51891222624 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51891222624 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51891222624 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51891720583#1** |  |  | 10 | 2 |  |  |
| 51891720583 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 51891720583 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51891720583 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51891720583 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51891720583 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **51891966523#1** |  |  | 9 | 1 |  |  |
| 51891966523 | Atomaton Validate PR / validate | `api repos/:repo/commits/d42387dc8a8a233d86056f80576b2d08f39ae0b6/check-runs` | 2 |  |  |  |
| 51891966523 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51891966523 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51891966523 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51891966523 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51891966523 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51891966523 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51891966523 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51892397012#1** |  |  | 13 | 3 |  |  |
| 51892397012 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51892397012 | Atomaton Validate PR / validate | `api repos/:repo/commits/d42387dc8a8a233d86056f80576b2d08f39ae0b6/check-runs` | 2 |  |  |  |
| 51892397012 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51892397012 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51892397012 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51892397012 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51892397012 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51892397012 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51892497000#1** |  |  | 7 | 0 |  |  |
| 51892497000 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51892497000 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51892497000 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51892497000 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/d42387dc8a8a233d86056f80576b2d08f39ae0b6/check-runs` | 1 |  |  |  |
| 51892497000 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51892497000 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51892497000 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
