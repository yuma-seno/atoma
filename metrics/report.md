# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-23.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 146 | 0.7% | 34 | 631 | 7 | 6.8 |
| Last 30 days | 561 | 3.6% | 85 | 1,714 | 9 | 8.0 |
| Last year | 563 | 3.6% | 85 | 1,714 | 9 | 8.0 |
| All time | 563 | 3.6% | 85 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 543 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

67 sessions.

**Ran to an end without a report:** 7 of 67 sessions whose last run the core recorded as `completed` — 10.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**42,150,911 tokens** over 91 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.1% of that prompt was served from cache**, over the 89 of 91 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 261,301 | 805,289 | 4,624,979 | 4,624,979 | 42,150,911 |
| messages per session | 35 | 129 | 268 | 268 | 3,473 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 25 | 37.3% |
| `atomaton` | 19 | 28.4% |
| `engineer` | 18 | 26.9% |
| `architect` | 4 | 6% |
| `designer` | 1 | 1.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 441 | 13 | 13 | 2.9% |
| `read` | 264 | 10 | 4 | 3.8% |
| `grep` | 150 | 7 | 1 | 4.7% |
| `edit` | 86 | 2 | 0 | 2.3% |
| `check_merge_readiness` | 53 | 0 | 0 | 0% |
| `create_pr` | 50 | 12 | 0 | 24% |
| `commit_and_push` | 49 | 0 | 0 | 0% |
| `merge_pr` | 31 | 0 | 0 | 0% |
| `fetch` | 29 | 3 | 0 | 10.3% |
| `load_skill` | 25 | 0 | 0 | 0% |
| `request_close_issue` | 20 | 2 | 0 | 10% |
| `get_pr` | 13 | 0 | 0 | 0% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `write` | 12 | 0 | 0 | 0% |
| `create_sub_issue` | 10 | 1 | 0 | 10% |
| `delegate_large` | 10 | 0 | 0 | 0% |
| `merge_base_into_branch` | 10 | 0 | 1 | 0% |
| `glob` | 9 | 1 | 0 | 11.1% |
| `get_pr_diff` | 8 | 0 | 0 | 0% |
| `update_pr` | 8 | 1 | 0 | 12.5% |
| `get_check_runs` | 7 | 0 | 0 | 0% |
| `list` | 7 | 0 | 0 | 0% |
| `delegate_readonly` | 5 | 0 | 1 | 0% |
| `search_code` | 5 | 0 | 0 | 0% |
| `get_workflow_run` | 3 | 0 | 0 | 0% |
| `launch_sub_agent` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 1 | 0 | 33.3% |
| `delegate` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `get_issue_comments` | 2 | 0 | 0 | 0% |
| `get_job_log` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `read_public_thread` | 2 | 0 | 0 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `get_branch` | 1 | 0 | 0 | 0% |
| `mark_ready_for_review` | 1 | 0 | 0 | 0% |
| `search_public_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 270 | 61.2% |
| `edit` | 84 | 19% |
| `open` | 40 | 9.1% |
| `search` | 34 | 7.7% |
| `verify` | 13 | 2.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 13 | 52% |
| `testing` | 7 | 28% |
| `object-design` | 4 | 16% |
| `vector-design` | 1 | 4% |

## Last 30 days

239 sessions.

**Ran to an end without a report:** 50 of 234 sessions whose last run the core recorded as `completed` — 21.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**374,072,221 tokens** over 280 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 278 of 280 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,416,656 | 12,145,033 | 25,491,973 | 374,072,221 |
| messages per session | 70 | 229 | 519 | 632 | 24,213 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 89 | 37.2% |
| `engineer` | 72 | 30.1% |
| `atomaton` | 66 | 27.6% |
| `architect` | 7 | 2.9% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,667 | 111 | 90 | 2.4% |
| `read` | 2,364 | 24 | 16 | 1% |
| `grep` | 1,225 | 14 | 1 | 1.1% |
| `edit` | 1,002 | 45 | 0 | 4.5% |
| `fetch` | 318 | 34 | 0 | 10.7% |
| `check_merge_readiness` | 178 | 0 | 0 | 0% |
| `commit_and_push` | 176 | 9 | 0 | 5.1% |
| `get_check_runs` | 174 | 5 | 0 | 2.9% |
| `get_pr` | 168 | 0 | 2 | 0% |
| `get_issue_comments` | 158 | 0 | 0 | 0% |
| `create_pr` | 134 | 22 | 0 | 16.4% |
| `get_issue` | 132 | 0 | 0 | 0% |
| `load_skill` | 123 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 94 | 4 | 0 | 4.3% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 72 | 0 | 0 | 0% |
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
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 1 | 0% |
| `get_workflow_run` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_job_log` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 1 | 0 | 0 | 0% |
| `search_public_issues` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,902 | 62.2% |
| `edit` | 617 | 13.2% |
| `search` | 610 | 13.1% |
| `open` | 313 | 6.7% |
| `verify` | 225 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 97 | 78.9% |
| `web-search` | 9 | 7.3% |
| `testing` | 7 | 5.7% |
| `object-design` | 4 | 3.3% |
| `environment` | 2 | 1.6% |
| `pipeline-setup` | 2 | 1.6% |
| `vector-design` | 1 | 0.8% |
| `writing/japanese` | 1 | 0.8% |

