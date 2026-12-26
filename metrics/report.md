# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-26.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 96 | 0% | 62 | 726 | 7 | 8.4 |
| Last 30 days | 597 | 2.8% | 84 | 1,714 | 9 | 8.0 |
| Last year | 611 | 3.3% | 84 | 1,714 | 9 | 8.0 |
| All time | 611 | 3.3% | 84 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 591 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

38 sessions.

**Ran to an end without a report:** 6 of 38 sessions whose last run the core recorded as `completed` — 15.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**49,260,294 tokens** over 66 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.1% of that prompt was served from cache**, over the 65 of 66 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 471,808 | 1,740,821 | 4,624,979 | 4,624,979 | 49,260,294 |
| messages per session | 72 | 162 | 244 | 244 | 3,244 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 16 | 42.1% |
| `atomaton` | 13 | 34.2% |
| `engineer` | 9 | 23.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 387 | 6 | 3 | 1.6% |
| `bash` | 298 | 13 | 8 | 4.4% |
| `grep` | 202 | 12 | 2 | 5.9% |
| `edit` | 91 | 1 | 0 | 1.1% |
| `load_skill` | 59 | 2 | 0 | 3.4% |
| `fetch` | 50 | 7 | 0 | 14% |
| `check_merge_readiness` | 44 | 0 | 0 | 0% |
| `commit_and_push` | 31 | 0 | 1 | 0% |
| `get_pr` | 23 | 0 | 0 | 0% |
| `create_pr` | 19 | 4 | 0 | 21.1% |
| `get_issue` | 16 | 0 | 0 | 0% |
| `get_pr_diff` | 16 | 0 | 0 | 0% |
| `get_issue_comments` | 15 | 0 | 0 | 0% |
| `update_pr` | 15 | 1 | 0 | 6.7% |
| `merge_base_into_branch` | 14 | 2 | 0 | 14.3% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `merge_pr` | 11 | 1 | 0 | 9.1% |
| `request_close_issue` | 10 | 2 | 0 | 20% |
| `read_public_thread` | 9 | 0 | 0 | 0% |
| `get_job_log` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 7 | 0 | 0 | 0% |
| `get_pr_reviews` | 6 | 0 | 0 | 0% |
| `list_prs` | 5 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `search_code` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `glob` | 4 | 1 | 0 | 25% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `list` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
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
| `other` | 187 | 62.8% |
| `edit` | 63 | 21.1% |
| `search` | 21 | 7% |
| `open` | 20 | 6.7% |
| `verify` | 7 | 2.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 29 | 49.2% |
| `testing` | 20 | 33.9% |
| `object-design` | 10 | 16.9% |

## Last 30 days

252 sessions.

