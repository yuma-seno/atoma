# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2027-01-02.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 134 | 0.7% | 98 | 694 | 11 | 10.4 |
| Last 30 days | 682 | 2.2% | 89 | 1,714 | 9 | 8.4 |
| Last year | 731 | 2.9% | 92 | 1,714 | 10 | 8.4 |
| All time | 731 | 2.9% | 92 | 1,714 | 10 | 8.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 710 |
| `failed` | 17 |
| `stopped` | 4 |

## Last 7 days

47 sessions.

**Ran to an end without a report:** 13 of 46 sessions whose last run the core recorded as `completed` — 28.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**49,653,389 tokens** over 49 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**82.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 708,839 | 2,554,257 | 4,401,097 | 4,401,097 | 49,653,389 |
| messages per session | 89 | 138 | 171 | 171 | 4,105 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 23 | 48.9% |
| `engineer` | 19 | 40.4% |
| `atomaton` | 5 | 10.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 645 | 2 | 0 | 0.3% |
| `bash` | 238 | 12 | 5 | 5% |
| `grep` | 191 | 9 | 0 | 4.7% |
| `load_skill` | 103 | 1 | 0 | 1% |
| `edit` | 69 | 2 | 0 | 2.9% |
| `fetch` | 59 | 3 | 0 | 5.1% |
| `get_job_log` | 59 | 0 | 0 | 0% |
| `get_issue_comments` | 58 | 0 | 0 | 0% |
| `check_merge_readiness` | 57 | 0 | 0 | 0% |
| `commit_and_push` | 35 | 0 | 0 | 0% |
| `get_pr` | 33 | 0 | 0 | 0% |
| `get_workflow_run` | 29 | 0 | 0 | 0% |
| `get_pr_diff` | 18 | 0 | 0 | 0% |
| `get_pr_reviews` | 18 | 0 | 0 | 0% |
| `update_pr` | 16 | 0 | 0 | 0% |
| `get_issue` | 15 | 0 | 0 | 0% |
| `list` | 12 | 0 | 0 | 0% |
| `list_workflow_runs` | 12 | 0 | 0 | 0% |
| `get_branch` | 11 | 0 | 0 | 0% |
| `search_issues` | 11 | 0 | 1 | 0% |
| `create_pr` | 10 | 0 | 0 | 0% |
| `list_prs` | 9 | 0 | 0 | 0% |
| `hand_off_after_ci` | 8 | 0 | 0 | 0% |
| `glob` | 7 | 1 | 0 | 14.3% |
| `merge_pr` | 6 | 1 | 0 | 16.7% |
| `read_public_thread` | 6 | 0 | 0 | 0% |
| `request_close_issue` | 6 | 1 | 0 | 16.7% |
| `search_public_issues` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 2 | 0 | 66.7% |
| `search_code` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 1 | 0 | 50% |
| `delegate_large` | 2 | 0 | 0 | 0% |
| `get_issue_family` | 2 | 0 | 0 | 0% |
| `write` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `list_pr_review_comments` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 119 | 50% |
| `edit` | 44 | 18.5% |
| `open` | 41 | 17.2% |
| `search` | 23 | 9.7% |
| `verify` | 11 | 4.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 40 | 38.8% |
| `testing` | 29 | 28.2% |
| `object-design` | 21 | 20.4% |
| `invariant-shape` | 10 | 9.7% |
| `agent-prompt-surface` | 1 | 1% |
| `pipeline-setup` | 1 | 1% |
| `web-search` | 1 | 1% |

## Last 30 days

274 sessions.

