# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 41 | 0% | 71 | 505 | 7 | 8.9 |
| Last 30 days | 592 | 2.4% | 83 | 1,714 | 9 | 8.0 |
| Last year | 630 | 3.2% | 85 | 1,714 | 9 | 8.0 |
| All time | 630 | 3.2% | 85 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 610 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

22 sessions.

**Ran to an end without a report:** 5 of 22 sessions whose last run the core recorded as `completed` — 22.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**14,092,286 tokens** over 28 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**85.2% of that prompt was served from cache**, over the 27 of 28 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 364,725 | 1,213,956 | 1,740,821 | 1,740,821 | 14,092,286 |
| messages per session | 61 | 102 | 131 | 131 | 1,435 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 10 | 45.5% |
| `engineer` | 7 | 31.8% |
| `atomaton` | 5 | 22.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 166 | 2 | 0 | 1.2% |
| `bash` | 131 | 7 | 3 | 5.3% |
| `grep` | 72 | 4 | 1 | 5.6% |
| `load_skill` | 39 | 1 | 0 | 2.6% |
| `fetch` | 32 | 2 | 0 | 6.3% |
| `check_merge_readiness` | 24 | 0 | 0 | 0% |
| `get_issue_comments` | 22 | 0 | 0 | 0% |
| `commit_and_push` | 12 | 0 | 0 | 0% |
| `get_pr` | 12 | 0 | 0 | 0% |
| `get_issue` | 10 | 0 | 0 | 0% |
| `get_pr_diff` | 8 | 0 | 0 | 0% |
| `edit` | 7 | 1 | 0 | 14.3% |
| `get_workflow_run` | 7 | 0 | 0 | 0% |
| `create_pr` | 6 | 0 | 0 | 0% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `read_public_thread` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 1 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `glob` | 4 | 1 | 0 | 25% |
| `merge_pr` | 4 | 1 | 0 | 25% |
| `request_close_issue` | 4 | 1 | 0 | 25% |
| `update_pr` | 4 | 0 | 0 | 0% |
| `get_job_log` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 3 | 2 | 0 | 66.7% |
| `search_code` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 1 | 0 | 50% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `get_branch` | 1 | 0 | 0 | 0% |
| `get_issue_family` | 1 | 0 | 0 | 0% |
| `write` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 61 | 46.6% |
| `open` | 28 | 21.4% |
| `edit` | 18 | 13.7% |
| `search` | 15 | 11.5% |
| `verify` | 9 | 6.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 20 | 51.3% |
| `testing` | 12 | 30.8% |
| `object-design` | 6 | 15.4% |
| `pipeline-setup` | 1 | 2.6% |

## Last 30 days

252 sessions.

