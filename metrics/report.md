# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2027-01-01.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 121 | 0% | 96 | 694 | 11 | 9.4 |
| Last 30 days | 672 | 2.1% | 87 | 1,714 | 9 | 8.2 |
| Last year | 715 | 2.8% | 89 | 1,714 | 9 | 8.3 |
| All time | 715 | 2.8% | 89 | 1,714 | 9 | 8.3 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 695 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

43 sessions.

**Ran to an end without a report:** 11 of 43 sessions whose last run the core recorded as `completed` — 25.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**48,039,258 tokens** over 49 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**82.7% of that prompt was served from cache**, over the 48 of 49 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 688,539 | 2,554,257 | 4,401,097 | 4,401,097 | 48,039,258 |
| messages per session | 89 | 138 | 141 | 141 | 3,666 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 20 | 46.5% |
| `engineer` | 17 | 39.5% |
| `atomaton` | 6 | 14% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 558 | 2 | 0 | 0.4% |
| `bash` | 229 | 11 | 5 | 4.8% |
| `grep` | 184 | 9 | 1 | 4.9% |
| `load_skill` | 92 | 1 | 0 | 1.1% |
| `fetch` | 58 | 3 | 0 | 5.2% |
| `check_merge_readiness` | 53 | 0 | 0 | 0% |
| `get_job_log` | 52 | 0 | 0 | 0% |
| `get_issue_comments` | 51 | 0 | 0 | 0% |
| `edit` | 40 | 2 | 0 | 5% |
| `commit_and_push` | 30 | 0 | 0 | 0% |
| `get_pr` | 28 | 0 | 0 | 0% |
| `get_workflow_run` | 24 | 0 | 0 | 0% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `get_pr_reviews` | 15 | 0 | 0 | 0% |
| `update_pr` | 15 | 0 | 0 | 0% |
| `list` | 11 | 0 | 0 | 0% |
| `search_issues` | 11 | 0 | 1 | 0% |
| `create_pr` | 10 | 0 | 0 | 0% |
| `list_workflow_runs` | 10 | 0 | 0 | 0% |
| `get_branch` | 9 | 0 | 0 | 0% |
| `list_prs` | 9 | 0 | 0 | 0% |
| `read_public_thread` | 8 | 0 | 0 | 0% |
| `glob` | 7 | 1 | 0 | 14.3% |
| `search_public_issues` | 7 | 0 | 0 | 0% |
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
| `japanese` | 38 | 41.3% |
| `testing` | 26 | 28.3% |
| `object-design` | 18 | 19.6% |
| `invariant-shape` | 7 | 7.6% |
| `agent-prompt-surface` | 1 | 1.1% |
| `pipeline-setup` | 1 | 1.1% |
| `web-search` | 1 | 1.1% |

## Last 30 days

273 sessions.

