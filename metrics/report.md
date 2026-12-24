# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-24.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 132 | 0% | 40 | 726 | 9 | 7.3 |
| Last 30 days | 575 | 3% | 85 | 1,714 | 9 | 8.0 |
| Last year | 589 | 3.4% | 85 | 1,714 | 9 | 8.0 |
| All time | 589 | 3.4% | 85 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 569 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

53 sessions.

**Ran to an end without a report:** 6 of 53 sessions whose last run the core recorded as `completed` — 11.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**45,001,614 tokens** over 74 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.7% of that prompt was served from cache**, over the 72 of 74 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 306,723 | 1,440,338 | 4,624,979 | 4,624,979 | 45,001,614 |
| messages per session | 41 | 158 | 268 | 268 | 3,582 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 18 | 34% |
| `atomaton` | 17 | 32.1% |
| `engineer` | 14 | 26.4% |
| `architect` | 4 | 7.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 433 | 14 | 10 | 3.2% |
| `read` | 333 | 10 | 4 | 3% |
| `grep` | 194 | 11 | 1 | 5.7% |
| `edit` | 94 | 1 | 0 | 1.1% |
| `check_merge_readiness` | 47 | 0 | 0 | 0% |
| `commit_and_push` | 45 | 0 | 1 | 0% |
| `create_pr` | 42 | 7 | 0 | 16.7% |
| `fetch` | 38 | 6 | 0 | 15.8% |
| `load_skill` | 37 | 1 | 0 | 2.7% |
| `merge_pr` | 28 | 1 | 0 | 3.6% |
| `request_close_issue` | 16 | 2 | 0 | 12.5% |
| `get_pr` | 15 | 0 | 0 | 0% |
| `update_pr` | 13 | 1 | 0 | 7.7% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `get_pr_diff` | 12 | 0 | 0 | 0% |
| `merge_base_into_branch` | 12 | 0 | 0 | 0% |
| `get_issue_comments` | 6 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `glob` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly` | 5 | 0 | 1 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `list` | 5 | 0 | 0 | 0% |
| `search_code` | 5 | 0 | 0 | 0% |
| `search_issues` | 4 | 0 | 0 | 0% |
| `create_sub_issue` | 3 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `read_public_thread` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `get_branch` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |
| `sync_branch` | 2 | 1 | 0 | 50% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `write` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 245 | 56.6% |
| `edit` | 87 | 20.1% |
| `open` | 42 | 9.7% |
| `search` | 40 | 9.2% |
| `verify` | 19 | 4.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 22 | 59.5% |
| `testing` | 11 | 29.7% |
| `object-design` | 4 | 10.8% |

## Last 30 days

242 sessions.

**Ran to an end without a report:** 50 of 237 sessions whose last run the core recorded as `completed` — 21.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**380,437,177 tokens** over 285 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 283 of 285 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 588,000 | 3,416,656 | 12,145,033 | 25,491,973 | 380,437,177 |
| messages per session | 73 | 228 | 519 | 632 | 24,568 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 90 | 37.2% |
| `engineer` | 74 | 30.6% |
| `atomaton` | 66 | 27.3% |
| `architect` | 7 | 2.9% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,595 | 110 | 93 | 2.4% |
| `read` | 2,434 | 27 | 17 | 1.1% |
| `grep` | 1,276 | 18 | 1 | 1.4% |
| `edit` | 994 | 45 | 0 | 4.5% |
| `fetch` | 330 | 37 | 0 | 11.2% |
| `check_merge_readiness` | 183 | 0 | 0 | 0% |
| `commit_and_push` | 183 | 9 | 1 | 4.9% |
| `get_pr` | 173 | 0 | 2 | 0% |
| `get_check_runs` | 171 | 5 | 0 | 2.9% |
| `get_issue_comments` | 161 | 0 | 0 | 0% |
| `create_pr` | 137 | 22 | 0 | 16.1% |
| `get_issue` | 133 | 0 | 0 | 0% |
| `load_skill` | 133 | 1 | 0 | 0.8% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 98 | 4 | 0 | 4.1% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 80 | 1 | 0 | 1.3% |
| `merge_pr` | 77 | 1 | 0 | 1.3% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 73 | 6 | 0 | 8.2% |
| `update_pr` | 51 | 1 | 0 | 2% |
| `write` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 46 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 38 | 0 | 0 | 0% |
| `search_issues` | 30 | 0 | 1 | 0% |
| `list_prs` | 23 | 0 | 2 | 0% |
| `merge_base_into_branch` | 22 | 1 | 1 | 4.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 17 | 0 | 1 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate` | 14 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,875 | 62.6% |
| `edit` | 620 | 13.5% |
| `search` | 579 | 12.6% |
| `open` | 290 | 6.3% |
| `verify` | 231 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 105 | 78.9% |
| `testing` | 11 | 8.3% |
| `web-search` | 9 | 6.8% |
| `object-design` | 4 | 3% |
| `pipeline-setup` | 2 | 1.5% |
| `environment` | 1 | 0.8% |
| `vector-design` | 1 | 0.8% |

