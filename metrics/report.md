# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-26.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 98 | 0% | 63 | 726 | 8 | 8.4 |
| Last 30 days | 592 | 2.5% | 84 | 1,714 | 9 | 8.0 |
| Last year | 613 | 3.3% | 84 | 1,714 | 9 | 8.0 |
| All time | 613 | 3.3% | 84 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 593 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

40 sessions.

**Ran to an end without a report:** 7 of 40 sessions whose last run the core recorded as `completed` — 17.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**49,529,976 tokens** over 67 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93% of that prompt was served from cache**, over the 66 of 67 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 442,585 | 1,740,821 | 4,624,979 | 4,624,979 | 49,529,976 |
| messages per session | 72 | 162 | 244 | 244 | 3,396 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 17 | 42.5% |
| `atomaton` | 14 | 35% |
| `engineer` | 9 | 22.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 404 | 6 | 3 | 1.5% |
| `bash` | 330 | 14 | 8 | 4.2% |
| `grep` | 213 | 15 | 2 | 7% |
| `edit` | 91 | 1 | 0 | 1.1% |
| `load_skill` | 59 | 2 | 0 | 3.4% |
| `fetch` | 53 | 8 | 0 | 15.1% |
| `check_merge_readiness` | 46 | 0 | 0 | 0% |
| `commit_and_push` | 32 | 0 | 1 | 0% |
| `get_pr` | 24 | 0 | 0 | 0% |
| `create_pr` | 20 | 4 | 0 | 20% |
| `get_issue` | 17 | 0 | 0 | 0% |
| `get_issue_comments` | 16 | 0 | 0 | 0% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `update_pr` | 15 | 1 | 0 | 6.7% |
| `merge_base_into_branch` | 14 | 2 | 0 | 14.3% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `merge_pr` | 11 | 1 | 0 | 9.1% |
| `request_close_issue` | 10 | 2 | 0 | 20% |
| `read_public_thread` | 9 | 0 | 0 | 0% |
| `get_job_log` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 7 | 0 | 0 | 0% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `delegate` | 5 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `search_code` | 5 | 0 | 0 | 0% |
| `glob` | 4 | 1 | 0 | 25% |
| `search_issues` | 4 | 0 | 0 | 0% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `list` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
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
| `other` | 200 | 60.6% |
| `edit` | 67 | 20.3% |
| `open` | 29 | 8.8% |
| `search` | 25 | 7.6% |
| `verify` | 9 | 2.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 29 | 49.2% |
| `testing` | 20 | 33.9% |
| `object-design` | 10 | 16.9% |

## Last 30 days

252 sessions.

**Ran to an end without a report:** 51 of 247 sessions whose last run the core recorded as `completed` — 20.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**387,424,259 tokens** over 305 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 302 of 305 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 554,359 | 3,101,649 | 11,157,973 | 25,491,973 | 387,424,259 |
| messages per session | 70 | 224 | 519 | 632 | 25,085 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 97 | 38.5% |
| `engineer` | 75 | 29.8% |
| `atomaton` | 68 | 27% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,556 | 111 | 92 | 2.4% |
| `read` | 2,534 | 27 | 17 | 1.1% |
| `grep` | 1,312 | 22 | 2 | 1.7% |
| `edit` | 969 | 44 | 0 | 4.5% |
| `fetch` | 344 | 39 | 0 | 11.3% |
| `check_merge_readiness` | 200 | 0 | 0 | 0% |
| `commit_and_push` | 187 | 9 | 1 | 4.8% |
| `get_pr` | 180 | 0 | 2 | 0% |
| `get_check_runs` | 170 | 5 | 0 | 2.9% |
| `get_issue_comments` | 170 | 0 | 0 | 0% |
| `load_skill` | 159 | 2 | 0 | 1.3% |
| `create_pr` | 138 | 21 | 0 | 15.2% |
| `get_issue` | 138 | 0 | 0 | 0% |
| `get_pr_diff` | 102 | 4 | 0 | 3.9% |
| `list` | 100 | 1 | 0 | 1% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 84 | 2 | 0 | 2.4% |
| `merge_pr` | 78 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 76 | 0 | 0 | 0% |
| `request_close_issue` | 74 | 6 | 0 | 8.1% |
| `update_pr` | 54 | 1 | 0 | 1.9% |
| `write` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 46 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 34 | 0 | 0 | 0% |
| `search_issues` | 33 | 0 | 1 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate` | 16 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate_readonly` | 13 | 0 | 1 | 0% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `get_job_log` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 7 | 0 | 0 | 0% |
| `delegate_readonly_large` | 6 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,857 | 62.7% |
| `edit` | 628 | 13.8% |
| `search` | 573 | 12.6% |
| `open` | 265 | 5.8% |
| `verify` | 233 | 5.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 116 | 73% |
| `testing` | 20 | 12.6% |
| `object-design` | 10 | 6.3% |
| `web-search` | 9 | 5.7% |
| `pipeline-setup` | 2 | 1.3% |
| `environment` | 1 | 0.6% |
| `vector-design` | 1 | 0.6% |