**Ran to an end without a report:** 57 of 269 sessions whose last run the core recorded as `completed` — 21.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**420,657,707 tokens** over 329 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the 326 of 329 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 573,885 | 3,101,649 | 11,157,973 | 25,491,973 | 420,657,707 |
| messages per session | 75 | 220 | 519 | 632 | 27,017 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 105 | 38.5% |
| `engineer` | 87 | 31.9% |
| `atomaton` | 69 | 25.3% |
| `architect` | 7 | 2.6% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,551 | 112 | 96 | 2.5% |
| `read` | 2,874 | 28 | 17 | 1% |
| `grep` | 1,361 | 26 | 2 | 1.9% |
| `edit` | 985 | 46 | 0 | 4.7% |
| `fetch` | 370 | 41 | 0 | 11.1% |
| `check_merge_readiness` | 229 | 0 | 0 | 0% |
| `load_skill` | 228 | 2 | 0 | 0.9% |
| `commit_and_push` | 205 | 9 | 1 | 4.4% |
| `get_issue_comments` | 205 | 0 | 0 | 0% |
| `get_pr` | 184 | 0 | 2 | 0% |
| `get_check_runs` | 160 | 5 | 0 | 3.1% |
| `get_issue` | 144 | 0 | 0 | 0% |
| `create_pr` | 139 | 19 | 0 | 13.7% |
| `get_pr_diff` | 107 | 4 | 0 | 3.7% |
| `list` | 94 | 0 | 0 | 0% |
| `get_branch` | 92 | 0 | 0 | 0% |
| `merge_pr` | 79 | 2 | 0 | 2.5% |
| `get_pr_reviews` | 78 | 0 | 0 | 0% |
| `glob` | 78 | 3 | 0 | 3.8% |
| `request_close_issue` | 73 | 7 | 0 | 9.6% |
| `update_pr` | 66 | 1 | 0 | 1.5% |
| `get_job_log` | 57 | 0 | 0 | 0% |
| `write` | 49 | 0 | 0 | 0% |
| `search_issues` | 41 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `list_pr_review_comments` | 38 | 0 | 0 | 0% |
| `search_code` | 34 | 0 | 0 | 0% |
| `get_workflow_run` | 30 | 0 | 0 | 0% |
| `list_prs` | 30 | 0 | 2 | 0% |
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
| `japanese` | 141 | 61.8% |
| `testing` | 41 | 18% |
| `object-design` | 24 | 10.5% |
| `web-search` | 10 | 4.4% |
| `invariant-shape` | 7 | 3.1% |
| `pipeline-setup` | 3 | 1.3% |
| `agent-prompt-surface` | 1 | 0.4% |
| `vector-design` | 1 | 0.4% |

## Last year

295 sessions.

**Ran to an end without a report:** 63 of 290 sessions whose last run the core recorded as `completed` — 21.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**438,043,563 tokens** over 349 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.3% of that prompt was served from cache**, over the 346 of 349 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 588,000 | 3,042,107 | 11,157,973 | 25,491,973 | 438,043,563 |
| messages per session | 74 | 220 | 519 | 632 | 29,210 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 116 | 39.3% |
| `engineer` | 94 | 31.9% |
| `atomaton` | 73 | 24.7% |
| `architect` | 7 | 2.4% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 5,060 | 124 | 101 | 2.5% |
| `read` | 3,104 | 29 | 17 | 0.9% |
| `grep` | 1,495 | 27 | 2 | 1.8% |
| `edit` | 1,057 | 47 | 0 | 4.4% |
| `fetch` | 401 | 41 | 0 | 10.2% |
| `check_merge_readiness` | 243 | 0 | 0 | 0% |
| `load_skill` | 241 | 2 | 0 | 0.8% |
| `commit_and_push` | 217 | 9 | 1 | 4.1% |
| `get_issue_comments` | 215 | 0 | 0 | 0% |
| `get_pr` | 206 | 0 | 2 | 0% |
| `get_check_runs` | 177 | 5 | 0 | 2.8% |
| `get_issue` | 151 | 0 | 0 | 0% |
| `create_pr` | 150 | 22 | 0 | 14.7% |
| `get_pr_diff` | 117 | 4 | 0 | 3.4% |
| `list` | 114 | 1 | 0 | 0.9% |
| `get_branch` | 96 | 0 | 0 | 0% |
| `glob` | 91 | 3 | 0 | 3.3% |
| `get_pr_reviews` | 90 | 0 | 0 | 0% |
| `merge_pr` | 82 | 2 | 0 | 2.4% |
| `request_close_issue` | 81 | 7 | 0 | 8.6% |
| `update_pr` | 66 | 1 | 0 | 1.5% |
| `get_job_log` | 57 | 0 | 0 | 0% |
| `write` | 55 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 43 | 0 | 0 | 0% |
| `search_issues` | 41 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `list_prs` | 33 | 0 | 2 | 0% |
| `get_workflow_run` | 30 | 0 | 0 | 0% |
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
| `japanese` | 149 | 61.8% |
| `testing` | 41 | 17% |
| `object-design` | 24 | 10% |
| `web-search` | 10 | 4.1% |
| `invariant-shape` | 7 | 2.9% |
| `pipeline-setup` | 3 | 1.2% |
| `environment` | 2 | 0.8% |
| `writing/japanese` | 2 | 0.8% |
| `agent-prompt-surface` | 1 | 0.4% |
| `delivery/pipeline-setup` | 1 | 0.4% |
| `vector-design` | 1 | 0.4% |