## Last year

248 sessions.

**Ran to an end without a report:** 52 of 243 sessions whose last run the core recorded as `completed` — 21.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**384,049,007 tokens** over 290 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 288 of 290 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 596,583 | 3,416,656 | 12,145,033 | 25,491,973 | 384,049,007 |
| messages per session | 73 | 229 | 519 | 632 | 25,345 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 92 | 37.1% |
| `engineer` | 77 | 31% |
| `atomaton` | 67 | 27% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,831 | 113 | 96 | 2.3% |
| `read` | 2,515 | 27 | 17 | 1.1% |
| `grep` | 1,291 | 18 | 1 | 1.4% |
| `edit` | 1,017 | 45 | 0 | 4.4% |
| `fetch` | 332 | 37 | 0 | 11.1% |
| `commit_and_push` | 187 | 9 | 1 | 4.8% |
| `check_merge_readiness` | 185 | 0 | 0 | 0% |
| `get_pr` | 178 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 162 | 0 | 0 | 0% |
| `create_pr` | 140 | 22 | 0 | 15.7% |
| `load_skill` | 138 | 1 | 0 | 0.7% |
| `get_issue` | 134 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 100 | 4 | 0 | 4% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `merge_pr` | 77 | 1 | 0 | 1.3% |
| `request_close_issue` | 76 | 6 | 0 | 7.9% |
| `get_pr_reviews` | 75 | 0 | 0 | 0% |
| `write` | 53 | 0 | 0 | 0% |
| `update_pr` | 51 | 1 | 0 | 2% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 30 | 0 | 1 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `merge_base_into_branch` | 22 | 1 | 1 | 4.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 14 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,026 | 62.6% |
| `edit` | 635 | 13.1% |
| `search` | 618 | 12.8% |
| `open` | 320 | 6.6% |
| `verify` | 232 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 106 | 76.8% |
| `testing` | 11 | 8% |
| `web-search` | 9 | 6.5% |
| `object-design` | 4 | 2.9% |
| `environment` | 2 | 1.4% |
| `pipeline-setup` | 2 | 1.4% |
| `writing/japanese` | 2 | 1.4% |
| `delivery/pipeline-setup` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

## All time

260 sessions.

