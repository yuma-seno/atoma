# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-31.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 36 | 0% | 73 | 505 | 7 | 9.0 |
| Last 30 days | 587 | 2.4% | 83 | 1,714 | 9 | 8.0 |
| Last year | 625 | 3.2% | 85 | 1,714 | 9 | 8.0 |
| All time | 625 | 3.2% | 85 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 605 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

20 sessions.

**Ran to an end without a report:** 5 of 20 sessions whose last run the core recorded as `completed` — 25%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**13,294,265 tokens** over 25 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**85.2% of that prompt was served from cache**, over the 24 of 25 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 369,523 | 1,213,956 | 1,740,821 | 1,740,821 | 13,294,265 |
| messages per session | 56 | 120 | 131 | 131 | 1,270 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 9 | 45% |
| `engineer` | 6 | 30% |
| `atomaton` | 5 | 25% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 162 | 1 | 0 | 0.6% |
| `bash` | 106 | 5 | 2 | 4.7% |
| `grep` | 69 | 4 | 1 | 5.8% |
| `load_skill` | 36 | 1 | 0 | 2.8% |
| `check_merge_readiness` | 23 | 0 | 0 | 0% |
| `get_issue_comments` | 18 | 0 | 0 | 0% |
| `fetch` | 17 | 2 | 0 | 11.8% |
| `commit_and_push` | 11 | 0 | 0 | 0% |
| `get_pr` | 10 | 0 | 0 | 0% |
| `get_issue` | 8 | 0 | 0 | 0% |
| `get_pr_diff` | 8 | 0 | 0 | 0% |
| `get_workflow_run` | 7 | 0 | 0 | 0% |
| `read_public_thread` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 1 | 0% |
| `search_public_issues` | 6 | 0 | 0 | 0% |
| `create_pr` | 5 | 0 | 0 | 0% |
| `edit` | 5 | 0 | 0 | 0% |
| `get_pr_reviews` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `glob` | 4 | 1 | 0 | 25% |
| `merge_pr` | 4 | 1 | 0 | 25% |
| `update_pr` | 4 | 0 | 0 | 0% |
| `get_job_log` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `request_close_issue` | 3 | 0 | 0 | 0% |
| `search_code` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 1 | 0 | 50% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 2 | 0 | 100% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 51 | 48.1% |
| `open` | 21 | 19.8% |
| `edit` | 15 | 14.2% |
| `search` | 11 | 10.4% |
| `verify` | 8 | 7.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 18 | 50% |
| `testing` | 11 | 30.6% |
| `object-design` | 6 | 16.7% |
| `pipeline-setup` | 1 | 2.8% |

## Last 30 days

250 sessions.

**Ran to an end without a report:** 51 of 246 sessions whose last run the core recorded as `completed` — 20.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**388,083,127 tokens** over 305 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.4% of that prompt was served from cache**, over the 302 of 305 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 554,359 | 3,101,649 | 11,157,973 | 25,491,973 | 388,083,127 |
| messages per session | 68 | 227 | 519 | 632 | 24,668 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 94 | 37.6% |
| `engineer` | 76 | 30.4% |
| `atomaton` | 68 | 27.2% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,428 | 106 | 93 | 2.4% |
| `read` | 2,484 | 27 | 17 | 1.1% |
| `grep` | 1,272 | 21 | 2 | 1.7% |
| `edit` | 950 | 44 | 0 | 4.6% |
| `fetch` | 331 | 39 | 0 | 11.8% |
| `check_merge_readiness` | 199 | 0 | 0 | 0% |
| `commit_and_push` | 186 | 9 | 1 | 4.8% |
| `get_issue_comments` | 173 | 0 | 0 | 0% |
| `get_pr` | 172 | 0 | 2 | 0% |
| `get_check_runs` | 164 | 5 | 0 | 3% |
| `load_skill` | 163 | 2 | 0 | 1.2% |
| `get_issue` | 136 | 0 | 0 | 0% |
| `create_pr` | 134 | 19 | 0 | 14.2% |
| `get_pr_diff` | 101 | 4 | 0 | 4% |
| `list` | 97 | 0 | 0 | 0% |
| `get_branch` | 84 | 0 | 0 | 0% |
| `merge_pr` | 78 | 2 | 0 | 2.6% |
| `glob` | 77 | 2 | 0 | 2.6% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 71 | 6 | 0 | 8.5% |
| `update_pr` | 55 | 1 | 0 | 1.8% |
| `write` | 47 | 0 | 0 | 0% |
| `list_pr_review_comments` | 43 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 36 | 0 | 2 | 0% |
| `search_code` | 33 | 0 | 0 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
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
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `list_issues` | 4 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,778 | 62.7% |
| `edit` | 610 | 13.8% |
| `search` | 554 | 12.5% |
| `open` | 259 | 5.8% |
| `verify` | 227 | 5.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 118 | 72.4% |
| `testing` | 22 | 13.5% |
| `object-design` | 10 | 6.1% |
| `web-search` | 9 | 5.5% |
| `pipeline-setup` | 3 | 1.8% |
| `vector-design` | 1 | 0.6% |

