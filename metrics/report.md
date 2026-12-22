# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-22.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 148 | 0.7% | 36 | 631 | 7 | 7.0 |
| Last 30 days | 556 | 3.6% | 86 | 1,714 | 9 | 8.0 |
| Last year | 557 | 3.6% | 86 | 1,714 | 9 | 8.0 |
| All time | 557 | 3.6% | 86 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 537 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

65 sessions.

**Ran to an end without a report:** 6 of 65 sessions whose last run the core recorded as `completed` — 9.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**40,669,393 tokens** over 86 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.5% of that prompt was served from cache**, over the 84 of 86 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 261,301 | 822,834 | 4,624,979 | 4,624,979 | 40,669,393 |
| messages per session | 34 | 124 | 268 | 268 | 3,270 |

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
| `grep` | 145 | 7 | 1 | 4.8% |
| `edit` | 86 | 2 | 0 | 2.3% |
| `check_merge_readiness` | 49 | 0 | 0 | 0% |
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
| `delegate_large` | 9 | 0 | 0 | 0% |
| `glob` | 9 | 1 | 0 | 11.1% |
| `merge_base_into_branch` | 9 | 0 | 1 | 0% |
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

238 sessions.

**Ran to an end without a report:** 49 of 233 sessions whose last run the core recorded as `completed` — 21%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**372,590,703 tokens** over 275 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 273 of 275 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 617,483 | 3,416,656 | 12,145,033 | 25,491,973 | 372,590,703 |
| messages per session | 70 | 229 | 519 | 632 | 24,164 |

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
| `grep` | 1,221 | 14 | 1 | 1.1% |
| `edit` | 1,006 | 45 | 0 | 4.5% |
| `fetch` | 308 | 32 | 0 | 10.4% |
| `commit_and_push` | 176 | 9 | 0 | 5.1% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `check_merge_readiness` | 174 | 0 | 0 | 0% |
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
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `merge_base_into_branch` | 17 | 1 | 1 | 5.9% |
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

## Last year

238 sessions.

**Ran to an end without a report:** 49 of 233 sessions whose last run the core recorded as `completed` — 21%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**372,590,703 tokens** over 275 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 273 of 275 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 617,483 | 3,416,656 | 12,145,033 | 25,491,973 | 372,590,703 |
| messages per session | 70 | 229 | 519 | 632 | 24,164 |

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
| `grep` | 1,221 | 14 | 1 | 1.1% |
| `edit` | 1,006 | 45 | 0 | 4.5% |
| `fetch` | 308 | 32 | 0 | 10.4% |
| `commit_and_push` | 176 | 9 | 0 | 5.1% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `check_merge_readiness` | 174 | 0 | 0 | 0% |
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
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `merge_base_into_branch` | 17 | 1 | 1 | 5.9% |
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