**Ran to an end without a report:** 52 of 243 sessions whose last run the core recorded as `completed` — 21.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**384,049,007 tokens** over 290 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 288 of 290 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 596,583 | 3,416,656 | 12,145,033 | 25,491,973 | 384,049,007 |
| messages per session | 68 | 228 | 519 | 632 | 25,383 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 92 | 35.4% |
| `engineer` | 88 | 33.8% |
| `atomaton` | 68 | 26.2% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,831 | 113 | 96 | 2.3% |
| `read` | 2,515 | 27 | 17 | 1.1% |
| `grep` | 1,291 | 18 | 1 | 1.4% |
| `edit` | 1,017 | 45 | 0 | 4.4% |
| `fetch` | 332 | 37 | 0 | 11.1% |
| `commit_and_push` | 187 | 9 | 1 | 4.8% |
| `check_merge_readiness` | 185 | 0 | 0 | 0% |
| `get_pr` | 178 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 162 | 0 | 0 | 0% |
| `create_pr` | 140 | 22 | 0 | 15.7% |
| `load_skill` | 138 | 1 | 0 | 0.7% |
| `get_issue` | 134 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 100 | 4 | 0 | 4% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `merge_pr` | 77 | 1 | 0 | 1.3% |
| `request_close_issue` | 76 | 6 | 0 | 7.9% |
| `get_pr_reviews` | 75 | 0 | 0 | 0% |
| `write` | 53 | 0 | 0 | 0% |
| `update_pr` | 51 | 1 | 0 | 2% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `search_code` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_issues` | 30 | 0 | 1 | 0% |
| `list_prs` | 24 | 0 | 2 | 0% |
| `merge_base_into_branch` | 22 | 1 | 1 | 4.5% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `delegate_readonly` | 18 | 0 | 1 | 0% |
| `create_root_issue` | 17 | 0 | 0 | 0% |
| `delegate_large` | 16 | 0 | 0 | 0% |
| `delegate` | 14 | 0 | 0 | 0% |
| `search_remote_code` | 13 | 3 | 0 | 23.1% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `read_public_thread` | 5 | 0 | 1 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `search_public_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 3,026 | 62.6% |
| `edit` | 635 | 13.1% |
| `search` | 618 | 12.8% |
| `open` | 320 | 6.6% |
| `verify` | 232 | 4.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 106 | 76.8% |
| `testing` | 11 | 8% |
| `web-search` | 9 | 6.5% |
| `object-design` | 4 | 2.9% |
| `environment` | 2 | 1.4% |
| `pipeline-setup` | 2 | 1.4% |
| `writing/japanese` | 2 | 1.4% |
| `delivery/pipeline-setup` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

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
| **Atomaton Validate PR** | (all) | 380 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 48 |
| Atomaton Validate PR | `run list` | 40 |
| Atomaton Validate PR | `pr view` | 37 |
| Atomaton Validate PR | `api graphql` | 34 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 31 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 23 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 19 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 17 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 16 |
| Atomaton Validate PR | `workflow run` | 15 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 13 |
| Atomaton Validate PR | `api repos/:repo/commits/df87e3db6b69d5b690c279d27359a81f60e76816/check-runs` | 12 |
| Atomaton Validate PR | `api repos/:repo/commits/dce5b3a04b3e38da30d2486f7cc5ea2fd7f1452b/check-runs` | 9 |
| Atomaton Validate PR | `api repos/:repo/commits/f5901ca8bd38bf64b97feb5a1576582b46c2f435/check-runs` | 9 |
| Atomaton Validate PR | `workflow view` | 9 |
| Atomaton Validate PR | `release download` | 8 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/089d555f216c40e687f064ef2d383c138bcf8756/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/c41fe49625c7f1546c361311dfc320e900cc64d2/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/bacd71ac21f8bcc9cf29706bd21d07f846c7d164/check-runs` | 5 |
| Atomaton Validate PR | `api repos/:repo/issues/comments/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/compare/7d698ad8fafc20886731037bff5c05c3f0cb92b0...bacd71ac21f8bcc9cf29706bd21d07f846c7d164` | 3 |
| Atomaton Validate PR | `issue comment` | 3 |
| Atomaton Validate PR | `issue list` | 2 |
| Atomaton Validate PR | `api repos/:repo/actions/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/compare/main...bacd71ac21f8bcc9cf29706bd21d07f846c7d164` | 1 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/labels` | 1 |
| Atomaton Validate PR | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Validate PR | `label create` | 1 |
| **Atomaton Runner** | (all) | 359 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 75 |
| Atomaton Runner | `run list` | 51 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 50 |
| Atomaton Runner | `api graphql` | 36 |
| Atomaton Runner | `pr view` | 28 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 14 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 12 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 9 |
| Atomaton Runner | `workflow run` | 9 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 7 |
| Atomaton Runner | `api rate_limit` | 6 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 6 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 6 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n/jobs` | 5 |
| Atomaton Runner | `api repos/:repo/commits/df87e3db6b69d5b690c279d27359a81f60e76816/check-runs` | 5 |
| Atomaton Runner | `api repos/:repo/collaborators` | 4 |
| Atomaton Runner | `api repos/:repo/commits/f5901ca8bd38bf64b97feb5a1576582b46c2f435/check-runs` | 4 |
| Atomaton Runner | `pr list` | 4 |
| Atomaton Runner | `api repos/:repo/commits/089d555f216c40e687f064ef2d383c138bcf8756/check-runs` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 3 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 3 |
| Atomaton Runner | `api repos/:repo/actions/jobs/:n/logs` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...089d555f216c40e687f064ef2d383c138bcf8756` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...df87e3db6b69d5b690c279d27359a81f60e76816` | 2 |
| Atomaton Runner | `api repos/:repo/compare/main...f5901ca8bd38bf64b97feb5a1576582b46c2f435` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Runner | `label create` | 2 |
| Atomaton Runner | `pr edit` | 1 |
| **Atomaton Manual Comment** | (all) | 181 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 47 |
| Atomaton Manual Comment | `api graphql` | 36 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 28 |
| Atomaton Manual Comment | `run list` | 26 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 10 |
| Atomaton Manual Comment | `api rate_limit` | 4 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n` | 4 |
| Atomaton Manual Comment | `api repos/:repo/collaborators` | 4 |
| Atomaton Manual Comment | `pr list` | 4 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-327` | 2 |
| Atomaton Manual Comment | `api repos/:repo/git/matching-refs/heads/atomaton/issue-328` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/labels` | 2 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Manual Comment | `issue comment` | 2 |
| Atomaton Manual Comment | `label create` | 2 |
| Atomaton Manual Comment | `pr create` | 2 |
| Atomaton Manual Comment | `workflow run` | 2 |
| **Atomaton Patrol** | (all) | 93 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 51 |
| Atomaton Patrol | `api graphql` | 12 |
| Atomaton Patrol | `api rate_limit` | 11 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 6 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 1 |
| **Atomaton Check** | (all) | 23 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 4 |
| Atomaton Check | `api repos/:repo/commits/df87e3db6b69d5b690c279d27359a81f60e76816/check-runs` | 3 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 3 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 3 |
| Atomaton Check | `pr view` | 3 |
| Atomaton Check | `run list` | 3 |
| Atomaton Check | `workflow run` | 3 |
| Atomaton Check | `api repos/:repo/commits/f5901ca8bd38bf64b97feb5a1576582b46c2f435/check-runs` | 1 |
| **Atomaton Update** | (all) | 18 |
| Atomaton Update | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton Update | `pr list` | 2 |
| Atomaton Update | `release download` | 2 |
| Atomaton Update | `api repos/:repo` | 1 |
| Atomaton Update | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |
| Atomaton Update | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Update | `api repos/:repo/releases/latest` | 1 |
| Atomaton Update | `api repos/:repo/statuses/bacd71ac21f8bcc9cf29706bd21d07f846c7d164` | 1 |
| Atomaton Update | `issue comment` | 1 |
| Atomaton Update | `issue list` | 1 |
| Atomaton Update | `pr create` | 1 |
| Atomaton Update | `pr view` | 1 |
| Atomaton Update | `run list` | 1 |
| Atomaton Update | `workflow run` | 1 |
| **Atomaton PR Closed** | (all) | 9 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 2 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 2 |
| Atomaton PR Closed | `pr view` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/bacd71ac21f8bcc9cf29706bd21d07f846c7d164/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 1 |
| **Atomaton New Release** | (all) | 3 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `pr list` | 1 |
| Atomaton New Release | `workflow run` | 1 |
| **Atomaton Deploy Entry** | (all) | 0 |