**Ran to an end without a report:** 51 of 248 sessions whose last run the core recorded as `completed` — 20.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**388,881,148 tokens** over 308 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.4% of that prompt was served from cache**, over the 305 of 308 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 553,139 | 3,101,649 | 11,157,973 | 25,491,973 | 388,881,148 |
| messages per session | 70 | 224 | 519 | 632 | 24,833 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 95 | 37.7% |
| `engineer` | 77 | 30.6% |
| `atomaton` | 68 | 27% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,453 | 108 | 94 | 2.4% |
| `read` | 2,488 | 28 | 17 | 1.1% |
| `grep` | 1,275 | 21 | 2 | 1.6% |
| `edit` | 952 | 45 | 0 | 4.7% |
| `fetch` | 346 | 39 | 0 | 11.3% |
| `check_merge_readiness` | 200 | 0 | 0 | 0% |
| `commit_and_push` | 187 | 9 | 1 | 4.8% |
| `get_issue_comments` | 177 | 0 | 0 | 0% |
| `get_pr` | 174 | 0 | 2 | 0% |
| `load_skill` | 166 | 2 | 0 | 1.2% |
| `get_check_runs` | 164 | 5 | 0 | 3% |
| `get_issue` | 138 | 0 | 0 | 0% |
| `create_pr` | 135 | 19 | 0 | 14.1% |
| `get_pr_diff` | 101 | 4 | 0 | 4% |
| `list` | 97 | 0 | 0 | 0% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `merge_pr` | 78 | 2 | 0 | 2.6% |
| `glob` | 77 | 2 | 0 | 2.6% |
| `get_pr_reviews` | 74 | 0 | 0 | 0% |
| `request_close_issue` | 72 | 7 | 0 | 9.7% |
| `update_pr` | 55 | 1 | 0 | 1.8% |
| `write` | 48 | 0 | 0 | 0% |
| `list_pr_review_comments` | 43 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 36 | 0 | 2 | 0% |
| `search_code` | 33 | 0 | 0 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_large` | 17 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 1 | 0 | 6.7% |
| `delegate_readonly` | 13 | 0 | 1 | 0% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `get_job_log` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 8 | 0 | 0 | 0% |
| `delegate_readonly_large` | 6 | 0 | 0 | 0% |
| `list_workflow_runs` | 6 | 0 | 0 | 0% |
| `list_issues` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_issue_family` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,788 | 62.6% |
| `edit` | 613 | 13.8% |
| `search` | 558 | 12.5% |
| `open` | 266 | 6% |
| `verify` | 228 | 5.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 120 | 72.3% |
| `testing` | 23 | 13.9% |
| `object-design` | 10 | 6% |
| `web-search` | 9 | 5.4% |
| `pipeline-setup` | 3 | 1.8% |
| `vector-design` | 1 | 0.6% |

## Last year

270 sessions.

**Ran to an end without a report:** 57 of 265 sessions whose last run the core recorded as `completed` — 21.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**401,805,320 tokens** over 323 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.3% of that prompt was served from cache**, over the 320 of 323 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 556,550 | 3,042,107 | 11,157,973 | 25,491,973 | 401,805,320 |
| messages per session | 70 | 227 | 519 | 632 | 26,780 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 102 | 37.8% |
| `engineer` | 84 | 31.1% |
| `atomaton` | 72 | 26.7% |
| `architect` | 7 | 2.6% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,962 | 120 | 99 | 2.4% |
| `read` | 2,681 | 29 | 17 | 1.1% |
| `grep` | 1,363 | 22 | 2 | 1.6% |
| `edit` | 1,024 | 46 | 0 | 4.5% |
| `fetch` | 364 | 39 | 0 | 10.7% |
| `check_merge_readiness` | 209 | 0 | 0 | 0% |
| `commit_and_push` | 199 | 9 | 1 | 4.5% |
| `get_pr` | 190 | 0 | 2 | 0% |
| `get_issue_comments` | 184 | 0 | 0 | 0% |
| `load_skill` | 177 | 2 | 0 | 1.1% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `create_pr` | 146 | 22 | 0 | 15.1% |
| `get_issue` | 144 | 0 | 0 | 0% |
| `get_pr_diff` | 108 | 4 | 0 | 3.7% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 88 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `get_pr_reviews` | 81 | 0 | 0 | 0% |
| `merge_pr` | 81 | 2 | 0 | 2.5% |
| `request_close_issue` | 80 | 7 | 0 | 8.8% |
| `update_pr` | 55 | 1 | 0 | 1.8% |
| `write` | 54 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 42 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 36 | 0 | 2 | 0% |
| `list_prs` | 27 | 0 | 2 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `create_root_issue` | 19 | 1 | 0 | 5.3% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `delegate_large` | 17 | 0 | 0 | 0% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_job_log` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 8 | 0 | 0 | 0% |
| `list_workflow_runs` | 6 | 0 | 0 | 0% |
| `list_issues` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_issue_family` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,087 | 62.2% |
| `edit` | 653 | 13.2% |
| `search` | 633 | 12.8% |
| `open` | 348 | 7% |
| `verify` | 241 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 126 | 71.2% |
| `testing` | 23 | 13% |
| `object-design` | 10 | 5.6% |
| `web-search` | 9 | 5.1% |
| `pipeline-setup` | 3 | 1.7% |
| `environment` | 2 | 1.1% |
| `writing/japanese` | 2 | 1.1% |
| `delivery/pipeline-setup` | 1 | 0.6% |
| `vector-design` | 1 | 0.6% |

