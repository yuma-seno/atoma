# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2027-01-01.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 118 | 0% | 95 | 694 | 10 | 9.3 |
| Last 30 days | 669 | 2.1% | 86 | 1,714 | 9 | 8.1 |
| Last year | 712 | 2.8% | 89 | 1,714 | 9 | 8.3 |
| All time | 712 | 2.8% | 89 | 1,714 | 9 | 8.3 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 692 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

41 sessions.

**Ran to an end without a report:** 11 of 41 sessions whose last run the core recorded as `completed` — 26.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,425,763 tokens** over 47 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**81% of that prompt was served from cache**, over the 46 of 47 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 528,840 | 1,806,064 | 2,945,397 | 2,945,397 | 39,425,763 |
| messages per session | 86 | 130 | 141 | 141 | 3,394 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 18 | 43.9% |
| `engineer` | 17 | 41.5% |
| `atomaton` | 6 | 14.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 474 | 2 | 0 | 0.4% |
| `bash` | 229 | 11 | 5 | 4.8% |
| `grep` | 175 | 9 | 1 | 5.1% |
| `load_skill` | 84 | 1 | 0 | 1.2% |
| `fetch` | 52 | 3 | 0 | 5.8% |
| `check_merge_readiness` | 51 | 0 | 0 | 0% |
| `get_job_log` | 51 | 0 | 0 | 0% |
| `get_issue_comments` | 45 | 0 | 0 | 0% |
| `edit` | 40 | 2 | 0 | 5% |
| `commit_and_push` | 30 | 0 | 0 | 0% |
| `get_pr` | 26 | 0 | 0 | 0% |
| `get_workflow_run` | 22 | 0 | 0 | 0% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `update_pr` | 15 | 0 | 0 | 0% |
| `get_issue` | 14 | 0 | 0 | 0% |
| `get_pr_reviews` | 13 | 0 | 0 | 0% |
| `search_issues` | 11 | 0 | 1 | 0% |
| `create_pr` | 10 | 0 | 0 | 0% |
| `list` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `list_prs` | 8 | 0 | 0 | 0% |
| `read_public_thread` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 7 | 0 | 0 | 0% |
| `glob` | 5 | 0 | 0 | 0% |
| `merge_pr` | 5 | 1 | 0 | 20% |
| `request_close_issue` | 5 | 1 | 0 | 20% |
| `delegate` | 4 | 0 | 0 | 0% |
| `search_code` | 4 | 0 | 0 | 0% |
| `hand_off_after_ci` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 2 | 0 | 66.7% |
| `create_root_issue` | 2 | 1 | 0 | 50% |
| `delegate_large` | 2 | 0 | 0 | 0% |
| `get_check_runs` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `write` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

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
| `japanese` | 36 | 42.9% |
| `testing` | 24 | 28.6% |
| `object-design` | 16 | 19% |
| `invariant-shape` | 5 | 6% |
| `agent-prompt-surface` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |
| `web-search` | 1 | 1.2% |

## Last 30 days

271 sessions.