## Last year

240 sessions.

**Ran to an end without a report:** 50 of 235 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**374,072,221 tokens** over 280 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 278 of 280 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,416,656 | 12,145,033 | 25,491,973 | 374,072,221 |
| messages per session | 70 | 229 | 519 | 632 | 24,367 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 89 | 37.1% |
| `engineer` | 73 | 30.4% |
| `atomaton` | 66 | 27.5% |
| `architect` | 7 | 2.9% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,723 | 112 | 93 | 2.4% |
| `read` | 2,378 | 24 | 16 | 1% |
| `grep` | 1,226 | 14 | 1 | 1.1% |
| `edit` | 1,006 | 45 | 0 | 4.5% |
| `fetch` | 318 | 34 | 0 | 10.7% |
| `check_merge_readiness` | 178 | 0 | 0 | 0% |
| `commit_and_push` | 177 | 9 | 0 | 5.1% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_pr` | 170 | 0 | 2 | 0% |
| `get_issue_comments` | 158 | 0 | 0 | 0% |
| `create_pr` | 135 | 22 | 0 | 16.3% |
| `get_issue` | 132 | 0 | 0 | 0% |
| `load_skill` | 125 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 94 | 4 | 0 | 4.3% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 72 | 0 | 0 | 0% |
| `request_close_issue` | 72 | 6 | 0 | 8.3% |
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
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 1 | 0% |
| `get_workflow_run` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_job_log` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 1 | 0 | 0 | 0% |
| `search_public_issues` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,956 | 62.6% |
| `edit` | 619 | 13.1% |
| `search` | 610 | 12.9% |
| `open` | 313 | 6.6% |
| `verify` | 225 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 97 | 77.6% |
| `web-search` | 9 | 7.2% |
| `testing` | 7 | 5.6% |
| `object-design` | 4 | 3.2% |
| `environment` | 2 | 1.6% |
| `pipeline-setup` | 2 | 1.6% |
| `writing/japanese` | 2 | 1.6% |
| `delivery/pipeline-setup` | 1 | 0.8% |
| `vector-design` | 1 | 0.8% |

## All time

252 sessions.