**372,590,703 tokens** over 275 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 273 of 275 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 617,483 | 3,416,656 | 12,145,033 | 25,491,973 | 372,590,703 |
| messages per session | 67 | 228 | 519 | 632 | 24,202 |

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
| `grep` | 1,221 | 14 | 1 | 1.1% |
| `edit` | 1,006 | 45 | 0 | 4.5% |
| `fetch` | 308 | 32 | 0 | 10.4% |
| `commit_and_push` | 176 | 9 | 0 | 5.1% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `check_merge_readiness` | 174 | 0 | 0 | 0% |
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
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `merge_base_into_branch` | 17 | 1 | 1 | 5.9% |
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
| **Atomaton Runner** | (all) | 1726 |
| Atomaton Runner | `api repos/:repo/actions/artifacts/:n/zip` | 1214 |
| Atomaton Runner | `api graphql` | 124 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 75 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 67 |
| Atomaton Runner | `run list` | 52 |
| Atomaton Runner | `pr view` | 34 |
| Atomaton Runner | `api repos/:repo/actions/artifacts` | 16 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 16 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 14 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 11 |
| Atomaton Runner | `api repos/:repo/commits/94fc980b5129b61891b0461aaf4ba8bbc6404875/check-runs` | 10 |
| Atomaton Runner | `api rate_limit` | 8 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 8 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 7 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 7 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 7 |
| Atomaton Runner | `label create` | 7 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 6 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 6 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |
| Atomaton Runner | `api repos/:repo/commits/145ada51d20f1a50a51ea7c7d1ac6ea52c319448/check-runs` | 5 |
| Atomaton Runner | `api repos/:repo/collaborators` | 4 |
| Atomaton Runner | `api repos/:repo/compare/main...94fc980b5129b61891b0461aaf4ba8bbc6404875` | 4 |
| Atomaton Runner | `api repos/:repo/issues/comments` | 4 |
| Atomaton Runner | `pr list` | 4 |
| Atomaton Runner | `api repos/:repo/compare/main...145ada51d20f1a50a51ea7c7d1ac6ea52c319448` | 2 |
| Atomaton Runner | `workflow run` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Runner | `api repos/:repo/commits/2e875955562c582052edd875f5f61435a015fc97/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-299` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Runner | `api repos/:repo/pulls` | 1 |
| **Atomaton Manual Comment** | (all) | 1218 |
| Atomaton Manual Comment | `api repos/:repo/actions/artifacts/:n/zip` | 854 |
| Atomaton Manual Comment | `api graphql` | 109 |
| Atomaton Manual Comment | `run list` | 62 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 53 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 49 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 29 |
| Atomaton Manual Comment | `api repos/:repo/actions/artifacts` | 12 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 7 |
| Atomaton Manual Comment | `api rate_limit` | 6 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n` | 6 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels` | 5 |
| Atomaton Manual Comment | `label create` | 5 |
| Atomaton Manual Comment | `api repos/:repo/collaborators` | 3 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments` | 3 |
| Atomaton Manual Comment | `pr list` | 3 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-309` | 2 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Manual Comment | `pr view` | 2 |
| Atomaton Manual Comment | `workflow run` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-310` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Manual Comment | `issue comment` | 1 |
| **Atomaton Entry** | (all) | 357 |
| Atomaton Entry | `api repos/:repo/actions/artifacts/:n/zip` | 258 |
| Atomaton Entry | `api graphql` | 36 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 18 |
| Atomaton Entry | `api repos/:repo/issues/:n/comments` | 15 |
| Atomaton Entry | `run list` | 12 |
| Atomaton Entry | `api repos/:repo/actions/artifacts` | 3 |
| Atomaton Entry | `api repos/:repo/issues/comments/:n` | 3 |
| Atomaton Entry | `api rate_limit` | 2 |
| Atomaton Entry | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Entry | `label create` | 2 |
| Atomaton Entry | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Entry | `api repos/:repo/collaborators` | 1 |
| Atomaton Entry | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Entry | `api repos/:repo/git/matching-refs/heads/atomaton/issue-309` | 1 |
| Atomaton Entry | `api repos/:repo/issues/comments` | 1 |
| Atomaton Entry | `pr list` | 1 |
| **Atomaton Run Watch** | (all) | 206 |
| Atomaton Run Watch | `run list` | 65 |
| Atomaton Run Watch | `api repos/:repo/issues/:n` | 36 |
| Atomaton Run Watch | `api graphql` | 30 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/comments` | 26 |
| Atomaton Run Watch | `api rate_limit` | 18 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels` | 7 |
| Atomaton Run Watch | `label create` | 7 |
| Atomaton Run Watch | `api repos/:repo/actions/runs/:n` | 3 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 3 |
| Atomaton Run Watch | `api repos/:repo/rules/branches/main` | 3 |
| Atomaton Run Watch | `pr view` | 3 |
| Atomaton Run Watch | `api repos/:repo/commits/94fc980b5129b61891b0461aaf4ba8bbc6404875/check-runs` | 2 |
| Atomaton Run Watch | `api repos/:repo/commits/2e875955562c582052edd875f5f61435a015fc97/check-runs` | 1 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Run Watch | `api repos/:repo/pulls/:n/files` | 1 |
| **Atomaton Validate PR** | (all) | 174 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 89 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 22 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 17 |
| Atomaton Validate PR | `pr view` | 9 |
| Atomaton Validate PR | `api graphql` | 6 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 5 |
| Atomaton Validate PR | `workflow run` | 5 |
| Atomaton Validate PR | `run list` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/94fc980b5129b61891b0461aaf4ba8bbc6404875/check-runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `workflow view` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/145ada51d20f1a50a51ea7c7d1ac6ea52c319448/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/2e875955562c582052edd875f5f61435a015fc97/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Validate PR | `issue comment` | 1 |
| Atomaton Validate PR | `label create` | 1 |
| **Atomaton Patrol** | (all) | 114 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 44 |
| Atomaton Patrol | `api graphql` | 15 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 13 |
| Atomaton Patrol | `run list` | 9 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `api rate_limit` | 6 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 2 |
| Atomaton Patrol | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton Patrol | `pr view` | 2 |
| Atomaton Patrol | `api repos/:repo/commits/145ada51d20f1a50a51ea7c7d1ac6ea52c319448/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/94fc980b5129b61891b0461aaf4ba8bbc6404875/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Patrol | `label create` | 1 |
| **Atomaton Sub-Issue Closed** | (all) | 27 |
| Atomaton Sub-Issue Closed | `api graphql` | 14 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n` | 4 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/comments` | 4 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues` | 2 |
| Atomaton Sub-Issue Closed | `api repos/:repo/git/matching-refs/heads/atomaton/issue-310` | 1 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Sub-Issue Closed | `pr list` | 1 |
| **Atomaton Check** | (all) | 4 |
| Atomaton Check | `api repos/:repo/releases/latest` | 3 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 1 |
| **Atomaton Deploy** | (all) | 3 |
| Atomaton Deploy | `api repos/:repo/git/matching-refs/tags` | 2 |
| Atomaton Deploy | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 3831 calls.

### By hour

| hour (UTC) | runs | calls | by workflow |
| --- | --- | --- | --- |
| 2026-12-22 12:00 | 11 | 506 | Atomaton Patrol: 42, Atomaton PR Closed: 8, Atomaton Validate PR: 218, Atomaton Deploy: 4, Atomaton Deploy Entry: 1, Atomaton Check: 1, Atomaton PR Entry: 6, Atomaton New Release: 3, Atomaton Update: 223 |
| 2026-12-22 13:00 | 3 | 44 | Atomaton Patrol: 42, Atomaton New Release: 2 |
| 2026-12-22 14:00 | 23 | 1467 | Atomaton Sub-Issue Closed: 36, Atomaton Validate PR: 98, Atomaton Check: 6, Atomaton Deploy: 3, Atomaton Runner: 925, Atomaton Run Watch: 66, Atomaton Entry: 264, Atomaton Manual Comment: 5, Atomaton Patrol: 62, Atomaton New Release: 2 |
| 2026-12-22 15:00 | 38 | 2284 | Atomaton Check: 9, Atomaton Manual Comment: 47, Atomaton Deploy: 52, Atomaton Runner: 1469, Atomaton Validate PR: 281, Atomaton Run Watch: 99, Atomaton Patrol: 124, Atomaton Release: 0, Atomaton Entry: 201, Atomaton New Release: 2 |
| 2026-12-22 16:00 | 40 | 2874 | Atomaton Entry: 3, Atomaton Deploy: 135, Atomaton Runner: 2245, Atomaton Manual Comment: 20, Atomaton Validate PR: 221, Atomaton Check: 7, Atomaton Sub-Issue Closed: 29, Atomaton Deploy Entry: 2, Atomaton PR Closed: 34, Atomaton Run Watch: 41, Atomaton Patrol: 135, Atomaton New Release: 2 |
| 2026-12-22 17:00 | 37 | 3828 | Atomaton Validate PR: 174, Atomaton Runner: 1726, Atomaton Deploy: 3, Atomaton Run Watch: 206, Atomaton Manual Comment: 1218, Atomaton Check: 4, Atomaton Sub-Issue Closed: 27, Atomaton Patrol: 114, Atomaton Entry: 354, Atomaton New Release: 2 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | core.used Δ |
| --- | --- | --- | --- | --- |
| **51087416672#1** |  |  | 157 | 210 |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/actions/artifacts/:n/zip` | 71 |  |
| 51087416672 | Atomaton Runner / run | `api graphql` | 33 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 14 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 12 |  |
| 51087416672 | Atomaton Runner / run | `run list` | 8 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |
| 51087416672 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/actions/artifacts` | 1 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-300` | 1 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/issues/comments` | 1 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51087416672 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51087416672 | Atomaton Runner / run | `label create` | 1 |  |
| 51087416672 | Atomaton Runner / run | `pr list` | 1 |  |
| **51083894973#1** |  |  | 41 | 1 |
| 51083894973 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 16 |  |
| 51083894973 | Atomaton Patrol / patrol | `api graphql` | 6 |  |
| 51083894973 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51083894973 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51083894973 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51083894973 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 3 |  |
| 51083894973 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51083894973 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51083894973 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| **51085875034#1** |  |  | 187 | 206 |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/actions/artifacts/:n/zip` | 59 |  |
| 51085875034 | Atomaton Runner / run | `api graphql` | 29 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 17 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 15 |  |
| 51085875034 | Atomaton Runner / run | `run list` | 15 |  |
| 51085875034 | Atomaton Runner / run | `pr view` | 11 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/commits/1ac183bf24cfcd297424d0e849ab552dcba01b76/check-runs` | 4 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |
| 51085875034 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/compare/main...1ac183bf24cfcd297424d0e849ab552dcba01b76` | 2 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51085875034 | Atomaton Runner / run | `label create` | 2 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/actions/artifacts` | 1 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/commits/4d3e758c5264e04bdc4493f2cce3798ca544c03b/check-runs` | 1 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/issues/comments` | 1 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51085875034 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51085875034 | Atomaton Runner / run | `pr list` | 1 |  |
| 51085875034 | Atomaton Runner / run | `workflow run` | 1 |  |
| **51084361722#1** |  |  | 25 | 5 |
| 51084361722 | Atomaton Run Watch / watch | `run list` | 8 |  |
| 51084361722 | Atomaton Run Watch / watch | `api graphql` | 4 |  |
| 51084361722 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n` | 4 |  |
| 51084361722 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51084361722 | Atomaton Run Watch / watch | `api rate_limit` | 2 |  |
| 51084361722 | Atomaton Run Watch / watch | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51084361722 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51084361722 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |
| 51084361722 | Atomaton Run Watch / watch | `label create` | 1 |  |
| **51077925329#1** |  |  | 2 |  |
| 51077925329 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51077925329 | Atomaton New Release / notify | `issue list` | 1 |  |
| **51078193219#1** |  |  | 21 | 0 |
| 51078193219 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51078193219 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 4 |  |
| 51078193219 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51078193219 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51078193219 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51078193219 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51078193219 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51078193219 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51070949034#1** |  |  | 21 | 0 |
| 51070949034 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51070949034 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 4 |  |
| 51070949034 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51070949034 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51070949034 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51070949034 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51070949034 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51070949034 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51065295163#1** |  |  | 2 |  |
| 51065295163 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51065295163 | Atomaton New Release / notify | `issue list` | 1 |  |
| **51065619411#1** |  |  | 21 | 0 |
| 51065619411 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51065619411 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 4 |  |
| 51065619411 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51065619411 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51065619411 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51065619411 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51065619411 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51065619411 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51059153367#1** |  |  | 21 | 0 |
| 51059153367 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51059153367 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 4 |  |
| 51059153367 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51059153367 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51059153367 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51059153367 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51059153367 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51059153367 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51055373840#1** |  |  | 8 |  |
| 51055373840 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51055373840 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51055373840 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |
| 51055373840 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |
| 51055373840 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/61eb59db66d9eceb2d01cca395b145ff0ec63173/check-runs` | 1 |  |
| 51055373840 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |
| 51055373840 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |
| **51054529646#1** |  |  | 218 |  |
| 51054529646 | Atomaton Validate PR / machinery | `release download` | 2 |  |
| 51054529646 | Atomaton Validate PR / machinery | `api repos/:repo/compare/014c4bb5ecc5a26983515ec419145b11081f5ee7...61eb59db66d9eceb2d01cca395b145ff0ec63173` | 1 |  |
| 51054529646 | Atomaton Validate PR / machinery | `pr view` | 1 |  |
| 51054529646 | Atomaton Validate PR / validate | `release download` | 178 |  |
| 51054529646 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 15 |  |
| 51054529646 | Atomaton Validate PR / validate | `pr view` | 4 |  |
| 51054529646 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |
| 51054529646 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51054529646 | Atomaton Validate PR / validate | `api repos/:repo/commits/61eb59db66d9eceb2d01cca395b145ff0ec63173/check-runs` | 2 |  |
| 51054529646 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 2 |  |
| 51054529646 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |
| 51054529646 | Atomaton Validate PR / validate | `api repos/:repo/compare/014c4bb5ecc5a26983515ec419145b11081f5ee7...61eb59db66d9eceb2d01cca395b145ff0ec63173` | 1 |  |
| 51054529646 | Atomaton Validate PR / validate | `api repos/:repo/releases` | 1 |  |
| 51054529646 | Atomaton Validate PR / validate | `issue comment` | 1 |  |
| 51054529646 | Atomaton Validate PR / validate | `issue list` | 1 |  |
| 51054529646 | Atomaton Validate PR / validate | `workflow run` | 1 |  |
| 51054529646 | Atomaton Validate PR / validate | `workflow view` | 1 |  |
| **51055417818#1** |  |  | 4 |  |
| 51055417818 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/014c4bb5ecc5a26983515ec419145b11081f5ee7...c6924e4da5ee481ffdf64f4483d357c40facd753` | 1 |  |
| 51055417818 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| 51055417818 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |
| 51055417818 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| **51054430111#1** |  |  | 0 |  |
| **51054759145#1** |  |  | 1 |  |
| 51054759145 | Atomaton Check / checks-w1 | `api repos/:repo/releases/latest` | 1 |  |
| **51054443468#1** |  |  | 6 |  |
| 51054443468 | Atomaton PR Entry / hand-off | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51054443468 | Atomaton PR Entry / hand-off | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51054443468 | Atomaton PR Entry / hand-off | `issue comment` | 1 |  |
| 51054443468 | Atomaton PR Entry / hand-off | `pr view` | 1 |  |
| 51054443468 | Atomaton PR Entry / hand-off | `run list` | 1 |  |
| 51054443468 | Atomaton PR Entry / hand-off | `workflow run` | 1 |  |
| **51053791957#1** |  |  | 3 |  |
| 51053791957 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51053791957 | Atomaton New Release / notify | `pr list` | 1 |  |
| 51053791957 | Atomaton New Release / notify | `workflow run` | 1 |  |
| **51055374264#1** |  |  | 1 |  |
| 51055374264 | Atomaton Deploy Entry / hand-off | `workflow run` | 1 |  |
| **51054139627#1** |  |  | 21 | 28 |
| 51054139627 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51054139627 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 4 |  |
| 51054139627 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51054139627 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51054139627 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51054139627 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51054139627 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51054139627 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51053913381#1** |  |  | 223 |  |
| 51053913381 | Atomaton Update / update | `release download` | 176 |  |
| 51053913381 | Atomaton Update / update | `pr view` | 29 |  |
| 51053913381 | Atomaton Update / update | `pr list` | 2 |  |
| 51053913381 | Atomaton Update / update | `api repos/:repo` | 1 |  |
| 51053913381 | Atomaton Update / update | `api repos/:repo/actions/runs` | 1 |  |
| 51053913381 | Atomaton Update / update | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51053913381 | Atomaton Update / update | `api repos/:repo/commits/61eb59db66d9eceb2d01cca395b145ff0ec63173/check-runs` | 1 |  |
| 51053913381 | Atomaton Update / update | `api repos/:repo/compare/main...61eb59db66d9eceb2d01cca395b145ff0ec63173` | 1 |  |
| 51053913381 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |
| 51053913381 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 1 |  |
| 51053913381 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51053913381 | Atomaton Update / update | `api repos/:repo/releases` | 1 |  |
| 51053913381 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |
| 51053913381 | Atomaton Update / update | `api repos/:repo/rules/branches/main` | 1 |  |
| 51053913381 | Atomaton Update / update | `api user` | 1 |  |
| 51053913381 | Atomaton Update / update | `issue list` | 1 |  |
| 51053913381 | Atomaton Update / update | `pr checks` | 1 |  |
| 51053913381 | Atomaton Update / update | `pr create` | 1 |  |
| 51053913381 | Atomaton Update / update | `pr merge` | 1 |  |