## Last year

260 sessions.

**Ran to an end without a report:** 54 of 255 sessions whose last run the core recorded as `completed` — 21.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**395,317,617 tokens** over 313 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 310 of 313 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 564,383 | 3,044,838 | 11,157,973 | 25,491,973 | 395,317,617 |
| messages per session | 72 | 228 | 519 | 632 | 26,215 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 100 | 38.5% |
| `engineer` | 79 | 30.4% |
| `atomaton` | 69 | 26.5% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,873 | 115 | 96 | 2.4% |
| `read` | 2,635 | 27 | 17 | 1% |
| `grep` | 1,354 | 22 | 2 | 1.6% |
| `edit` | 1,019 | 45 | 0 | 4.4% |
| `fetch` | 347 | 39 | 0 | 11.2% |
| `check_merge_readiness` | 203 | 0 | 0 | 0% |
| `commit_and_push` | 193 | 9 | 1 | 4.7% |
| `get_pr` | 188 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 172 | 0 | 0 | 0% |
| `load_skill` | 164 | 2 | 0 | 1.2% |
| `create_pr` | 143 | 22 | 0 | 15.4% |
| `get_issue` | 139 | 0 | 0 | 0% |
| `get_pr_diff` | 106 | 4 | 0 | 3.8% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `get_pr_reviews` | 79 | 0 | 0 | 0% |
| `merge_pr` | 79 | 1 | 0 | 1.3% |
| `request_close_issue` | 78 | 6 | 0 | 7.7% |
| `update_pr` | 54 | 1 | 0 | 1.9% |
| `write` | 53 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 42 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 33 | 0 | 1 | 0% |
| `list_prs` | 26 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate` | 16 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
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
| `other` | 3,044 | 62.5% |
| `edit` | 644 | 13.2% |
| `search` | 622 | 12.8% |
| `open` | 329 | 6.8% |
| `verify` | 234 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 117 | 71.3% |
| `testing` | 20 | 12.2% |
| `object-design` | 10 | 6.1% |
| `web-search` | 9 | 5.5% |
| `environment` | 2 | 1.2% |
| `pipeline-setup` | 2 | 1.2% |
| `writing/japanese` | 2 | 1.2% |
| `delivery/pipeline-setup` | 1 | 0.6% |
| `vector-design` | 1 | 0.6% |

## All time

273 sessions.

**Ran to an end without a report:** 54 of 255 sessions whose last run the core recorded as `completed` — 21.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 13 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**395,317,617 tokens** over 313 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 310 of 313 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 564,383 | 3,044,838 | 11,157,973 | 25,491,973 | 395,317,617 |
| messages per session | 68 | 224 | 519 | 632 | 26,258 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 101 | 37% |
| `engineer` | 90 | 33% |
| `atomaton` | 70 | 25.6% |
| `architect` | 7 | 2.6% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,873 | 115 | 96 | 2.4% |
| `read` | 2,635 | 27 | 17 | 1% |
| `grep` | 1,354 | 22 | 2 | 1.6% |
| `edit` | 1,019 | 45 | 0 | 4.4% |
| `fetch` | 347 | 39 | 0 | 11.2% |
| `check_merge_readiness` | 203 | 0 | 0 | 0% |
| `commit_and_push` | 193 | 9 | 1 | 4.7% |
| `get_pr` | 188 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 172 | 0 | 0 | 0% |
| `load_skill` | 164 | 2 | 0 | 1.2% |
| `create_pr` | 143 | 22 | 0 | 15.4% |
| `get_issue` | 139 | 0 | 0 | 0% |
| `get_pr_diff` | 106 | 4 | 0 | 3.8% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `get_pr_reviews` | 79 | 0 | 0 | 0% |
| `merge_pr` | 79 | 1 | 0 | 1.3% |
| `request_close_issue` | 78 | 6 | 0 | 7.7% |
| `update_pr` | 54 | 1 | 0 | 1.9% |
| `write` | 53 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 42 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 33 | 0 | 1 | 0% |
| `list_prs` | 26 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate` | 16 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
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
| `other` | 3,044 | 62.5% |
| `edit` | 644 | 13.2% |
| `search` | 622 | 12.8% |
| `open` | 329 | 6.8% |
| `verify` | 234 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 117 | 71.3% |
| `testing` | 20 | 12.2% |
| `object-design` | 10 | 6.1% |
| `web-search` | 9 | 5.5% |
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
| `atomaton-github-mcp/check_merge_readiness` | 15 | 139 | 9.3 | `pr view` 19, `api repos/:repo/actions/runs` 15, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 15, `api repos/:repo/issues/:n/comments` 15, `api repos/:repo/pulls/:n/files` 15, `api repos/:repo/rules/branches/main` 15, `api graphql` 10, `api repos/:repo/collaborators/yuma-seno/permission` 5, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 3, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 3, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 3, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 3, `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` 2, `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` 2, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` 1, `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` 1, `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` 1, `api repos/:repo/compare/main...6359a19560ad886a1571db48b6f27726b2a27c33` 1, `api repos/:repo/compare/main...8753a97700bedd4249734fce2c8d14d7b97c16d5` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/merge_pr` | 2 | 52 | 26.0 | `api repos/:repo/issues/:n/comments` 12, `api graphql` 8, `api repos/:repo/issues/:n` 4, `workflow run` 4, `api repos/:repo/actions/runs` 2, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 2, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/pulls` 2, `api repos/:repo/pulls/:n/files` 2, `api repos/:repo/rules/branches/main` 2, `pr merge` 2, `pr view` 2, `workflow view` 2, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 1, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 1, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 1, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 1, `api repos/:repo/git/refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/refs/heads/atomaton/issue-368` 1 |
| `atomaton-github-mcp/create_pr` | 3 | 37 | 12.3 | `api repos/:repo/issues/:n/comments` 9, `api graphql` 3, `api repos/:repo/collaborators` 3, `api repos/:repo/issues/:n` 3, `api repos/:repo/issues/comments/:n` 3, `api repos/:repo/pulls/:n/files` 3, `issue comment` 3, `pr create` 3, `run list` 3, `workflow run` 3, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/get_issue_comments` | 9 | 30 | 3.3 | `api graphql` 21, `issue view` 9 |
| `atomaton-search-mcp/search_issues` | 2 | 29 | 14.5 | `api repos/:repo/issues/:n/comments` 22, `api repos/:repo/issues` 6, `api rate_limit` 1 |
| `atomaton-github-mcp/commit_and_push` | 6 | 25 | 4.2 | `pr list` 6, `api graphql` 3, `api repos/:repo/issues/:n/comments` 3, `api repos/:repo/pulls/:n/files` 3, `run list` 3, `workflow run` 3, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1 |
| `atomaton-github-mcp/get_issue` | 5 | 20 | 4.0 | `api graphql` 15, `issue view` 5 |
| `atomaton-github-public-mcp/read_public_thread` | 6 | 16 | 2.7 | `api repos/:repo/issues/:n` 6, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/update_pr` | 3 | 15 | 5.0 | `api repos/:repo/collaborators` 3, `api repos/:repo/issues/:n` 3, `api repos/:repo/issues/:n/comments` 3, `pr edit` 3, `pr view` 3 |
| `atomaton-github-mcp/get_workflow_run` | 7 | 14 | 2.0 | `api repos/:repo/actions/runs/:n` 7, `api repos/:repo/actions/runs/:n/jobs` 7 |
| `atomaton-github-mcp/request_close_issue` | 2 | 14 | 7.0 | `api graphql` 4, `api repos/:repo/issues/:n` 4, `issue comment` 2, `issue view` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 5 | 10 | 2.0 | `api rate_limit` 5, `api search/issues` 5 |
| `atomaton-github-mcp/get_pr` | 9 | 9 | 1.0 | `pr view` 9 |
| `atomaton-github-mcp/merge_base_into_branch` | 2 | 9 | 4.5 | `api graphql` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n/comments` 1, `api repos/:repo/pulls/:n/files` 1, `pr list` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_diff` | 6 | 6 | 1.0 | `api repos/:repo/pulls/:n` 6 |
| `atomaton-github-mcp/get_pr_reviews` | 4 | 4 | 1.0 | `pr view` 4 |
| `atomaton-github-mcp/list_prs` | 2 | 4 | 2.0 | `api graphql` 2, `pr list` 2 |
| `atomaton-github-mcp/get_job_log` | 3 | 3 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 3 |
| `atomaton-github-mcp/list_workflow_runs` | 2 | 2 | 1.0 | `api repos/:repo/actions/runs` 2 |
| `atomaton-github-mcp/list_issues` | 1 | 2 | 2.0 | `api graphql` 1, `issue list` 1 |
| `atomaton-files-mcp/read` | 90 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 85 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 47 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 11 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 7 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 3 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 3 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly_large` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Manual Comment** | (all) | 117 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 37 |
| Atomaton Manual Comment | `api graphql` | 21 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 14 |
| Atomaton Manual Comment | `run list` | 13 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 8 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 6 |
| Atomaton Manual Comment | `api rate_limit` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Manual Comment | `api repos/:repo/collaborators` | 2 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` | 2 |
| Atomaton Manual Comment | `pr list` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Manual Comment | `issue comment` | 1 |
| Atomaton Manual Comment | `issue view` | 1 |
| Atomaton Manual Comment | `label create` | 1 |
| Atomaton Manual Comment | `pr create` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton Validate PR** | (all) | 85 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 15 |
| Atomaton Validate PR | `pr view` | 9 |
| Atomaton Validate PR | `run list` | 8 |
| Atomaton Validate PR | `api graphql` | 7 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 6 |
| Atomaton Validate PR | `release download` | 5 |
| Atomaton Validate PR | `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/3b81014642ef7dd0975c8330b5065dacb48f2bf5/check-runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/3b81014642ef7dd0975c8330b5065dacb48f2bf5/statuses` | 2 |
| Atomaton Validate PR | `api repos/:repo/compare/58ad1ba2c1301118615599c289d942c787567e95...3b81014642ef7dd0975c8330b5065dacb48f2bf5` | 2 |
| Atomaton Validate PR | `workflow run` | 2 |
| Atomaton Validate PR | `api rate_limit` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Validate PR | `api repos/:repo/compare/main...3b81014642ef7dd0975c8330b5065dacb48f2bf5` | 1 |
| Atomaton Validate PR | `api repos/:repo/pulls` | 1 |
| Atomaton Validate PR | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Validate PR | `issue list` | 1 |
| Atomaton Validate PR | `pr merge` | 1 |
| Atomaton Validate PR | `workflow view` | 1 |
| **Atomaton Patrol** | (all) | 67 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 26 |
| Atomaton Patrol | `api graphql` | 15 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Check** | (all) | 14 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Check | `pr view` | 2 |
| Atomaton Check | `run list` | 2 |
| Atomaton Check | `workflow run` | 2 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |
| Atomaton Check | `api repos/:repo/commits/3b81014642ef7dd0975c8330b5065dacb48f2bf5/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 1 |
| **Atomaton PR Closed** | (all) | 7 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/3b81014642ef7dd0975c8330b5065dacb48f2bf5/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton Deploy** | (all) | 4 |
| Atomaton Deploy | `api repos/:repo/git/matching-refs/tags` | 2 |
| Atomaton Deploy | `api repos/:repo/compare/58ad1ba2c1301118615599c289d942c787567e95...e9489104f2ea9bf6093369d08eb6e6a8ef93e8bb` | 1 |
| Atomaton Deploy | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |
| **Atomaton Deploy Entry** | (all) | 1 |
| Atomaton Deploy Entry | `workflow run` | 1 |
| **Atomaton Entry** | (all) | 1 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 1 |