## Last year

268 sessions.

**Ran to an end without a report:** 57 of 263 sessions whose last run the core recorded as `completed` — 21.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**401,007,299 tokens** over 320 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.3% of that prompt was served from cache**, over the 317 of 320 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 564,421 | 3,044,838 | 11,157,973 | 25,491,973 | 401,007,299 |
| messages per session | 70 | 227 | 519 | 632 | 26,615 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 101 | 37.7% |
| `engineer` | 83 | 31% |
| `atomaton` | 72 | 26.9% |
| `architect` | 7 | 2.6% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,937 | 118 | 98 | 2.4% |
| `read` | 2,677 | 28 | 17 | 1% |
| `grep` | 1,360 | 22 | 2 | 1.6% |
| `edit` | 1,022 | 45 | 0 | 4.4% |
| `fetch` | 349 | 39 | 0 | 11.2% |
| `check_merge_readiness` | 208 | 0 | 0 | 0% |
| `commit_and_push` | 198 | 9 | 1 | 4.5% |
| `get_pr` | 188 | 0 | 2 | 0% |
| `get_issue_comments` | 180 | 0 | 0 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `load_skill` | 174 | 2 | 0 | 1.1% |
| `create_pr` | 145 | 22 | 0 | 15.2% |
| `get_issue` | 142 | 0 | 0 | 0% |
| `get_pr_diff` | 108 | 4 | 0 | 3.7% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `merge_pr` | 81 | 2 | 0 | 2.5% |
| `get_pr_reviews` | 80 | 0 | 0 | 0% |
| `request_close_issue` | 79 | 6 | 0 | 7.6% |
| `update_pr` | 55 | 1 | 0 | 1.8% |
| `write` | 53 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 42 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 36 | 0 | 2 | 0% |
| `list_prs` | 27 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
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
| `list_issues` | 5 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,077 | 62.3% |
| `edit` | 650 | 13.2% |
| `search` | 629 | 12.7% |
| `open` | 341 | 6.9% |
| `verify` | 240 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 124 | 71.3% |
| `testing` | 22 | 12.6% |
| `object-design` | 10 | 5.7% |
| `web-search` | 9 | 5.2% |
| `pipeline-setup` | 3 | 1.7% |
| `environment` | 2 | 1.1% |
| `writing/japanese` | 2 | 1.1% |
| `delivery/pipeline-setup` | 1 | 0.6% |
| `vector-design` | 1 | 0.6% |

## All time

283 sessions.