**Ran to an end without a report:** 59 of 269 sessions whose last run the core recorded as `completed` — 21.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**419,787,123 tokens** over 326 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.4% of that prompt was served from cache**, over the 323 of 326 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 575,638 | 3,101,649 | 11,157,973 | 25,491,973 | 419,787,123 |
| messages per session | 75 | 220 | 519 | 632 | 27,339 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 106 | 38.7% |
| `engineer` | 87 | 31.8% |
| `atomaton` | 69 | 25.2% |
| `architect` | 7 | 2.6% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,519 | 112 | 96 | 2.5% |
| `read` | 2,960 | 28 | 17 | 0.9% |
| `grep` | 1,372 | 26 | 2 | 1.9% |
| `edit` | 1,012 | 46 | 0 | 4.5% |
| `fetch` | 366 | 41 | 0 | 11.2% |
| `load_skill` | 240 | 2 | 0 | 0.8% |
| `check_merge_readiness` | 230 | 0 | 0 | 0% |
| `get_issue_comments` | 211 | 0 | 0 | 0% |
| `commit_and_push` | 208 | 9 | 1 | 4.3% |
| `get_pr` | 186 | 0 | 2 | 0% |
| `get_check_runs` | 157 | 5 | 0 | 3.2% |
| `get_issue` | 144 | 0 | 0 | 0% |
| `create_pr` | 138 | 19 | 0 | 13.8% |
| `get_pr_diff` | 106 | 1 | 0 | 0.9% |
| `get_branch` | 93 | 0 | 0 | 0% |
| `list` | 91 | 0 | 0 | 0% |
| `merge_pr` | 80 | 2 | 0 | 2.5% |
| `get_pr_reviews` | 79 | 0 | 0 | 0% |
| `request_close_issue` | 74 | 7 | 0 | 9.5% |
| `glob` | 68 | 3 | 0 | 4.4% |
| `update_pr` | 66 | 1 | 0 | 1.5% |
| `get_job_log` | 64 | 0 | 0 | 0% |
| `write` | 48 | 0 | 0 | 0% |
| `search_issues` | 41 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `list_pr_review_comments` | 37 | 0 | 0 | 0% |
| `get_workflow_run` | 35 | 0 | 0 | 0% |
| `search_code` | 33 | 0 | 0 | 0% |
| `list_prs` | 31 | 0 | 2 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_large` | 18 | 0 | 0 | 0% |
| `read_public_thread` | 16 | 0 | 1 | 0% |
| `list_workflow_runs` | 15 | 0 | 0 | 0% |
| `create_root_issue` | 14 | 1 | 0 | 7.1% |
| `search_remote_code` | 14 | 4 | 0 | 28.6% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly` | 12 | 0 | 1 | 0% |
| `search_public_issues` | 11 | 0 | 0 | 0% |
| `hand_off_after_ci` | 8 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_issue_family` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,807 | 62.1% |
| `edit` | 639 | 14.1% |
| `search` | 566 | 12.5% |
| `open` | 277 | 6.1% |
| `verify` | 230 | 5.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 144 | 60% |
| `testing` | 44 | 18.3% |
| `object-design` | 27 | 11.3% |
| `invariant-shape` | 10 | 4.2% |
| `web-search` | 10 | 4.2% |
| `pipeline-setup` | 3 | 1.3% |
| `agent-prompt-surface` | 1 | 0.4% |
| `vector-design` | 1 | 0.4% |

## Last year

300 sessions.

**Ran to an end without a report:** 65 of 294 sessions whose last run the core recorded as `completed` — 22.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**441,546,292 tokens** over 351 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.3% of that prompt was served from cache**, over the 348 of 351 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 596,583 | 2,945,397 | 11,157,973 | 25,491,973 | 441,546,292 |
| messages per session | 75 | 220 | 519 | 632 | 29,780 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 119 | 39.7% |
| `engineer` | 96 | 32% |
| `atomaton` | 73 | 24.3% |
| `architect` | 7 | 2.3% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 5,069 | 125 | 101 | 2.5% |
| `read` | 3,217 | 29 | 17 | 0.9% |
| `grep` | 1,520 | 27 | 2 | 1.8% |
| `edit` | 1,086 | 47 | 0 | 4.3% |
| `fetch` | 402 | 41 | 0 | 10.2% |
| `load_skill` | 253 | 2 | 0 | 0.8% |
| `check_merge_readiness` | 247 | 0 | 0 | 0% |
| `get_issue_comments` | 223 | 0 | 0 | 0% |
| `commit_and_push` | 222 | 9 | 1 | 4.1% |
| `get_pr` | 212 | 0 | 2 | 0% |
| `get_check_runs` | 178 | 5 | 0 | 2.8% |
| `get_issue` | 152 | 0 | 0 | 0% |
| `create_pr` | 150 | 22 | 0 | 14.7% |
| `get_pr_diff` | 119 | 4 | 0 | 3.4% |
| `list` | 115 | 1 | 0 | 0.9% |
| `get_branch` | 98 | 0 | 0 | 0% |
| `get_pr_reviews` | 93 | 0 | 0 | 0% |
| `glob` | 92 | 3 | 0 | 3.3% |
| `merge_pr` | 83 | 2 | 0 | 2.4% |
| `request_close_issue` | 82 | 7 | 0 | 8.5% |
| `update_pr` | 67 | 1 | 0 | 1.5% |
| `get_job_log` | 64 | 0 | 0 | 0% |
| `write` | 55 | 0 | 0 | 0% |
| `list_pr_review_comments` | 49 | 0 | 0 | 0% |
| `search_code` | 43 | 0 | 0 | 0% |
| `search_issues` | 42 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `get_workflow_run` | 35 | 0 | 0 | 0% |
| `list_prs` | 34 | 0 | 2 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `create_root_issue` | 19 | 1 | 0 | 5.3% |
| `delegate_readonly` | 19 | 0 | 1 | 0% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_large` | 18 | 0 | 0 | 0% |
| `read_public_thread` | 16 | 0 | 1 | 0% |
| `list_workflow_runs` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 14 | 4 | 0 | 28.6% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `search_public_issues` | 11 | 0 | 0 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `hand_off_after_ci` | 8 | 0 | 0 | 0% |
| `list_issues` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_issue_family` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,145 | 62% |
| `edit` | 679 | 13.4% |
| `search` | 641 | 12.6% |
| `open` | 361 | 7.1% |
| `verify` | 243 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 152 | 60.1% |
| `testing` | 44 | 17.4% |
| `object-design` | 27 | 10.7% |
| `invariant-shape` | 10 | 4% |
| `web-search` | 10 | 4% |
| `pipeline-setup` | 3 | 1.2% |
| `environment` | 2 | 0.8% |
| `writing/japanese` | 2 | 0.8% |
| `agent-prompt-surface` | 1 | 0.4% |
| `delivery/pipeline-setup` | 1 | 0.4% |
| `vector-design` | 1 | 0.4% |

## All time

335 sessions.

**Ran to an end without a report:** 65 of 294 sessions whose last run the core recorded as `completed` — 22.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 35 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**441,546,292 tokens** over 351 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.3% of that prompt was served from cache**, over the 348 of 351 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 596,583 | 2,945,397 | 11,157,973 | 25,491,973 | 441,546,292 |
| messages per session | 67 | 208 | 353 | 632 | 29,928 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 140 | 41.8% |
| `engineer` | 107 | 31.9% |
| `atomaton` | 76 | 22.7% |
| `architect` | 7 | 2.1% |
| `antigravity-engineer` | 2 | 0.6% |
| `antigravity-test` | 2 | 0.6% |
| `designer` | 1 | 0.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 5,069 | 125 | 101 | 2.5% |
| `read` | 3,217 | 29 | 17 | 0.9% |
| `grep` | 1,520 | 27 | 2 | 1.8% |
| `edit` | 1,086 | 47 | 0 | 4.3% |
| `fetch` | 402 | 41 | 0 | 10.2% |
| `load_skill` | 253 | 2 | 0 | 0.8% |
| `check_merge_readiness` | 247 | 0 | 0 | 0% |
| `get_issue_comments` | 223 | 0 | 0 | 0% |
| `commit_and_push` | 222 | 9 | 1 | 4.1% |
| `get_pr` | 212 | 0 | 2 | 0% |
| `get_check_runs` | 178 | 5 | 0 | 2.8% |
| `get_issue` | 152 | 0 | 0 | 0% |
| `create_pr` | 150 | 22 | 0 | 14.7% |
| `get_pr_diff` | 119 | 4 | 0 | 3.4% |
| `list` | 115 | 1 | 0 | 0.9% |
| `get_branch` | 98 | 0 | 0 | 0% |
| `get_pr_reviews` | 93 | 0 | 0 | 0% |
| `glob` | 92 | 3 | 0 | 3.3% |
| `merge_pr` | 83 | 2 | 0 | 2.4% |
| `request_close_issue` | 82 | 7 | 0 | 8.5% |
| `update_pr` | 67 | 1 | 0 | 1.5% |
| `get_job_log` | 64 | 0 | 0 | 0% |
| `write` | 55 | 0 | 0 | 0% |
| `list_pr_review_comments` | 49 | 0 | 0 | 0% |
| `search_code` | 43 | 0 | 0 | 0% |
| `search_issues` | 42 | 0 | 2 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `get_workflow_run` | 35 | 0 | 0 | 0% |
| `list_prs` | 34 | 0 | 2 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `create_root_issue` | 19 | 1 | 0 | 5.3% |
| `delegate_readonly` | 19 | 0 | 1 | 0% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_large` | 18 | 0 | 0 | 0% |
| `read_public_thread` | 16 | 0 | 1 | 0% |
| `list_workflow_runs` | 15 | 0 | 0 | 0% |
| `search_remote_code` | 14 | 4 | 0 | 28.6% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `search_public_issues` | 11 | 0 | 0 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `hand_off_after_ci` | 8 | 0 | 0 | 0% |
| `list_issues` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_issue_family` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,145 | 62% |
| `edit` | 679 | 13.4% |
| `search` | 641 | 12.6% |
| `open` | 361 | 7.1% |
| `verify` | 243 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 152 | 60.1% |
| `testing` | 44 | 17.4% |
| `object-design` | 27 | 10.7% |
| `invariant-shape` | 10 | 4% |
| `web-search` | 10 | 4% |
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
| `atomaton-github-mcp/check_merge_readiness` | 56 | 504 | 9.0 | `api repos/:repo/pulls/:n/files` 60, `pr view` 60, `api repos/:repo/actions/runs` 56, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 56, `api repos/:repo/issues/:n/comments` 56, `api repos/:repo/rules/branches/main` 56, `api graphql` 39, `api repos/:repo/collaborators/yuma-seno/permission` 9, `api repos/:repo/commits/7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8/check-runs` 4, `api repos/:repo/commits/b34f84d7ae26f0a576c281d5db6e48ec866e6635/check-runs` 4, `api repos/:repo/commits/c6ac53fbb53db7ee2d471df7f684081fc5b2e451/check-runs` 4, `api repos/:repo/compare/main...7f79ff1131b954a8fb4e87f54fa8bd9eef31e3c8` 4, `api repos/:repo/compare/main...b34f84d7ae26f0a576c281d5db6e48ec866e6635` 4, `api repos/:repo/compare/main...c6ac53fbb53db7ee2d471df7f684081fc5b2e451` 4, `api repos/:repo/commits/1d8d0572c6757df3649b1ca13b53f6b194a63e0a/check-runs` 3, `api repos/:repo/commits/2c32e4f0efb3049449c81e39074a5f7e82f2f2a6/check-runs` 3, `api repos/:repo/commits/2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049/check-runs` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 3, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 3, `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/check-runs` 3, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 3, `api repos/:repo/compare/main...1d8d0572c6757df3649b1ca13b53f6b194a63e0a` 3, `api repos/:repo/compare/main...2c32e4f0efb3049449c81e39074a5f7e82f2f2a6` 3, `api repos/:repo/compare/main...2ef8f08e2b5e9008e4e8b229c1a220e8eb6f7049` 3, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 3, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 3, `api repos/:repo/compare/main...c7aa0c98363e4967608551afbea4e6b6781c9466` 3, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 3, `api repos/:repo/commits/4e9540a4b0dd2876fc5cd14a4fb9869c3d5fb22c/check-runs` 2, `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` 2, `api repos/:repo/commits/c924d3f5883da3c2968d208b7f18bbd506b1045c/check-runs` 2, `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` 2, `api repos/:repo/compare/main...4e9540a4b0dd2876fc5cd14a4fb9869c3d5fb22c` 2, `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` 2, `api repos/:repo/compare/main...c924d3f5883da3c2968d208b7f18bbd506b1045c` 2, `api repos/:repo/compare/main...f32f8e6afc410e9366ee0658a9ec1287fbe98766` 2, `api repos/:repo/commits/1364253dfd3ca6181043e5f20e9bc295d3f782f9/check-runs` 1, `api repos/:repo/commits/29c4b88f4b5dc4dc207515acf07d9b357f881466/check-runs` 1, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` 1, `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` 1, `api repos/:repo/commits/618b3fdeebb060ee931576e5a7347cb452d2fad1/check-runs` 1, `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` 1, `api repos/:repo/commits/7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f/check-runs` 1, `api repos/:repo/commits/7d81a31cb737a47cdd844b6bdd546965e600448d/check-runs` 1, `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` 1, `api repos/:repo/commits/977f7acbacbf177a0550be742b25db2799bb495f/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/d930ed5b45612cff499acaf98209a6dca9e28787/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...1364253dfd3ca6181043e5f20e9bc295d3f782f9` 1, `api repos/:repo/compare/main...29c4b88f4b5dc4dc207515acf07d9b357f881466` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb` 1, `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` 1, `api repos/:repo/compare/main...618b3fdeebb060ee931576e5a7347cb452d2fad1` 1, `api repos/:repo/compare/main...6359a19560ad886a1571db48b6f27726b2a27c33` 1, `api repos/:repo/compare/main...7252d4264ebe93ee9294a6f6dedcabeb3beb0c6f` 1, `api repos/:repo/compare/main...7d81a31cb737a47cdd844b6bdd546965e600448d` 1, `api repos/:repo/compare/main...8753a97700bedd4249734fce2c8d14d7b97c16d5` 1, `api repos/:repo/compare/main...977f7acbacbf177a0550be742b25db2799bb495f` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...d930ed5b45612cff499acaf98209a6dca9e28787` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/commit_and_push` | 27 | 296 | 11.0 | `api repos/:repo/issues/:n` 84, `api repos/:repo/issues/:n/comments` 78, `api graphql` 30, `pr list` 27, `api repos/:repo/pulls/:n/files` 22, `run list` 20, `workflow run` 20, `api repos/:repo/actions/runs/:n/jobs` 6, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-394` 1 |
| `atomaton-github-mcp/get_issue_comments` | 59 | 195 | 3.3 | `api graphql` 136, `issue view` 59 |
| `atomaton-github-mcp/merge_pr` | 6 | 153 | 25.5 | `api repos/:repo/issues/:n/comments` 39, `api graphql` 24, `api repos/:repo/issues/:n` 22, `workflow run` 10, `api repos/:repo/actions/runs` 5, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 5, `api repos/:repo/pulls` 5, `api repos/:repo/pulls/:n/files` 5, `api repos/:repo/rules/branches/main` 5, `pr merge` 5, `pr view` 5, `workflow view` 5, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 1, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 1, `api repos/:repo/commits/977f7acbacbf177a0550be742b25db2799bb495f/check-runs` 1, `api repos/:repo/commits/c6ac53fbb53db7ee2d471df7f684081fc5b2e451/check-runs` 1, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 1, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 1, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 1, `api repos/:repo/compare/main...977f7acbacbf177a0550be742b25db2799bb495f` 1, `api repos/:repo/compare/main...c6ac53fbb53db7ee2d471df7f684081fc5b2e451` 1, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 1, `api repos/:repo/git/refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/refs/heads/atomaton/issue-394` 1 |
| `atomaton-github-mcp/update_pr` | 13 | 116 | 8.9 | `api repos/:repo/issues/:n` 39, `api repos/:repo/issues/:n/comments` 30, `api repos/:repo/collaborators` 13, `pr edit` 13, `pr view` 13, `api graphql` 8 |
| `atomaton-github-mcp/create_pr` | 6 | 106 | 17.7 | `api repos/:repo/issues/:n/comments` 27, `api graphql` 18, `api repos/:repo/issues/:n` 18, `api repos/:repo/collaborators` 6, `api repos/:repo/issues/comments/:n` 6, `api repos/:repo/pulls/:n/files` 6, `issue comment` 6, `pr create` 6, `run list` 6, `workflow run` 6, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-search-mcp/search_issues` | 13 | 103 | 7.9 | `api repos/:repo/issues/:n/comments` 51, `api repos/:repo/issues` 25, `api repos/:repo/issues/:n` 16, `api graphql` 8, `api rate_limit` 3 |
| `atomaton-github-mcp/get_issue` | 18 | 72 | 4.0 | `api graphql` 54, `issue view` 18 |
| `atomaton-github-mcp/get_workflow_run` | 27 | 54 | 2.0 | `api repos/:repo/actions/runs/:n` 27, `api repos/:repo/actions/runs/:n/jobs` 27 |
| `atomaton-github-mcp/request_close_issue` | 6 | 48 | 8.0 | `api graphql` 15, `api repos/:repo/issues/:n` 13, `issue view` 6, `issue comment` 5, `api repos/:repo/issues/:n/comments` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-394` 1 |
| `atomaton-github-mcp/hand_off_after_ci` | 7 | 47 | 6.7 | `api repos/:repo/issues/:n` 18, `api repos/:repo/issues/:n/comments` 11, `issue comment` 7, `pr view` 7, `api graphql` 4 |
| `atomaton-github-mcp/get_job_log` | 45 | 45 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 45 |
| `atomaton-github-mcp/get_pr` | 38 | 38 | 1.0 | `pr view` 38 |
| `atomaton-github-public-mcp/read_public_thread` | 17 | 38 | 2.2 | `api repos/:repo/issues/:n` 17, `api repos/:repo/issues/:n/comments` 17, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/create_root_issue` | 2 | 31 | 15.5 | `api repos/:repo/issues/:n/comments` 8, `api repos/:repo/issues/:n` 7, `api graphql` 5, `api repos/:repo/collaborators` 2, `issue comment` 2, `issue list` 2, `api repos/:repo/issues/:n/labels` 1, `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` 1, `issue create` 1, `label create` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_diff` | 25 | 25 | 1.0 | `api repos/:repo/pulls/:n` 25 |
| `atomaton-github-mcp/get_pr_reviews` | 22 | 22 | 1.0 | `pr view` 22 |
| `atomaton-github-public-mcp/search_public_issues` | 10 | 20 | 2.0 | `api rate_limit` 10, `api search/issues` 10 |
| `atomaton-github-mcp/merge_base_into_branch` | 3 | 15 | 5.0 | `api graphql` 5, `api repos/:repo/issues/:n/comments` 2, `pr list` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n` 1, `api repos/:repo/pulls/:n/files` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 12 | 12 | 1.0 | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 8, `api repos/:repo/actions/runs` 4 |
| `atomaton-github-mcp/list_prs` | 6 | 12 | 2.0 | `api graphql` 6, `pr list` 6 |
| `atomaton-github-mcp/get_branch` | 9 | 9 | 1.0 | `api repos/:repo/branches/atomaton/issue-385` 6, `api repos/:repo/branches/atomaton/issue-394` 2, `api repos/:repo/branches/atomaton/issue-386` 1 |
| `atomaton-github-mcp/search_remote_code` | 1 | 7 | 7.0 | `api rate_limit` 4, `search code` 3 |
| `atomaton-github-mcp/get_check_runs` | 3 | 3 | 1.0 | `api repos/:repo/commits/977f7acbacbf177a0550be742b25db2799bb495f/check-runs` 1, `api repos/:repo/commits/atomaton/issue-385/check-runs` 1, `api repos/:repo/commits/atomaton/update-v0.46.0/check-runs` 1 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/list_pr_review_comments` | 2 | 2 | 1.0 | `api repos/:repo/pulls/:n/comments` 2 |
| `atomaton-files-mcp/read` | 990 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 282 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 224 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 87 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 58 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 54 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 32 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 11 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/list` | 7 | 0 | 0.0 |  |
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
| **Atomaton Validate PR** | (all) | 133 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 24 |
| Atomaton Validate PR | `release download` | 23 |
| Atomaton Validate PR | `pr view` | 16 |
| Atomaton Validate PR | `run list` | 8 |
| Atomaton Validate PR | `api repos/:repo/commits/df86d150c75f180af4ca93b0d9cc7d4445f48237/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 6 |
| Atomaton Validate PR | `api repos/:repo/compare/aa710d18c8e4de30308ea0a4d9f965b212223bc2...df86d150c75f180af4ca93b0d9cc7d4445f48237` | 5 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 5 |
| Atomaton Validate PR | `issue list` | 5 |
| Atomaton Validate PR | `api graphql` | 4 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/dc6dc01327c4ac0082487bbc55ec23a6451606ad/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/compare/aa710d18c8e4de30308ea0a4d9f965b212223bc2...dc6dc01327c4ac0082487bbc55ec23a6451606ad` | 4 |
| Atomaton Validate PR | `workflow run` | 4 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `workflow view` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/dc6dc01327c4ac0082487bbc55ec23a6451606ad/statuses` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/df86d150c75f180af4ca93b0d9cc7d4445f48237/statuses` | 1 |
| **Atomaton Runner** | (all) | 110 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 27 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 24 |
| Atomaton Runner | `run list` | 12 |
| Atomaton Runner | `pr view` | 9 |
| Atomaton Runner | `api graphql` | 5 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 5 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 3 |
| Atomaton Runner | `api rate_limit` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Runner | `api repos/:repo/commits/df86d150c75f180af4ca93b0d9cc7d4445f48237/check-runs` | 2 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 2 |
| Atomaton Runner | `workflow run` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 1 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Runner | `api repos/:repo/collaborators` | 1 |
| Atomaton Runner | `api repos/:repo/commits/dc6dc01327c4ac0082487bbc55ec23a6451606ad/check-runs` | 1 |
| Atomaton Runner | `api repos/:repo/compare/main...df86d150c75f180af4ca93b0d9cc7d4445f48237` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 1 |
| Atomaton Runner | `issue comment` | 1 |
| Atomaton Runner | `issue view` | 1 |
| Atomaton Runner | `label create` | 1 |
| Atomaton Runner | `pr list` | 1 |
| **Atomaton Patrol** | (all) | 91 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 48 |
| Atomaton Patrol | `api graphql` | 17 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Update** | (all) | 22 |
| Atomaton Update | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Update | `pr list` | 3 |
| Atomaton Update | `api repos/:repo/issues/:n` | 2 |
| Atomaton Update | `release download` | 2 |
| Atomaton Update | `api rate_limit` | 1 |
| Atomaton Update | `api repos/:repo` | 1 |
| Atomaton Update | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |
| Atomaton Update | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Update | `api repos/:repo/releases/latest` | 1 |
| Atomaton Update | `issue comment` | 1 |
| Atomaton Update | `issue list` | 1 |
| Atomaton Update | `pr create` | 1 |
| Atomaton Update | `pr view` | 1 |
| Atomaton Update | `run list` | 1 |
| Atomaton Update | `workflow run` | 1 |
| **Atomaton Check** | (all) | 12 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 2 |
| Atomaton Check | `api repos/:repo/issues/:n` | 2 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Check | `api repos/:repo/commits/dc6dc01327c4ac0082487bbc55ec23a6451606ad/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Check | `pr view` | 1 |
| Atomaton Check | `run list` | 1 |
| Atomaton Check | `workflow run` | 1 |
| **Atomaton New Release** | (all) | 6 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 2 |
| Atomaton New Release | `api rate_limit` | 1 |
| Atomaton New Release | `issue list` | 1 |
| Atomaton New Release | `pr list` | 1 |
| Atomaton New Release | `workflow run` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 374 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2027-01-01 22:00 | 7 | 201 | 14 | Atomaton Validate PR: 40, Atomaton PR Closed: 14, Atomaton New Release: 2, Atomaton Deploy: 4, Atomaton Deploy Entry: 1, Atomaton Patrol: 140 |
| 2027-01-01 23:00 | 8 | 143 | 13 | Atomaton New Release: 2, Atomaton Patrol: 96, Atomaton Deploy Entry: 0, Atomaton Validate PR: 28, Atomaton Check: 10, Atomaton PR Entry: 7 |
| 2027-01-02 00:00 | 22 | 317 | 21 | Atomaton Validate PR: 90, Atomaton PR Closed: 14, Atomaton Patrol: 138, Atomaton Deploy: 11, Atomaton Check: 28, Atomaton Deploy Entry: 1, Atomaton New Release: 6, Atomaton PR Entry: 7, Atomaton Update: 22 |
| 2027-01-02 01:00 | 15 | 232 | 20 | Atomaton Validate PR: 64, Atomaton PR Closed: 28, Atomaton New Release: 2, Atomaton Deploy Entry: 2, Atomaton Deploy: 8, Atomaton Patrol: 112, Atomaton Check: 9, Atomaton PR Entry: 7 |
| 2027-01-02 02:00 | 11 | 171 | 10 | Atomaton New Release: 2, Atomaton Patrol: 92, Atomaton PR Closed: 14, Atomaton Deploy Entry: 1, Atomaton Deploy: 11, Atomaton Validate PR: 42, Atomaton Check: 9 |
| 2027-01-02 03:00 | 14 | 374 | 52 | Atomaton Patrol: 91, Atomaton New Release: 6, Atomaton Validate PR: 133, Atomaton Check: 12, Atomaton Runner: 110, Atomaton Update: 22, Atomaton Deploy Entry: 0 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2027-01-01 22:00 | 4831 / 5000 | 4933 / 5000 | 30 / 30 | 10 / 10 | 4925 / 5000 | 4876 / 5000 |
| 2027-01-01 23:00 | 4982 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-02 00:00 | 4902 / 5000 | 4986 / 5000 | 30 / 30 | 10 / 10 | 4962 / 5000 | 4964 / 5000 |
| 2027-01-02 01:00 | 4968 / 5000 | 4962 / 5000 | 30 / 30 | 10 / 10 | 4944 / 5000 | 4944 / 5000 |
| 2027-01-02 02:00 | 4964 / 5000 | 4986 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2027-01-02 03:00 | 4832 / 5000 | 4957 / 5000 | 30 / 30 | 10 / 10 | 4789 / 5000 | 4905 / 5000 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **53236583012#1** |  |  | 21 | 0 | 10 | 4 |
| 53236583012 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53236583012 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53236583012 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53236583012 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53236583012 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53236583012 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 3 |  |  |  |
| 53236583012 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53236583012 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53236583012 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53236583012 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53236625304#1** |  |  | 10 | 1 |  |  |
| 53236625304 | Atomaton Validate PR / validate | `api repos/:repo/commits/f39566fced43dd302300f6138f927aa93567fbc3/check-runs` | 2 |  |  |  |
| 53236625304 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53236625304 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53236625304 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53236625304 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53236625304 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 53236625304 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 53236625304 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53236625304 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53236734099#1** |  |  | 9 | 0 |  |  |
| 53236734099 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53236734099 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53236734099 | Atomaton Check / signal-validation | `api repos/:repo/commits/f39566fced43dd302300f6138f927aa93567fbc3/check-runs` | 1 |  |  |  |
| 53236734099 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53236734099 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53236734099 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53236734099 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53236734099 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53237056310#1** |  |  | 32 | 5 |  |  |
| 53237056310 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 4 |  |  |  |
| 53237056310 | Atomaton Validate PR / validate | `api repos/:repo/commits/f39566fced43dd302300f6138f927aa93567fbc3/check-runs` | 2 |  |  |  |
| 53237056310 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53237056310 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53237056310 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / validate | `api repos/:repo/commits/f39566fced43dd302300f6138f927aa93567fbc3/statuses` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `pr view` | 2 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/f39566fced43dd302300f6138f927aa93567fbc3/check-runs` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/f39566fced43dd302300f6138f927aa93567fbc3/statuses` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...f39566fced43dd302300f6138f927aa93567fbc3` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `workflow run` | 1 |  |  |  |
| 53237056310 | Atomaton Validate PR / auto-merge | `workflow view` | 1 |  |  |  |
| **53237187071#1** |  |  | 4 | 0 |  |  |
| 53237187071 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 53237187071 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53237187071 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 53237187071 | Atomaton Deploy / dispatch-new-tags | `workflow run` | 1 |  |  |  |
| **53237282608#1** |  |  | 3 | 0 |  |  |
| 53237282608 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/main...aa710d18c8e4de30308ea0a4d9f965b212223bc2` | 1 |  |  |  |
| 53237282608 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 53237282608 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **53239977475#1** |  |  | 2 | 0 |  |  |
| 53239977475 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53239977475 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **53240121086#1** |  |  | 58 | 0 | 48 | 12 |
| 53240121086 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53240121086 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 53240121086 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 53240121086 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 53240121086 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53240121086 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 23 |  |  |  |
| 53240121086 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53240121086 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53240121086 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53240121086 | Atomaton Patrol / dashboard | `api graphql` | 17 |  |  |  |
| 53240121086 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53241525957#1** |  |  | 4 | 0 |  |  |
| 53241525957 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 53241525957 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53241525957 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 53241525957 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **53241541163#1** |  |  | 22 | 1 |  |  |
| 53241541163 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 53241541163 | Atomaton Update / update | `pr list` | 3 |  |  |  |
| 53241541163 | Atomaton Update / update | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53241541163 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 53241541163 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 53241541163 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 53241541163 | Atomaton Update / update | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53241541163 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 53241541163 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53241541163 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 53241541163 | Atomaton Update / update | `issue comment` | 1 |  |  |  |
| 53241541163 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 53241541163 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 53241541163 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 53241541163 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 53241541163 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **53241573123#1** |  |  | 0 | 0 |  |  |
| **53241584010#1** |  |  | 19 | 1 |  |  |
| 53241584010 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53241584010 | Atomaton Validate PR / machinery | `api repos/:repo/compare/aa710d18c8e4de30308ea0a4d9f965b212223bc2...dc6dc01327c4ac0082487bbc55ec23a6451606ad` | 1 |  |  |  |
| 53241584010 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53241584010 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53241584010 | Atomaton Validate PR / validate | `api repos/:repo/commits/dc6dc01327c4ac0082487bbc55ec23a6451606ad/check-runs` | 2 |  |  |  |
| 53241584010 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53241584010 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53241584010 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53241584010 | Atomaton Validate PR / validate | `api repos/:repo/compare/aa710d18c8e4de30308ea0a4d9f965b212223bc2...dc6dc01327c4ac0082487bbc55ec23a6451606ad` | 1 |  |  |  |
| 53241584010 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53241584010 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53241584010 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53241584010 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53241584010 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53241714079#1** |  |  | 11 | 1 |  |  |
| 53241714079 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 53241714079 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 53241714079 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 53241714079 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53241714079 | Atomaton Check / signal-validation | `api repos/:repo/commits/dc6dc01327c4ac0082487bbc55ec23a6451606ad/check-runs` | 1 |  |  |  |
| 53241714079 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 53241714079 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 53241714079 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 53241714079 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **53242005323#1** |  |  | 33 | 8 |  |  |
| 53242005323 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53242005323 | Atomaton Validate PR / machinery | `api repos/:repo/compare/aa710d18c8e4de30308ea0a4d9f965b212223bc2...dc6dc01327c4ac0082487bbc55ec23a6451606ad` | 1 |  |  |  |
| 53242005323 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 10 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `api repos/:repo/commits/dc6dc01327c4ac0082487bbc55ec23a6451606ad/check-runs` | 2 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `api repos/:repo/commits/dc6dc01327c4ac0082487bbc55ec23a6451606ad/statuses` | 1 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `api repos/:repo/compare/aa710d18c8e4de30308ea0a4d9f965b212223bc2...dc6dc01327c4ac0082487bbc55ec23a6451606ad` | 1 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53242005323 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **53242429796#1** |  |  | 19 | 1 |  |  |
| 53242429796 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53242429796 | Atomaton Validate PR / machinery | `api repos/:repo/compare/aa710d18c8e4de30308ea0a4d9f965b212223bc2...df86d150c75f180af4ca93b0d9cc7d4445f48237` | 1 |  |  |  |
| 53242429796 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53242429796 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53242429796 | Atomaton Validate PR / validate | `api repos/:repo/commits/df86d150c75f180af4ca93b0d9cc7d4445f48237/check-runs` | 2 |  |  |  |
| 53242429796 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53242429796 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53242429796 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 53242429796 | Atomaton Validate PR / validate | `api repos/:repo/compare/aa710d18c8e4de30308ea0a4d9f965b212223bc2...df86d150c75f180af4ca93b0d9cc7d4445f48237` | 1 |  |  |  |
| 53242429796 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53242429796 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53242429796 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53242429796 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 53242429796 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **53242525101#1** |  |  | 1 | 0 |  |  |
| 53242525101 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| **53242149445#1** |  |  | 110 | 26 | 44 | 12 |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 27 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 24 |  |  |  |
| 53242149445 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 53242149445 | Atomaton Runner / run | `pr view` | 9 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api graphql` | 5 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 5 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 3 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/commits/df86d150c75f180af4ca93b0d9cc7d4445f48237/check-runs` | 2 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 53242149445 | Atomaton Runner / run | `workflow run` | 2 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/commits/dc6dc01327c4ac0082487bbc55ec23a6451606ad/check-runs` | 1 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/compare/main...df86d150c75f180af4ca93b0d9cc7d4445f48237` | 1 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 53242149445 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 53242149445 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 53242149445 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 53242149445 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 53242149445 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **53242537155#1** |  |  | 18 | 1 |  |  |
| 53242537155 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 53242537155 | Atomaton Validate PR / machinery | `api repos/:repo/compare/aa710d18c8e4de30308ea0a4d9f965b212223bc2...df86d150c75f180af4ca93b0d9cc7d4445f48237` | 1 |  |  |  |
| 53242537155 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 53242537155 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53242537155 | Atomaton Validate PR / validate | `api repos/:repo/commits/df86d150c75f180af4ca93b0d9cc7d4445f48237/check-runs` | 2 |  |  |  |
| 53242537155 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 53242537155 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53242537155 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 53242537155 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53242537155 | Atomaton Validate PR / validate | `api repos/:repo/compare/aa710d18c8e4de30308ea0a4d9f965b212223bc2...df86d150c75f180af4ca93b0d9cc7d4445f48237` | 1 |  |  |  |
| 53242537155 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 53242537155 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53242537155 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| **53242871376#1** |  |  | 33 | 0 | 27 | 3 |
| 53242871376 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 53242871376 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 25 |  |  |  |
| 53242871376 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 53242871376 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 53242871376 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 53242871376 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **53242900150#1** |  |  | 44 | 13 |  |  |
| 53242900150 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 11 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `api graphql` | 4 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `api repos/:repo/commits/df86d150c75f180af4ca93b0d9cc7d4445f48237/check-runs` | 2 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `api repos/:repo/commits/df86d150c75f180af4ca93b0d9cc7d4445f48237/statuses` | 1 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `api repos/:repo/compare/aa710d18c8e4de30308ea0a4d9f965b212223bc2...df86d150c75f180af4ca93b0d9cc7d4445f48237` | 1 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 53242900150 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
