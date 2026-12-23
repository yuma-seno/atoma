# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-23.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 150 | 0.7% | 36 | 631 | 7 | 7.0 |
| Last 30 days | 557 | 3.6% | 85 | 1,714 | 9 | 8.0 |
| Last year | 559 | 3.6% | 85 | 1,714 | 9 | 8.0 |
| All time | 559 | 3.6% | 85 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 539 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

65 sessions.

**Ran to an end without a report:** 6 of 65 sessions whose last run the core recorded as `completed` — 9.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**41,284,899 tokens** over 88 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.2% of that prompt was served from cache**, over the 86 of 88 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 261,301 | 822,834 | 4,624,979 | 4,624,979 | 41,284,899 |
| messages per session | 35 | 124 | 268 | 268 | 3,284 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 24 | 36.9% |
| `atomaton` | 19 | 29.2% |
| `engineer` | 17 | 26.2% |
| `architect` | 4 | 6.2% |
| `designer` | 1 | 1.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 422 | 12 | 13 | 2.8% |
| `read` | 233 | 10 | 4 | 4.3% |
| `grep` | 146 | 7 | 1 | 4.8% |
| `edit` | 86 | 2 | 0 | 2.3% |
| `check_merge_readiness` | 51 | 0 | 0 | 0% |
| `commit_and_push` | 48 | 0 | 0 | 0% |
| `create_pr` | 48 | 11 | 0 | 22.9% |
| `merge_pr` | 30 | 0 | 0 | 0% |
| `load_skill` | 22 | 0 | 0 | 0% |
| `request_close_issue` | 20 | 2 | 0 | 10% |
| `fetch` | 19 | 1 | 0 | 5.3% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `get_pr` | 12 | 0 | 0 | 0% |
| `write` | 12 | 0 | 0 | 0% |
| `create_sub_issue` | 10 | 1 | 0 | 10% |
| `merge_base_into_branch` | 10 | 0 | 1 | 0% |
| `delegate_large` | 9 | 0 | 0 | 0% |
| `glob` | 9 | 1 | 0 | 11.1% |
| `get_pr_diff` | 8 | 0 | 0 | 0% |
| `update_pr` | 8 | 1 | 0 | 12.5% |
| `get_check_runs` | 7 | 0 | 0 | 0% |
| `list` | 7 | 0 | 0 | 0% |
| `delegate_readonly` | 5 | 0 | 1 | 0% |
| `search_code` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `get_workflow_run` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `get_branch` | 1 | 0 | 0 | 0% |
| `get_issue_comments` | 1 | 0 | 0 | 0% |
| `get_job_log` | 1 | 0 | 0 | 0% |
| `mark_ready_for_review` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 261 | 61.8% |
| `edit` | 81 | 19.2% |
| `open` | 37 | 8.8% |
| `search` | 30 | 7.1% |
| `verify` | 13 | 3.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 12 | 54.5% |
| `testing` | 6 | 27.3% |
| `object-design` | 3 | 13.6% |
| `vector-design` | 1 | 4.5% |

## Last 30 days

237 sessions.

