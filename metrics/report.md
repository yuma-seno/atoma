# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-26.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 87 | 0% | 62 | 726 | 8 | 7.9 |
| Last 30 days | 588 | 2.9% | 84 | 1,714 | 9 | 8.0 |
| Last year | 602 | 3.3% | 84 | 1,714 | 9 | 8.0 |
| All time | 602 | 3.3% | 84 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 582 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

35 sessions.

**Ran to an end without a report:** 5 of 35 sessions whose last run the core recorded as `completed` — 14.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**47,085,387 tokens** over 59 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.1% of that prompt was served from cache**, over the 58 of 59 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 519,013 | 1,868,503 | 4,624,979 | 4,624,979 | 47,085,387 |
| messages per session | 75 | 162 | 244 | 244 | 3,039 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 14 | 40% |
| `atomaton` | 13 | 37.1% |
| `engineer` | 8 | 22.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 362 | 6 | 3 | 1.7% |
| `bash` | 290 | 12 | 8 | 4.1% |
| `grep` | 192 | 11 | 2 | 5.7% |
| `edit` | 91 | 1 | 0 | 1.1% |
| `load_skill` | 51 | 1 | 0 | 2% |
| `fetch` | 49 | 7 | 0 | 14.3% |
| `check_merge_readiness` | 38 | 0 | 0 | 0% |
| `commit_and_push` | 29 | 0 | 1 | 0% |
| `get_pr` | 20 | 0 | 0 | 0% |
| `create_pr` | 18 | 4 | 0 | 22.2% |
| `get_issue` | 16 | 0 | 0 | 0% |
| `get_issue_comments` | 14 | 0 | 0 | 0% |
| `get_pr_diff` | 14 | 0 | 0 | 0% |
| `update_pr` | 14 | 1 | 0 | 7.1% |
| `merge_base_into_branch` | 13 | 0 | 0 | 0% |
| `get_workflow_run` | 11 | 0 | 0 | 0% |
| `merge_pr` | 9 | 1 | 0 | 11.1% |
| `read_public_thread` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 2 | 0 | 25% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `get_pr_reviews` | 4 | 0 | 0 | 0% |
| `glob` | 4 | 1 | 0 | 25% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `list` | 3 | 0 | 0 | 0% |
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
| `other` | 182 | 62.8% |
| `edit` | 60 | 20.7% |
| `search` | 21 | 7.2% |
| `open` | 20 | 6.9% |
| `verify` | 7 | 2.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 26 | 51% |
| `testing` | 17 | 33.3% |
| `object-design` | 8 | 15.7% |

## Last 30 days

249 sessions.

**Ran to an end without a report:** 50 of 244 sessions whose last run the core recorded as `completed` — 20.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**389,261,198 tokens** over 300 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 297 of 300 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 575,638 | 3,231,625 | 12,145,033 | 25,491,973 | 389,261,198 |
| messages per session | 72 | 228 | 519 | 632 | 25,081 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 95 | 38.2% |
| `engineer` | 75 | 30.1% |
| `atomaton` | 67 | 26.9% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,597 | 110 | 93 | 2.4% |
| `read` | 2,512 | 27 | 17 | 1.1% |
| `grep` | 1,318 | 18 | 2 | 1.4% |
| `edit` | 996 | 45 | 0 | 4.5% |
| `fetch` | 341 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 193 | 0 | 0 | 0% |
| `commit_and_push` | 186 | 9 | 1 | 4.8% |
| `get_pr` | 179 | 0 | 2 | 0% |
| `get_check_runs` | 171 | 5 | 0 | 2.9% |
| `get_issue_comments` | 169 | 0 | 0 | 0% |
| `load_skill` | 151 | 1 | 0 | 0.7% |
| `create_pr` | 138 | 22 | 0 | 15.9% |
| `get_issue` | 137 | 0 | 0 | 0% |
| `get_pr_diff` | 102 | 4 | 0 | 3.9% |
| `list` | 100 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 84 | 2 | 0 | 2.4% |
| `merge_pr` | 77 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 75 | 0 | 0 | 0% |
| `request_close_issue` | 73 | 6 | 0 | 8.2% |
| `update_pr` | 53 | 1 | 0 | 1.9% |
| `write` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 46 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 31 | 0 | 1 | 0% |
| `list_prs` | 25 | 0 | 2 | 0% |
| `merge_base_into_branch` | 23 | 1 | 1 | 4.3% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `get_workflow_run` | 11 | 0 | 0 | 0% |
| `read_public_thread` | 10 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,875 | 62.5% |
| `edit` | 622 | 13.5% |
| `search` | 579 | 12.6% |
| `open` | 290 | 6.3% |
| `verify` | 231 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 113 | 74.8% |
| `testing` | 17 | 11.3% |
| `web-search` | 9 | 6% |
| `object-design` | 8 | 5.3% |
| `pipeline-setup` | 2 | 1.3% |
| `environment` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