## All time

285 sessions.

**Ran to an end without a report:** 57 of 265 sessions whose last run the core recorded as `completed` — 21.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 15 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**401,805,320 tokens** over 323 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.3% of that prompt was served from cache**, over the 320 of 323 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 556,550 | 3,042,107 | 11,157,973 | 25,491,973 | 401,805,320 |
| messages per session | 67 | 220 | 519 | 632 | 26,833 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 105 | 36.8% |
| `engineer` | 95 | 33.3% |
| `atomaton` | 73 | 25.6% |
| `architect` | 7 | 2.5% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,962 | 120 | 99 | 2.4% |
| `read` | 2,681 | 29 | 17 | 1.1% |
| `grep` | 1,363 | 22 | 2 | 1.6% |
| `edit` | 1,024 | 46 | 0 | 4.5% |
| `fetch` | 364 | 39 | 0 | 10.7% |
| `check_merge_readiness` | 209 | 0 | 0 | 0% |
| `commit_and_push` | 199 | 9 | 1 | 4.5% |
| `get_pr` | 190 | 0 | 2 | 0% |
| `get_issue_comments` | 184 | 0 | 0 | 0% |
| `load_skill` | 177 | 2 | 0 | 1.1% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `create_pr` | 146 | 22 | 0 | 15.1% |
| `get_issue` | 144 | 0 | 0 | 0% |
| `get_pr_diff` | 108 | 4 | 0 | 3.7% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 88 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `get_pr_reviews` | 81 | 0 | 0 | 0% |
| `merge_pr` | 81 | 2 | 0 | 2.5% |
| `request_close_issue` | 80 | 7 | 0 | 8.8% |
| `update_pr` | 55 | 1 | 0 | 1.8% |
| `write` | 54 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 42 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 36 | 0 | 2 | 0% |
| `list_prs` | 27 | 0 | 2 | 0% |
| `merge_base_into_branch` | 25 | 3 | 1 | 12% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `create_root_issue` | 19 | 1 | 0 | 5.3% |
| `delegate` | 18 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `delegate_large` | 17 | 0 | 0 | 0% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_job_log` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 8 | 0 | 0 | 0% |
| `list_workflow_runs` | 6 | 0 | 0 | 0% |
| `list_issues` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_issue_family` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,087 | 62.2% |
| `edit` | 653 | 13.2% |
| `search` | 633 | 12.8% |
| `open` | 348 | 7% |
| `verify` | 241 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 126 | 71.2% |
| `testing` | 23 | 13% |
| `object-design` | 10 | 5.6% |
| `web-search` | 9 | 5.1% |
| `pipeline-setup` | 3 | 1.7% |
| `environment` | 2 | 1.1% |
| `writing/japanese` | 2 | 1.1% |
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
| `atomaton-github-mcp/check_merge_readiness` | 23 | 208 | 9.0 | `pr view` 27, `api repos/:repo/actions/runs` 23, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 23, `api repos/:repo/issues/:n/comments` 23, `api repos/:repo/pulls/:n/files` 23, `api repos/:repo/rules/branches/main` 23, `api graphql` 15, `api repos/:repo/collaborators/yuma-seno/permission` 5, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 3, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 3, `api repos/:repo/commits/c7aa0c98363e4967608551afbea4e6b6781c9466/check-runs` 3, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 3, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 3, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 3, `api repos/:repo/compare/main...c7aa0c98363e4967608551afbea4e6b6781c9466` 3, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 3, `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` 2, `api repos/:repo/commits/f32f8e6afc410e9366ee0658a9ec1287fbe98766/check-runs` 2, `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` 2, `api repos/:repo/compare/main...f32f8e6afc410e9366ee0658a9ec1287fbe98766` 2, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` 1, `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` 1, `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` 1, `api repos/:repo/compare/main...6359a19560ad886a1571db48b6f27726b2a27c33` 1, `api repos/:repo/compare/main...8753a97700bedd4249734fce2c8d14d7b97c16d5` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/merge_pr` | 4 | 78 | 19.5 | `api repos/:repo/issues/:n/comments` 18, `api graphql` 12, `api repos/:repo/issues/:n` 6, `workflow run` 6, `api repos/:repo/actions/runs` 3, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 3, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/pulls` 3, `api repos/:repo/pulls/:n/files` 3, `api repos/:repo/rules/branches/main` 3, `pr merge` 3, `pr view` 3, `workflow view` 3, `api repos/:repo/commits/57e6ad843e4d007bf311b32d56c57e8f3ea0207b/check-runs` 1, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 1, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 1, `api repos/:repo/compare/main...57e6ad843e4d007bf311b32d56c57e8f3ea0207b` 1, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 1, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 1, `api repos/:repo/git/refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/refs/heads/atomaton/issue-376` 1 |
| `atomaton-github-mcp/get_issue_comments` | 19 | 64 | 3.4 | `api graphql` 45, `issue view` 19 |
| `atomaton-github-mcp/create_pr` | 4 | 60 | 15.0 | `api repos/:repo/issues/:n/comments` 15, `api graphql` 8, `api repos/:repo/issues/:n` 8, `api repos/:repo/collaborators` 4, `api repos/:repo/issues/comments/:n` 4, `api repos/:repo/pulls/:n/files` 4, `issue comment` 4, `pr create` 4, `run list` 4, `workflow run` 4, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-search-mcp/search_issues` | 6 | 51 | 8.5 | `api repos/:repo/issues/:n/comments` 31, `api repos/:repo/issues` 14, `api graphql` 2, `api rate_limit` 2, `api repos/:repo/issues/:n` 2 |
| `atomaton-github-mcp/commit_and_push` | 10 | 49 | 4.9 | `pr list` 10, `api graphql` 7, `api repos/:repo/issues/:n/comments` 7, `api repos/:repo/pulls/:n/files` 5, `run list` 5, `workflow run` 5, `api repos/:repo/actions/runs/:n/jobs` 3, `api repos/:repo/issues/:n` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` 1 |
| `atomaton-github-mcp/get_issue` | 8 | 32 | 4.0 | `api graphql` 24, `issue view` 8 |
| `atomaton-github-mcp/create_root_issue` | 2 | 31 | 15.5 | `api repos/:repo/issues/:n/comments` 8, `api repos/:repo/issues/:n` 7, `api graphql` 5, `api repos/:repo/collaborators` 2, `issue comment` 2, `issue list` 2, `api repos/:repo/issues/:n/labels` 1, `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` 1, `issue create` 1, `label create` 1, `workflow run` 1 |
| `atomaton-github-mcp/request_close_issue` | 3 | 21 | 7.0 | `api graphql` 6, `api repos/:repo/issues/:n` 6, `issue comment` 3, `issue view` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1 |
| `atomaton-github-mcp/update_pr` | 4 | 20 | 5.0 | `api repos/:repo/collaborators` 4, `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4, `pr edit` 4, `pr view` 4 |
| `atomaton-github-public-mcp/read_public_thread` | 6 | 16 | 2.7 | `api repos/:repo/issues/:n` 6, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/get_workflow_run` | 7 | 14 | 2.0 | `api repos/:repo/actions/runs/:n` 7, `api repos/:repo/actions/runs/:n/jobs` 7 |
| `atomaton-github-public-mcp/search_public_issues` | 6 | 12 | 2.0 | `api rate_limit` 6, `api search/issues` 6 |
| `atomaton-github-mcp/get_pr` | 10 | 10 | 1.0 | `pr view` 10 |
| `atomaton-github-mcp/get_pr_diff` | 10 | 10 | 1.0 | `api repos/:repo/pulls/:n` 10 |
| `atomaton-github-mcp/merge_base_into_branch` | 2 | 9 | 4.5 | `api graphql` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n/comments` 1, `api repos/:repo/pulls/:n/files` 1, `pr list` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 7 | 7 | 1.0 | `pr view` 7 |
| `atomaton-github-mcp/list_prs` | 3 | 6 | 2.0 | `api graphql` 3, `pr list` 3 |
| `atomaton-github-mcp/get_job_log` | 3 | 3 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 3 |
| `atomaton-github-mcp/list_issues` | 2 | 3 | 1.5 | `issue list` 2, `api graphql` 1 |
| `atomaton-github-mcp/list_workflow_runs` | 2 | 2 | 1.0 | `api repos/:repo/actions/runs` 2 |
| `atomaton-files-mcp/read` | 222 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 172 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 71 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 20 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 15 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/list@untrusted` | 6 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 5 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 4 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 4 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 3 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_large` | 1 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly_large` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 334 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 96 |
| Atomaton Runner | `api graphql` | 85 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 60 |
| Atomaton Runner | `run list` | 29 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 9 |
| Atomaton Runner | `api rate_limit` | 7 |
| Atomaton Runner | `api repos/:repo/collaborators` | 6 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 5 |
| Atomaton Runner | `pr list` | 5 |
| Atomaton Runner | `issue view` | 4 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` | 3 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 3 |
| Atomaton Runner | `issue comment` | 3 |
| Atomaton Runner | `issue list` | 3 |
| Atomaton Runner | `label create` | 3 |
| Atomaton Runner | `workflow run` | 3 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` | 2 |
| Atomaton Runner | `api repos/:repo/issues` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Runner | `api search/issues` | 1 |
| Atomaton Runner | `issue create` | 1 |
| Atomaton Runner | `pr create` | 1 |
| **Atomaton Entry** | (all) | 100 |
| Atomaton Entry | `api graphql` | 29 |
| Atomaton Entry | `api repos/:repo/issues/:n/comments` | 25 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 20 |
| Atomaton Entry | `run list` | 12 |
| Atomaton Entry | `api rate_limit` | 2 |
| Atomaton Entry | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Entry | `issue view` | 2 |
| Atomaton Entry | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Entry | `api repos/:repo/collaborators` | 1 |
| Atomaton Entry | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Entry | `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` | 1 |
| Atomaton Entry | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Entry | `label create` | 1 |
| Atomaton Entry | `pr list` | 1 |
| Atomaton Entry | `workflow run` | 1 |
| **Atomaton Sub-Issue Closed** | (all) | 63 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/comments` | 25 |
| Atomaton Sub-Issue Closed | `api graphql` | 19 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n` | 14 |
| Atomaton Sub-Issue Closed | `pr list` | 2 |
| Atomaton Sub-Issue Closed | `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` | 1 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Sub-Issue Closed | `workflow run` | 1 |
| **Atomaton Patrol** | (all) | 57 |
| Atomaton Patrol | `api graphql` | 16 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 15 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Validate PR** | (all) | 45 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 9 |
| Atomaton Validate PR | `run list` | 8 |
| Atomaton Validate PR | `api graphql` | 7 |
| Atomaton Validate PR | `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` | 4 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 4 |
| Atomaton Validate PR | `pr view` | 3 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton Validate PR | `workflow run` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 1 |
| Atomaton Validate PR | `workflow view` | 1 |
| **Atomaton PR Closed** | (all) | 33 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 11 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 10 |
| Atomaton PR Closed | `api graphql` | 6 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| Atomaton PR Closed | `workflow run` | 1 |
| **Atomaton Manual Comment** | (all) | 23 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 6 |
| Atomaton Manual Comment | `api graphql` | 4 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 4 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Manual Comment | `issue comment` | 2 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/refs/heads/atomaton/issue-386` | 1 |
| Atomaton Manual Comment | `pr list` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton Check** | (all) | 14 |
| Atomaton Check | `api repos/:repo/issues/:n` | 3 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Check | `api graphql` | 1 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |
| Atomaton Check | `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Check | `pr view` | 1 |
| Atomaton Check | `run list` | 1 |
| Atomaton Check | `workflow run` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 671 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 03:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-31 04:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-31 05:00 | 3 | 56 | 0 | Atomaton Patrol: 54, Atomaton New Release: 2 |
| 2026-12-31 06:00 | 11 | 187 | 9 | Atomaton Deploy Entry: 1, Atomaton Validate PR: 57, Atomaton New Release: 4, Atomaton Update: 19, Atomaton Patrol: 82, Atomaton PR Closed: 13, Atomaton Check: 7, Atomaton Deploy: 4 |
| 2026-12-31 07:00 | 6 | 376 | 72 | Atomaton New Release: 2, Atomaton Patrol: 55, Atomaton Entry: 100, Atomaton Runner: 219 |
| 2026-12-31 08:00 | 11 | 333 | 52 | Atomaton Validate PR: 45, Atomaton Check: 14, Atomaton New Release: 2, Atomaton Runner: 115, Atomaton Patrol: 38, Atomaton PR Closed: 33, Atomaton Manual Comment: 23, Atomaton Sub-Issue Closed: 63 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 03:00 | 4988 / 5000 | 4991 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 04:00 | 4987 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 05:00 | 4981 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 06:00 | 4927 / 5000 | 4972 / 5000 | 30 / 30 | 10 / 10 | 4976 / 5000 | 4927 / 5000 |
| 2026-12-31 07:00 | 4922 / 5000 | 4963 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 08:00 | 4845 / 5000 | 4917 / 5000 | 29 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52914897396#1** |  |  | 13 | 1 |  |  |
| 52914897396 | Atomaton PR Closed / freeze-guard | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52914897396 | Atomaton PR Closed / freeze-guard | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52914897396 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52914897396 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/f4ce24e525a8b533db06ce034b8247ef305e8eba/check-runs` | 1 |  |  |  |
| 52914897396 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52914897396 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52914897396 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 52914897396 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52914897396 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 52914897396 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| **52914920151#1** |  |  | 4 | 0 |  |  |
| 52914920151 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/64973c8665e0b9e27e1970e983895d815e7cc08d...42babb6cbb2c9572296605f2d5b6511aee2056a5` | 1 |  |  |  |
| 52914920151 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 52914920151 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52914920151 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| **52917906313#1** |  |  | 31 | 0 | 23 | 4 |
| 52917906313 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52917906313 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52917906313 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52917906313 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52917906313 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52917906313 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 13 |  |  |  |
| 52917906313 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52917906313 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52917906313 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52917906313 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52920972393#1** |  |  | 2 | 0 |  |  |
| 52920972393 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52920972393 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52921155355#1** |  |  | 36 | 0 | 4 | 4 |
| 52921155355 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52921155355 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52921155355 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52921155355 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 52921155355 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52921155355 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52921155355 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52921155355 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52921155355 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52921155355 | Atomaton Patrol / dashboard | `api graphql` | 16 |  |  |  |
| 52921155355 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52924545896#1** |  |  | 19 | 0 | 4 | 0 |
| 52924545896 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52924545896 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52924545896 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52924545896 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52924545896 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52924545896 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52924545896 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52924545896 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52924545896 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52924545896 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52925557818#1** |  |  | 100 | 26 | 21 | 11 |
| 52925557818 | Atomaton Entry / route | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52925557818 | Atomaton Entry / route | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52925557818 | Atomaton Entry / run | `api graphql` | 29 |  |  |  |
| 52925557818 | Atomaton Entry / run | `api repos/:repo/issues/:n/comments` | 25 |  |  |  |
| 52925557818 | Atomaton Entry / run | `api repos/:repo/issues/:n` | 18 |  |  |  |
| 52925557818 | Atomaton Entry / run | `run list` | 12 |  |  |  |
| 52925557818 | Atomaton Entry / run | `api rate_limit` | 2 |  |  |  |
| 52925557818 | Atomaton Entry / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52925557818 | Atomaton Entry / run | `issue view` | 2 |  |  |  |
| 52925557818 | Atomaton Entry / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52925557818 | Atomaton Entry / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52925557818 | Atomaton Entry / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` | 1 |  |  |  |
| 52925557818 | Atomaton Entry / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 52925557818 | Atomaton Entry / run | `label create` | 1 |  |  |  |
| 52925557818 | Atomaton Entry / run | `pr list` | 1 |  |  |  |
| 52925557818 | Atomaton Entry / run | `workflow run` | 1 |  |  |  |
| **52925915921#1** |  |  | 119 | 19 | 18 | 17 |
| 52925915921 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 41 |  |  |  |
| 52925915921 | Atomaton Runner / run | `api graphql` | 28 |  |  |  |
| 52925915921 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 20 |  |  |  |
| 52925915921 | Atomaton Runner / run | `run list` | 8 |  |  |  |
| 52925915921 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 52925915921 | Atomaton Runner / run | `issue list` | 3 |  |  |  |
| 52925915921 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52925915921 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52925915921 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 52925915921 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-385` | 2 |  |  |  |
| 52925915921 | Atomaton Runner / run | `api repos/:repo/issues` | 2 |  |  |  |
| 52925915921 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52925915921 | Atomaton Runner / run | `issue comment` | 1 |  |  |  |
| 52925915921 | Atomaton Runner / run | `issue create` | 1 |  |  |  |
| 52925915921 | Atomaton Runner / run | `issue view` | 1 |  |  |  |
| 52925915921 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52927059433#1** |  |  | 100 | 27 | 18 | 12 |
| 52927059433 | Atomaton Runner / run | `api graphql` | 32 |  |  |  |
| 52927059433 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 25 |  |  |  |
| 52927059433 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 17 |  |  |  |
| 52927059433 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 52927059433 | Atomaton Runner / run | `issue view` | 3 |  |  |  |
| 52927059433 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 52927059433 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 52927059433 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52927059433 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 52927059433 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` | 1 |  |  |  |
| 52927059433 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 52927059433 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 52927059433 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| 52927059433 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52928140042#1** |  |  | 8 | 1 |  |  |
| 52928140042 | Atomaton Validate PR / validate | `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` | 2 |  |  |  |
| 52928140042 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52928140042 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52928140042 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52928140042 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52928140042 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52928140042 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52928219142#1** |  |  | 14 | 0 |  |  |
| 52928219142 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52928219142 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52928219142 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52928219142 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 52928219142 | Atomaton Check / signal-validation | `api graphql` | 1 |  |  |  |
| 52928219142 | Atomaton Check / signal-validation | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52928219142 | Atomaton Check / signal-validation | `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` | 1 |  |  |  |
| 52928219142 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52928219142 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52928219142 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52928219142 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52927494730#1** |  |  | 115 | 18 | 33 | 17 |
| 52927494730 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 30 |  |  |  |
| 52927494730 | Atomaton Runner / run | `api graphql` | 25 |  |  |  |
| 52927494730 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 23 |  |  |  |
| 52927494730 | Atomaton Runner / run | `run list` | 9 |  |  |  |
| 52927494730 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |  |  |
| 52927494730 | Atomaton Runner / run | `api rate_limit` | 3 |  |  |  |
| 52927494730 | Atomaton Runner / run | `api repos/:repo/collaborators` | 3 |  |  |  |
| 52927494730 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 52927494730 | Atomaton Runner / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` | 2 |  |  |  |
| 52927494730 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |  |  |
| 52927494730 | Atomaton Runner / run | `issue comment` | 2 |  |  |  |
| 52927494730 | Atomaton Runner / run | `label create` | 2 |  |  |  |
| 52927494730 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 52927494730 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 52927494730 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 52927494730 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52927494730 | Atomaton Runner / run | `api search/issues` | 1 |  |  |  |
| 52927494730 | Atomaton Runner / run | `pr create` | 1 |  |  |  |
| 52927494730 | Atomaton Runner / run | `workflow run` | 1 |  |  |  |
| **52928736725#1** |  |  | 37 | 9 |  |  |
| 52928736725 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 9 |  |  |  |
| 52928736725 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 52928736725 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 52928736725 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52928736725 | Atomaton Validate PR / validate | `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` | 2 |  |  |  |
| 52928736725 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52928736725 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52928736725 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52928736725 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52928736725 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52928736725 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **52928950425#1** |  |  | 2 | 0 |  |  |
| 52928950425 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52928950425 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52929167696#1** |  |  | 38 | 0 | 25 | 11 |
| 52929167696 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52929167696 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 14 |  |  |  |
| 52929167696 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52929167696 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52929167696 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52929167696 | Atomaton Patrol / dashboard | `api graphql` | 16 |  |  |  |
| 52929167696 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52929280447#1** |  |  | 33 | 6 |  |  |
| 52929280447 | Atomaton PR Closed / freeze-guard | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52929280447 | Atomaton PR Closed / freeze-guard | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 52929280447 | Atomaton PR Closed / freeze-guard | `api graphql` | 1 |  |  |  |
| 52929280447 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52929280447 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52929280447 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` | 1 |  |  |  |
| 52929280447 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 52929280447 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52929280447 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 52929280447 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 52929280447 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n` | 5 |  |  |  |
| 52929280447 | Atomaton PR Closed / reinvoke-origin-agent | `api graphql` | 4 |  |  |  |
| 52929280447 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 52929280447 | Atomaton PR Closed / reinvoke-origin-agent | `workflow run` | 1 |  |  |  |
| 52929280447 | Atomaton PR Closed / resolve-parent | `api graphql` | 1 |  |  |  |
| **52929818471#1** |  |  | 2 | 0 |  |  |
| 52929818471 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52929818471 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| **52929815238#1** |  |  | 21 | 5 |  |  |
| 52929815238 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 52929815238 | Atomaton Manual Comment / parse | `api graphql` | 4 |  |  |  |
| 52929815238 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52929815238 | Atomaton Manual Comment / parse | `issue comment` | 2 |  |  |  |
| 52929815238 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 52929815238 | Atomaton Manual Comment / parse | `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` | 1 |  |  |  |
| 52929815238 | Atomaton Manual Comment / parse | `api repos/:repo/git/refs/heads/atomaton/issue-386` | 1 |  |  |  |
| 52929815238 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 52929815238 | Atomaton Manual Comment / parse | `pr list` | 1 |  |  |  |
| 52929815238 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |  |  |
| **52929864131#1** |  |  | 40 | 11 |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / branch-guard | `api graphql` | 1 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / stop-run | `api graphql` | 3 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / stop-run | `pr list` | 1 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / dashboard | `api graphql` | 2 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / check | `api graphql` | 1 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / prune | `api repos/:repo/issues/:n/comments` | 8 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / prune | `api graphql` | 1 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n/comments` | 7 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / resume-waiting | `api graphql` | 3 |  |  |  |
| 52929864131 | Atomaton Sub-Issue Closed / resume-waiting | `workflow run` | 1 |  |  |  |
| **52929944012#1** |  |  | 23 | 2 |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / branch-guard | `api graphql` | 1 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/git/matching-refs/heads/atomaton/issue-386` | 1 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / check | `api graphql` | 1 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / stop-run | `api graphql` | 3 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / stop-run | `pr list` | 1 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / dashboard | `api graphql` | 2 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / prune | `api graphql` | 1 |  |  |  |
| 52929944012 | Atomaton Sub-Issue Closed / prune | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