Total: 298 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-26 11:00 | 23 | 236 | 20 | Atomaton Validate PR: 78, Atomaton New Release: 2, Atomaton PR Entry: 12, Atomaton Check: 18, Atomaton Deploy Entry: 1, Atomaton Patrol: 114, Atomaton PR Closed: 7, Atomaton Deploy: 4 |
| 2026-12-26 12:00 | 7 | 128 | 3 | Atomaton Validate PR: 28, Atomaton Deploy: 7, Atomaton New Release: 2, Atomaton Check: 6, Atomaton Patrol: 85 |
| 2026-12-26 13:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-26 14:00 | 19 | 312 | 45 | Atomaton New Release: 2, Atomaton Patrol: 83, Atomaton Validate PR: 72, Atomaton Manual Comment: 14, Atomaton PR Closed: 10, Atomaton Deploy: 11, Atomaton Check: 14, Atomaton Deploy Entry: 1, Atomaton Runner: 101, Atomaton PR Entry: 4 |
| 2026-12-26 15:00 | 14 | 190 | 9 | Atomaton Patrol: 80, Atomaton Update: 17, Atomaton Deploy Entry: 1, Atomaton New Release: 4, Atomaton Validate PR: 57, Atomaton PR Closed: 7, Atomaton Check: 7, Atomaton Deploy: 4, Atomaton Entry: 1, Atomaton Manual Comment: 12 |
| 2026-12-26 16:00 | 6 | 194 | 31 | Atomaton Validate PR: 46, Atomaton Check: 8, Atomaton New Release: 2, Atomaton Manual Comment: 105, Atomaton Patrol: 33 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-26 11:00 | 4949 / 5000 | 4975 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 12:00 | 4940 / 5000 | 4977 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 13:00 | 4934 / 5000 | 4997 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 14:00 | 4952 / 5000 | 4976 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 15:00 | 4926 / 5000 | 4973 / 5000 | 30 / 30 | 10 / 10 | 4716 / 5000 | 4972 / 5000 |
| 2026-12-26 16:00 | 4912 / 5000 | 4973 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51961960997#1** |  |  | 48 | 0 | 37 | 2 |
| 51961960997 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51961960997 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51961960997 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51961960997 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51961960997 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51961960997 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 30 |  |  |  |
| 51961960997 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51961960997 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51961960997 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51961960997 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51965591585#1** |  |  | 4 | 0 |  |  |
| 51965591585 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 51965591585 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51965591585 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 51965591585 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **51965656354#1** |  |  | 17 | 0 |  |  |
| 51965656354 | Atomaton Update / update | `pr list` | 2 |  |  |  |
| 51965656354 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 51965656354 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 51965656354 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 51965656354 | Atomaton Update / update | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51965656354 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 51965656354 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51965656354 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51965656354 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51965656354 | Atomaton Update / update | `api repos/:repo/statuses/3b81014642ef7dd0975c8330b5065dacb48f2bf5` | 1 |  |  |  |
| 51965656354 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 51965656354 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 51965656354 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 51965656354 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 51965656354 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **51965693640#1** |  |  | 0 | 0 |  |  |
| **51965708929#1** |  |  | 46 | 1 | 15 | 6 |
| 51965708929 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51965708929 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 8 |  |  |  |
| 51965708929 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51965708929 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51965708929 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51965708929 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51965708929 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51965708929 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51965708929 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51965708929 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51965708929 | Atomaton Patrol / patrol | `api repos/:repo/commits/3b81014642ef7dd0975c8330b5065dacb48f2bf5/check-runs` | 1 |  |  |  |
| 51965708929 | Atomaton Patrol / patrol | `pr view` | 1 |  |  |  |
| 51965708929 | Atomaton Patrol / patrol | `run list` | 1 |  |  |  |
| 51965708929 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51965708929 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51965700392#1** |  |  | 18 | 1 |  |  |
| 51965700392 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51965700392 | Atomaton Validate PR / machinery | `api repos/:repo/compare/58ad1ba2c1301118615599c289d942c787567e95...3b81014642ef7dd0975c8330b5065dacb48f2bf5` | 1 |  |  |  |
| 51965700392 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51965700392 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51965700392 | Atomaton Validate PR / validate | `api repos/:repo/commits/3b81014642ef7dd0975c8330b5065dacb48f2bf5/check-runs` | 2 |  |  |  |
| 51965700392 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51965700392 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51965700392 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51965700392 | Atomaton Validate PR / validate | `api repos/:repo/compare/58ad1ba2c1301118615599c289d942c787567e95...3b81014642ef7dd0975c8330b5065dacb48f2bf5` | 1 |  |  |  |
| 51965700392 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51965700392 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51965700392 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51965700392 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51965966374#1** |  |  | 7 | 0 |  |  |
| 51965966374 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51965966374 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51965966374 | Atomaton Check / signal-validation | `api repos/:repo/commits/3b81014642ef7dd0975c8330b5065dacb48f2bf5/check-runs` | 1 |  |  |  |
| 51965966374 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51965966374 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51965966374 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51965966374 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51966451784#1** |  |  | 39 | 5 |  |  |
| 51966451784 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51966451784 | Atomaton Validate PR / machinery | `api repos/:repo/compare/58ad1ba2c1301118615599c289d942c787567e95...3b81014642ef7dd0975c8330b5065dacb48f2bf5` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51966451784 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51966451784 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51966451784 | Atomaton Validate PR / validate | `api repos/:repo/commits/3b81014642ef7dd0975c8330b5065dacb48f2bf5/check-runs` | 2 |  |  |  |
| 51966451784 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51966451784 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / validate | `api repos/:repo/commits/3b81014642ef7dd0975c8330b5065dacb48f2bf5/statuses` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / validate | `api repos/:repo/compare/58ad1ba2c1301118615599c289d942c787567e95...3b81014642ef7dd0975c8330b5065dacb48f2bf5` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / auto-merge | `pr view` | 2 |  |  |  |
| 51966451784 | Atomaton Validate PR / auto-merge | `api rate_limit` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/3b81014642ef7dd0975c8330b5065dacb48f2bf5/check-runs` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/3b81014642ef7dd0975c8330b5065dacb48f2bf5/statuses` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...3b81014642ef7dd0975c8330b5065dacb48f2bf5` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51966451784 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| **51966791508#1** |  |  | 1 | 0 |  |  |
| 51966791508 | Atomaton Deploy Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51966792133#1** |  |  | 7 | 0 |  |  |
| 51966792133 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51966792133 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51966792133 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51966792133 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/3b81014642ef7dd0975c8330b5065dacb48f2bf5/check-runs` | 1 |  |  |  |
| 51966792133 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51966792133 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51966792133 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| **51966896520#1** |  |  | 4 | 0 |  |  |
| 51966896520 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/58ad1ba2c1301118615599c289d942c787567e95...e9489104f2ea9bf6093369d08eb6e6a8ef93e8bb` | 1 |  |  |  |
| 51966896520 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 51966896520 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51966896520 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| **51968968138#1** |  |  | 34 | 0 | 18 | 0 |
| 51968968138 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51968968138 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51968968138 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51968968138 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51968968138 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51968968138 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 16 |  |  |  |
| 51968968138 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51968968138 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51968968138 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51968968138 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51970549740#1** |  |  | 2 | 0 |  |  |
| 51970549740 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51970549740 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **51970546512#1** |  |  | 1 | 0 |  |  |
| 51970546512 | Atomaton Entry / route | `api repos/:repo/issues/:n` | 1 |  |  |  |
| **51970730049#1** |  |  | 115 | 23 | 21 | 14 |
| 51970730049 | Atomaton Manual Comment / parse | `run list` | 4 |  |  |  |
| 51970730049 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51970730049 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51970730049 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51970730049 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/comments` | 34 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `api graphql` | 21 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n` | 13 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `run list` | 9 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `api repos/:repo/collaborators/yuma-seno/permission` | 6 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `api repos/:repo/issues/comments/:n` | 4 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `api rate_limit` | 2 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` | 2 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `pr list` | 2 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `issue comment` | 1 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `issue view` | 1 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `label create` | 1 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `pr create` | 1 |  |  |  |
| 51970730049 | Atomaton Manual Comment / run | `workflow run` | 1 |  |  |  |
| **51971905746#1** |  |  | 8 | 1 |  |  |
| 51971905746 | Atomaton Validate PR / validate | `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` | 2 |  |  |  |
| 51971905746 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51971905746 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51971905746 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51971905746 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51971905746 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51971905746 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51972175888#1** |  |  | 8 | 0 |  |  |
| 51972175888 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51972175888 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51972175888 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51972175888 | Atomaton Check / signal-validation | `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` | 1 |  |  |  |
| 51972175888 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51972175888 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51972175888 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51972175888 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51972808277#1** |  |  | 38 | 9 |  |  |
| 51972808277 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 51972808277 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51972808277 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51972808277 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51972808277 | Atomaton Validate PR / validate | `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` | 2 |  |  |  |
| 51972808277 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51972808277 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51972808277 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51972808277 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51972808277 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51972808277 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51972808277 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51972795021#1** |  |  | 2 | 0 |  |  |
| 51972795021 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51972795021 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51972929468#1** |  |  | 33 | 0 | 14 | 3 |
| 51972929468 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 10 |  |  |  |
| 51972929468 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51972929468 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51972929468 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51972929468 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51972929468 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51972929468 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
