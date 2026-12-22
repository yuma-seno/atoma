# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-22.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 139 | 0.7% | 34 | 631 | 7 | 6.8 |
| Last 30 days | 547 | 3.7% | 85 | 1,714 | 9 | 8.0 |
| Last year | 548 | 3.6% | 86 | 1,714 | 9 | 8.0 |
| All time | 548 | 3.6% | 86 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 528 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

62 sessions.

**Ran to an end without a report:** 7 of 62 sessions whose last run the core recorded as `completed` — 11.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**31,578,041 tokens** over 78 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**91.9% of that prompt was served from cache**, over the 76 of 78 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 245,162 | 788,927 | 4,624,979 | 4,624,979 | 31,578,041 |
| messages per session | 35 | 99 | 268 | 268 | 2,986 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 23 | 37.1% |
| `atomaton` | 17 | 27.4% |
| `engineer` | 17 | 27.4% |
| `architect` | 4 | 6.5% |
| `designer` | 1 | 1.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 384 | 9 | 11 | 2.3% |
| `read` | 219 | 9 | 4 | 4.1% |
| `grep` | 125 | 5 | 1 | 4% |
| `edit` | 77 | 2 | 0 | 2.6% |
| `create_pr` | 47 | 11 | 0 | 23.4% |
| `check_merge_readiness` | 46 | 0 | 0 | 0% |
| `commit_and_push` | 46 | 0 | 0 | 0% |
| `merge_pr` | 29 | 0 | 0 | 0% |
| `request_close_issue` | 19 | 1 | 0 | 5.3% |
| `load_skill` | 18 | 0 | 0 | 0% |
| `write` | 12 | 0 | 0 | 0% |
| `get_pr` | 11 | 0 | 0 | 0% |
| `create_sub_issue` | 10 | 1 | 0 | 10% |
| `delegate_large` | 9 | 0 | 0 | 0% |
| `fetch` | 9 | 1 | 0 | 11.1% |
| `glob` | 9 | 1 | 0 | 11.1% |
| `get_issue` | 8 | 0 | 0 | 0% |
| `get_pr_diff` | 7 | 0 | 0 | 0% |
| `list` | 7 | 0 | 0 | 0% |
| `merge_base_into_branch` | 7 | 0 | 1 | 0% |
| `get_check_runs` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `delegate_readonly` | 5 | 0 | 1 | 0% |
| `search_code` | 5 | 0 | 0 | 0% |
| `launch_sub_agent` | 3 | 0 | 0 | 0% |
| `search_issues` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `get_issue_comments` | 1 | 0 | 0 | 0% |
| `get_job_log` | 1 | 0 | 0 | 0% |
| `get_workflow_run` | 1 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 230 | 59.9% |
| `edit` | 75 | 19.5% |
| `open` | 36 | 9.4% |
| `search` | 30 | 7.8% |
| `verify` | 13 | 3.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 10 | 55.6% |
| `testing` | 5 | 27.8% |
| `object-design` | 2 | 11.1% |
| `vector-design` | 1 | 5.6% |

## Last 30 days

235 sessions.

**Ran to an end without a report:** 50 of 230 sessions whose last run the core recorded as `completed` — 21.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**363,499,351 tokens** over 267 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 265 of 267 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,448,809 | 12,145,033 | 25,491,973 | 363,499,351 |
| messages per session | 70 | 229 | 519 | 632 | 23,880 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 87 | 37% |
| `engineer` | 72 | 30.6% |
| `atomaton` | 64 | 27.2% |
| `architect` | 7 | 3% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,666 | 108 | 91 | 2.3% |
| `read` | 2,333 | 23 | 16 | 1% |
| `grep` | 1,201 | 12 | 1 | 1% |
| `edit` | 997 | 45 | 0 | 4.5% |
| `fetch` | 298 | 32 | 0 | 10.7% |
| `commit_and_push` | 174 | 9 | 0 | 5.2% |
| `get_check_runs` | 174 | 5 | 0 | 2.9% |
| `check_merge_readiness` | 171 | 0 | 0 | 0% |
| `get_pr` | 168 | 0 | 2 | 0% |
| `get_issue_comments` | 157 | 0 | 0 | 0% |
| `create_pr` | 132 | 21 | 0 | 15.9% |
| `get_issue` | 128 | 0 | 0 | 0% |
| `load_skill` | 118 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 93 | 4 | 0 | 4.3% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 71 | 5 | 0 | 7% |
| `merge_pr` | 70 | 0 | 0 | 0% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 44 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 1 | 1 | 6.7% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `read_public_thread` | 2 | 0 | 1 | 0% |
| `get_job_log` | 1 | 0 | 0 | 0% |
| `get_workflow_run` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,916 | 62.5% |
| `edit` | 610 | 13.1% |
| `search` | 606 | 13% |
| `open` | 309 | 6.6% |
| `verify` | 225 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 94 | 79.7% |
| `web-search` | 9 | 7.6% |
| `testing` | 5 | 4.2% |
| `environment` | 2 | 1.7% |
| `object-design` | 2 | 1.7% |
| `pipeline-setup` | 2 | 1.7% |
| `writing/japanese` | 2 | 1.7% |
| `delivery/pipeline-setup` | 1 | 0.8% |
| `vector-design` | 1 | 0.8% |