## Last year

255 sessions.

**Ran to an end without a report:** 52 of 250 sessions whose last run the core recorded as `completed` — 20.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**392,873,028 tokens** over 305 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 302 of 305 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 575,638 | 3,101,649 | 11,157,973 | 25,491,973 | 392,873,028 |
| messages per session | 72 | 228 | 519 | 632 | 25,858 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 97 | 38% |
| `engineer` | 78 | 30.6% |
| `atomaton` | 68 | 26.7% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,833 | 113 | 96 | 2.3% |
| `read` | 2,593 | 27 | 17 | 1% |
| `grep` | 1,333 | 18 | 2 | 1.4% |
| `edit` | 1,019 | 45 | 0 | 4.4% |
| `fetch` | 343 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 195 | 0 | 0 | 0% |
| `commit_and_push` | 190 | 9 | 1 | 4.7% |
| `get_pr` | 184 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 170 | 0 | 0 | 0% |
| `load_skill` | 156 | 1 | 0 | 0.6% |
| `create_pr` | 141 | 22 | 0 | 15.6% |
| `get_issue` | 138 | 0 | 0 | 0% |
| `get_pr_diff` | 104 | 4 | 0 | 3.8% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `get_pr_reviews` | 77 | 0 | 0 | 0% |
| `merge_pr` | 77 | 1 | 0 | 1.3% |
| `request_close_issue` | 76 | 6 | 0 | 7.9% |
| `update_pr` | 53 | 1 | 0 | 1.9% |
| `write` | 53 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 40 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 31 | 0 | 1 | 0% |
| `list_prs` | 26 | 0 | 2 | 0% |
| `merge_base_into_branch` | 23 | 1 | 1 | 4.3% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `get_workflow_run` | 11 | 0 | 0 | 0% |
| `read_public_thread` | 10 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `list_issues` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,026 | 62.6% |
| `edit` | 637 | 13.2% |
| `search` | 618 | 12.8% |
| `open` | 320 | 6.6% |
| `verify` | 232 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 114 | 73.1% |
| `testing` | 17 | 10.9% |
| `web-search` | 9 | 5.8% |
| `object-design` | 8 | 5.1% |
| `environment` | 2 | 1.3% |
| `pipeline-setup` | 2 | 1.3% |
| `writing/japanese` | 2 | 1.3% |
| `delivery/pipeline-setup` | 1 | 0.6% |
| `vector-design` | 1 | 0.6% |

## All time

267 sessions.