**Ran to an end without a report:** 57 of 263 sessions whose last run the core recorded as `completed` — 21.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 15 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**401,007,299 tokens** over 320 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.3% of that prompt was served from cache**, over the 317 of 320 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 564,421 | 3,044,838 | 11,157,973 | 25,491,973 | 401,007,299 |
| messages per session | 66 | 220 | 519 | 632 | 26,668 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 104 | 36.7% |
| `engineer` | 94 | 33.2% |
| `atomaton` | 73 | 25.8% |
| `architect` | 7 | 2.5% |
| `antigravity-engineer` | 2 | 0.7% |
| `antigravity-test` | 2 | 0.7% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,937 | 118 | 98 | 2.4% |
| `read` | 2,677 | 28 | 17 | 1% |
| `grep` | 1,360 | 22 | 2 | 1.6% |
| `edit` | 1,022 | 45 | 0 | 4.4% |
| `fetch` | 349 | 39 | 0 | 11.2% |
| `check_merge_readiness` | 208 | 0 | 0 | 0% |
| `commit_and_push` | 198 | 9 | 1 | 4.5% |
| `get_pr` | 188 | 0 | 2 | 0% |
| `get_issue_comments` | 180 | 0 | 0 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `load_skill` | 174 | 2 | 0 | 1.1% |
| `create_pr` | 145 | 22 | 0 | 15.2% |
| `get_issue` | 142 | 0 | 0 | 0% |
| `get_pr_diff` | 108 | 4 | 0 | 3.7% |
| `list` | 103 | 1 | 0 | 1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 86 | 2 | 0 | 2.3% |
| `merge_pr` | 81 | 2 | 0 | 2.5% |
| `get_pr_reviews` | 80 | 0 | 0 | 0% |
| `request_close_issue` | 79 | 6 | 0 | 7.6% |
| `update_pr` | 55 | 1 | 0 | 1.8% |
| `write` | 53 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 42 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 36 | 0 | 2 | 0% |
| `list_prs` | 27 | 0 | 2 | 0% |
| `merge_base_into_branch` | 24 | 3 | 1 | 12.5% |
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
| `list_issues` | 5 | 0 | 0 | 0% |
| `list_workflow_runs` | 5 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,077 | 62.3% |
| `edit` | 650 | 13.2% |
| `search` | 629 | 12.7% |
| `open` | 341 | 6.9% |
| `verify` | 240 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 124 | 71.3% |
| `testing` | 22 | 12.6% |
| `object-design` | 10 | 5.7% |
| `web-search` | 9 | 5.2% |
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
| `atomaton-github-mcp/get_issue_comments` | 16 | 52 | 3.3 | `api graphql` 36, `issue view` 16 |
| `atomaton-search-mcp/search_issues` | 4 | 40 | 10.0 | `api repos/:repo/issues/:n/comments` 26, `api repos/:repo/issues` 12, `api rate_limit` 2 |
| `atomaton-github-mcp/commit_and_push` | 8 | 37 | 4.6 | `pr list` 8, `api repos/:repo/issues/:n/comments` 5, `api repos/:repo/pulls/:n/files` 5, `run list` 5, `workflow run` 5, `api graphql` 3, `api repos/:repo/actions/runs/:n/jobs` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1 |
| `atomaton-github-mcp/create_pr` | 3 | 37 | 12.3 | `api repos/:repo/issues/:n/comments` 9, `api graphql` 3, `api repos/:repo/collaborators` 3, `api repos/:repo/issues/:n` 3, `api repos/:repo/issues/comments/:n` 3, `api repos/:repo/pulls/:n/files` 3, `issue comment` 3, `pr create` 3, `run list` 3, `workflow run` 3, `api repos/:repo/actions/runs/:n/jobs` 1 |
| `atomaton-github-mcp/request_close_issue` | 3 | 21 | 7.0 | `api graphql` 6, `api repos/:repo/issues/:n` 6, `issue comment` 3, `issue view` 3, `api repos/:repo/git/matching-refs/heads/atomaton/issue-362` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-368` 1, `api repos/:repo/git/matching-refs/heads/atomaton/issue-376` 1 |
| `atomaton-github-mcp/get_issue` | 5 | 20 | 4.0 | `api graphql` 15, `issue view` 5 |
| `atomaton-github-mcp/update_pr` | 4 | 20 | 5.0 | `api repos/:repo/collaborators` 4, `api repos/:repo/issues/:n` 4, `api repos/:repo/issues/:n/comments` 4, `pr edit` 4, `pr view` 4 |
| `atomaton-github-public-mcp/read_public_thread` | 6 | 16 | 2.7 | `api repos/:repo/issues/:n` 6, `api repos/:repo/issues/:n/comments` 6, `api repos/:repo/pulls/:n/reviews` 4 |
| `atomaton-github-mcp/get_workflow_run` | 7 | 14 | 2.0 | `api repos/:repo/actions/runs/:n` 7, `api repos/:repo/actions/runs/:n/jobs` 7 |
| `atomaton-github-mcp/get_pr` | 10 | 10 | 1.0 | `pr view` 10 |
| `atomaton-github-mcp/get_pr_diff` | 10 | 10 | 1.0 | `api repos/:repo/pulls/:n` 10 |
| `atomaton-github-public-mcp/search_public_issues` | 5 | 10 | 2.0 | `api rate_limit` 5, `api search/issues` 5 |
| `atomaton-github-mcp/merge_base_into_branch` | 2 | 9 | 4.5 | `api graphql` 2, `api repos/:repo/actions/runs/:n/jobs` 1, `api repos/:repo/issues/:n/comments` 1, `api repos/:repo/pulls/:n/files` 1, `pr list` 1, `pr view` 1, `run list` 1, `workflow run` 1 |
| `atomaton-github-mcp/get_pr_reviews` | 7 | 7 | 1.0 | `pr view` 7 |
| `atomaton-github-mcp/list_prs` | 3 | 6 | 2.0 | `api graphql` 3, `pr list` 3 |
| `atomaton-github-mcp/get_job_log` | 3 | 3 | 1.0 | `api repos/:repo/actions/jobs/:n/logs` 3 |
| `atomaton-github-mcp/list_workflow_runs` | 2 | 2 | 1.0 | `api repos/:repo/actions/runs` 2 |
| `atomaton-github-mcp/list_issues` | 1 | 2 | 2.0 | `api graphql` 1, `issue list` 1 |
| `atomaton-files-mcp/read` | 215 | 0 | 0.0 |  |
| `atomaton-shell-mcp/bash@untrusted` | 104 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep` | 69 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 13 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 10 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 8 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 4 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 4 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/list@untrusted` | 3 | 0 | 0.0 |  |
| `atomaton-search-mcp/search_code` | 3 | 0 | 0.0 |  |
| `atomaton-files-mcp/edit` | 2 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly_large` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Patrol** | (all) | 45 |
| Atomaton Patrol | `api graphql` | 16 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 3 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Validate PR** | (all) | 8 |
| Atomaton Validate PR | `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 1 |
| Atomaton Validate PR | `pr view` | 1 |
| Atomaton Validate PR | `workflow run` | 1 |
| Atomaton Validate PR | `workflow view` | 1 |
| **Atomaton Entry** | (all) | 3 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 2 |
| Atomaton Entry | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 58 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-31 03:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-31 04:00 | 3 | 56 | 0 | Atomaton New Release: 2, Atomaton Patrol: 54 |
| 2026-12-31 05:00 | 3 | 56 | 0 | Atomaton Patrol: 54, Atomaton New Release: 2 |
| 2026-12-31 06:00 | 11 | 187 | 9 | Atomaton Deploy Entry: 1, Atomaton Validate PR: 57, Atomaton New Release: 4, Atomaton Update: 19, Atomaton Patrol: 82, Atomaton PR Closed: 13, Atomaton Check: 7, Atomaton Deploy: 4 |
| 2026-12-31 07:00 | 4 | 50 | 0 | Atomaton New Release: 2, Atomaton Patrol: 45, Atomaton Entry: 3 |
| 2026-12-31 08:00 | 1 | 8 | 1 | Atomaton Validate PR: 8 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-31 03:00 | 4988 / 5000 | 4991 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 04:00 | 4987 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 05:00 | 4981 / 5000 | 4994 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 06:00 | 4927 / 5000 | 4972 / 5000 | 30 / 30 | 10 / 10 | 4976 / 5000 | 4927 / 5000 |
| 2026-12-31 07:00 | 4922 / 5000 | 4967 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-31 08:00 | unknown | unknown | unknown | unknown | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **52902315755#1** |  |  | 19 | 0 | 7 | 2 |
| 52902315755 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52902315755 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52902315755 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52902315755 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52902315755 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52902315755 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52902315755 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52902315755 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52902315755 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52902315755 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52906223610#1** |  |  | 2 | 0 |  |  |
| 52906223610 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52906223610 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **52906380396#1** |  |  | 36 | 0 | -14 | 5 |
| 52906380396 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52906380396 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52906380396 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52906380396 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52906380396 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52906380396 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 3 |  |  |  |
| 52906380396 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52906380396 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52906380396 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52906380396 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 52906380396 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52909612709#1** |  |  | 18 | 0 | 3 | 2 |
| 52909612709 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52909612709 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52909612709 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52909612709 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52909612709 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52909612709 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52909612709 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52909612709 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52909612709 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52914030579#1** |  |  | 4 | 0 |  |  |
| 52914030579 | Atomaton New Release / notify | `api rate_limit` | 1 |  |  |  |
| 52914030579 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52914030579 | Atomaton New Release / notify | `pr list` | 1 |  |  |  |
| 52914030579 | Atomaton New Release / notify | `workflow run` | 1 |  |  |  |
| **52914110897#1** |  |  | 0 | 0 |  |  |
| **52914064722#1** |  |  | 19 | 0 |  |  |
| 52914064722 | Atomaton Update / update | `pr list` | 3 |  |  |  |
| 52914064722 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 52914064722 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 52914064722 | Atomaton Update / update | `api rate_limit` | 1 |  |  |  |
| 52914064722 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 52914064722 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 52914064722 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52914064722 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 52914064722 | Atomaton Update / update | `api repos/:repo/statuses/f4ce24e525a8b533db06ce034b8247ef305e8eba` | 1 |  |  |  |
| 52914064722 | Atomaton Update / update | `issue comment` | 1 |  |  |  |
| 52914064722 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 52914064722 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 52914064722 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 52914064722 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 52914064722 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **52914124654#1** |  |  | 18 | 1 |  |  |
| 52914124654 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 52914124654 | Atomaton Validate PR / machinery | `api repos/:repo/compare/64973c8665e0b9e27e1970e983895d815e7cc08d...f4ce24e525a8b533db06ce034b8247ef305e8eba` | 1 |  |  |  |
| 52914124654 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 52914124654 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52914124654 | Atomaton Validate PR / validate | `api repos/:repo/commits/f4ce24e525a8b533db06ce034b8247ef305e8eba/check-runs` | 2 |  |  |  |
| 52914124654 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 52914124654 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52914124654 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52914124654 | Atomaton Validate PR / validate | `api repos/:repo/compare/64973c8665e0b9e27e1970e983895d815e7cc08d...f4ce24e525a8b533db06ce034b8247ef305e8eba` | 1 |  |  |  |
| 52914124654 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52914124654 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 52914124654 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52914124654 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **52914285616#1** |  |  | 51 | 2 | 10 | 11 |
| 52914285616 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52914285616 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 6 |  |  |  |
| 52914285616 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52914285616 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52914285616 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52914285616 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 52914285616 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 52914285616 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 52914285616 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 52914285616 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 52914285616 | Atomaton Patrol / patrol | `api graphql` | 1 |  |  |  |
| 52914285616 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52914285616 | Atomaton Patrol / patrol | `api repos/:repo/commits/f4ce24e525a8b533db06ce034b8247ef305e8eba/check-runs` | 1 |  |  |  |
| 52914285616 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 52914285616 | Atomaton Patrol / patrol | `pr view` | 1 |  |  |  |
| 52914285616 | Atomaton Patrol / dashboard | `api graphql` | 16 |  |  |  |
| 52914285616 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52914300464#1** |  |  | 7 | 0 |  |  |
| 52914300464 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 52914300464 | Atomaton Check / signal-validation | `api repos/:repo/commits/f4ce24e525a8b533db06ce034b8247ef305e8eba/check-runs` | 1 |  |  |  |
| 52914300464 | Atomaton Check / signal-validation | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52914300464 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52914300464 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 52914300464 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 52914300464 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **52914675319#1** |  |  | 39 | 5 |  |  |
| 52914675319 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 52914675319 | Atomaton Validate PR / machinery | `api repos/:repo/compare/64973c8665e0b9e27e1970e983895d815e7cc08d...f4ce24e525a8b533db06ce034b8247ef305e8eba` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 52914675319 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 52914675319 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 52914675319 | Atomaton Validate PR / validate | `api repos/:repo/commits/f4ce24e525a8b533db06ce034b8247ef305e8eba/check-runs` | 2 |  |  |  |
| 52914675319 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52914675319 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / validate | `api repos/:repo/commits/f4ce24e525a8b533db06ce034b8247ef305e8eba/statuses` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / validate | `api repos/:repo/compare/64973c8665e0b9e27e1970e983895d815e7cc08d...f4ce24e525a8b533db06ce034b8247ef305e8eba` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / auto-merge | `pr view` | 2 |  |  |  |
| 52914675319 | Atomaton Validate PR / auto-merge | `api rate_limit` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/f4ce24e525a8b533db06ce034b8247ef305e8eba/check-runs` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/f4ce24e525a8b533db06ce034b8247ef305e8eba/statuses` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...f4ce24e525a8b533db06ce034b8247ef305e8eba` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52914675319 | Atomaton Validate PR / auto-merge | `pr merge` | 1 |  |  |  |
| **52914896933#1** |  |  | 1 | 0 |  |  |
| 52914896933 | Atomaton Deploy Entry / hand-off | `workflow run` | 1 |  |  |  |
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
| **52924545896#1** |  |  | 9 | 0 | 3 | 0 |
| 52924545896 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 52924545896 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 52924545896 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 52924545896 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 1 |  |  |  |
| 52924545896 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 52924545896 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **52925557818#1** |  |  | 3 | 0 |  |  |
| 52925557818 | Atomaton Entry / route | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 52925557818 | Atomaton Entry / route | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| **52928140042#1** |  |  | 8 | 1 |  |  |
| 52928140042 | Atomaton Validate PR / validate | `api repos/:repo/commits/50ad91bfcdc6af0b7c8ec0de04a66ca603c9e8cb/check-runs` | 2 |  |  |  |
| 52928140042 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 52928140042 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 52928140042 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 52928140042 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 52928140042 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 52928140042 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