## Last year

235 sessions.

**Ran to an end without a report:** 50 of 230 sessions whose last run the core recorded as `completed` — 21.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**363,499,351 tokens** over 267 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 265 of 267 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,448,809 | 12,145,033 | 25,491,973 | 363,499,351 |
| messages per session | 70 | 229 | 519 | 632 | 23,880 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 87 | 37% |
| `engineer` | 72 | 30.6% |
| `atomaton` | 64 | 27.2% |
| `architect` | 7 | 3% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,666 | 108 | 91 | 2.3% |
| `read` | 2,333 | 23 | 16 | 1% |
| `grep` | 1,201 | 12 | 1 | 1% |
| `edit` | 997 | 45 | 0 | 4.5% |
| `fetch` | 298 | 32 | 0 | 10.7% |
| `commit_and_push` | 174 | 9 | 0 | 5.2% |
| `get_check_runs` | 174 | 5 | 0 | 2.9% |
| `check_merge_readiness` | 171 | 0 | 0 | 0% |
| `get_pr` | 168 | 0 | 2 | 0% |
| `get_issue_comments` | 157 | 0 | 0 | 0% |
| `create_pr` | 132 | 21 | 0 | 15.9% |
| `get_issue` | 128 | 0 | 0 | 0% |
| `load_skill` | 118 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 93 | 4 | 0 | 4.3% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 71 | 5 | 0 | 7% |
| `merge_pr` | 70 | 0 | 0 | 0% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 44 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 1 | 1 | 6.7% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `read_public_thread` | 2 | 0 | 1 | 0% |
| `get_job_log` | 1 | 0 | 0 | 0% |
| `get_workflow_run` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,916 | 62.5% |
| `edit` | 610 | 13.1% |
| `search` | 606 | 13% |
| `open` | 309 | 6.6% |
| `verify` | 225 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 94 | 79.7% |
| `web-search` | 9 | 7.6% |
| `testing` | 5 | 4.2% |
| `environment` | 2 | 1.7% |
| `object-design` | 2 | 1.7% |
| `pipeline-setup` | 2 | 1.7% |
| `writing/japanese` | 2 | 1.7% |
| `delivery/pipeline-setup` | 1 | 0.8% |
| `vector-design` | 1 | 0.8% |

## All time

247 sessions.