**Ran to an end without a report:** 50 of 235 sessions whose last run the core recorded as `completed` — 21.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**374,072,221 tokens** over 280 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 278 of 280 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,416,656 | 12,145,033 | 25,491,973 | 374,072,221 |
| messages per session | 67 | 227 | 519 | 632 | 24,405 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 89 | 35.3% |
| `engineer` | 84 | 33.3% |
| `atomaton` | 67 | 26.6% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,723 | 112 | 93 | 2.4% |
| `read` | 2,378 | 24 | 16 | 1% |
| `grep` | 1,226 | 14 | 1 | 1.1% |
| `edit` | 1,006 | 45 | 0 | 4.5% |
| `fetch` | 318 | 34 | 0 | 10.7% |
| `check_merge_readiness` | 178 | 0 | 0 | 0% |
| `commit_and_push` | 177 | 9 | 0 | 5.1% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_pr` | 170 | 0 | 2 | 0% |
| `get_issue_comments` | 158 | 0 | 0 | 0% |
| `create_pr` | 135 | 22 | 0 | 16.3% |
| `get_issue` | 132 | 0 | 0 | 0% |
| `load_skill` | 125 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 94 | 4 | 0 | 4.3% |
| `get_branch` | 86 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 72 | 0 | 0 | 0% |
| `request_close_issue` | 72 | 6 | 0 | 8.3% |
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
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 4 | 0 | 1 | 0% |
| `get_workflow_run` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `get_job_log` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `mark_ready_for_review` | 1 | 0 | 0 | 0% |
| `search_public_issues` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,956 | 62.6% |
| `edit` | 619 | 13.1% |
| `search` | 610 | 12.9% |
| `open` | 313 | 6.6% |
| `verify` | 225 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 97 | 77.6% |
| `web-search` | 9 | 7.2% |
| `testing` | 7 | 5.6% |
| `object-design` | 4 | 3.2% |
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
| **Atomaton Runner** | (all) | 449 |
| Atomaton Runner | `api graphql` | 88 |
| Atomaton Runner | `api repos/:repo/actions/artifacts/:n/zip` | 66 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 55 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 51 |
| Atomaton Runner | `run list` | 39 |
| Atomaton Runner | `pr view` | 34 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 16 |
| Atomaton Runner | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 10 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 8 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 8 |
| Atomaton Runner | `api rate_limit` | 6 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 6 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |
| Atomaton Runner | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 6 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 5 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 5 |
| Atomaton Runner | `label create` | 5 |
| Atomaton Runner | `api repos/:repo/compare/main...84471e4095ccfbcdc3b5e5c6ae7884f0da27187b` | 4 |
| Atomaton Runner | `api repos/:repo/actions/artifacts` | 3 |
| Atomaton Runner | `api repos/:repo/collaborators` | 3 |
| Atomaton Runner | `api repos/:repo/issues/comments` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 3 |
| Atomaton Runner | `pr list` | 3 |
| Atomaton Runner | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 2 |
| Atomaton Runner | `workflow run` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| **Atomaton Manual Comment** | (all) | 159 |
| Atomaton Manual Comment | `api graphql` | 40 |
| Atomaton Manual Comment | `run list` | 22 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 21 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 19 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 14 |
| Atomaton Manual Comment | `api repos/:repo/actions/artifacts/:n/zip` | 11 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n` | 3 |
| Atomaton Manual Comment | `workflow run` | 3 |
| Atomaton Manual Comment | `api rate_limit` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Manual Comment | `label create` | 2 |
| Atomaton Manual Comment | `pr list` | 2 |
| Atomaton Manual Comment | `pr view` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/artifacts` | 1 |
| Atomaton Manual Comment | `api repos/:repo/collaborators` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-297` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-299` | 1 |
| Atomaton Manual Comment | `api repos/:repo/git/refs/heads/atomaton/issue-299` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments` | 1 |
| Atomaton Manual Comment | `issue comment` | 1 |
| **Atomaton Validate PR** | (all) | 152 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 59 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 22 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 17 |
| Atomaton Validate PR | `pr view` | 11 |
| Atomaton Validate PR | `api graphql` | 8 |
| Atomaton Validate PR | `run list` | 8 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 5 |
| Atomaton Validate PR | `workflow run` | 4 |
| Atomaton Validate PR | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/compare/f39b8a4a9757c2a5aff29d98600d939a725450af...e19ec7c088cf9b8863fd93d16e180983981da433` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/87480b6d43f03215bb08c9533803ac6ce3ba2de5/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 1 |
| Atomaton Validate PR | `issue comment` | 1 |
| Atomaton Validate PR | `label create` | 1 |
| Atomaton Validate PR | `release download` | 1 |
| Atomaton Validate PR | `workflow view` | 1 |
| **Atomaton Patrol** | (all) | 131 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 43 |
| Atomaton Patrol | `api graphql` | 15 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 13 |
| Atomaton Patrol | `run list` | 9 |
| Atomaton Patrol | `api repos/:repo/issues` | 8 |
| Atomaton Patrol | `api rate_limit` | 6 |
| Atomaton Patrol | `pr view` | 6 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Patrol | `api repos/:repo/rules/branches/main` | 4 |
| Atomaton Patrol | `issue list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Patrol | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Patrol | `label create` | 2 |
| Atomaton Patrol | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/87480b6d43f03215bb08c9533803ac6ce3ba2de5/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/compare/main...1b6f6ca03454b03ffef821877a92e5e83860add4` | 1 |
| Atomaton Patrol | `api repos/:repo/compare/main...e19ec7c088cf9b8863fd93d16e180983981da433` | 1 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| **Atomaton Run Watch** | (all) | 90 |
| Atomaton Run Watch | `run list` | 28 |
| Atomaton Run Watch | `api repos/:repo/issues/:n` | 16 |
| Atomaton Run Watch | `api graphql` | 12 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/comments` | 11 |
| Atomaton Run Watch | `api rate_limit` | 8 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels` | 3 |
| Atomaton Run Watch | `label create` | 3 |
| Atomaton Run Watch | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Run Watch | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton Run Watch | `pr view` | 2 |
| Atomaton Run Watch | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 1 |
| Atomaton Run Watch | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| **Atomaton Sub-Issue Closed** | (all) | 39 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/comments` | 17 |
| Atomaton Sub-Issue Closed | `api graphql` | 14 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n` | 4 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues` | 2 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton Sub-Issue Closed | `pr list` | 1 |
| **Atomaton PR Closed** | (all) | 8 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 2 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/1b6f6ca03454b03ffef821877a92e5e83860add4/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton Deploy** | (all) | 6 |
| Atomaton Deploy | `api repos/:repo/git/matching-refs/tags` | 3 |
| Atomaton Deploy | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton Deploy | `api repos/:repo/compare/f39b8a4a9757c2a5aff29d98600d939a725450af...72e0056397f091f477f70a920a8d91c354124916` | 1 |
| **Atomaton Check** | (all) | 4 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Check | `api repos/:repo/releases/latest` | 2 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |
| **Atomaton Deploy Entry** | (all) | 1 |
| Atomaton Deploy Entry | `workflow run` | 1 |