**Ran to an end without a report:** 57 of 267 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**412,044,212 tokens** over 327 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.5% of that prompt was served from cache**, over the 324 of 327 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 568,984 | 3,042,107 | 11,157,973 | 25,491,973 | 412,044,212 |
| messages per session | 74 | 220 | 519 | 632 | 26,745 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 103 | 38% |
| `engineer` | 87 | 32.1% |
| `atomaton` | 69 | 25.5% |
| `architect` | 7 | 2.6% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,551 | 112 | 96 | 2.5% |
| `read` | 2,790 | 28 | 17 | 1% |
| `grep` | 1,352 | 26 | 2 | 1.9% |
| `edit` | 985 | 46 | 0 | 4.7% |
| `fetch` | 364 | 41 | 0 | 11.3% |
| `check_merge_readiness` | 227 | 0 | 0 | 0% |
| `load_skill` | 220 | 2 | 0 | 0.9% |
| `commit_and_push` | 205 | 9 | 1 | 4.4% |
| `get_issue_comments` | 199 | 0 | 0 | 0% |
| `get_pr` | 182 | 0 | 2 | 0% |
| `get_check_runs` | 160 | 5 | 0 | 3.1% |
| `get_issue` | 143 | 0 | 0 | 0% |
| `create_pr` | 139 | 19 | 0 | 13.7% |
| `get_pr_diff` | 107 | 4 | 0 | 3.7% |
| `list` | 93 | 0 | 0 | 0% |
| `get_branch` | 91 | 0 | 0 | 0% |
| `merge_pr` | 79 | 2 | 0 | 2.5% |
| `get_pr_reviews` | 76 | 0 | 0 | 0% |
| `glob` | 76 | 2 | 0 | 2.6% |
| `request_close_issue` | 73 | 7 | 0 | 9.6% |
| `update_pr` | 66 | 1 | 0 | 1.5% |
| `get_job_log` | 56 | 0 | 0 | 0% |
| `write` | 49 | 0 | 0 | 0% |
| `search_issues` | 41 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `list_pr_review_comments` | 38 | 0 | 0 | 0% |
| `search_code` | 34 | 0 | 0 | 0% |
| `list_prs` | 29 | 0 | 2 | 0% |
| `get_workflow_run` | 28 | 0 | 0 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_large` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 1 | 0 | 6.7% |
| `search_remote_code` | 14 | 4 | 0 | 28.6% |
| `delegate_readonly` | 13 | 0 | 1 | 0% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `read_public_thread` | 13 | 0 | 1 | 0% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `search_public_issues` | 9 | 0 | 0 | 0% |
| `delegate_readonly_large` | 6 | 0 | 0 | 0% |
| `list_issues` | 4 | 0 | 0 | 0% |
| `hand_off_after_ci` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_issue_family` | 2 | 0 | 0 | 0% |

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
| `japanese` | 139 | 63.2% |
| `testing` | 39 | 17.7% |
| `object-design` | 22 | 10% |
| `web-search` | 10 | 4.5% |
| `invariant-shape` | 5 | 2.3% |
| `pipeline-setup` | 3 | 1.4% |
| `agent-prompt-surface` | 1 | 0.5% |
| `vector-design` | 1 | 0.5% |

## Last year

293 sessions.

**Ran to an end without a report:** 63 of 288 sessions whose last run the core recorded as `completed` — 21.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**429,430,068 tokens** over 347 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the 344 of 347 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 578,862 | 2,889,017 | 11,157,973 | 25,491,973 | 429,430,068 |
| messages per session | 74 | 220 | 519 | 632 | 28,938 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 114 | 38.9% |
| `engineer` | 94 | 32.1% |
| `atomaton` | 73 | 24.9% |
| `architect` | 7 | 2.4% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 5,060 | 124 | 101 | 2.5% |
| `read` | 3,020 | 29 | 17 | 1% |
| `grep` | 1,486 | 27 | 2 | 1.8% |
| `edit` | 1,057 | 47 | 0 | 4.4% |
| `fetch` | 395 | 41 | 0 | 10.4% |
| `check_merge_readiness` | 241 | 0 | 0 | 0% |
| `load_skill` | 233 | 2 | 0 | 0.9% |
| `commit_and_push` | 217 | 9 | 1 | 4.1% |
| `get_issue_comments` | 209 | 0 | 0 | 0% |
| `get_pr` | 204 | 0 | 2 | 0% |
| `get_check_runs` | 177 | 5 | 0 | 2.8% |
| `create_pr` | 150 | 22 | 0 | 14.7% |
| `get_issue` | 150 | 0 | 0 | 0% |
| `get_pr_diff` | 117 | 4 | 0 | 3.4% |
| `list` | 113 | 1 | 0 | 0.9% |
| `get_branch` | 95 | 0 | 0 | 0% |
| `glob` | 89 | 2 | 0 | 2.2% |
| `get_pr_reviews` | 88 | 0 | 0 | 0% |
| `merge_pr` | 82 | 2 | 0 | 2.4% |
| `request_close_issue` | 81 | 7 | 0 | 8.6% |
| `update_pr` | 66 | 1 | 0 | 1.5% |
| `get_job_log` | 56 | 0 | 0 | 0% |
| `write` | 55 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 43 | 0 | 0 | 0% |
| `search_issues` | 41 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `list_prs` | 32 | 0 | 2 | 0% |
| `get_workflow_run` | 28 | 0 | 0 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `create_root_issue` | 19 | 1 | 0 | 5.3% |
| `delegate_readonly` | 19 | 0 | 1 | 0% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_large` | 18 | 0 | 0 | 0% |
| `search_remote_code` | 14 | 4 | 0 | 28.6% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `read_public_thread` | 13 | 0 | 1 | 0% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `search_public_issues` | 9 | 0 | 0 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `list_issues` | 5 | 0 | 0 | 0% |
| `hand_off_after_ci` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_issue_family` | 2 | 0 | 0 | 0% |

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
| `japanese` | 147 | 63.1% |
| `testing` | 39 | 16.7% |
| `object-design` | 22 | 9.4% |
| `web-search` | 10 | 4.3% |
| `invariant-shape` | 5 | 2.1% |
| `pipeline-setup` | 3 | 1.3% |
| `environment` | 2 | 0.9% |
| `writing/japanese` | 2 | 0.9% |
| `agent-prompt-surface` | 1 | 0.4% |
| `delivery/pipeline-setup` | 1 | 0.4% |
| `vector-design` | 1 | 0.4% |