**Ran to an end without a report:** 50 of 230 sessions whose last run the core recorded as `completed` — 21.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**363,499,351 tokens** over 267 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 265 of 267 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 612,600 | 3,448,809 | 12,145,033 | 25,491,973 | 363,499,351 |
| messages per session | 67 | 228 | 519 | 632 | 23,918 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 87 | 35.2% |
| `engineer` | 83 | 33.6% |
| `atomaton` | 65 | 26.3% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,666 | 108 | 91 | 2.3% |
| `read` | 2,333 | 23 | 16 | 1% |
| `grep` | 1,201 | 12 | 1 | 1% |
| `edit` | 997 | 45 | 0 | 4.5% |
| `fetch` | 298 | 32 | 0 | 10.7% |
| `commit_and_push` | 174 | 9 | 0 | 5.2% |
| `get_check_runs` | 174 | 5 | 0 | 2.9% |
| `check_merge_readiness` | 171 | 0 | 0 | 0% |
| `get_pr` | 168 | 0 | 2 | 0% |
| `get_issue_comments` | 157 | 0 | 0 | 0% |
| `create_pr` | 132 | 21 | 0 | 15.9% |
| `get_issue` | 128 | 0 | 0 | 0% |
| `load_skill` | 118 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 93 | 4 | 0 | 4.3% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 71 | 5 | 0 | 7% |
| `merge_pr` | 70 | 0 | 0 | 0% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 44 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `create_root_issue` | 16 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `merge_base_into_branch` | 15 | 1 | 1 | 6.7% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `list_workflow_runs` | 2 | 0 | 0 | 0% |
| `read_public_thread` | 2 | 0 | 1 | 0% |
| `get_job_log` | 1 | 0 | 0 | 0% |
| `get_workflow_run` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,916 | 62.5% |
| `edit` | 610 | 13.1% |
| `search` | 606 | 13% |
| `open` | 309 | 6.6% |
| `verify` | 225 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 94 | 79.7% |
| `web-search` | 9 | 7.6% |
| `testing` | 5 | 4.2% |
| `environment` | 2 | 1.7% |
| `object-design` | 2 | 1.7% |
| `pipeline-setup` | 2 | 1.7% |
| `writing/japanese` | 2 | 1.7% |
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
| **Atomaton Runner** | (all) | 2671 |
| Atomaton Runner | `api repos/:repo/actions/artifacts/:n/zip` | 1592 |
| Atomaton Runner | `api graphql` | 282 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 159 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 146 |
| Atomaton Runner | `run list` | 112 |
| Atomaton Runner | `pr view` | 66 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 30 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 30 |
| Atomaton Runner | `api repos/:repo/actions/artifacts` | 23 |
| Atomaton Runner | `api rate_limit` | 18 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 18 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 18 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 17 |
| Atomaton Runner | `label create` | 17 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 16 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 12 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 12 |
| Atomaton Runner | `api repos/:repo/commits/845305aa2187a19dcc07089703b953711d180648/check-runs` | 10 |
| Atomaton Runner | `api repos/:repo/collaborators` | 9 |
| Atomaton Runner | `api repos/:repo/issues/comments` | 9 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 9 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 9 |
| Atomaton Runner | `pr list` | 9 |
| Atomaton Runner | `api repos/:repo/commits/74a27b292a6808bb7a7d4387456cca98840b4122/check-runs` | 6 |
| Atomaton Runner | `api repos/:repo/commits/d96e722617c4eb673e0d3b095215bb0103cc157e/check-runs` | 6 |
| Atomaton Runner | `workflow run` | 6 |
| Atomaton Runner | `api repos/:repo/commits/9cfd074bc0524c80e6d49d1432f88b26d5937a71/check-runs` | 4 |
| Atomaton Runner | `api repos/:repo/commits/cde4ca710885b3330fb35079c06548fbb99ee641/check-runs` | 4 |
| Atomaton Runner | `api repos/:repo/compare/main...845305aa2187a19dcc07089703b953711d180648` | 4 |
| Atomaton Runner | `api repos/:repo/pulls` | 3 |
| Atomaton Runner | `api repos/:repo/compare/main...74a27b292a6808bb7a7d4387456cca98840b4122` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...9cfd074bc0524c80e6d49d1432f88b26d5937a71` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...cde4ca710885b3330fb35079c06548fbb99ee641` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...d96e722617c4eb673e0d3b095215bb0103cc157e` | 2 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-299` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 2 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Runner | `api repos/:repo/git/matching-refs/heads/atomaton/issue-303` | 1 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| **Atomaton Validate PR** | (all) | 390 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 138 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 52 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 47 |
| Atomaton Validate PR | `pr view` | 31 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 19 |
| Atomaton Validate PR | `api graphql` | 17 |
| Atomaton Validate PR | `run list` | 16 |
| Atomaton Validate PR | `workflow run` | 9 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 8 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels` | 7 |
| Atomaton Validate PR | `label create` | 7 |
| Atomaton Validate PR | `api repos/:repo/commits/845305aa2187a19dcc07089703b953711d180648/check-runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Validate PR | `issue comment` | 4 |
| Atomaton Validate PR | `workflow view` | 4 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/9cfd074bc0524c80e6d49d1432f88b26d5937a71/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/b8889289f3e36ed809ca8a56333968442fed0e2c/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/cde4ca710885b3330fb35079c06548fbb99ee641/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/d10fad66723028ca50479cb0072b5820dd8a6132/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/d96e722617c4eb673e0d3b095215bb0103cc157e/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/faea734c25043b537be030e37df333bb1c13779b/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/2e875955562c582052edd875f5f61435a015fc97/check-runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/commits/74a27b292a6808bb7a7d4387456cca98840b4122/check-runs` | 1 |
| **Atomaton Patrol** | (all) | 221 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 64 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 30 |
| Atomaton Patrol | `api graphql` | 24 |
| Atomaton Patrol | `run list` | 16 |
| Atomaton Patrol | `api repos/:repo/issues` | 12 |
| Atomaton Patrol | `pr view` | 10 |
| Atomaton Patrol | `api rate_limit` | 9 |
| Atomaton Patrol | `api repos/:repo/rules/branches/main` | 8 |
| Atomaton Patrol | `issue list` | 6 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 5 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n` | 5 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels` | 5 |
| Atomaton Patrol | `label create` | 5 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 3 |
| Atomaton Patrol | `api repos/:repo/pulls/:n/files` | 3 |
| Atomaton Patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |
| Atomaton Patrol | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/2e875955562c582052edd875f5f61435a015fc97/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/74a27b292a6808bb7a7d4387456cca98840b4122/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/845305aa2187a19dcc07089703b953711d180648/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/9cfd074bc0524c80e6d49d1432f88b26d5937a71/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/b8889289f3e36ed809ca8a56333968442fed0e2c/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/d10fad66723028ca50479cb0072b5820dd8a6132/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/d96e722617c4eb673e0d3b095215bb0103cc157e/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/commits/faea734c25043b537be030e37df333bb1c13779b/check-runs` | 1 |
| Atomaton Patrol | `api repos/:repo/compare/main...74a27b292a6808bb7a7d4387456cca98840b4122` | 1 |
| Atomaton Patrol | `api repos/:repo/compare/main...9cfd074bc0524c80e6d49d1432f88b26d5937a71` | 1 |
| Atomaton Patrol | `workflow run` | 1 |
| **Atomaton Entry** | (all) | 198 |
| Atomaton Entry | `api repos/:repo/actions/artifacts/:n/zip` | 113 |
| Atomaton Entry | `api graphql` | 33 |
| Atomaton Entry | `api repos/:repo/issues/:n` | 13 |
| Atomaton Entry | `api repos/:repo/issues/:n/comments` | 13 |
| Atomaton Entry | `run list` | 8 |
| Atomaton Entry | `api repos/:repo/issues/comments/:n` | 4 |
| Atomaton Entry | `api rate_limit` | 2 |
| Atomaton Entry | `api repos/:repo/actions/artifacts` | 2 |
| Atomaton Entry | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Entry | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Entry | `label create` | 2 |
| Atomaton Entry | `api repos/:repo/collaborators` | 1 |
| Atomaton Entry | `api repos/:repo/git/matching-refs/heads/atomaton/issue-303` | 1 |
| Atomaton Entry | `api repos/:repo/issues/comments` | 1 |
| Atomaton Entry | `pr list` | 1 |
| **Atomaton Deploy** | (all) | 131 |
| Atomaton Deploy | `run view` | 100 |
| Atomaton Deploy | `api repos/:repo/git/matching-refs/tags` | 12 |
| Atomaton Deploy | `api repos/:repo/rules/branches/main` | 8 |
| Atomaton Deploy | `run list` | 4 |
| Atomaton Deploy | `workflow run` | 2 |
| Atomaton Deploy | `api repos/:repo/compare/323e21d47393a7afbe10d2df6b8f472275893732...aae70cf66d2960f3fd5175cf50ff5f044693ebe5` | 1 |
| Atomaton Deploy | `api repos/:repo/compare/d96b550fbb4858c8b6c8261c228805b67c5d4396...ab8f92b4bbbfa5e86ab2c6341e4e8029b0c0ce86` | 1 |
| Atomaton Deploy | `api repos/:repo/compare/main...323e21d47393a7afbe10d2df6b8f472275893732` | 1 |
| Atomaton Deploy | `api repos/:repo/compare/main...d96b550fbb4858c8b6c8261c228805b67c5d4396` | 1 |
| Atomaton Deploy | `api repos/:repo/compare/main...f3f37d074bbed3ed63f80407a2be772b12e82873` | 1 |
| **Atomaton Run Watch** | (all) | 116 |
| Atomaton Run Watch | `run list` | 36 |
| Atomaton Run Watch | `api repos/:repo/issues/:n` | 20 |
| Atomaton Run Watch | `api graphql` | 14 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/comments` | 14 |
| Atomaton Run Watch | `api rate_limit` | 10 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels` | 4 |
| Atomaton Run Watch | `label create` | 4 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 3 |
| Atomaton Run Watch | `api repos/:repo/rules/branches/main` | 3 |
| Atomaton Run Watch | `pr view` | 3 |
| Atomaton Run Watch | `api repos/:repo/actions/runs/:n` | 1 |
| Atomaton Run Watch | `api repos/:repo/commits/74a27b292a6808bb7a7d4387456cca98840b4122/check-runs` | 1 |
| Atomaton Run Watch | `api repos/:repo/commits/845305aa2187a19dcc07089703b953711d180648/check-runs` | 1 |
| Atomaton Run Watch | `api repos/:repo/commits/d96e722617c4eb673e0d3b095215bb0103cc157e/check-runs` | 1 |
| Atomaton Run Watch | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| **Atomaton Manual Comment** | (all) | 51 |
| Atomaton Manual Comment | `run list` | 15 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 12 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 7 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 3 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 3 |
| Atomaton Manual Comment | `pr view` | 3 |
| Atomaton Manual Comment | `workflow run` | 3 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| **Atomaton PR Closed** | (all) | 34 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 10 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 8 |
| Atomaton PR Closed | `api graphql` | 4 |
| Atomaton PR Closed | `pr view` | 4 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 2 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 2 |
| Atomaton PR Closed | `workflow run` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/9cfd074bc0524c80e6d49d1432f88b26d5937a71/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/commits/cde4ca710885b3330fb35079c06548fbb99ee641/check-runs` | 1 |
| **Atomaton Sub-Issue Closed** | (all) | 29 |
| Atomaton Sub-Issue Closed | `api graphql` | 14 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/comments` | 6 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n` | 4 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues` | 2 |
| Atomaton Sub-Issue Closed | `api repos/:repo/git/matching-refs/heads/atomaton/issue-303` | 1 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |
| Atomaton Sub-Issue Closed | `pr list` | 1 |
| **Atomaton Check** | (all) | 12 |
| Atomaton Check | `api repos/:repo/releases/latest` | 8 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 4 |
| **Atomaton Deploy Entry** | (all) | 2 |
| Atomaton Deploy Entry | `workflow run` | 2 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 3857 calls.