Total: 1041 calls.

### By hour

| hour (UTC) | runs | calls | by workflow |
| --- | --- | --- | --- |
| 2026-12-22 21:00 | 3 | 112 | Atomaton Patrol: 110, Atomaton New Release: 2 |
| 2026-12-22 22:00 | 7 | 553 | Atomaton Patrol: 126, Atomaton Validate PR: 231, Atomaton Check: 1, Atomaton New Release: 3, Atomaton Update: 192, Atomaton Deploy Entry: 0 |
| 2026-12-22 23:00 | 3 | 138 | Atomaton Patrol: 136, Atomaton New Release: 2 |
| 2026-12-23 00:00 | 3 | 138 | Atomaton Patrol: 136, Atomaton New Release: 2 |
| 2026-12-23 01:00 | 10 | 394 | Atomaton Run Watch: 25, Atomaton Validate PR: 29, Atomaton PR Closed: 8, Atomaton Deploy: 4, Atomaton Deploy Entry: 1, Atomaton Patrol: 136, Atomaton Manual Comment: 18, Atomaton New Release: 2, Atomaton Runner: 171 |
| 2026-12-23 02:00 | 18 | 717 | Atomaton Validate PR: 123, Atomaton Check: 4, Atomaton Runner: 278, Atomaton Manual Comment: 141, Atomaton Sub-Issue Closed: 39, Atomaton Patrol: 63, Atomaton Run Watch: 65, Atomaton New Release: 2, Atomaton Deploy: 2 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | core.used Δ |
| --- | --- | --- | --- | --- |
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
| **51223862444#1** |  |  | 108 | 66 |
| 51223862444 | Atomaton Manual Comment / parse | `run list` | 4 |  |
| 51223862444 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 3 |  |
| 51223862444 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |
| 51223862444 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |
| 51223862444 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |
| 51223862444 | Atomaton Manual Comment / run | `api graphql` | 35 |  |
| 51223862444 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n` | 13 |  |
| 51223862444 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/comments` | 13 |  |
| 51223862444 | Atomaton Manual Comment / run | `api repos/:repo/actions/artifacts/:n/zip` | 11 |  |
| 51223862444 | Atomaton Manual Comment / run | `run list` | 8 |  |
| 51223862444 | Atomaton Manual Comment / run | `api repos/:repo/issues/comments/:n` | 3 |  |
| 51223862444 | Atomaton Manual Comment / run | `api rate_limit` | 2 |  |
| 51223862444 | Atomaton Manual Comment / run | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51223862444 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51223862444 | Atomaton Manual Comment / run | `label create` | 2 |  |
| 51223862444 | Atomaton Manual Comment / run | `api repos/:repo/actions/artifacts` | 1 |  |
| 51223862444 | Atomaton Manual Comment / run | `api repos/:repo/collaborators` | 1 |  |
| 51223862444 | Atomaton Manual Comment / run | `api repos/:repo/git/matching-refs/heads/atomaton/issue-297` | 1 |  |
| 51223862444 | Atomaton Manual Comment / run | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |
| 51223862444 | Atomaton Manual Comment / run | `api repos/:repo/issues/comments` | 1 |  |
| 51223862444 | Atomaton Manual Comment / run | `pr list` | 1 |  |
| **51223926320#1** |  |  | 2 |  |
| 51223926320 | Atomaton Check / checks-w1 | `api repos/:repo/releases/latest` | 1 |  |
| 51223926320 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |
| **51223377761#1** |  |  | 133 | 64 |
| 51223377761 | Atomaton Runner / run | `api graphql` | 29 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 18 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 15 |  |
| 51223377761 | Atomaton Runner / run | `run list` | 15 |  |
| 51223377761 | Atomaton Runner / run | `pr view` | 11 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 4 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 4 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |
| 51223377761 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/actions/artifacts/:n/zip` | 2 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/compare/main...84471e4095ccfbcdc3b5e5c6ae7884f0da27187b` | 2 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51223377761 | Atomaton Runner / run | `label create` | 2 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/actions/artifacts` | 1 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/commits/e19ec7c088cf9b8863fd93d16e180983981da433/check-runs` | 1 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/issues/comments` | 1 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51223377761 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51223377761 | Atomaton Runner / run | `pr list` | 1 |  |
| 51223377761 | Atomaton Runner / run | `workflow run` | 1 |  |
| **51224064248#1** |  |  | 33 |  |
| 51224064248 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |
| 51224064248 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 4 |  |
| 51224064248 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |
| 51224064248 | Atomaton Validate PR / validate | `run list` | 4 |  |
| 51224064248 | Atomaton Validate PR / validate | `api graphql` | 3 |  |
| 51224064248 | Atomaton Validate PR / validate | `pr view` | 3 |  |
| 51224064248 | Atomaton Validate PR / validate | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 2 |  |
| 51224064248 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 2 |  |
| 51224064248 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51224064248 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |
| 51224064248 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51224064248 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |
| 51224064248 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 1 |  |
| 51224064248 | Atomaton Validate PR / validate | `label create` | 1 |  |
| **51225284141#1** |  |  | 73 |  |
| 51225284141 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 53 |  |
| 51225284141 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 5 |  |
| 51225284141 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |
| 51225284141 | Atomaton Validate PR / validate | `pr view` | 2 |  |
| 51225284141 | Atomaton Validate PR / validate | `workflow run` | 2 |  |
| 51225284141 | Atomaton Validate PR / validate | `api graphql` | 1 |  |
| 51225284141 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |
| 51225284141 | Atomaton Validate PR / validate | `api repos/:repo/commits/87480b6d43f03215bb08c9533803ac6ce3ba2de5/check-runs` | 1 |  |
| 51225284141 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |
| 51225284141 | Atomaton Validate PR / validate | `issue comment` | 1 |  |
| 51225284141 | Atomaton Validate PR / validate | `workflow view` | 1 |  |
| **51225323048#1** |  |  | 17 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api graphql` | 3 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 3 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 2 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api repos/:repo/git/matching-refs/heads/atomaton/issue-299` | 1 |  |
| 51225323048 | Atomaton Manual Comment / parse | `api repos/:repo/git/refs/heads/atomaton/issue-299` | 1 |  |
| 51225323048 | Atomaton Manual Comment / parse | `issue comment` | 1 |  |
| 51225323048 | Atomaton Manual Comment / parse | `pr list` | 1 |  |
| 51225323048 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |
| **51225326481#1** |  |  | 2 |  |
| 51225326481 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51225326481 | Atomaton New Release / notify | `issue list` | 1 |  |
| **51225586917#1** |  |  | 39 |  |
| 51225586917 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |
| 51225586917 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |
| 51225586917 | Atomaton Sub-Issue Closed / stop-run | `api graphql` | 3 |  |
| 51225586917 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51225586917 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n` | 1 |  |
| 51225586917 | Atomaton Sub-Issue Closed / stop-run | `pr list` | 1 |  |
| 51225586917 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n` | 1 |  |
| 51225586917 | Atomaton Sub-Issue Closed / check | `api graphql` | 1 |  |
| 51225586917 | Atomaton Sub-Issue Closed / dashboard | `api graphql` | 10 |  |
| 51225586917 | Atomaton Sub-Issue Closed / prune | `api repos/:repo/issues/:n/comments` | 14 |  |
| 51225586917 | Atomaton Sub-Issue Closed / prune | `api repos/:repo/issues` | 2 |  |
| **51225629418#1** |  |  | 2 |  |
| 51225629418 | Atomaton Check / checks-w1 | `api repos/:repo/releases/latest` | 1 |  |
| 51225629418 | Atomaton Check / atomaton-check | `api repos/:repo/issues/:n/comments` | 1 |  |
| **51225542130#1** |  |  | 25 | 8 |
| 51225542130 | Atomaton Run Watch / watch | `run list` | 8 |  |
| 51225542130 | Atomaton Run Watch / watch | `api graphql` | 4 |  |
| 51225542130 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n` | 4 |  |
| 51225542130 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51225542130 | Atomaton Run Watch / watch | `api rate_limit` | 2 |  |
| 51225542130 | Atomaton Run Watch / watch | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51225542130 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51225542130 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |
| 51225542130 | Atomaton Run Watch / watch | `label create` | 1 |  |
| **51225602515#1** |  |  | 16 | 0 |
| 51225602515 | Atomaton Run Watch / watch | `api graphql` | 4 |  |
| 51225602515 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n` | 4 |  |
| 51225602515 | Atomaton Run Watch / watch | `run list` | 4 |  |
| 51225602515 | Atomaton Run Watch / watch | `api rate_limit` | 2 |  |
| 51225602515 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/comments` | 2 |  |
| **51225617923#1** |  |  | 63 | 7 |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 21 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 8 |  |
| 51225617923 | Atomaton Patrol / patrol | `api graphql` | 6 |  |
| 51225617923 | Atomaton Patrol / patrol | `run list` | 5 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51225617923 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs/:n` | 2 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/labels` | 2 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 2 |  |
| 51225617923 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51225617923 | Atomaton Patrol / patrol | `label create` | 2 |  |
| 51225617923 | Atomaton Patrol / patrol | `pr view` | 2 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 1 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/commits/87480b6d43f03215bb08c9533803ac6ce3ba2de5/check-runs` | 1 |  |
| 51225617923 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |
| **51225794121#1** |  |  | 16 |  |
| 51225794121 | Atomaton Manual Comment / parse | `run list` | 5 |  |
| 51225794121 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 3 |  |
| 51225794121 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |
| 51225794121 | Atomaton Manual Comment / parse | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |
| 51225794121 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |
| 51225794121 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |
| 51225794121 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 1 |  |
| 51225794121 | Atomaton Manual Comment / parse | `pr view` | 1 |  |
| 51225794121 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |
| **51226651718#1** |  |  | 17 |  |
| 51226651718 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |
| 51226651718 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |
| 51226651718 | Atomaton Validate PR / validate | `pr view` | 2 |  |
| 51226651718 | Atomaton Validate PR / validate | `api graphql` | 1 |  |
| 51226651718 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |
| 51226651718 | Atomaton Validate PR / validate | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 1 |  |
| 51226651718 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |
| 51226651718 | Atomaton Validate PR / validate | `workflow run` | 1 |  |
| **51226697883#1** |  |  | 24 | 3 |
| 51226697883 | Atomaton Run Watch / watch | `run list` | 8 |  |
| 51226697883 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n` | 4 |  |
| 51226697883 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/comments` | 3 |  |
| 51226697883 | Atomaton Run Watch / watch | `api graphql` | 2 |  |
| 51226697883 | Atomaton Run Watch / watch | `api rate_limit` | 2 |  |
| 51226697883 | Atomaton Run Watch / watch | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 1 |  |
| 51226697883 | Atomaton Run Watch / watch | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51226697883 | Atomaton Run Watch / watch | `api repos/:repo/rules/branches/main` | 1 |  |
| 51226697883 | Atomaton Run Watch / watch | `label create` | 1 |  |
| 51226697883 | Atomaton Run Watch / watch | `pr view` | 1 |  |
| **51227459900#1** |  |  | 2 |  |
| 51227459900 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |
| 51227459900 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |
| **51227112558#1** |  |  | 145 | 72 |
| 51227112558 | Atomaton Runner / run | `api graphql` | 29 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/actions/artifacts/:n/zip` | 23 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 17 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 16 |  |
| 51227112558 | Atomaton Runner / run | `pr view` | 12 |  |
| 51227112558 | Atomaton Runner / run | `run list` | 12 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/commits/84471e4095ccfbcdc3b5e5c6ae7884f0da27187b/check-runs` | 6 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 6 |  |
| 51227112558 | Atomaton Runner / run | `api rate_limit` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/compare/main...84471e4095ccfbcdc3b5e5c6ae7884f0da27187b` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 2 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/actions/artifacts` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/issues/comments` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |
| 51227112558 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |
| 51227112558 | Atomaton Runner / run | `label create` | 1 |  |
| 51227112558 | Atomaton Runner / run | `pr list` | 1 |  |