## All time

327 sessions.

**Ran to an end without a report:** 63 of 290 sessions whose last run the core recorded as `completed` — 21.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 32 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**438,043,563 tokens** over 349 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.3% of that prompt was served from cache**, over the 346 of 349 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 588,000 | 3,042,107 | 11,157,973 | 25,491,973 | 438,043,563 |
| messages per session | 67 | 209 | 353 | 632 | 29,343 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 134 | 41% |
| `engineer` | 105 | 32.1% |
| `atomaton` | 76 | 23.2% |
| `architect` | 7 | 2.1% |
| `antigravity-engineer` | 2 | 0.6% |
| `antigravity-test` | 2 | 0.6% |
| `designer` | 1 | 0.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 5,060 | 124 | 101 | 2.5% |
| `read` | 3,104 | 29 | 17 | 0.9% |
| `grep` | 1,495 | 27 | 2 | 1.8% |
| `edit` | 1,057 | 47 | 0 | 4.4% |
| `fetch` | 401 | 41 | 0 | 10.2% |
| `check_merge_readiness` | 243 | 0 | 0 | 0% |
| `load_skill` | 241 | 2 | 0 | 0.8% |
| `commit_and_push` | 217 | 9 | 1 | 4.1% |
| `get_issue_comments` | 215 | 0 | 0 | 0% |
| `get_pr` | 206 | 0 | 2 | 0% |
| `get_check_runs` | 177 | 5 | 0 | 2.8% |
| `get_issue` | 151 | 0 | 0 | 0% |
| `create_pr` | 150 | 22 | 0 | 14.7% |
| `get_pr_diff` | 117 | 4 | 0 | 3.4% |
| `list` | 114 | 1 | 0 | 0.9% |
| `get_branch` | 96 | 0 | 0 | 0% |
| `glob` | 91 | 3 | 0 | 3.3% |
| `get_pr_reviews` | 90 | 0 | 0 | 0% |
| `merge_pr` | 82 | 2 | 0 | 2.4% |
| `request_close_issue` | 81 | 7 | 0 | 8.6% |
| `update_pr` | 66 | 1 | 0 | 1.5% |
| `get_job_log` | 57 | 0 | 0 | 0% |
| `write` | 55 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 43 | 0 | 0 | 0% |
| `search_issues` | 41 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `list_prs` | 33 | 0 | 2 | 0% |
| `get_workflow_run` | 30 | 0 | 0 | 0% |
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
| `japanese` | 149 | 61.8% |
| `testing` | 41 | 17% |
| `object-design` | 24 | 10% |
| `web-search` | 10 | 4.1% |
| `invariant-shape` | 7 | 2.9% |
| `pipeline-setup` | 3 | 1.2% |
| `environment` | 2 | 0.8% |
| `writing/japanese` | 2 | 0.8% |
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
| `atomaton-github-mcp/check_merge_readiness` | 53 | 477 | 9.0 | `api repos/:repo/pulls/:n/files` 57, `pr view` 57, `api repos/:repo/actions/runs` 53, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 53, `api repos/:repo/issues/:n/comments` 53, `api repos/:repo/rules/branches/main` 53, `api graphql` 36, `api repos/:repo/collaborators/yuma-seno/permission` 9, `api repos/:repo/commits/7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8/check-runs` 4, `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` 4, `api repos/:repo/commits/c6ac53fbb53db7ee2d471df7f684081fc5b2e451/check-runs` 4, `api repos/:repo/compare/main...7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8` 4, `api repos/:repo/compare/main...b34f84d7ae26f0a576c281d5db6e48ec866e6635` 4, `api repos/:repo/compare/main...c6ac53fbb53db7ee2d471df7f684081fc5b2e451` 4, `api repos/:repo/commits/1d8d0572c6757df3649b1ca13b53f6b194a63e0a/check-runs` 3, `api repos/:repo/commits/2c32e4f0efb3049449c81e39074a5f7e82f2f2a6/check-runs` 3, `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 3, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 3, `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/check-runs` 3, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 3, `api repos/:repo/compare/main...1d8d0572c6757df3649b1ca13b53f6b194a63e0a` 3, `api repos/:repo/compare/main...2c32e4f0efb3049449c81e39074a5f7e82f2f2a6` 3, `api repos/:repo/compare/main...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` 3, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 3, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 3, `api repos/:repo/compare/main...c7aa0c98363e4967608551afbea4e6b6781c9466` 3, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 3, `api repos/:repo/commits/4e9540a4b0dd2876fc5cd14a4fb9869c3d5fb22c/check-runs` 2, `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` 2, `api repos/:repo/commits/c924d3f5883da3c2968d208b7f18bbd506b1045c/check-runs` 2, `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` 2, `api repos/:repo/compare/main...4e9540a4b0dd2876fc5cd14a4fb9869c3d5fb22c` 2, `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` 2, `api repos/:repo/compare/main...c924d3f5883da3c2968d208b7f18bbd506b1045c` 2, `api repos/:repo/compare/main...f32f8e6afc410e9366ee0658a9ec1287fbe98766` 2, `api repos/:repo/commits/29c4b88f4b5dc4dc207515acf07d9b357f881466/check-runs` 1, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` 1, `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` 1, `api repos/:repo/commits/618b3fdeebb060ee931576e5a7347cb452d2fad1/check-runs` 1, `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` 1, `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` 1, `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/d930ed5b45612cff499acaf98209a6dca9e28787/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...29c4b88f4b5dc4dc207515acf07d9b357f881466` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb` 1, `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` 1, `api repos/:repo/compare/main...618b3fdeebb060ee931576e5a7347cb452d2fad1` 1, `api repos/:repo/compare/main...6359a19560ad886a1571db48b6f27726b2a27c33` 1, `api repos/:repo/compare/main...7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f` 1, `api repos/:repo/compare/main...8753a97700bedd4249734fce2c8d14d7b97c16d5` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...d930ed5b45612cff499acaf98209a6dca9e28787` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/commit_and_push` | 23 | 233 | 10.1 | `api repos/:repo/issues/:n` 62, `api repos/:repo/issues/:n/comments` 59, `api graphql` 24, `pr list` 23, `api repos/:repo/pulls/:n/files` 18, `run list` 16, `workflow run` 16, `api repos/:repo/actions/runs/:n/jobs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-394` 1 |
| `atomaton-github-mcp/get_issue_comments` | 49 | 165 | 3.4 | `api graphql` 116, `issue view` 49 |
| `atomaton-github-mcp/merge_pr` | 5 | 115 | 23.0 | `api repos/:repo/issues/:n/comments` 28, `api graphql` 18, `api repos/:repo/issues/:n` 14, `workflow run` 8, `api repos/:repo/actions/runs` 4, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 4, `api repos/:repo/pulls` 4, `api repos/:repo/pulls/:n/files` 4, `api repos/:repo/rules/branches/main` 4, `pr merge` 4, `pr view` 4, `workflow view` 4, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 1, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 1, `api repos/:repo/commits/c6ac53fbb53db7ee2d471df7f684081fc5b2e451/check-runs` 1, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 1, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 1, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 1, `api repos/:repo/compare/main...c6ac53fbb53db7ee2d471df7f684081fc5b2e451` 1, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 1, `api repos/:repo/git/refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/refs/heads/atomaton/issue-385` 1 |
| `atomaton-github-mcp/create_pr` | 6 | 106 | 17.7 | `api repos/:repo/issues/:n/comments` 27, `api graphql` 18, `api repos/:repo/issues/:n` 18, `api repos/:repo/collaborators` 6, `api repos/:repo/issues/comments/:n` 6, `api repos/:repo/pulls/:n/files` 6, `issue comment` 6, `pr create` 6, `run list` 6, `workflow run` 6, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/update_pr` | 12 | 105 | 8.8 | `api repos/:repo/issues/:n` 35, `api repos/:repo/issues/:n/comments` 27, `api repos/:repo/collaborators` 12, `pr edit` 12, `pr view` 12, `api graphql` 7 |
| `atomaton-search-mcp/search_issues` | 13 | 103 | 7.9 | `api repos/:repo/issues/:n/comments` 51, `api repos/:repo/issues` 25, `api repos/:repo/issues/:n` 16, `api graphql` 8, `api rate_limit` 3 |
| `atomaton-github-mcp/get_issue` | 17 | 68 | 4.0 | `api graphql` 51, `issue view` 17 |
| `atomaton-github-mcp/get_workflow_run` | 21 | 42 | 2.0 | `api repos/:repo/actions/runs/:n` 21, `api repos/:repo/actions/runs/:n/jobs` 21 |
| `atomaton-github-public-mcp/read_public_thread` | 17 | 38 | 2.2 | `api repos/:repo/issues/:n` 17, `api repos/:repo/issues/:n/comments` 17, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/request_close_issue` | 5 | 38 | 7.6 | `api graphql` 12, `api repos/:repo/issues/:n` 10, `issue view` 5, `issue comment` 4, `api repos/:repo/issues/:n/comments` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1 |
| `atomaton-github-mcp/get_job_log` | 36 | 36 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 36 |
| `atomaton-github-mcp/get_pr` | 31 | 31 | 1.0 | `pr view` 31 |
| `atomaton-github-mcp/create_root_issue` | 2 | 31 | 15.5 | `api repos/:repo/issues/:n/comments` 8, `api repos/:repo/issues/:n` 7, `api graphql` 5, `api repos/:repo/collaborators` 2, `issue comment` 2, `issue list` 2, `api repos/:repo/issues/:n/labels` 1, `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` 1, `issue create` 1, `label create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_diff` | 22 | 22 | 1.0 | `api repos/:repo/pulls/:n` 22 |
| `atomaton-github-public-mcp/search_public_issues` | 10 | 20 | 2.0 | `api rate_limit` 10, `api search/issues` 10 |
| `atomaton-github-mcp/hand_off_after_ci` | 3 | 18 | 6.0 | `api repos/:repo/issues/:n` 7, `api repos/:repo/issues/:n/comments` 4, `issue comment` 3, `pr view` 3, `api graphql` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 17 | 17 | 1.0 | `pr view` 17 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 15 | 5.0 | `api graphql` 5, `api repos/:repo/issues/:n/comments` 2, `pr list` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n` 1, `api repos/:repo/pulls/:n/files` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/list_prs` | 6 | 12 | 2.0 | `api graphql` 6, `pr list` 6 |
| `atomaton-github-mcp/list_workflow_runs` | 10 | 10 | 1.0 | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 7, `api repos/:repo/actions/runs` 3 |
| `atomaton-github-mcp/get_branch` | 7 | 7 | 1.0 | `api repos/:repo/branches/atomaton/issue-385` 6, `api repos/:repo/branches/atomaton/issue-386` 1 |
| `atomaton-github-mcp/search_remote_code` | 1 | 7 | 7.0 | `api rate_limit` 4, `search code` 3 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/get_check_runs` | 2 | 2 | 1.0 | `api repos/:repo/commits/atomaton/issue-385/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.46.0/check-runs` 1 |
| `atomaton-github-mcp/list_pr_review_comments` | 1 | 1 | 1.0 | `api repos/:repo/pulls/:n/comments` 1 |
| `atomaton-files-mcp/read` | 880 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 273 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 199 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 80 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 58 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 32 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 27 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 11 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 7 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 6 | 0 | 0.0 |  |
| `atomaton-files-mcp/list@untrusted` | 6 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 4 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 4 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_large` | 2 | 0 | 0.0 |  |
| `atomaton-files-mcp/write` | 2 | 0 | 0.0 |  |
| `atomaton-github-mcp/get_issue_family` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly` | 1 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly_large` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 474 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 133 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 85 |
| Atomaton Runner | `api graphql` | 83 |
| Atomaton Runner | `run list` | 39 |
| Atomaton Runner | `pr view` | 21 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 11 |
| Atomaton Runner | `issue view` | 9 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 8 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 8 |
| Atomaton Runner | `workflow run` | 8 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 7 |
| Atomaton Runner | `pr list` | 7 |
| Atomaton Runner | `api rate_limit` | 6 |
| Atomaton Runner | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/collaborators` | 5 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 5 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 4 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 3 |
| Atomaton Runner | `api repos/:repo/compare/main...7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 3 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 2 |
| Atomaton Runner | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-394` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 2 |
| Atomaton Runner | `issue comment` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...7d81a31cb737a47cdd844b6bdd546965e600448d` | 1 |
| Atomaton Runner | `api repos/:repo/issues` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Runner | `label create` | 1 |
| Atomaton Runner | `pr create` | 1 |
| Atomaton Runner | `pr edit` | 1 |
| **Atomaton Validate PR** | (all) | 249 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 60 |
| Atomaton Validate PR | `run list` | 32 |
| Atomaton Validate PR | `pr view` | 19 |
| Atomaton Validate PR | `api graphql` | 18 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 16 |
| Atomaton Validate PR | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 15 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 14 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 13 |
| Atomaton Validate PR | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 12 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 11 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 11 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 8 |
| Atomaton Validate PR | `workflow run` | 7 |
| Atomaton Validate PR | `workflow view` | 5 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `issue comment` | 2 |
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
| **Atomaton Patrol** | (all) | 176 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 56 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 32 |
| Atomaton Patrol | `api graphql` | 27 |
| Atomaton Patrol | `api rate_limit` | 16 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 8 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 6 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 5 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 3 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 3 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 2 |
| Atomaton Patrol | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 1 |
| Atomaton Patrol | `pr view` | 1 |
| **Atomaton Check** | (all) | 66 |
| Atomaton Check | `api repos/:repo/issues/:n` | 15 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 15 |
| Atomaton Check | `api graphql` | 5 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 5 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 5 |
| Atomaton Check | `pr view` | 5 |
| Atomaton Check | `run list` | 5 |
| Atomaton Check | `workflow run` | 5 |
| Atomaton Check | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 3 |
| Atomaton Check | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 2 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 1148 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2027-01-01 16:00 | 11 | 194 | 10 | Atomaton Validate PR: 62, Atomaton Patrol: 79, Atomaton Update: 20, Atomaton Deploy Entry: 1, Atomaton New Release: 4, Atomaton Check: 10, Atomaton PR Closed: 14, Atomaton Deploy: 4 |
| 2027-01-01 17:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2027-01-01 18:00 | 3 | 57 | 0 | Atomaton New Release: 2, Atomaton Patrol: 55 |
| 2027-01-01 19:00 | 3 | 58 | 0 | Atomaton Patrol: 56, Atomaton New Release: 2 |
| 2027-01-01 20:00 | 25 | 1108 | 216 | Atomaton Entry: 181, Atomaton Patrol: 136, Atomaton New Release: 2, Atomaton Validate PR: 249, Atomaton Check: 66, Atomaton Runner: 474 |
| 2027-01-01 21:00 | 2 | 42 | 0 | Atomaton New Release: 2, Atomaton Patrol: 40 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2027-01-01 16:00 | 4925 / 5000 | 4987 / 5000 | 30 / 30 | 10 / 10 | 4968 / 5000 | 4955 / 5000 |
| 2027-01-01 17:00 | 4920 / 5000 | 4983 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 18:00 | 4988 / 5000 | 4996 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 19:00 | 4983 / 5000 | 4992 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 20:00 | 4882 / 5000 | 4940 / 5000 | 28 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-01 21:00 | 4863 / 5000 | 4944 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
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
| **53195911740#1** |  |  | 97 | 35 | 38 | -116 |
| 53195911740 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53195911740 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 21 |  |  |  |
| 53195911740 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53195911740 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53195911740 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53195911740 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 29 |  |  |  |
| 53195911740 | Atomaton Patrol / patrol | `api graphql` | 10 |  |  |  |
| 53195911740 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 8 |  |  |  |
| 53195911740 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 53195911740 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53195911740 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 53195911740 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53195911740 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53195911740 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53195911740 | Atomaton Patrol / patrol | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 1 |  |  |  |
| 53195911740 | Atomaton Patrol / patrol | `pr view` | 1 |  |  |  |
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
| **53194700656#1** |  |  | 199 | 43 | -54 | -41 |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 56 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api graphql` | 32 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 30 |  |  |  |
| 53194700656 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 53194700656 | Atomaton Runner / run | `pr view` | 11 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 5 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 5 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |  |  |
| 53194700656 | Atomaton Runner / run | `issue view` | 5 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/compare/main...7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f` | 3 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 3 |  |  |  |
| 53194700656 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 2 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 2 |  |  |  |
| 53194700656 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/issues` | 1 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53194700656 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 53194700656 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| **53196475411#1** |  |  | 13 | 0 |  |  |
| 53196475411 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53196475411 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53196475411 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53196475411 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53196475411 | Atomaton Check / signal-validation | `api graphql` | 1 |  |  |  |
| 53196475411 | Atomaton Check / signal-validation | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 1 |  |  |  |
| 53196475411 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53196475411 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53196475411 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53196475411 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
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
| **53197653548#1** |  |  | 13 | 0 |  |  |
| 53197653548 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53197653548 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53197653548 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53197653548 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53197653548 | Atomaton Check / signal-validation | `api graphql` | 1 |  |  |  |
| 53197653548 | Atomaton Check / signal-validation | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 1 |  |  |  |
| 53197653548 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53197653548 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53197653548 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53197653548 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53197833688#1** |  |  | 8 | 1 |  |  |
| 53197833688 | Atomaton Validate PR / validate | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 2 |  |  |  |
| 53197833688 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53197833688 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53197833688 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53197833688 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53197833688 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53197833688 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **53197874603#1** |  |  | 8 | 1 |  |  |
| 53197874603 | Atomaton Validate PR / validate | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 2 |  |  |  |
| 53197874603 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53197874603 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53197874603 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53197874603 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53197874603 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53197874603 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **53196452541#1** |  |  | 173 | 37 | 42 | 20 |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 49 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 37 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api graphql` | 24 |  |  |  |
| 53196452541 | Atomaton Runner / run | `run list` | 14 |  |  |  |
| 53196452541 | Atomaton Runner / run | `pr view` | 10 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 5 |  |  |  |
| 53196452541 | Atomaton Runner / run | `workflow run` | 4 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 3 |  |  |  |
| 53196452541 | Atomaton Runner / run | `issue view` | 3 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 2 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 53196452541 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` | 1 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/compare/main...7d81a31cb737a47cdd844b6bdd546965e600448d` | 1 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 53196452541 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 53196452541 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 53196452541 | Atomaton Runner / run | `pr edit` | 1 |  |  |  |
| **53198013541#1** |  |  | 43 | 10 |  |  |
| 53198013541 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 53198013541 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 53198013541 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 53198013541 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 53198013541 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 53198013541 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 53198013541 | Atomaton Validate PR / validate | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 2 |  |  |  |
| 53198013541 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53198013541 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53198013541 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53198013541 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 53198013541 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53198231212#1** |  |  | 9 | 1 |  |  |
| 53198231212 | Atomaton Validate PR / validate | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 2 |  |  |  |
| 53198231212 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53198231212 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53198231212 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53198231212 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53198231212 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 53198231212 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53198231212 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53198338101#1** |  |  | 13 | 0 |  |  |
| 53198338101 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53198338101 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53198338101 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53198338101 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53198338101 | Atomaton Check / signal-validation | `api graphql` | 1 |  |  |  |
| 53198338101 | Atomaton Check / signal-validation | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 1 |  |  |  |
| 53198338101 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53198338101 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53198338101 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53198338101 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53198626858#1** |  |  | 27 | 8 |  |  |
| 53198626858 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 53198626858 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 53198626858 | Atomaton Validate PR / validate | `api graphql` | 2 |  |  |  |
| 53198626858 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53198626858 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 53198626858 | Atomaton Validate PR / validate | `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` | 2 |  |  |  |
| 53198626858 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53198626858 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53198626858 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53198626858 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 53198626858 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **53199643051#1** |  |  | 2 | 0 |  |  |
| 53199643051 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53199643051 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53199770041#1** |  |  | 40 | 0 | 36 | 4 |
| 53199770041 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53199770041 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 34 |  |  |  |
| 53199770041 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53199770041 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53199770041 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