### By hour

| hour (UTC) | runs | calls | by workflow |
| --- | --- | --- | --- |
| 2026-12-22 11:00 | 3 | 44 | Atomaton Patrol: 42, Atomaton New Release: 2 |
| 2026-12-22 12:00 | 11 | 506 | Atomaton Patrol: 42, Atomaton PR Closed: 8, Atomaton Validate PR: 218, Atomaton Deploy: 4, Atomaton Deploy Entry: 1, Atomaton Check: 1, Atomaton PR Entry: 6, Atomaton New Release: 3, Atomaton Update: 223 |
| 2026-12-22 13:00 | 3 | 44 | Atomaton Patrol: 42, Atomaton New Release: 2 |
| 2026-12-22 14:00 | 23 | 1467 | Atomaton Sub-Issue Closed: 36, Atomaton Validate PR: 98, Atomaton Check: 6, Atomaton Deploy: 3, Atomaton Runner: 925, Atomaton Run Watch: 66, Atomaton Entry: 264, Atomaton Manual Comment: 5, Atomaton Patrol: 62, Atomaton New Release: 2 |
| 2026-12-22 15:00 | 38 | 2284 | Atomaton Check: 9, Atomaton Manual Comment: 47, Atomaton Deploy: 52, Atomaton Runner: 1469, Atomaton Validate PR: 281, Atomaton Run Watch: 99, Atomaton Patrol: 124, Atomaton Release: 0, Atomaton Entry: 201, Atomaton New Release: 2 |
| 2026-12-22 16:00 | 38 | 2435 | Atomaton Deploy: 79, Atomaton Manual Comment: 20, Atomaton Validate PR: 221, Atomaton Check: 7, Atomaton Sub-Issue Closed: 29, Atomaton Deploy Entry: 2, Atomaton PR Closed: 34, Atomaton Run Watch: 41, Atomaton Runner: 1865, Atomaton Patrol: 135, Atomaton New Release: 2 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | core.used Δ |
| --- | --- | --- | --- | --- |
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
| **51047190917#1** |  |  | 21 | 0 |
| 51047190917 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51047190917 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 4 |  |
| 51047190917 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51047190917 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51047190917 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51047190917 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51047190917 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51047190917 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51041874571#1** |  |  | 21 | 0 |
| 51041874571 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |
| 51041874571 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 4 |  |
| 51041874571 | Atomaton Patrol / patrol | `run list` | 4 |  |
| 51041874571 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |
| 51041874571 | Atomaton Patrol / patrol | `api graphql` | 2 |  |
| 51041874571 | Atomaton Patrol / patrol | `issue list` | 2 |  |
| 51041874571 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 1 |  |
| 51041874571 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 1 |  |
| **51041637532#1** |  |  | 2 |  |
| 51041637532 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |
| 51041637532 | Atomaton New Release / notify | `issue list` | 1 |  |