**Ran to an end without a report:** 51 of 247 sessions whose last run the core recorded as `completed` — 20.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**391,436,105 tokens** over 307 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 304 of 307 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 564,383 | 3,101,649 | 11,157,973 | 25,491,973 | 391,436,105 |
| messages per session | 72 | 227 | 519 | 632 | 25,286 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 97 | 38.5% |
| `engineer` | 76 | 30.2% |
| `atomaton` | 67 | 26.6% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,605 | 111 | 93 | 2.4% |
| `read` | 2,537 | 27 | 17 | 1.1% |
| `grep` | 1,328 | 19 | 2 | 1.4% |
| `edit` | 996 | 45 | 0 | 4.5% |
| `fetch` | 342 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 199 | 0 | 0 | 0% |
| `commit_and_push` | 188 | 9 | 1 | 4.8% |
| `get_pr` | 182 | 0 | 2 | 0% |
| `get_check_runs` | 171 | 5 | 0 | 2.9% |
| `get_issue_comments` | 170 | 0 | 0 | 0% |
| `load_skill` | 159 | 2 | 0 | 1.3% |
| `create_pr` | 139 | 22 | 0 | 15.8% |
| `get_issue` | 137 | 0 | 0 | 0% |
| `get_pr_diff` | 104 | 4 | 0 | 3.8% |
| `list` | 100 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 84 | 2 | 0 | 2.4% |
| `merge_pr` | 79 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 77 | 0 | 0 | 0% |
| `request_close_issue` | 75 | 6 | 0 | 8% |
| `update_pr` | 54 | 1 | 0 | 1.9% |
| `write` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 46 | 0 | 0 | 0% |
| `search_code` | 41 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 32 | 0 | 1 | 0% |
| `list_prs` | 25 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate` | 15 | 0 | 0 | 0% |
| `get_workflow_run` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `read_public_thread` | 11 | 0 | 1 | 0% |
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
| `get_job_log` | 8 | 0 | 0 | 0% |
| `search_public_issues` | 7 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,880 | 62.5% |
| `edit` | 625 | 13.6% |
| `search` | 579 | 12.6% |
| `open` | 290 | 6.3% |
| `verify` | 231 | 5% |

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

258 sessions.

**Ran to an end without a report:** 53 of 253 sessions whose last run the core recorded as `completed` — 20.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**395,047,935 tokens** over 312 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 309 of 312 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 564,421 | 3,044,838 | 11,157,973 | 25,491,973 | 395,047,935 |
| messages per session | 72 | 228 | 519 | 632 | 26,063 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 99 | 38.4% |
| `engineer` | 79 | 30.6% |
| `atomaton` | 68 | 26.4% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,841 | 114 | 96 | 2.4% |
| `read` | 2,618 | 27 | 17 | 1% |
| `grep` | 1,343 | 19 | 2 | 1.4% |
| `edit` | 1,019 | 45 | 0 | 4.4% |
| `fetch` | 344 | 38 | 0 | 11% |
| `check_merge_readiness` | 201 | 0 | 0 | 0% |
| `commit_and_push` | 192 | 9 | 1 | 4.7% |
| `get_pr` | 187 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 171 | 0 | 0 | 0% |
| `load_skill` | 164 | 2 | 0 | 1.2% |
| `create_pr` | 142 | 22 | 0 | 15.5% |
| `get_issue` | 138 | 0 | 0 | 0% |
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
| `search_issues` | 32 | 0 | 1 | 0% |
| `list_prs` | 26 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 15 | 0 | 0 | 0% |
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
| `other` | 3,031 | 62.6% |
| `edit` | 640 | 13.2% |
| `search` | 618 | 12.8% |
| `open` | 320 | 6.6% |
| `verify` | 232 | 4.8% |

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

270 sessions.

**Ran to an end without a report:** 53 of 253 sessions whose last run the core recorded as `completed` — 20.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**395,047,935 tokens** over 312 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 309 of 312 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 564,421 | 3,044,838 | 11,157,973 | 25,491,973 | 395,047,935 |
| messages per session | 68 | 227 | 519 | 632 | 26,101 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 99 | 36.7% |
| `engineer` | 90 | 33.3% |
| `atomaton` | 69 | 25.6% |
| `architect` | 7 | 2.6% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,841 | 114 | 96 | 2.4% |
| `read` | 2,618 | 27 | 17 | 1% |
| `grep` | 1,343 | 19 | 2 | 1.4% |
| `edit` | 1,019 | 45 | 0 | 4.4% |
| `fetch` | 344 | 38 | 0 | 11% |
| `check_merge_readiness` | 201 | 0 | 0 | 0% |
| `commit_and_push` | 192 | 9 | 1 | 4.7% |
| `get_pr` | 187 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 171 | 0 | 0 | 0% |
| `load_skill` | 164 | 2 | 0 | 1.2% |
| `create_pr` | 142 | 22 | 0 | 15.5% |
| `get_issue` | 138 | 0 | 0 | 0% |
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
| `search_issues` | 32 | 0 | 1 | 0% |
| `list_prs` | 26 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 15 | 0 | 0 | 0% |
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
| `other` | 3,031 | 62.6% |
| `edit` | 640 | 13.2% |
| `search` | 618 | 12.8% |
| `open` | 320 | 6.6% |
| `verify` | 232 | 4.8% |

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
| `atomaton-github-mcp/check_merge_readiness` | 14 | 130 | 9.3 | `pr view` 18, `api repos/:repo/actions/runs` 14, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 14, `api repos/:repo/issues/:n/comments` 14, `api repos/:repo/pulls/:n/files` 14, `api repos/:repo/rules/branches/main` 14, `api graphql` 10, `api repos/:repo/collaborators/yuma-seno/permission` 4, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 3, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 3, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 3, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 3, `api repos/:repo/commits/58abfaaa6191b55356095d57bb5eb1fb9071fe69/check-runs` 2, `api repos/:repo/compare/main...58abfaaa6191b55356095d57bb5eb1fb9071fe69` 2, `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` 1, `api repos/:repo/commits/595a988a26afe5bff198860f298bea93723e8e6a/check-runs` 1, `api repos/:repo/commits/8753a97700bedd4249734fce2c8d14d7b97c16d5/check-runs` 1, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...417bca4d45c2278c6f879b8d31dbe29b573e3323` 1, `api repos/:repo/compare/main...595a988a26afe5bff198860f298bea93723e8e6a` 1, `api repos/:repo/compare/main...8753a97700bedd4249734fce2c8d14d7b97c16d5` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/merge_pr` | 2 | 52 | 26.0 | `api repos/:repo/issues/:n/comments` 12, `api graphql` 8, `api repos/:repo/issues/:n` 4, `workflow run` 4, `api repos/:repo/actions/runs` 2, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 2, `api repos/:repo/collaborators/yuma-seno/permission` 2, `api repos/:repo/pulls` 2, `api repos/:repo/pulls/:n/files` 2, `api repos/:repo/rules/branches/main` 2, `pr merge` 2, `pr view` 2, `workflow view` 2, `api repos/:repo/commits/7a356aac1f2eccbf6207e0b6125a547de033fa5f/check-runs` 1, `api repos/:repo/commits/df3557b71f2cb8d87e85d863baa8794c02617f1b/check-runs` 1, `api repos/:repo/compare/main...7a356aac1f2eccbf6207e0b6125a547de033fa5f` 1, `api repos/:repo/compare/main...df3557b71f2cb8d87e85d863baa8794c02617f1b` 1, `api repos/:repo/git/refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/refs/heads/atomaton/issue-368` 1 |
| `atomaton-github-mcp/get_issue_comments` | 9 | 30 | 3.3 | `api graphql` 21, `issue view` 9 |
| `atomaton-search-mcp/search_issues` | 2 | 29 | 14.5 | `api repos/:repo/issues/:n/comments` 22, `api repos/:repo/issues` 6, `api rate_limit` 1 |
| `atomaton-github-mcp/create_pr` | 2 | 24 | 12.0 | `api repos/:repo/issues/:n/comments` 6, `api graphql` 2, `api repos/:repo/collaborators` 2, `api repos/:repo/issues/:n` 2, `api repos/:repo/issues/comments/:n` 2, `api repos/:repo/pulls/:n/files` 2, `issue comment` 2, `pr create` 2, `run list` 2, `workflow run` 2 |
| `atomaton-github-mcp/commit_and_push` | 5 | 22 | 4.4 | `pr list` 5, `api repos/:repo/issues/:n/comments` 3, `api repos/:repo/pulls/:n/files` 3, `run list` 3, `workflow run` 3, `api graphql` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1 |
| `atomaton-github-public-mcp/read_public_thread` | 6 | 16 | 2.7 | `api repos/:repo/issues/:n` 6, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/get_issue` | 4 | 16 | 4.0 | `api graphql` 12, `issue view` 4 |
| `atomaton-github-mcp/update_pr` | 3 | 15 | 5.0 | `api repos/:repo/collaborators` 3, `api repos/:repo/issues/:n` 3, `api repos/:repo/issues/:n/comments` 3, `pr edit` 3, `pr view` 3 |
| `atomaton-github-mcp/get_workflow_run` | 7 | 14 | 2.0 | `api repos/:repo/actions/runs/:n` 7, `api repos/:repo/actions/runs/:n/jobs` 7 |
| `atomaton-github-mcp/request_close_issue` | 2 | 14 | 7.0 | `api graphql` 4, `api repos/:repo/issues/:n` 4, `issue comment` 2, `issue view` 2, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1 |
| `atomaton-github-public-mcp/search_public_issues` | 5 | 10 | 2.0 | `api rate_limit` 5, `api search/issues` 5 |
| `atomaton-github-mcp/merge_base_into_branch` | 2 | 9 | 4.5 | `api graphql` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n/comments` 1, `api repos/:repo/pulls/:n/files` 1, `pr list` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr` | 8 | 8 | 1.0 | `pr view` 8 |
| `atomaton-github-mcp/get_pr_diff` | 6 | 6 | 1.0 | `api repos/:repo/pulls/:n` 6 |
| `atomaton-github-mcp/list_prs` | 2 | 4 | 2.0 | `api graphql` 2, `pr list` 2 |
| `atomaton-github-mcp/get_job_log` | 3 | 3 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 3 |
| `atomaton-github-mcp/get_pr_reviews` | 3 | 3 | 1.0 | `pr view` 3 |
| `atomaton-github-mcp/list_workflow_runs` | 2 | 2 | 1.0 | `api repos/:repo/actions/runs` 2 |
| `atomaton-github-mcp/list_issues` | 1 | 2 | 2.0 | `api graphql` 1, `issue list` 1 |
| `atomaton-files-mcp/read` | 78 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 44 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 15 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 10 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 7 | 0 | 0.0 |  |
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
| **Atomaton Patrol** | (all) | 43 |
| Atomaton Patrol | `api graphql` | 15 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 2 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Validate PR** | (all) | 35 |
| Atomaton Validate PR | `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 5 |
| Atomaton Validate PR | `pr view` | 4 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Validate PR | `workflow run` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 1 |
| Atomaton Validate PR | `issue comment` | 1 |
| Atomaton Validate PR | `workflow view` | 1 |
| **Atomaton Manual Comment** | (all) | 14 |
| Atomaton Manual Comment | `run list` | 5 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 1 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Manual Comment | `pr view` | 1 |
| Atomaton Manual Comment | `workflow run` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 94 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-26 09:00 | 32 | 1192 | 247 | Atomaton Entry: 1, Atomaton Manual Comment: 107, Atomaton New Release: 2, Atomaton Patrol: 145, Atomaton Validate PR: 224, Atomaton Sub-Issue Closed: 22, Atomaton Runner: 657, Atomaton Check: 24, Atomaton Deploy: 10 |
| 2026-12-26 10:00 | 8 | 101 | 6 | Atomaton New Release: 2, Atomaton Patrol: 64, Atomaton Validate PR: 25, Atomaton Check: 6, Atomaton Deploy Entry: 0, Atomaton PR Entry: 4 |
| 2026-12-26 11:00 | 23 | 236 | 20 | Atomaton Validate PR: 78, Atomaton New Release: 2, Atomaton PR Entry: 12, Atomaton Check: 18, Atomaton Deploy Entry: 1, Atomaton Patrol: 114, Atomaton PR Closed: 7, Atomaton Deploy: 4 |
| 2026-12-26 12:00 | 7 | 128 | 3 | Atomaton Validate PR: 28, Atomaton Deploy: 7, Atomaton New Release: 2, Atomaton Check: 6, Atomaton Patrol: 85 |
| 2026-12-26 13:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-26 14:00 | 6 | 76 | 11 | Atomaton New Release: 2, Atomaton Patrol: 25, Atomaton Validate PR: 35, Atomaton Manual Comment: 14 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-26 09:00 | 4716 / 5000 | 4921 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 10:00 | 4978 / 5000 | 4910 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 11:00 | 4949 / 5000 | 4975 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 12:00 | 4940 / 5000 | 4977 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 13:00 | 4934 / 5000 | 4997 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-26 14:00 | 4992 / 5000 | 4997 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51944362870#1** |  |  | 7 | 0 |  |  |
| 51944362870 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51944362870 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/87a338a42299ca7fc69d83c5289860e18239dca7/check-runs` | 1 |  |  |  |
| 51944362870 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51944362870 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51944362870 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 51944362870 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51944362870 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| **51944362901#1** |  |  | 1 | 0 |  |  |
| 51944362901 | Atomaton Deploy Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51944381417#1** |  |  | 4 | 0 |  |  |
| 51944381417 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/0b3da969f25d1a3b13f3941cbbf2d851ae0310da...19b39473ed1714322c3b165620f7534fecd5b9d4` | 1 |  |  |  |
| 51944381417 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 51944381417 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51944381417 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| **51944417926#1** |  |  | 9 | 1 |  |  |
| 51944417926 | Atomaton Validate PR / validate | `api repos/:repo/commits/7558bf1d9258eb7a5f44f6da59845e07d8e75d9a/check-runs` | 2 |  |  |  |
| 51944417926 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51944417926 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51944417926 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51944417926 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51944417926 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51944417926 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51944417926 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51944498240#1** |  |  | 6 | 0 |  |  |
| 51944498240 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51944498240 | Atomaton Check / signal-validation | `api repos/:repo/commits/7558bf1d9258eb7a5f44f6da59845e07d8e75d9a/check-runs` | 1 |  |  |  |
| 51944498240 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51944498240 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51944498240 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51944498240 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51944892395#1** |  |  | 28 | 3 |  |  |
| 51944892395 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51944892395 | Atomaton Validate PR / validate | `api repos/:repo/commits/7558bf1d9258eb7a5f44f6da59845e07d8e75d9a/check-runs` | 2 |  |  |  |
| 51944892395 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51944892395 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51944892395 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / validate | `api repos/:repo/commits/7558bf1d9258eb7a5f44f6da59845e07d8e75d9a/statuses` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `pr view` | 2 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/7558bf1d9258eb7a5f44f6da59845e07d8e75d9a/check-runs` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/7558bf1d9258eb7a5f44f6da59845e07d8e75d9a/statuses` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...7558bf1d9258eb7a5f44f6da59845e07d8e75d9a` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `workflow run` | 1 |  |  |  |
| 51944892395 | Atomaton Validate PR / auto-merge | `workflow view` | 1 |  |  |  |
| **51945057744#1** |  |  | 4 | 0 |  |  |
| 51945057744 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 51945057744 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51945057744 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 51945057744 | Atomaton Deploy / dispatch-new-tags | `workflow run` | 1 |  |  |  |
| **51945213406#1** |  |  | 3 | 0 |  |  |
| 51945213406 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/main...0925d42182ec499e5a4a71727f58adfe6f72eb09` | 1 |  |  |  |
| 51945213406 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 51945213406 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51945592693#1** |  |  | 2 | 0 |  |  |
| 51945592693 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51945592693 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51945775045#1** |  |  | 64 | 0 | 50 | 6 |
| 51945775045 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51945775045 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51945775045 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51945775045 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51945775045 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51945775045 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 31 |  |  |  |
| 51945775045 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51945775045 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51945775045 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51945775045 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51945775045 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51948430363#1** |  |  | 21 | 0 | 5 | 0 |
| 51948430363 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51948430363 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 3 |  |  |  |
| 51948430363 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51948430363 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51948430363 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51948430363 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51948430363 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51948430363 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51948430363 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51948430363 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51951946814#1** |  |  | 2 | 0 |  |  |
| 51951946814 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51951946814 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51952059639#1** |  |  | 36 | 0 | 5 | 3 |
| 51952059639 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51952059639 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51952059639 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51952059639 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51952059639 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51952059639 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 3 |  |  |  |
| 51952059639 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51952059639 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51952059639 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51952059639 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51952059639 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51955128156#1** |  |  | 18 | 0 | 4 | 0 |
| 51955128156 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51955128156 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51955128156 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51955128156 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51955128156 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51955128156 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51955128156 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51955128156 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51955128156 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51958678387#1** |  |  | 2 | 0 |  |  |
| 51958678387 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51958678387 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51958795760#1** |  |  | 25 | 0 | 4 | -2 |
| 51958795760 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51958795760 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51958795760 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51958795760 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |  |  |
| 51958795760 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51958795760 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51958795760 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51959896306#1** |  |  | 9 | 1 |  |  |
| 51959896306 | Atomaton Validate PR / validate | `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` | 2 |  |  |  |
| 51959896306 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51959896306 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51959896306 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51959896306 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51959896306 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51959896306 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51959896306 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51960097943#1** |  |  | 14 | 2 |  |  |
| 51960097943 | Atomaton Manual Comment / parse | `run list` | 5 |  |  |  |
| 51960097943 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51960097943 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51960097943 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51960097943 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 51960097943 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51960097943 | Atomaton Manual Comment / parse | `pr view` | 1 |  |  |  |
| 51960097943 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |  |  |
| **51960139571#1** |  |  | 7 | 1 |  |  |
| 51960139571 | Atomaton Validate PR / validate | `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` | 2 |  |  |  |
| 51960139571 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51960139571 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51960139571 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51960139571 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51960139571 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51960371545#1** |  |  | 19 | 7 |  |  |
| 51960371545 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51960371545 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 51960371545 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51960371545 | Atomaton Validate PR / validate | `api repos/:repo/commits/6359a19560ad886a1571db48b6f27726b2a27c33/check-runs` | 2 |  |  |  |
| 51960371545 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51960371545 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51960371545 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51960371545 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51960371545 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51960371545 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