**Ran to an end without a report:** 52 of 250 sessions whose last run the core recorded as `completed` — 20.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**392,873,028 tokens** over 305 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 302 of 305 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 575,638 | 3,101,649 | 11,157,973 | 25,491,973 | 392,873,028 |
| messages per session | 68 | 227 | 519 | 632 | 25,896 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 97 | 36.3% |
| `engineer` | 89 | 33.3% |
| `atomaton` | 69 | 25.8% |
| `architect` | 7 | 2.6% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,833 | 113 | 96 | 2.3% |
| `read` | 2,593 | 27 | 17 | 1% |
| `grep` | 1,333 | 18 | 2 | 1.4% |
| `edit` | 1,019 | 45 | 0 | 4.4% |
| `fetch` | 343 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 195 | 0 | 0 | 0% |
| `commit_and_push` | 190 | 9 | 1 | 4.7% |
| `get_pr` | 184 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 170 | 0 | 0 | 0% |
| `load_skill` | 156 | 1 | 0 | 0.6% |
| `create_pr` | 141 | 22 | 0 | 15.6% |
| `get_issue` | 138 | 0 | 0 | 0% |
| `get_pr_diff` | 104 | 4 | 0 | 3.8% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `get_pr_reviews` | 77 | 0 | 0 | 0% |
| `merge_pr` | 77 | 1 | 0 | 1.3% |
| `request_close_issue` | 76 | 6 | 0 | 7.9% |
| `update_pr` | 53 | 1 | 0 | 1.9% |
| `write` | 53 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 40 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 31 | 0 | 1 | 0% |
| `list_prs` | 26 | 0 | 2 | 0% |
| `merge_base_into_branch` | 23 | 1 | 1 | 4.3% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `get_workflow_run` | 11 | 0 | 0 | 0% |
| `read_public_thread` | 10 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_job_log` | 7 | 0 | 0 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `list_issues` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,026 | 62.6% |
| `edit` | 637 | 13.2% |
| `search` | 618 | 12.8% |
| `open` | 320 | 6.6% |
| `verify` | 232 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 114 | 73.1% |
| `testing` | 17 | 10.9% |
| `web-search` | 9 | 5.8% |
| `object-design` | 8 | 5.1% |
| `environment` | 2 | 1.3% |
| `pipeline-setup` | 2 | 1.3% |
| `writing/japanese` | 2 | 1.3% |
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
| `atomaton-github-mcp/check_merge_readiness` | 7 | 67 | 9.6 | `pr view` 11, `api repos/:repo/actions/runs` 7, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 7, `api repos/:repo/issues/:n/comments` 7, `api repos/:repo/pulls/:n/files` 7, `api repos/:repo/rules/branches/main` 7, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api graphql` 3, `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` 2, `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` 2, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/get_issue_comments` | 8 | 27 | 3.4 | `api graphql` 19, `issue view` 8 |
| `atomaton-search-mcp/search_issues` | 1 | 26 | 26.0 | `api repos/:repo/issues/:n/comments` 20, `api repos/:repo/issues` 5, `api rate_limit` 1 |
| `atomaton-github-mcp/get_issue` | 4 | 16 | 4.0 | `api graphql` 12, `issue view` 4 |
| `atomaton-github-public-mcp/read_public_thread` | 5 | 14 | 2.8 | `api repos/:repo/issues/:n` 5, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/create_pr` | 1 | 12 | 12.0 | `api repos/:repo/issues/:n/comments` 3, `api graphql` 1, `api repos/:repo/collaborators` 1, `api repos/:repo/issues/:n` 1, `api repos/:repo/issues/comments/:n` 1, `api repos/:repo/pulls/:n/files` 1, `issue comment` 1, `pr create` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 4 | 8 | 2.0 | `api rate_limit` 4, `api search/issues` 4 |
| `atomaton-github-mcp/commit_and_push` | 2 | 8 | 4.0 | `pr list` 2, `api graphql` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/issues/:n/comments` 1, `api repos/:repo/pulls/:n/files` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/merge_base_into_branch` | 1 | 7 | 7.0 | `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n/comments` 1, `api repos/:repo/pulls/:n/files` 1, `pr list` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_workflow_run` | 3 | 6 | 2.0 | `api repos/:repo/actions/runs/:n` 3, `api repos/:repo/actions/runs/:n/jobs` 3 |
| `atomaton-github-mcp/get_pr` | 5 | 5 | 1.0 | `pr view` 5 |
| `atomaton-github-mcp/update_pr` | 1 | 5 | 5.0 | `api repos/:repo/collaborators` 1, `api repos/:repo/issues/:n` 1, `api repos/:repo/issues/:n/comments` 1, `pr edit` 1, `pr view` 1 |
| `atomaton-github-mcp/list_prs` | 2 | 4 | 2.0 | `api graphql` 2, `pr list` 2 |
| `atomaton-github-mcp/get_pr_diff` | 3 | 3 | 1.0 | `api repos/:repo/pulls/:n` 3 |
| `atomaton-github-mcp/get_job_log` | 2 | 2 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 2 |
| `atomaton-github-mcp/get_pr_reviews` | 2 | 2 | 1.0 | `pr view` 2 |
| `atomaton-github-mcp/list_issues` | 1 | 2 | 2.0 | `api graphql` 1, `issue list` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 1 | 1 | 1.0 | `api repos/:repo/actions/runs` 1 |
| `atomaton-files-mcp/read` | 58 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 36 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 7 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 6 | 0 | 0.0 |  |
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
| **Atomaton Runner** | (all) | 523 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 109 |
| Atomaton Runner | `api graphql` | 74 |
| Atomaton Runner | `run list` | 64 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 63 |
| Atomaton Runner | `pr view` | 32 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 18 |
| Atomaton Runner | `api repos/:repo/collaborators/yuma-seno/permission` | 15 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 15 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 14 |
| Atomaton Runner | `workflow run` | 12 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 10 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 9 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 9 |
| Atomaton Runner | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 9 |
| Atomaton Runner | `api rate_limit` | 8 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 8 |
| Atomaton Runner | `pr list` | 8 |
| Atomaton Runner | `api repos/:repo/collaborators` | 6 |
| Atomaton Runner | `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` | 6 |
| Atomaton Runner | `issue view` | 6 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 4 |
| Atomaton Runner | `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 3 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Runner | `issue comment` | 1 |
| Atomaton Runner | `label create` | 1 |
| Atomaton Runner | `pr create` | 1 |
| Atomaton Runner | `pr edit` | 1 |
| **Atomaton Validate PR** | (all) | 220 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 31 |
| Atomaton Validate PR | `pr view` | 23 |
| Atomaton Validate PR | `run list` | 20 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 18 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 14 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 14 |
| Atomaton Validate PR | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 14 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 12 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 11 |
| Atomaton Validate PR | `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` | 11 |
| Atomaton Validate PR | `workflow run` | 8 |
| Atomaton Validate PR | `api graphql` | 7 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 7 |
| Atomaton Validate PR | `workflow view` | 7 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/1be6152a2ac1fcfbb985d531795fcb748fc045c2/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/d42387dc8a8a233d86056f80576b2d08f39ae0b6/check-runs` | 4 |
| Atomaton Validate PR | `issue comment` | 3 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| **Atomaton Entry** | (all) | 147 |
| Atomaton Entry | `api repos/:repo/issues/:n/comments` | 48 |
| Atomaton Entry | `api graphql` | 27 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 22 |
| Atomaton Entry | `run list` | 12 |
| Atomaton Entry | `api rate_limit` | 7 |
| Atomaton Entry | `api repos/:repo/issues` | 5 |
| Atomaton Entry | `api repos/:repo/pulls/:n/reviews` | 4 |
| Atomaton Entry | `api search/issues` | 4 |
| Atomaton Entry | `api repos/:repo/issues/comments/:n` | 3 |
| Atomaton Entry | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Entry | `issue view` | 2 |
| Atomaton Entry | `label create` | 2 |
| Atomaton Entry | `pr list` | 2 |
| Atomaton Entry | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Entry | `api repos/:repo/collaborators` | 1 |
| Atomaton Entry | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Entry | `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` | 1 |
| Atomaton Entry | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Entry | `issue list` | 1 |
| Atomaton Entry | `pr view` | 1 |
| **Atomaton Patrol** | (all) | 133 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 70 |
| Atomaton Patrol | `api graphql` | 17 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 3 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Manual Comment** | (all) | 107 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 27 |
| Atomaton Manual Comment | `api graphql` | 22 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 17 |
| Atomaton Manual Comment | `run list` | 16 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 10 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 5 |
| Atomaton Manual Comment | `api rate_limit` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/collaborators` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Manual Comment | `label create` | 1 |
| Atomaton Manual Comment | `pr list` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton Check** | (all) | 37 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 6 |
| Atomaton Check | `pr view` | 6 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 5 |
| Atomaton Check | `run list` | 5 |
| Atomaton Check | `workflow run` | 5 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 4 |
| Atomaton Check | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 2 |
| Atomaton Check | `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` | 2 |
| Atomaton Check | `api repos/:repo/commits/1be6152a2ac1fcfbb985d531795fcb748fc045c2/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/d42387dc8a8a233d86056f80576b2d08f39ae0b6/check-runs` | 1 |
| **Atomaton PR Closed** | (all) | 12 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton PR Closed | `pr view` | 3 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 2 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/5319243ffddf76eaa9de7d65d114d10ef349325f/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/commits/d42387dc8a8a233d86056f80576b2d08f39ae0b6/check-runs` | 1 |
| **Atomaton PR Entry** | (all) | 9 |
| Atomaton PR Entry | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton PR Entry | `pr view` | 2 |
| Atomaton PR Entry | `run list` | 2 |
| Atomaton PR Entry | `workflow run` | 2 |
| Atomaton PR Entry | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| **Atomaton Deploy** | (all) | 4 |
| Atomaton Deploy | `api repos/:repo/git/matching-refs/tags` | 2 |
| Atomaton Deploy | `api repos/:repo/compare/c2ba32f3914cc8606b562a4784904287ff9d51dd...8c3f38c5abef9896c144625b3ab5db682a56fa74` | 1 |
| Atomaton Deploy | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |
| **Atomaton Deploy Entry** | (all) | 1 |
| Atomaton Deploy Entry | `workflow run` | 1 |

Total: 1195 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-25 23:00 | 3 | 72 | 0 | Atomaton Patrol: 70, Atomaton New Release: 2 |
| 2026-12-26 00:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-26 01:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2026-12-26 02:00 | 3 | 55 | 0 | Atomaton New Release: 2, Atomaton Patrol: 53 |
| 2026-12-26 03:00 | 31 | 750 | 146 | Atomaton New Release: 2, Atomaton Patrol: 76, Atomaton Entry: 147, Atomaton Manual Comment: 107, Atomaton Validate PR: 125, Atomaton PR Closed: 12, Atomaton Check: 20, Atomaton PR Entry: 9, Atomaton Deploy: 4, Atomaton Runner: 247, Atomaton Deploy Entry: 1 |
| 2026-12-26 04:00 | 16 | 482 | 82 | Atomaton Validate PR: 95, Atomaton Check: 17, Atomaton New Release: 2, Atomaton Runner: 276, Atomaton Patrol: 92 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-25 23:00 | 4930 / 5000 | 4988 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 00:00 | 4987 / 5000 | 4996 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 01:00 | 4982 / 5000 | 4991 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 02:00 | 4984 / 5000 | 4991 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 03:00 | 4854 / 5000 | 4934 / 5000 | 26 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 04:00 | 4775 / 5000 | 4882 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51893125405#1** |  |  | 129 | 34 | 33 | 14 |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 26 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 18 |  |  |  |
| 51893125405 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api graphql` | 14 |  |  |  |
| 51893125405 | Atomaton Runner / run | `pr view` | 9 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` | 5 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 5 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` | 3 |  |  |  |
| 51893125405 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 1 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51893125405 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 51893125405 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 51893125405 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **51893544599#1** |  |  | 24 | 7 |  |  |
| 51893544599 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51893544599 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 51893544599 | Atomaton Validate PR / validate | `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` | 3 |  |  |  |
| 51893544599 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 2 |  |  |  |
| 51893544599 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51893544599 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51893544599 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51893544599 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51893544599 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51893544599 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 51893544599 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51893622020#1** |  |  | 9 | 1 |  |  |
| 51893622020 | Atomaton Validate PR / validate | `api repos/:repo/commits/1be6152a2ac1fcfbb985d531795fcb748fc045c2/check-runs` | 2 |  |  |  |
| 51893622020 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51893622020 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51893622020 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51893622020 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51893622020 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51893622020 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51893622020 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51893645729#1** |  |  | 7 | 1 |  |  |
| 51893645729 | Atomaton Validate PR / validate | `api repos/:repo/commits/1be6152a2ac1fcfbb985d531795fcb748fc045c2/check-runs` | 2 |  |  |  |
| 51893645729 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51893645729 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51893645729 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51893645729 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51893645729 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51893698194#1** |  |  | 3 | 0 |  |  |
| 51893698194 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51893698194 | Atomaton Check / signal-validation | `api repos/:repo/commits/1be6152a2ac1fcfbb985d531795fcb748fc045c2/check-runs` | 1 |  |  |  |
| 51893698194 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| **51893887534#1** |  |  | 8 | 1 |  |  |
| 51893887534 | Atomaton Validate PR / validate | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 2 |  |  |  |
| 51893887534 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51893887534 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51893887534 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51893887534 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51893887534 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51893887534 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51893966891#1** |  |  | 7 | 0 |  |  |
| 51893966891 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51893966891 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51893966891 | Atomaton Check / signal-validation | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 1 |  |  |  |
| 51893966891 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51893966891 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51893966891 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51893966891 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51893992069#1** |  |  | 7 | 1 |  |  |
| 51893992069 | Atomaton Validate PR / validate | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 2 |  |  |  |
| 51893992069 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51893992069 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51893992069 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51893992069 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51893992069 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51893447331#1** |  |  | 135 | 31 | 42 | 19 |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 32 |  |  |  |
| 51893447331 | Atomaton Runner / run | `run list` | 19 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 17 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api graphql` | 13 |  |  |  |
| 51893447331 | Atomaton Runner / run | `pr view` | 9 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 6 |  |  |  |
| 51893447331 | Atomaton Runner / run | `workflow run` | 5 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 4 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 3 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 51893447331 | Atomaton Runner / run | `pr list` | 3 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` | 2 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` | 1 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51893447331 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 51893447331 | Atomaton Runner / run | `pr edit` | 1 |  |  |  |
| **51894119836#1** |  |  | 7 | 1 |  |  |
| 51894119836 | Atomaton Validate PR / validate | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 2 |  |  |  |
| 51894119836 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51894119836 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51894119836 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51894119836 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51894119836 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51894233322#1** |  |  | 21 | 6 |  |  |
| 51894233322 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51894233322 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 51894233322 | Atomaton Validate PR / validate | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 2 |  |  |  |
| 51894233322 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51894233322 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51894233322 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51894233322 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51894233322 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51894233322 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51894233322 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| **51894341565#1** |  |  | 8 | 1 |  |  |
| 51894341565 | Atomaton Validate PR / validate | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 2 |  |  |  |
| 51894341565 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51894341565 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51894341565 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51894341565 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51894341565 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51894341565 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51894027890#1** |  |  | 141 | 32 | 36 | 14 |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 26 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api graphql` | 17 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 16 |  |  |  |
| 51894027890 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 51894027890 | Atomaton Runner / run | `pr view` | 10 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 6 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 6 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 6 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 5 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` | 4 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 3 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 51894027890 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 1 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51894027890 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 51894027890 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 51894027890 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **51894415696#1** |  |  | 7 | 0 |  |  |
| 51894415696 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51894415696 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51894415696 | Atomaton Check / signal-validation | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 1 |  |  |  |
| 51894415696 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51894415696 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51894415696 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51894415696 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51894470229#1** |  |  | 7 | 1 |  |  |
| 51894470229 | Atomaton Validate PR / validate | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 2 |  |  |  |
| 51894470229 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51894470229 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51894470229 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51894470229 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51894470229 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51894629136#1** |  |  | 2 | 0 |  |  |
| 51894629136 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51894629136 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51894711776#1** |  |  | 22 | 6 |  |  |
| 51894711776 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51894711776 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 51894711776 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 51894711776 | Atomaton Validate PR / validate | `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` | 2 |  |  |  |
| 51894711776 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51894711776 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51894711776 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51894711776 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51894711776 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 51894711776 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51894799325#1** |  |  | 92 | 0 | 82 | 9 |
| 51894799325 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51894799325 | Atomaton Patrol / prune-rescue | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51894799325 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 68 |  |  |  |
| 51894799325 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51894799325 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51894799325 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51894799325 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51894799325 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51894844354#1** |  |  | 8 | 1 |  |  |
| 51894844354 | Atomaton Validate PR / validate | `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` | 2 |  |  |  |
| 51894844354 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51894844354 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51894844354 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51894844354 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51894844354 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51894844354 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51895073201#1** |  |  | 7 | 1 |  |  |
| 51895073201 | Atomaton Validate PR / validate | `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` | 2 |  |  |  |
| 51895073201 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51895073201 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51895073201 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51895073201 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51895073201 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