**Ran to an end without a report:** 49 of 232 sessions whose last run the core recorded as `completed` — 21.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**373,206,209 tokens** over 277 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 275 of 277 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 615,722 | 3,416,656 | 12,145,033 | 25,491,973 | 373,206,209 |
| messages per session | 70 | 229 | 519 | 632 | 24,024 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 88 | 37.1% |
| `engineer` | 71 | 30% |
| `atomaton` | 66 | 27.8% |
| `architect` | 7 | 3% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,648 | 110 | 90 | 2.4% |
| `read` | 2,333 | 24 | 16 | 1% |
| `grep` | 1,221 | 14 | 1 | 1.1% |
| `edit` | 1,002 | 45 | 0 | 4.5% |
| `fetch` | 308 | 32 | 0 | 10.4% |
| `check_merge_readiness` | 176 | 0 | 0 | 0% |
| `commit_and_push` | 175 | 9 | 0 | 5.1% |
| `get_check_runs` | 174 | 5 | 0 | 2.9% |
| `get_pr` | 167 | 0 | 2 | 0% |
| `get_issue_comments` | 157 | 0 | 0 | 0% |
| `create_pr` | 132 | 21 | 0 | 15.9% |
| `get_issue` | 132 | 0 | 0 | 0% |
| `load_skill` | 120 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 94 | 4 | 0 | 4.3% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 71 | 0 | 0 | 0% |
| `request_close_issue` | 71 | 6 | 0 | 8.5% |
| `write` | 50 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 46 | 1 | 0 | 2.2% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `list_prs` | 22 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 18 | 1 | 1 | 5.6% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_workflow_run` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `read_public_thread` | 2 | 0 | 1 | 0% |
| `get_job_log` | 1 | 0 | 0 | 0% |
| `mark_ready_for_review` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,893 | 62.2% |
| `edit` | 614 | 13.2% |
| `search` | 606 | 13% |
| `open` | 310 | 6.7% |
| `verify` | 225 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 96 | 80% |
| `web-search` | 9 | 7.5% |
| `testing` | 6 | 5% |
| `object-design` | 3 | 2.5% |
| `environment` | 2 | 1.7% |
| `pipeline-setup` | 2 | 1.7% |
| `vector-design` | 1 | 0.8% |
| `writing/japanese` | 1 | 0.8% |

## Last year

238 sessions.

**Ran to an end without a report:** 49 of 233 sessions whose last run the core recorded as `completed` — 21%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**373,206,209 tokens** over 277 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 275 of 277 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 615,722 | 3,416,656 | 12,145,033 | 25,491,973 | 373,206,209 |
| messages per session | 70 | 229 | 519 | 632 | 24,178 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 88 | 37% |
| `engineer` | 72 | 30.3% |
| `atomaton` | 66 | 27.7% |
| `architect` | 7 | 2.9% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,704 | 111 | 93 | 2.4% |
| `read` | 2,347 | 24 | 16 | 1% |
| `grep` | 1,222 | 14 | 1 | 1.1% |
| `edit` | 1,006 | 45 | 0 | 4.5% |
| `fetch` | 308 | 32 | 0 | 10.4% |
| `check_merge_readiness` | 176 | 0 | 0 | 0% |
| `commit_and_push` | 176 | 9 | 0 | 5.1% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_pr` | 169 | 0 | 2 | 0% |
| `get_issue_comments` | 157 | 0 | 0 | 0% |
| `create_pr` | 133 | 21 | 0 | 15.8% |
| `get_issue` | 132 | 0 | 0 | 0% |
| `load_skill` | 122 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 94 | 4 | 0 | 4.3% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 72 | 6 | 0 | 8.3% |
| `merge_pr` | 71 | 0 | 0 | 0% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 46 | 1 | 0 | 2.2% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `list_prs` | 23 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 18 | 1 | 1 | 5.6% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_workflow_run` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `read_public_thread` | 2 | 0 | 1 | 0% |
| `get_job_log` | 1 | 0 | 0 | 0% |
| `mark_ready_for_review` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,947 | 62.6% |
| `edit` | 616 | 13.1% |
| `search` | 606 | 12.9% |
| `open` | 310 | 6.6% |
| `verify` | 225 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 96 | 78.7% |
| `web-search` | 9 | 7.4% |
| `testing` | 6 | 4.9% |
| `object-design` | 3 | 2.5% |
| `environment` | 2 | 1.6% |
| `pipeline-setup` | 2 | 1.6% |
| `writing/japanese` | 2 | 1.6% |
| `delivery/pipeline-setup` | 1 | 0.8% |
| `vector-design` | 1 | 0.8% |

## All time

250 sessions.

**Ran to an end without a report:** 49 of 233 sessions whose last run the core recorded as `completed` — 21%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**373,206,209 tokens** over 277 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 275 of 277 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 615,722 | 3,416,656 | 12,145,033 | 25,491,973 | 373,206,209 |
| messages per session | 67 | 228 | 519 | 632 | 24,216 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 88 | 35.2% |
| `engineer` | 83 | 33.2% |
| `atomaton` | 67 | 26.8% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,704 | 111 | 93 | 2.4% |
| `read` | 2,347 | 24 | 16 | 1% |
| `grep` | 1,222 | 14 | 1 | 1.1% |
| `edit` | 1,006 | 45 | 0 | 4.5% |
| `fetch` | 308 | 32 | 0 | 10.4% |
| `check_merge_readiness` | 176 | 0 | 0 | 0% |
| `commit_and_push` | 176 | 9 | 0 | 5.1% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_pr` | 169 | 0 | 2 | 0% |
| `get_issue_comments` | 157 | 0 | 0 | 0% |
| `create_pr` | 133 | 21 | 0 | 15.8% |
| `get_issue` | 132 | 0 | 0 | 0% |
| `load_skill` | 122 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 94 | 4 | 0 | 4.3% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 72 | 6 | 0 | 8.3% |
| `merge_pr` | 71 | 0 | 0 | 0% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 46 | 1 | 0 | 2.2% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `list_prs` | 23 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `merge_base_into_branch` | 18 | 1 | 1 | 5.6% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_workflow_run` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `read_public_thread` | 2 | 0 | 1 | 0% |
| `get_job_log` | 1 | 0 | 0 | 0% |
| `mark_ready_for_review` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,947 | 62.6% |
| `edit` | 616 | 13.1% |
| `search` | 606 | 12.9% |
| `open` | 310 | 6.6% |
| `verify` | 225 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 96 | 78.7% |
| `web-search` | 9 | 7.4% |
| `testing` | 6 | 4.9% |
| `object-design` | 3 | 2.5% |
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
| **Atomaton Runner** | (all) | 171 |
| Atomaton Runner | `api repos/:repo/actions/artifacts/:n/zip` | 41 |
| Atomaton Runner | `api graphql` | 30 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 21 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 19 |
| Atomaton Runner | `run list` | 12 |
| Atomaton Runner | `pr view` | 11 |
| Atomaton Runner | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 5 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 5 |
| Atomaton Runner | `api rate_limit` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 2 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Runner | `label create` | 2 |
| Atomaton Runner | `api repos/:repo/actions/artifacts` | 1 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Runner | `api repos/:repo/collaborators` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Runner | `api repos/:repo/issues/comments` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 1 |
| Atomaton Runner | `pr list` | 1 |
| Atomaton Runner | `workflow run` | 1 |
| **Atomaton Patrol** | (all) | 136 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 44 |
| Atomaton Patrol | `api graphql` | 18 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 10 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `pr view` | 8 |
| Atomaton Patrol | `run list` | 8 |
| Atomaton Patrol | `api rate_limit` | 6 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 6 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |
| Atomaton Patrol | `api repos/:repo/pulls/:n/files` | 4 |
| Atomaton Patrol | `api repos/:repo/rules/branches/main` | 4 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 2 |
| Atomaton Patrol | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 2 |
| Atomaton Patrol | `api repos/:repo/compare/main...1b6f6ca03454b03ffef821877a92e5e83860add4` | 2 |
| Atomaton Patrol | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 2 |
| **Atomaton Validate PR** | (all) | 29 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 6 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 4 |
| Atomaton Validate PR | `pr view` | 4 |
| Atomaton Validate PR | `run list` | 4 |
| Atomaton Validate PR | `api graphql` | 3 |
| Atomaton Validate PR | `api repos/:repo/compare/f39b8a4a9757c2a5aff29d98600d939a725450af...e19ec7c088cf9b8863fd93d16e180983981da433` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 1 |
| Atomaton Validate PR | `release download` | 1 |
| Atomaton Validate PR | `workflow run` | 1 |
| **Atomaton Run Watch** | (all) | 25 |
| Atomaton Run Watch | `run list` | 8 |
| Atomaton Run Watch | `api repos/:repo/issues/:n` | 4 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Run Watch | `api graphql` | 2 |
| Atomaton Run Watch | `api rate_limit` | 2 |
| Atomaton Run Watch | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Run Watch | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Run Watch | `api repos/:repo/rules/branches/main` | 1 |
| Atomaton Run Watch | `label create` | 1 |
| Atomaton Run Watch | `pr view` | 1 |
| **Atomaton Manual Comment** | (all) | 18 |
| Atomaton Manual Comment | `run list` | 5 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 3 |
| Atomaton Manual Comment | `api graphql` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 1 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Manual Comment | `pr view` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton PR Closed** | (all) | 8 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 2 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton Deploy** | (all) | 4 |
| Atomaton Deploy | `api repos/:repo/git/matching-refs/tags` | 2 |
| Atomaton Deploy | `api repos/:repo/compare/f39b8a4a9757c2a5aff29d98600d939a725450af...72e0056397f091f477f70a920a8d91c354124916` | 1 |
| Atomaton Deploy | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `pr list` | 1 |
| **Atomaton Deploy Entry** | (all) | 1 |
| Atomaton Deploy Entry | `workflow run` | 1 |

Total: 394 calls.

### By hour

| hour (UTC) | runs | calls | by workflow |
| --- | --- | --- | --- |
| 2026-12-22 21:00 | 3 | 112 | Atomaton Patrol: 110, Atomaton New Release: 2 |
| 2026-12-22 22:00 | 7 | 553 | Atomaton Patrol: 126, Atomaton Validate PR: 231, Atomaton Check: 1, Atomaton New Release: 3, Atomaton Update: 192, Atomaton Deploy Entry: 0 |
| 2026-12-22 23:00 | 3 | 138 | Atomaton Patrol: 136, Atomaton New Release: 2 |
| 2026-12-23 00:00 | 3 | 138 | Atomaton Patrol: 136, Atomaton New Release: 2 |
| 2026-12-23 01:00 | 10 | 394 | Atomaton Run Watch: 25, Atomaton Validate PR: 29, Atomaton PR Closed: 8, Atomaton Deploy: 4, Atomaton Deploy Entry: 1, Atomaton Patrol: 136, Atomaton Manual Comment: 18, Atomaton New Release: 2, Atomaton Runner: 171 |
| 2026-12-23 02:00 | 1 | 0 | Atomaton Validate PR: 0 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | core.used Δ |
| --- | --- | --- | --- | --- |
| **51182625910#1** |  |  | 231 |  |
| 51182625910 | Atomaton Validate PR / machinery | `release download` | 2 |  |
| 51182625910 | Atomaton Validate PR / machinery | `api repos/:repo/compare/f39b8a4a9757c2a5aff29d98600d939a725450af...1b6f6ca03454b03ffef821877a92e5e83860add4` | 1 |  |
| 51182625910 | Atomaton Validate PR / machinery | `pr view` | 1 |  |
| 51182625910 | Atomaton Validate PR / validate | `release download` | 179 |  |
| 51182625910 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 17 |  |
| 51182625910 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51182625910 | Atomaton Validate PR / validate | `pr view` | 3 |  |
| 51182625910 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |
| 51182625910 | Atomaton Validate PR / validate | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |  |
| 51182625910 | Atomaton Validate PR / validate | `api repos/:repo/compare/f39b8a4a9757c2a5aff29d98600d939a725450af...1b6f6ca03454b03ffef821877a92e5e83860add4` | 1 |  |
| 51182625910 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |
| 51182625910 | Atomaton Validate PR / validate | `api repos/:repo/releases` | 1 |  |
| 51182625910 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |
| 51182625910 | Atomaton Validate PR / validate | `issue list` | 1 |  |
| 51182625910 | Atomaton Validate PR / validate | `workflow run` | 1 |  |
| 51182625910 | Atomaton Validate PR / validate | `workflow view` | 1 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `pr view` | 3 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n` | 2 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/status` | 1 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...1b6f6ca03454b03ffef821877a92e5e83860add4` | 1 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `issue comment` | 1 |  |
| 51182625910 | Atomaton Validate PR / auto-merge | `label create` | 1 |  |
| **51182921227#1** |  |  | 1 |  |
| 51182921227 | Atomaton Check / checks-w1 | `api repos/:repo/releases/latest` | 1 |  |
| **51187874972#1** |  |  | 71 | 6 |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 22 |  |
| 51187874972 | Atomaton Patrol / patrol | `api graphql` | 9 |  |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 7 |  |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51187874972 | Atomaton Patrol / patrol | `pr view` | 4 |  |
| 51187874972 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51187874972 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 3 |  |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 2 |  |
| 51187874972 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |  |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |  |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...1b6f6ca03454b03ffef821877a92e5e83860add4` | 1 |  |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 1 |  |
| 51187874972 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |
| **51193726591#1** |  |  | 2 |  |
| 51193726591 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51193726591 | Atomaton New Release / notify | `pr list` | 1 |  |
| **51193979898#1** |  |  | 68 | 3 |
| 51193979898 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 22 |  |
| 51193979898 | Atomaton Patrol / patrol | `api graphql` | 9 |  |
| 51193979898 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 5 |  |
| 51193979898 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51193979898 | Atomaton Patrol / patrol | `pr view` | 4 |  |
| 51193979898 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51193979898 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51193979898 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 3 |  |
| 51193979898 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51193979898 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51193979898 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51193979898 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 2 |  |
| 51193979898 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51193979898 | Atomaton Patrol / patrol | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |  |
| 51193979898 | Atomaton Patrol / patrol | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |  |
| 51193979898 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...1b6f6ca03454b03ffef821877a92e5e83860add4` | 1 |  |
| 51193979898 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 1 |  |
| **51199004320#1** |  |  | 68 | 2 |
| 51199004320 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 22 |  |
| 51199004320 | Atomaton Patrol / patrol | `api graphql` | 9 |  |
| 51199004320 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 5 |  |
| 51199004320 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51199004320 | Atomaton Patrol / patrol | `pr view` | 4 |  |
| 51199004320 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51199004320 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51199004320 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 3 |  |
| 51199004320 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51199004320 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51199004320 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51199004320 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 2 |  |
| 51199004320 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51199004320 | Atomaton Patrol / patrol | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |  |
| 51199004320 | Atomaton Patrol / patrol | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |  |
| 51199004320 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...1b6f6ca03454b03ffef821877a92e5e83860add4` | 1 |  |
| 51199004320 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 1 |  |
| **51206539395#1** |  |  | 2 |  |
| 51206539395 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51206539395 | Atomaton New Release / notify | `pr list` | 1 |  |
| **51207130145#1** |  |  | 68 | 2 |
| 51207130145 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 22 |  |
| 51207130145 | Atomaton Patrol / patrol | `api graphql` | 9 |  |
| 51207130145 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 5 |  |
| 51207130145 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51207130145 | Atomaton Patrol / patrol | `pr view` | 4 |  |
| 51207130145 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51207130145 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51207130145 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 3 |  |
| 51207130145 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51207130145 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51207130145 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51207130145 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 2 |  |
| 51207130145 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51207130145 | Atomaton Patrol / patrol | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |  |
| 51207130145 | Atomaton Patrol / patrol | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |  |
| 51207130145 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...1b6f6ca03454b03ffef821877a92e5e83860add4` | 1 |  |
| 51207130145 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 1 |  |
| **51211464931#1** |  |  | 68 | 2 |
| 51211464931 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 22 |  |
| 51211464931 | Atomaton Patrol / patrol | `api graphql` | 9 |  |
| 51211464931 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 5 |  |
| 51211464931 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51211464931 | Atomaton Patrol / patrol | `pr view` | 4 |  |
| 51211464931 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51211464931 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51211464931 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 3 |  |
| 51211464931 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51211464931 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51211464931 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51211464931 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 2 |  |
| 51211464931 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51211464931 | Atomaton Patrol / patrol | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |  |
| 51211464931 | Atomaton Patrol / patrol | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |  |
| 51211464931 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...1b6f6ca03454b03ffef821877a92e5e83860add4` | 1 |  |
| 51211464931 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 1 |  |
| **51215217255#1** |  |  | 2 |  |
| 51215217255 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51215217255 | Atomaton New Release / notify | `pr list` | 1 |  |
| **51215462030#1** |  |  | 68 | 2 |
| 51215462030 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 22 |  |
| 51215462030 | Atomaton Patrol / patrol | `api graphql` | 9 |  |
| 51215462030 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 5 |  |
| 51215462030 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51215462030 | Atomaton Patrol / patrol | `pr view` | 4 |  |
| 51215462030 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51215462030 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51215462030 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 3 |  |
| 51215462030 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51215462030 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51215462030 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51215462030 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 2 |  |
| 51215462030 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51215462030 | Atomaton Patrol / patrol | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |  |
| 51215462030 | Atomaton Patrol / patrol | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |  |
| 51215462030 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...1b6f6ca03454b03ffef821877a92e5e83860add4` | 1 |  |
| 51215462030 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 1 |  |
| **51220078558#1** |  |  | 68 | 2 |
| 51220078558 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 22 |  |
| 51220078558 | Atomaton Patrol / patrol | `api graphql` | 9 |  |
| 51220078558 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 5 |  |
| 51220078558 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51220078558 | Atomaton Patrol / patrol | `pr view` | 4 |  |
| 51220078558 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51220078558 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51220078558 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 3 |  |
| 51220078558 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51220078558 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51220078558 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51220078558 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 2 |  |
| 51220078558 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51220078558 | Atomaton Patrol / patrol | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |  |
| 51220078558 | Atomaton Patrol / patrol | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |  |
| 51220078558 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...1b6f6ca03454b03ffef821877a92e5e83860add4` | 1 |  |
| 51220078558 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 1 |  |
| **51221761808#1** |  |  | 8 |  |
| 51221761808 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51221761808 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51221761808 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |
| 51221761808 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |
| 51221761808 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |  |
| 51221761808 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |
| 51221761808 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |
| **51221761499#1** |  |  | 1 |  |
| 51221761499 | Atomaton Deploy Entry / hand-off | `workflow run` | 1 |  |
| **51221799288#1** |  |  | 4 |  |
| 51221799288 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/f39b8a4a9757c2a5aff29d98600d939a725450af...72e0056397f091f477f70a920a8d91c354124916` | 1 |  |
| 51221799288 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| 51221799288 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |
| 51221799288 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| **51222678002#1** |  |  | 18 |  |
| 51222678002 | Atomaton Manual Comment / parse | `run list` | 5 |  |
| 51222678002 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 3 |  |
| 51222678002 | Atomaton Manual Comment / parse | `api graphql` | 2 |  |
| 51222678002 | Atomaton Manual Comment / parse | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51222678002 | Atomaton Manual Comment / parse | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |
| 51222678002 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |
| 51222678002 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |
| 51222678002 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51222678002 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51222678002 | Atomaton Manual Comment / parse | `pr view` | 1 |  |
| 51222678002 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |
| **51222725061#1** |  |  | 29 |  |
| 51222725061 | Atomaton Validate PR / machinery | `api repos/:repo/compare/f39b8a4a9757c2a5aff29d98600d939a725450af...e19ec7c088cf9b8863fd93d16e180983981da433` | 1 |  |
| 51222725061 | Atomaton Validate PR / machinery | `pr view` | 1 |  |
| 51222725061 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |
| 51222725061 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |
| 51222725061 | Atomaton Validate PR / validate | `run list` | 4 |  |
| 51222725061 | Atomaton Validate PR / validate | `api graphql` | 3 |  |
| 51222725061 | Atomaton Validate PR / validate | `pr view` | 3 |  |
| 51222725061 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51222725061 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51222725061 | Atomaton Validate PR / validate | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |  |
| 51222725061 | Atomaton Validate PR / validate | `api repos/:repo/compare/f39b8a4a9757c2a5aff29d98600d939a725450af...e19ec7c088cf9b8863fd93d16e180983981da433` | 1 |  |
| 51222725061 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |
| 51222725061 | Atomaton Validate PR / validate | `release download` | 1 |  |
| 51222725061 | Atomaton Validate PR / validate | `workflow run` | 1 |  |
| **51222766553#1** |  |  | 25 | 6 |
| 51222766553 | Atomaton Run Watch / watch | `run list` | 8 |  |
| 51222766553 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n` | 4 |  |
| 51222766553 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51222766553 | Atomaton Run Watch / watch | `api graphql` | 2 |  |
| 51222766553 | Atomaton Run Watch / watch | `api rate_limit` | 2 |  |
| 51222766553 | Atomaton Run Watch / watch | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51222766553 | Atomaton Run Watch / watch | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |  |
| 51222766553 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51222766553 | Atomaton Run Watch / watch | `api repos/:repo/rules/branches/main` | 1 |  |
| 51222766553 | Atomaton Run Watch / watch | `label create` | 1 |  |
| 51222766553 | Atomaton Run Watch / watch | `pr view` | 1 |  |
| **51222905893#1** |  |  | 171 | 79 |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/actions/artifacts/:n/zip` | 41 |  |
| 51222905893 | Atomaton Runner / run | `api graphql` | 30 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 21 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 19 |  |
| 51222905893 | Atomaton Runner / run | `run list` | 12 |  |
| 51222905893 | Atomaton Runner / run | `pr view` | 11 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 5 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |
| 51222905893 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 2 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51222905893 | Atomaton Runner / run | `label create` | 2 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/actions/artifacts` | 1 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/issues/comments` | 1 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51222905893 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51222905893 | Atomaton Runner / run | `pr list` | 1 |  |
| 51222905893 | Atomaton Runner / run | `workflow run` | 1 |  |
| **51223771530#1** |  |  | 0 |  |