Total: 1066 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-24 00:00 | 12 | 181 | 10 | Atomaton Manual Comment: 2, Atomaton Validate PR: 52, Atomaton Check: 6, Atomaton Deploy Entry: 1, Atomaton New Release: 3, Atomaton Update: 15, Atomaton Patrol: 91, Atomaton PR Closed: 7, Atomaton Deploy: 4 |
| 2026-12-24 01:00 | 3 | 73 | 6 | Atomaton New Release: 2, Atomaton Patrol: 71 |
| 2026-12-24 02:00 | 3 | 73 | 6 | Atomaton Patrol: 71, Atomaton New Release: 2 |
| 2026-12-24 03:00 | 11 | 186 | 12 | Atomaton Update: 17, Atomaton Validate PR: 52, Atomaton New Release: 3, Atomaton Deploy Entry: 1, Atomaton Patrol: 95, Atomaton PR Closed: 7, Atomaton Deploy: 4, Atomaton Check: 7 |
| 2026-12-24 04:00 | 12 | 241 | 60 | Atomaton New Release: 2, Atomaton Patrol: 66, Atomaton Entry: 2, Atomaton Manual Comment: 101, Atomaton Sub-Issue Closed: 55, Atomaton Validate PR: 8, Atomaton Check: 7 |
| 2026-12-24 05:00 | 35 | 928 | 156 | Atomaton Validate PR: 372, Atomaton Runner: 359, Atomaton Check: 16, Atomaton Update: 18, Atomaton Deploy Entry: 0, Atomaton Manual Comment: 82, Atomaton New Release: 3, Atomaton Patrol: 69, Atomaton PR Closed: 9 |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51514930078#1** |  |  | 8 | 1 |  |  |
| 51514930078 | Atomaton Validate PR / validate | `api repos/:repo/commits/089d555f216c40e687f064ef2d383c138bcf8756/check-runs` | 2 |  |  |  |
| 51514930078 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51514930078 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51514930078 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51514930078 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51514930078 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51514930078 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51514936510#1** |  |  | 18 | 0 |  |  |
| 51514936510 | Atomaton Update / update | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51514936510 | Atomaton Update / update | `pr list` | 2 |  |  |  |
| 51514936510 | Atomaton Update / update | `release download` | 2 |  |  |  |
| 51514936510 | Atomaton Update / update | `api repos/:repo` | 1 |  |  |  |
| 51514936510 | Atomaton Update / update | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51514936510 | Atomaton Update / update | `api repos/:repo/contents/.github/workflows/atomaton-pr-entry.yml` | 1 |  |  |  |
| 51514936510 | Atomaton Update / update | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51514936510 | Atomaton Update / update | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51514936510 | Atomaton Update / update | `api repos/:repo/statuses/bacd71ac21f8bcc9cf29706bd21d07f846c7d164` | 1 |  |  |  |
| 51514936510 | Atomaton Update / update | `issue comment` | 1 |  |  |  |
| 51514936510 | Atomaton Update / update | `issue list` | 1 |  |  |  |
| 51514936510 | Atomaton Update / update | `pr create` | 1 |  |  |  |
| 51514936510 | Atomaton Update / update | `pr view` | 1 |  |  |  |
| 51514936510 | Atomaton Update / update | `run list` | 1 |  |  |  |
| 51514936510 | Atomaton Update / update | `workflow run` | 1 |  |  |  |
| **51514589359#1** |  |  | 120 | 26 | -131 | 26 |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 25 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 18 |  |  |  |
| 51514589359 | Atomaton Runner / run | `run list` | 16 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api graphql` | 13 |  |  |  |
| 51514589359 | Atomaton Runner / run | `pr view` | 9 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/commits/f5901ca8bd38bf64b97feb5a1576582b46c2f435/check-runs` | 4 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 4 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 4 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 51514589359 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/compare/main...f5901ca8bd38bf64b97feb5a1576582b46c2f435` | 2 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/actions/jobs/:n/logs` | 1 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51514589359 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 51514589359 | Atomaton Runner / run | `label create` | 1 |  |  |  |
| 51514589359 | Atomaton Runner / run | `pr list` | 1 |  |  |  |
| **51514310661#1** |  |  | 121 | 28 | -104 | 37 |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 26 |  |  |  |
| 51514310661 | Atomaton Runner / run | `run list` | 19 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 14 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api graphql` | 10 |  |  |  |
| 51514310661 | Atomaton Runner / run | `pr view` | 10 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 6 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 4 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/commits/089d555f216c40e687f064ef2d383c138bcf8756/check-runs` | 3 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 3 |  |  |  |
| 51514310661 | Atomaton Runner / run | `workflow run` | 3 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 2 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n/jobs` | 2 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 2 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/collaborators` | 2 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/compare/main...089d555f216c40e687f064ef2d383c138bcf8756` | 2 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51514310661 | Atomaton Runner / run | `pr list` | 2 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/commits/df87e3db6b69d5b690c279d27359a81f60e76816/check-runs` | 1 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51514310661 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| 51514310661 | Atomaton Runner / run | `pr edit` | 1 |  |  |  |
| **51514988123#1** |  |  | 0 | 0 |  |  |
| **51515012268#1** |  |  | 24 | 5 |  |  |
| 51515012268 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51515012268 | Atomaton Validate PR / validate | `run list` | 4 |  |  |  |
| 51515012268 | Atomaton Validate PR / validate | `api repos/:repo/commits/f5901ca8bd38bf64b97feb5a1576582b46c2f435/check-runs` | 3 |  |  |  |
| 51515012268 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 51515012268 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 2 |  |  |  |
| 51515012268 | Atomaton Validate PR / validate | `api repos/:repo/issues/comments/:n` | 2 |  |  |  |
| 51515012268 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51515012268 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51515012268 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51515012268 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51515012268 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51515148204#1** |  |  | 0 | 0 |  |  |
| **51514998885#1** |  |  | 18 | 1 |  |  |
| 51514998885 | Atomaton Validate PR / machinery | `release download` | 2 |  |  |  |
| 51514998885 | Atomaton Validate PR / machinery | `api repos/:repo/compare/7d698ad8fafc20886731037bff5c05c3f0cb92b0...bacd71ac21f8bcc9cf29706bd21d07f846c7d164` | 1 |  |  |  |
| 51514998885 | Atomaton Validate PR / machinery | `pr view` | 1 |  |  |  |
| 51514998885 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51514998885 | Atomaton Validate PR / validate | `api repos/:repo/commits/bacd71ac21f8bcc9cf29706bd21d07f846c7d164/check-runs` | 2 |  |  |  |
| 51514998885 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51514998885 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51514998885 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51514998885 | Atomaton Validate PR / validate | `api repos/:repo/compare/7d698ad8fafc20886731037bff5c05c3f0cb92b0...bacd71ac21f8bcc9cf29706bd21d07f846c7d164` | 1 |  |  |  |
| 51514998885 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51514998885 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51514998885 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51514998885 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51515110026#1** |  |  | 69 | 0 | 54 | 6 |
| 51515110026 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 50 |  |  |  |
| 51515110026 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51515110026 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51515110026 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51515110026 | Atomaton Patrol / dashboard | `api graphql` | 12 |  |  |  |
| 51515110026 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51515067840#1** |  |  | 7 | 1 |  |  |
| 51515067840 | Atomaton Validate PR / validate | `api repos/:repo/commits/089d555f216c40e687f064ef2d383c138bcf8756/check-runs` | 2 |  |  |  |
| 51515067840 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51515067840 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51515067840 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51515067840 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51515067840 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51515607393#1** |  |  | 8 | 1 |  |  |
| 51515607393 | Atomaton Validate PR / validate | `api repos/:repo/commits/c41fe49625c7f1546c361311dfc320e900cc64d2/check-runs` | 2 |  |  |  |
| 51515607393 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51515607393 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51515607393 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51515607393 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51515607393 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51515607393 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51515766942#1** |  |  | 7 | 1 |  |  |
| 51515766942 | Atomaton Validate PR / validate | `api repos/:repo/commits/c41fe49625c7f1546c361311dfc320e900cc64d2/check-runs` | 2 |  |  |  |
| 51515766942 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51515766942 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51515766942 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51515766942 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51515766942 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51515745730#1** |  |  | 36 | 7 |  |  |
| 51515745730 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51515745730 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51515745730 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51515745730 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51515745730 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51515745730 | Atomaton Validate PR / validate | `api repos/:repo/commits/089d555f216c40e687f064ef2d383c138bcf8756/check-runs` | 2 |  |  |  |
| 51515745730 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51515745730 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51515745730 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51515745730 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51515745730 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51516497564#1** |  |  | 36 | 7 |  |  |
| 51516497564 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51516497564 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51516497564 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51516497564 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51516497564 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51516497564 | Atomaton Validate PR / validate | `api repos/:repo/commits/c41fe49625c7f1546c361311dfc320e900cc64d2/check-runs` | 2 |  |  |  |
| 51516497564 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51516497564 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51516497564 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51516497564 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51516497564 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51516505303#1** |  |  | 33 | 3 |  |  |
| 51516505303 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51516505303 | Atomaton Validate PR / validate | `pr view` | 3 |  |  |  |
| 51516505303 | Atomaton Validate PR / validate | `release download` | 3 |  |  |  |
| 51516505303 | Atomaton Validate PR / validate | `api repos/:repo/commits/bacd71ac21f8bcc9cf29706bd21d07f846c7d164/check-runs` | 2 |  |  |  |
| 51516505303 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / validate | `api repos/:repo/compare/7d698ad8fafc20886731037bff5c05c3f0cb92b0...bacd71ac21f8bcc9cf29706bd21d07f846c7d164` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / validate | `issue list` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / auto-merge | `pr view` | 3 |  |  |  |
| 51516505303 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51516505303 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/runs` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / auto-merge | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / auto-merge | `api repos/:repo/commits/bacd71ac21f8bcc9cf29706bd21d07f846c7d164/check-runs` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / auto-merge | `api repos/:repo/compare/main...bacd71ac21f8bcc9cf29706bd21d07f846c7d164` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / auto-merge | `api repos/:repo/issues/:n/labels` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / auto-merge | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / auto-merge | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / auto-merge | `issue comment` | 1 |  |  |  |
| 51516505303 | Atomaton Validate PR / auto-merge | `label create` | 1 |  |  |  |
| **51517589199#1** |  |  | 8 | 1 |  |  |
| 51517589199 | Atomaton Validate PR / validate | `api repos/:repo/commits/dce5b3a04b3e38da30d2486f7cc5ea2fd7f1452b/check-runs` | 2 |  |  |  |
| 51517589199 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51517589199 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51517589199 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51517589199 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51517589199 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51517589199 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51517654936#1** |  |  | 7 | 1 |  |  |
| 51517654936 | Atomaton Validate PR / validate | `api repos/:repo/commits/dce5b3a04b3e38da30d2486f7cc5ea2fd7f1452b/check-runs` | 2 |  |  |  |
| 51517654936 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51517654936 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51517654936 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51517654936 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51517654936 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| **51517973500#1** |  |  | 38 | 7 |  |  |
| 51517973500 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51517973500 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51517973500 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51517973500 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51517973500 | Atomaton Validate PR / validate | `api repos/:repo/commits/dce5b3a04b3e38da30d2486f7cc5ea2fd7f1452b/check-runs` | 3 |  |  |  |
| 51517973500 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 2 |  |  |  |
| 51517973500 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 2 |  |  |  |
| 51517973500 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51517973500 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51517973500 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51517973500 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51517973500 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51518080125#1** |  |  | 35 | 7 |  |  |
| 51518080125 | Atomaton Validate PR / validate | `run list` | 8 |  |  |  |
| 51518080125 | Atomaton Validate PR / validate | `api graphql` | 7 |  |  |  |
| 51518080125 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 6 |  |  |  |
| 51518080125 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 4 |  |  |  |
| 51518080125 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 3 |  |  |  |
| 51518080125 | Atomaton Validate PR / validate | `api repos/:repo/commits/dce5b3a04b3e38da30d2486f7cc5ea2fd7f1452b/check-runs` | 2 |  |  |  |
| 51518080125 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51518080125 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51518080125 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51518080125 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51518629902#1** |  |  | 9 | 0 |  |  |
| 51518629902 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51518629902 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51518629902 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51518629902 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51518629902 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/bacd71ac21f8bcc9cf29706bd21d07f846c7d164/check-runs` | 1 |  |  |  |
| 51518629902 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 51518629902 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51518629902 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