## All time

325 sessions.

**Ran to an end without a report:** 63 of 288 sessions whose last run the core recorded as `completed` — 21.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 32 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**429,430,068 tokens** over 347 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the 344 of 347 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 578,862 | 2,889,017 | 11,157,973 | 25,491,973 | 429,430,068 |
| messages per session | 66 | 209 | 353 | 632 | 29,071 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 132 | 40.6% |
| `engineer` | 105 | 32.3% |
| `atomaton` | 76 | 23.4% |
| `architect` | 7 | 2.2% |
| `antigravity-engineer` | 2 | 0.6% |
| `antigravity-test` | 2 | 0.6% |
| `designer` | 1 | 0.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 5,060 | 124 | 101 | 2.5% |
| `read` | 3,020 | 29 | 17 | 1% |
| `grep` | 1,486 | 27 | 2 | 1.8% |
| `edit` | 1,057 | 47 | 0 | 4.4% |
| `fetch` | 395 | 41 | 0 | 10.4% |
| `check_merge_readiness` | 241 | 0 | 0 | 0% |
| `load_skill` | 233 | 2 | 0 | 0.9% |
| `commit_and_push` | 217 | 9 | 1 | 4.1% |
| `get_issue_comments` | 209 | 0 | 0 | 0% |
| `get_pr` | 204 | 0 | 2 | 0% |
| `get_check_runs` | 177 | 5 | 0 | 2.8% |
| `create_pr` | 150 | 22 | 0 | 14.7% |
| `get_issue` | 150 | 0 | 0 | 0% |
| `get_pr_diff` | 117 | 4 | 0 | 3.4% |
| `list` | 113 | 1 | 0 | 0.9% |
| `get_branch` | 95 | 0 | 0 | 0% |
| `glob` | 89 | 2 | 0 | 2.2% |
| `get_pr_reviews` | 88 | 0 | 0 | 0% |
| `merge_pr` | 82 | 2 | 0 | 2.4% |
| `request_close_issue` | 81 | 7 | 0 | 8.6% |
| `update_pr` | 66 | 1 | 0 | 1.5% |
| `get_job_log` | 56 | 0 | 0 | 0% |
| `write` | 55 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 43 | 0 | 0 | 0% |
| `search_issues` | 41 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `list_prs` | 32 | 0 | 2 | 0% |
| `get_workflow_run` | 28 | 0 | 0 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `create_root_issue` | 19 | 1 | 0 | 5.3% |
| `delegate_readonly` | 19 | 0 | 1 | 0% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_large` | 18 | 0 | 0 | 0% |
| `search_remote_code` | 14 | 4 | 0 | 28.6% |
| `list_workflow_runs` | 13 | 0 | 0 | 0% |
| `read_public_thread` | 13 | 0 | 1 | 0% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `search_public_issues` | 9 | 0 | 0 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `list_issues` | 5 | 0 | 0 | 0% |
| `hand_off_after_ci` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_issue_family` | 2 | 0 | 0 | 0% |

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
| `japanese` | 147 | 63.1% |
| `testing` | 39 | 16.7% |
| `object-design` | 22 | 9.4% |
| `web-search` | 10 | 4.3% |
| `invariant-shape` | 5 | 2.1% |
| `pipeline-setup` | 3 | 1.3% |
| `environment` | 2 | 0.9% |
| `writing/japanese` | 2 | 0.9% |
| `agent-prompt-surface` | 1 | 0.4% |
| `delivery/pipeline-setup` | 1 | 0.4% |
| `vector-design` | 1 | 0.4% |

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
| `atomaton-github-mcp/check_merge_readiness` | 52 | 468 | 9.0 | `api repos/:repo/pulls/:n/files` 56, `pr view` 56, `api repos/:repo/actions/runs` 52, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 52, `api repos/:repo/issues/:n/comments` 52, `api repos/:repo/rules/branches/main` 52, `api graphql` 35, `api repos/:repo/collaborators/yuma-seno/permission` 9, `api repos/:repo/commits/7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8/check-runs` 4, `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` 4, `api repos/:repo/commits/c6ac53fbb53db7ee2d471df7f684081fc5b2e451/check-runs` 4, `api repos/:repo/compare/main...7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8` 4, `api repos/:repo/compare/main...b34f84d7ae26f0a576c281d5db6e48ec866e6635` 4, `api repos/:repo/compare/main...c6ac53fbb53db7ee2d471df7f684081fc5b2e451` 4, `api repos/:repo/commits/1d8d0572c6757df3649b1ca13b53f6b194a63e0a/check-runs` 3, `api repos/:repo/commits/2c32e4f0efb3049449c81e39074a5f7e82f2f2a6/check-runs` 3, `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 3, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 3, `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/check-runs` 3, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 3, `api repos/:repo/compare/main...1d8d0572c6757df3649b1ca13b53f6b194a63e0a` 3, `api repos/:repo/compare/main...2c32e4f0efb3049449c81e39074a5f7e82f2f2a6` 3, `api repos/:repo/compare/main...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` 3, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 3, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 3, `api repos/:repo/compare/main...c7aa0c98363e4967608551afbea4e6b6781c9466` 3, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 3, `api repos/:repo/commits/4e9540a4b0dd2876fc5cd14a4fb9869c3d5fb22c/check-runs` 2, `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` 2, `api repos/:repo/commits/c924d3f5883da3c2968d208b7f18bbd506b1045c/check-runs` 2, `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` 2, `api repos/:repo/compare/main...4e9540a4b0dd2876fc5cd14a4fb9869c3d5fb22c` 2, `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` 2, `api repos/:repo/compare/main...c924d3f5883da3c2968d208b7f18bbd506b1045c` 2, `api repos/:repo/compare/main...f32f8e6afc410e9366ee0658a9ec1287fbe98766` 2, `api repos/:repo/commits/29c4b88f4b5dc4dc207515acf07d9b357f881466/check-runs` 1, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` 1, `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` 1, `api repos/:repo/commits/618b3fdeebb060ee931576e5a7347cb452d2fad1/check-runs` 1, `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` 1, `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/d930ed5b45612cff499acaf98209a6dca9e28787/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...29c4b88f4b5dc4dc207515acf07d9b357f881466` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb` 1, `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` 1, `api repos/:repo/compare/main...618b3fdeebb060ee931576e5a7347cb452d2fad1` 1, `api repos/:repo/compare/main...6359a19560ad886a1571db48b6f27726b2a27c33` 1, `api repos/:repo/compare/main...8753a97700bedd4249734fce2c8d14d7b97c16d5` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...d930ed5b45612cff499acaf98209a6dca9e28787` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/commit_and_push` | 22 | 216 | 9.8 | `api repos/:repo/issues/:n` 56, `api repos/:repo/issues/:n/comments` 54, `api graphql` 22, `pr list` 22, `api repos/:repo/pulls/:n/files` 17, `run list` 15, `workflow run` 15, `api repos/:repo/actions/runs/:n/jobs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-394` 1 |
| `atomaton-github-mcp/get_issue_comments` | 43 | 145 | 3.4 | `api graphql` 102, `issue view` 43 |
| `atomaton-github-mcp/merge_pr` | 5 | 115 | 23.0 | `api repos/:repo/issues/:n/comments` 28, `api graphql` 18, `api repos/:repo/issues/:n` 14, `workflow run` 8, `api repos/:repo/actions/runs` 4, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 4, `api repos/:repo/pulls` 4, `api repos/:repo/pulls/:n/files` 4, `api repos/:repo/rules/branches/main` 4, `pr merge` 4, `pr view` 4, `workflow view` 4, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 1, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 1, `api repos/:repo/commits/c6ac53fbb53db7ee2d471df7f684081fc5b2e451/check-runs` 1, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 1, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 1, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 1, `api repos/:repo/compare/main...c6ac53fbb53db7ee2d471df7f684081fc5b2e451` 1, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 1, `api repos/:repo/git/refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/refs/heads/atomaton/issue-385` 1 |
| `atomaton-github-mcp/create_pr` | 6 | 106 | 17.7 | `api repos/:repo/issues/:n/comments` 27, `api graphql` 18, `api repos/:repo/issues/:n` 18, `api repos/:repo/collaborators` 6, `api repos/:repo/issues/comments/:n` 6, `api repos/:repo/pulls/:n/files` 6, `issue comment` 6, `pr create` 6, `run list` 6, `workflow run` 6, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-search-mcp/search_issues` | 12 | 95 | 7.9 | `api repos/:repo/issues/:n/comments` 48, `api repos/:repo/issues` 24, `api repos/:repo/issues/:n` 13, `api graphql` 7, `api rate_limit` 3 |
| `atomaton-github-mcp/update_pr` | 11 | 94 | 8.5 | `api repos/:repo/issues/:n` 31, `api repos/:repo/issues/:n/comments` 24, `api repos/:repo/collaborators` 11, `pr edit` 11, `pr view` 11, `api graphql` 6 |
| `atomaton-github-mcp/get_issue` | 15 | 60 | 4.0 | `api graphql` 45, `issue view` 15 |
| `atomaton-github-mcp/get_workflow_run` | 19 | 38 | 2.0 | `api repos/:repo/actions/runs/:n` 19, `api repos/:repo/actions/runs/:n/jobs` 19 |
| `atomaton-github-public-mcp/read_public_thread` | 17 | 38 | 2.2 | `api repos/:repo/issues/:n` 17, `api repos/:repo/issues/:n/comments` 17, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/request_close_issue` | 5 | 38 | 7.6 | `api graphql` 12, `api repos/:repo/issues/:n` 10, `issue view` 5, `issue comment` 4, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1 |
| `atomaton-github-mcp/get_job_log` | 34 | 34 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 34 |
| `atomaton-github-mcp/create_root_issue` | 2 | 31 | 15.5 | `api repos/:repo/issues/:n/comments` 8, `api repos/:repo/issues/:n` 7, `api graphql` 5, `api repos/:repo/collaborators` 2, `issue comment` 2, `issue list` 2, `api repos/:repo/issues/:n/labels` 1, `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` 1, `issue create` 1, `label create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr` | 29 | 29 | 1.0 | `pr view` 29 |
| `atomaton-github-mcp/get_pr_diff` | 21 | 21 | 1.0 | `api repos/:repo/pulls/:n` 21 |
| `atomaton-github-public-mcp/search_public_issues` | 10 | 20 | 2.0 | `api rate_limit` 10, `api search/issues` 10 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 15 | 5.0 | `api graphql` 5, `api repos/:repo/issues/:n/comments` 2, `pr list` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n` 1, `api repos/:repo/pulls/:n/files` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 14 | 14 | 1.0 | `pr view` 14 |
| `atomaton-github-mcp/list_workflow_runs` | 10 | 10 | 1.0 | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 7, `api repos/:repo/actions/runs` 3 |
| `atomaton-github-mcp/list_prs` | 5 | 10 | 2.0 | `api graphql` 5, `pr list` 5 |
| `atomaton-github-mcp/hand_off_after_ci` | 2 | 10 | 5.0 | `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 2, `issue comment` 2, `pr view` 2 |
| `atomaton-github-mcp/get_branch` | 7 | 7 | 1.0 | `api repos/:repo/branches/atomaton/issue-385` 6, `api repos/:repo/branches/atomaton/issue-386` 1 |
| `atomaton-github-mcp/search_remote_code` | 1 | 7 | 7.0 | `api rate_limit` 4, `search code` 3 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/get_check_runs` | 2 | 2 | 1.0 | `api repos/:repo/commits/atomaton/issue-385/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.46.0/check-runs` 1 |
| `atomaton-files-mcp/read` | 745 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 273 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 176 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 78 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 58 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 32 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 15 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 11 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 6 | 0 | 0.0 |  |
| `atomaton-files-mcp/list@untrusted` | 6 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 5 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 4 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 4 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_large` | 2 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly_large` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Entry** | (all) | 181 |
| Atomaton Entry | `api graphql` | 54 |
| Atomaton Entry | `api repos/:repo/issues/:n/comments` | 51 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 34 |
| Atomaton Entry | `run list` | 12 |
| Atomaton Entry | `issue view` | 9 |
| Atomaton Entry | `api rate_limit` | 4 |
| Atomaton Entry | `api repos/:repo/issues` | 3 |
| Atomaton Entry | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Entry | `api search/issues` | 2 |
| Atomaton Entry | `pr list` | 2 |
| Atomaton Entry | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Entry | `api repos/:repo/collaborators` | 1 |
| Atomaton Entry | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Entry | `api repos/:repo/git/matching-refs/heads/atomaton/issue-394` | 1 |
| Atomaton Entry | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Entry | `label create` | 1 |
| Atomaton Entry | `pr view` | 1 |
| Atomaton Entry | `workflow run` | 1 |
| **Atomaton Validate PR** | (all) | 154 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 38 |
| Atomaton Validate PR | `run list` | 20 |
| Atomaton Validate PR | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 15 |
| Atomaton Validate PR | `pr view` | 12 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 10 |
| Atomaton Validate PR | `api graphql` | 9 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 8 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 8 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 6 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 6 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 5 |
| Atomaton Validate PR | `workflow run` | 5 |
| Atomaton Validate PR | `workflow view` | 4 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 2 |
| Atomaton Validate PR | `issue comment` | 1 |
| **Atomaton Runner** | (all) | 102 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 28 |
| Atomaton Runner | `api graphql` | 27 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 18 |
| Atomaton Runner | `run list` | 9 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 4 |
| Atomaton Runner | `pr list` | 3 |
| Atomaton Runner | `api rate_limit` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Runner | `api repos/:repo/collaborators` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-394` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Runner | `issue comment` | 1 |
| Atomaton Runner | `issue view` | 1 |
| Atomaton Runner | `pr create` | 1 |
| Atomaton Runner | `workflow run` | 1 |
| **Atomaton Patrol** | (all) | 68 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 22 |
| Atomaton Patrol | `api graphql` | 17 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Check** | (all) | 27 |
| Atomaton Check | `api repos/:repo/issues/:n` | 6 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 6 |
| Atomaton Check | `api graphql` | 2 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 2 |
| Atomaton Check | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 2 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Check | `pr view` | 2 |
| Atomaton Check | `run list` | 2 |
| Atomaton Check | `workflow run` | 2 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 534 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2027-01-01 15:00 | 11 | 202 | 14 | Atomaton Patrol: 85, Atomaton New Release: 4, Atomaton Validate PR: 62, Atomaton Update: 22, Atomaton Deploy Entry: 1, Atomaton PR Closed: 14, Atomaton Check: 10, Atomaton Deploy: 4 |
| 2027-01-01 16:00 | 11 | 194 | 10 | Atomaton Validate PR: 62, Atomaton Patrol: 79, Atomaton Update: 20, Atomaton Deploy Entry: 1, Atomaton New Release: 4, Atomaton Check: 10, Atomaton PR Closed: 14, Atomaton Deploy: 4 |
| 2027-01-01 17:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2027-01-01 18:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2027-01-01 19:00 | 3 | 58 | 0 | Atomaton Patrol: 56, Atomaton New Release: 2 |
| 2027-01-01 20:00 | 15 | 534 | 80 | Atomaton Entry: 181, Atomaton Patrol: 68, Atomaton New Release: 2, Atomaton Validate PR: 154, Atomaton Check: 27, Atomaton Runner: 102 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2027-01-01 15:00 | 4927 / 5000 | 4982 / 5000 | 30 / 30 | 10 / 10 | 4891 / 5000 | 4969 / 5000 |
| 2027-01-01 16:00 | 4925 / 5000 | 4987 / 5000 | 30 / 30 | 10 / 10 | 4968 / 5000 | 4955 / 5000 |
| 2027-01-01 17:00 | 4920 / 5000 | 4983 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 18:00 | 4988 / 5000 | 4996 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 19:00 | 4983 / 5000 | 4992 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 20:00 | 4882 / 5000 | 4940 / 5000 | 28 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **53178281826#1** |  |  | 36 | 0 | 4 | 1 |
| 53178281826 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53178281826 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53178281826 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53178281826 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53178281826 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53178281826 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53178281826 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53178281826 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53178281826 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53178281826 | Atomaton Patrol / dashboard | `api graphql` | 16 |  |  |  |
| 53178281826 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53181426094#1** |  |  | 19 | 0 | 4 | 4 |
| 53181426094 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53181426094 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53181426094 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53181426094 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53181426094 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53181426094 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53181426094 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53181426094 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53181426094 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53181426094 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53185182296#1** |  |  | 2 | 0 |  |  |
| 53185182296 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53185182296 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53185322391#1** |  |  | 36 | 0 | 8 | 4 |
| 53185322391 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53185322391 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53185322391 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53185322391 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53185322391 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53185322391 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53185322391 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53185322391 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53185322391 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53185322391 | Atomaton Patrol / dashboard | `api graphql` | 16 |  |  |  |
| 53185322391 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53188726756#1** |  |  | 20 | 0 | 4 | 1 |
| 53188726756 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53188726756 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53188726756 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53188726756 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53188726756 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53188726756 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| 53188726756 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53188726756 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53188726756 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 53188726756 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| **53192562949#1** |  |  | 2 | 0 |  |  |
| 53192562949 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53192562949 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53192708858#1** |  |  | 181 | 26 | 21 | 24 |
| 53192708858 | Atomaton Entry / route | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53192708858 | Atomaton Entry / route | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 53192708858 | Atomaton Entry / run | `api graphql` | 54 |  |  |  |
| 53192708858 | Atomaton Entry / run | `api repos/:repo/issues/:n/comments` | 51 |  |  |  |
| 53192708858 | Atomaton Entry / run | `api repos/:repo/issues/:n` | 32 |  |  |  |
| 53192708858 | Atomaton Entry / run | `run list` | 12 |  |  |  |
| 53192708858 | Atomaton Entry / run | `issue view` | 9 |  |  |  |
| 53192708858 | Atomaton Entry / run | `api rate_limit` | 4 |  |  |  |
| 53192708858 | Atomaton Entry / run | `api repos/:repo/issues` | 3 |  |  |  |
| 53192708858 | Atomaton Entry / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 53192708858 | Atomaton Entry / run | `api search/issues` | 2 |  |  |  |
| 53192708858 | Atomaton Entry / run | `pr list` | 2 |  |  |  |
| 53192708858 | Atomaton Entry / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53192708858 | Atomaton Entry / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 53192708858 | Atomaton Entry / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-394` | 1 |  |  |  |
| 53192708858 | Atomaton Entry / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 53192708858 | Atomaton Entry / run | `label create` | 1 |  |  |  |
| 53192708858 | Atomaton Entry / run | `pr view` | 1 |  |  |  |
| 53192708858 | Atomaton Entry / run | `workflow run` | 1 |  |  |  |
| **53192720802#1** |  |  | 39 | 2 | 9 | 8 |
| 53192720802 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53192720802 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53192720802 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53192720802 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 53192720802 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53192720802 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53192720802 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53192720802 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 53192720802 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53192720802 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53192720802 | Atomaton Patrol / dashboard | `api graphql` | 17 |  |  |  |
| 53192720802 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53194199934#1** |  |  | 9 | 1 |  |  |
| 53194199934 | Atomaton Validate PR / validate | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 2 |  |  |  |
| 53194199934 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53194199934 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53194199934 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53194199934 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53194199934 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 53194199934 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53194199934 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53194278792#1** |  |  | 14 | 0 |  |  |
| 53194278792 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53194278792 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53194278792 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53194278792 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53194278792 | Atomaton Check / signal-validation | `api graphql` | 1 |  |  |  |
| 53194278792 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53194278792 | Atomaton Check / signal-validation | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 1 |  |  |  |
| 53194278792 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53194278792 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53194278792 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53194278792 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53193612037#1** |  |  | 102 | 18 | 20 | 16 |
| 53193612037 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 28 |  |  |  |
| 53193612037 | Atomaton Runner / run | `api graphql` | 27 |  |  |  |
| 53193612037 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 18 |  |  |  |
| 53193612037 | Atomaton Runner / run | `run list` | 9 |  |  |  |
| 53193612037 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |  |  |
| 53193612037 | Atomaton Runner / run | `pr list` | 3 |  |  |  |
| 53193612037 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 53193612037 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53193612037 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 53193612037 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-394` | 2 |  |  |  |
| 53193612037 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53193612037 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 53193612037 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 53193612037 | Atomaton Runner / run | `pr create` | 1 |  |  |  |
| 53193612037 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **53194569352#1** |  |  | 41 | 9 |  |  |
| 53194569352 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 53194569352 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 53194569352 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 53194569352 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 53194569352 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 53194569352 | Atomaton Validate PR / validate | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 2 |  |  |  |
| 53194569352 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53194569352 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53194569352 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53194569352 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53194569352 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 53194569352 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53194826724#1** |  |  | 9 | 1 |  |  |
| 53194826724 | Atomaton Validate PR / validate | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 2 |  |  |  |
| 53194826724 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53194826724 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53194826724 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53194826724 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53194826724 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 53194826724 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53194826724 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53194897883#1** |  |  | 13 | 0 |  |  |
| 53194897883 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53194897883 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53194897883 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53194897883 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53194897883 | Atomaton Check / signal-validation | `api graphql` | 1 |  |  |  |
| 53194897883 | Atomaton Check / signal-validation | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 1 |  |  |  |
| 53194897883 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53194897883 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53194897883 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53194897883 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53195160554#1** |  |  | 28 | 7 |  |  |
| 53195160554 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 53195160554 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 53195160554 | Atomaton Validate PR / validate | `api graphql` | 2 |  |  |  |
| 53195160554 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53195160554 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 53195160554 | Atomaton Validate PR / validate | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 2 |  |  |  |
| 53195160554 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53195160554 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53195160554 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53195160554 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53195160554 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **53195911740#1** |  |  | 29 | 0 | 23 | -60 |
| 53195911740 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53195911740 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 21 |  |  |  |
| 53195911740 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53195911740 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53195911740 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53195911740 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53196410007#1** |  |  | 9 | 1 |  |  |
| 53196410007 | Atomaton Validate PR / validate | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 2 |  |  |  |
| 53196410007 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53196410007 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53196410007 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53196410007 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53196410007 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 53196410007 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53196410007 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53196674695#1** |  |  | 26 | 7 |  |  |
| 53196674695 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 7 |  |  |  |
| 53196674695 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 53196674695 | Atomaton Validate PR / validate | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 3 |  |  |  |
| 53196674695 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 53196674695 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 2 |  |  |  |
| 53196674695 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53196674695 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53196674695 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53196674695 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53196674695 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53196674695 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **53196749616#1** |  |  | 23 | 7 |  |  |
| 53196749616 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 7 |  |  |  |
| 53196749616 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 53196749616 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53196749616 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 53196749616 | Atomaton Validate PR / validate | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 2 |  |  |  |
| 53196749616 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53196749616 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53196749616 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53196749616 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **53197585795#1** |  |  | 9 | 1 |  |  |
| 53197585795 | Atomaton Validate PR / validate | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 2 |  |  |  |
| 53197585795 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53197585795 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53197585795 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53197585795 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53197585795 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 53197585795 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53197585795 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
