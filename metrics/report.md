# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-25.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 84 | 0% | 62 | 726 | 9 | 8.0 |
| Last 30 days | 580 | 2.9% | 84 | 1,714 | 9 | 8.0 |
| Last year | 594 | 3.4% | 84 | 1,714 | 9 | 8.0 |
| All time | 594 | 3.4% | 84 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 574 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

36 sessions.

**Ran to an end without a report:** 5 of 36 sessions whose last run the core recorded as `completed` — 13.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**44,352,969 tokens** over 56 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.2% of that prompt was served from cache**, over the 55 of 56 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 535,114 | 1,868,503 | 4,624,979 | 4,624,979 | 44,352,969 |
| messages per session | 62 | 162 | 244 | 244 | 2,844 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 14 | 38.9% |
| `atomaton` | 13 | 36.1% |
| `engineer` | 8 | 22.2% |
| `architect` | 1 | 2.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 331 | 9 | 3 | 2.7% |
| `bash` | 302 | 14 | 8 | 4.6% |
| `grep` | 174 | 11 | 1 | 6.3% |
| `edit` | 89 | 1 | 0 | 1.1% |
| `fetch` | 49 | 7 | 0 | 14.3% |
| `load_skill` | 45 | 1 | 0 | 2.2% |
| `check_merge_readiness` | 34 | 0 | 0 | 0% |
| `commit_and_push` | 27 | 0 | 1 | 0% |
| `create_pr` | 19 | 5 | 0 | 26.3% |
| `get_issue` | 14 | 0 | 0 | 0% |
| `get_pr` | 14 | 0 | 0 | 0% |
| `merge_base_into_branch` | 12 | 0 | 0 | 0% |
| `update_pr` | 12 | 1 | 0 | 8.3% |
| `get_pr_diff` | 11 | 0 | 0 | 0% |
| `merge_pr` | 10 | 1 | 0 | 10% |
| `request_close_issue` | 9 | 2 | 0 | 22.2% |
| `get_issue_comments` | 8 | 0 | 0 | 0% |
| `get_workflow_run` | 6 | 0 | 0 | 0% |
| `get_job_log` | 5 | 0 | 0 | 0% |
| `search_code` | 4 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `get_check_runs` | 3 | 0 | 0 | 0% |
| `glob` | 3 | 2 | 0 | 66.7% |
| `list` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `list_workflow_runs` | 3 | 0 | 0 | 0% |
| `mark_ready_for_review` | 3 | 0 | 0 | 0% |
| `read_public_thread` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `get_branch` | 2 | 0 | 0 | 0% |
| `get_pr_reviews` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `search_public_issues` | 2 | 0 | 0 | 0% |
| `delegate_large` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 0 | 0 | 0% |
| `write` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 194 | 64.2% |
| `edit` | 60 | 19.9% |
| `search` | 21 | 7% |
| `open` | 20 | 6.6% |
| `verify` | 7 | 2.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 24 | 53.3% |
| `testing` | 15 | 33.3% |
| `object-design` | 6 | 13.3% |

## Last 30 days

246 sessions.

**Ran to an end without a report:** 50 of 241 sessions whose last run the core recorded as `completed` — 20.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**385,977,757 tokens** over 294 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 292 of 294 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 588,000 | 3,231,625 | 12,145,033 | 25,491,973 | 385,977,757 |
| messages per session | 70 | 228 | 519 | 632 | 24,767 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 94 | 38.2% |
| `engineer` | 74 | 30.1% |
| `atomaton` | 66 | 26.8% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,595 | 110 | 93 | 2.4% |
| `read` | 2,465 | 27 | 17 | 1.1% |
| `grep` | 1,296 | 18 | 1 | 1.4% |
| `edit` | 994 | 45 | 0 | 4.5% |
| `fetch` | 341 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 188 | 0 | 0 | 0% |
| `commit_and_push` | 183 | 9 | 1 | 4.9% |
| `get_pr` | 173 | 0 | 2 | 0% |
| `get_check_runs` | 171 | 5 | 0 | 2.9% |
| `get_issue_comments` | 163 | 0 | 0 | 0% |
| `load_skill` | 144 | 1 | 0 | 0.7% |
| `create_pr` | 137 | 22 | 0 | 16.1% |
| `get_issue` | 135 | 0 | 0 | 0% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 99 | 4 | 0 | 4% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 82 | 2 | 0 | 2.4% |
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
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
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
| `japanese` | 110 | 76.4% |
| `testing` | 15 | 10.4% |
| `web-search` | 9 | 6.3% |
| `object-design` | 6 | 4.2% |
| `pipeline-setup` | 2 | 1.4% |
| `environment` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

## Last year

252 sessions.

**Ran to an end without a report:** 52 of 247 sessions whose last run the core recorded as `completed` — 21.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**389,589,587 tokens** over 299 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 297 of 299 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 588,000 | 3,231,625 | 12,145,033 | 25,491,973 | 389,589,587 |
| messages per session | 70 | 228 | 519 | 632 | 25,544 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 96 | 38.1% |
| `engineer` | 77 | 30.6% |
| `atomaton` | 67 | 26.6% |
| `architect` | 7 | 2.8% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,831 | 113 | 96 | 2.3% |
| `read` | 2,546 | 27 | 17 | 1.1% |
| `grep` | 1,311 | 18 | 1 | 1.4% |
| `edit` | 1,017 | 45 | 0 | 4.4% |
| `fetch` | 343 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 190 | 0 | 0 | 0% |
| `commit_and_push` | 187 | 9 | 1 | 4.8% |
| `get_pr` | 178 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 164 | 0 | 0 | 0% |
| `load_skill` | 149 | 1 | 0 | 0.7% |
| `create_pr` | 140 | 22 | 0 | 15.7% |
| `get_issue` | 136 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 101 | 4 | 0 | 4% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 84 | 2 | 0 | 2.4% |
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
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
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
| `japanese` | 111 | 74.5% |
| `testing` | 15 | 10.1% |
| `web-search` | 9 | 6% |
| `object-design` | 6 | 4% |
| `environment` | 2 | 1.3% |
| `pipeline-setup` | 2 | 1.3% |
| `writing/japanese` | 2 | 1.3% |
| `delivery/pipeline-setup` | 1 | 0.7% |
| `vector-design` | 1 | 0.7% |

## All time

264 sessions.

**Ran to an end without a report:** 52 of 247 sessions whose last run the core recorded as `completed` — 21.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**389,589,587 tokens** over 299 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 297 of 299 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 588,000 | 3,231,625 | 12,145,033 | 25,491,973 | 389,589,587 |
| messages per session | 68 | 227 | 519 | 632 | 25,582 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 96 | 36.4% |
| `engineer` | 88 | 33.3% |
| `atomaton` | 68 | 25.8% |
| `architect` | 7 | 2.7% |
| `antigravity-engineer` | 2 | 0.8% |
| `antigravity-test` | 2 | 0.8% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,831 | 113 | 96 | 2.3% |
| `read` | 2,546 | 27 | 17 | 1.1% |
| `grep` | 1,311 | 18 | 1 | 1.4% |
| `edit` | 1,017 | 45 | 0 | 4.4% |
| `fetch` | 343 | 38 | 0 | 11.1% |
| `check_merge_readiness` | 190 | 0 | 0 | 0% |
| `commit_and_push` | 187 | 9 | 1 | 4.8% |
| `get_pr` | 178 | 0 | 2 | 0% |
| `get_check_runs` | 175 | 5 | 0 | 2.9% |
| `get_issue_comments` | 164 | 0 | 0 | 0% |
| `load_skill` | 149 | 1 | 0 | 0.7% |
| `create_pr` | 140 | 22 | 0 | 15.7% |
| `get_issue` | 136 | 0 | 0 | 0% |
| `list` | 103 | 1 | 0 | 1% |
| `get_pr_diff` | 101 | 4 | 0 | 4% |
| `get_branch` | 87 | 0 | 0 | 0% |
| `glob` | 84 | 2 | 0 | 2.4% |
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
| `delegate_readonly_large` | 8 | 0 | 0 | 0% |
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
| `japanese` | 111 | 74.5% |
| `testing` | 15 | 10.1% |
| `web-search` | 9 | 6% |
| `object-design` | 6 | 4% |
| `environment` | 2 | 1.3% |
| `pipeline-setup` | 2 | 1.3% |
| `writing/japanese` | 2 | 1.3% |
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

### By MCP tool, all records

A `@untrusted` row is counted from a file the run's shell commands can write.

| tool | times called | API calls | per call | by endpoint |
| --- | --- | --- | --- | --- |
| `atomaton-github-mcp/check_merge_readiness` | 3 | 30 | 10.0 | `pr view` 6, `api repos/:repo/actions/runs` 3, `api repos/:repo/actions/workflows/atomaton-check.yml/runs` 3, `api repos/:repo/collaborators/yuma-seno/permission` 3, `api repos/:repo/issues/:n/comments` 3, `api repos/:repo/pulls/:n/files` 3, `api repos/:repo/rules/branches/main` 3, `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` 1, `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` 1, `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` 1, `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` 1, `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` 1, `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` 1 |
| `atomaton-github-mcp/get_issue` | 2 | 8 | 4.0 | `api graphql` 6, `issue view` 2 |
| `atomaton-github-mcp/get_issue_comments` | 2 | 8 | 4.0 | `api graphql` 6, `issue view` 2 |
| `atomaton-files-mcp/grep` | 15 | 0 | 0.0 |  |
| `atomaton-files-mcp/read` | 10 | 0 | 0.0 |  |
| `atomaton-web-mcp/fetch` | 9 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob@untrusted` | 7 | 0 | 0.0 |  |
| `atomaton-delegate-mcp/delegate_readonly_large` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/glob` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/grep@untrusted` | 1 | 0 | 0.0 |  |
| `atomaton-files-mcp/read@untrusted` | 1 | 0 | 0.0 |  |

### Last hour, all runs

| workflow | endpoint | calls |
| --- | --- | --- |
| **Atomaton Runner** | (all) | 224 |
| Atomaton Runner | `api repos/:repo/issues/:n/comments` | 35 |
| Atomaton Runner | `api repos/:repo/issues/:n` | 28 |
| Atomaton Runner | `run list` | 24 |
| Atomaton Runner | `pr view` | 22 |
| Atomaton Runner | `api graphql` | 18 |
| Atomaton Runner | `api repos/:repo/collaborators/yuma-seno/permission` | 16 |
| Atomaton Runner | `api repos/:repo/rules/branches/main` | 10 |
| Atomaton Runner | `api repos/:repo/issues/comments/:n` | 7 |
| Atomaton Runner | `api repos/:repo/actions/runs` | 6 |
| Atomaton Runner | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |
| Atomaton Runner | `api repos/:repo/pulls/:n/files` | 6 |
| Atomaton Runner | `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` | 5 |
| Atomaton Runner | `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` | 5 |
| Atomaton Runner | `api rate_limit` | 4 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels` | 4 |
| Atomaton Runner | `api repos/:repo/pulls/:n` | 4 |
| Atomaton Runner | `issue view` | 4 |
| Atomaton Runner | `label create` | 4 |
| Atomaton Runner | `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` | 3 |
| Atomaton Runner | `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` | 3 |
| Atomaton Runner | `api repos/:repo/actions/runs/:n` | 2 |
| Atomaton Runner | `api repos/:repo/collaborators` | 2 |
| Atomaton Runner | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n/comments` | 2 |
| Atomaton Runner | `api repos/:repo/pulls/:n/reviews` | 2 |
| **Atomaton Patrol** | (all) | 204 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts/:n/zip` | 80 |
| Atomaton Patrol | `api graphql` | 33 |
| Atomaton Patrol | `api repos/:repo/issues/:n/comments` | 18 |
| Atomaton Patrol | `api rate_limit` | 15 |
| Atomaton Patrol | `pr view` | 11 |
| Atomaton Patrol | `api repos/:repo/actions/artifacts` | 6 |
| Atomaton Patrol | `api repos/:repo/actions/runs` | 4 |
| Atomaton Patrol | `api repos/:repo/issues` | 4 |
| Atomaton Patrol | `run list` | 4 |
| Atomaton Patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |
| Atomaton Patrol | `api repos/:repo/issues/:n` | 3 |
| Atomaton Patrol | `api repos/:repo/issues/comments` | 3 |
| Atomaton Patrol | `api repos/:repo/pulls/:n/files` | 3 |
| Atomaton Patrol | `api repos/:repo/rules/branches/main` | 3 |
| Atomaton Patrol | `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` | 2 |
| Atomaton Patrol | `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` | 2 |
| Atomaton Patrol | `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` | 2 |
| Atomaton Patrol | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 2 |
| Atomaton Patrol | `issue list` | 2 |
| Atomaton Patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Patrol | `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` | 1 |
| Atomaton Patrol | `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` | 1 |
| Atomaton Patrol | `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` | 1 |
| **Atomaton Validate PR** | (all) | 132 |
| Atomaton Validate PR | `api repos/:repo/issues/:n/comments` | 22 |
| Atomaton Validate PR | `pr view` | 19 |
| Atomaton Validate PR | `api repos/:repo/issues/:n` | 10 |
| Atomaton Validate PR | `api repos/:repo/rules/branches/main` | 9 |
| Atomaton Validate PR | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` | 6 |
| Atomaton Validate PR | `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` | 6 |
| Atomaton Validate PR | `release download` | 6 |
| Atomaton Validate PR | `api repos/:repo/collaborators/yuma-seno/permission` | 5 |
| Atomaton Validate PR | `workflow run` | 5 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n/jobs` | 4 |
| Atomaton Validate PR | `api repos/:repo/check-runs/:n` | 4 |
| Atomaton Validate PR | `api repos/:repo/actions/runs/:n` | 3 |
| Atomaton Validate PR | `api repos/:repo/check-runs` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/34bbd9018157643465bd126ba5ff8221c62a5496/check-runs` | 3 |
| Atomaton Validate PR | `issue comment` | 3 |
| Atomaton Validate PR | `workflow view` | 3 |
| Atomaton Validate PR | `api repos/:repo/commits/34bbd9018157643465bd126ba5ff8221c62a5496/statuses` | 2 |
| Atomaton Validate PR | `api repos/:repo/commits/a052f3c716b76969da5a69f54cb5645aadbfab18/check-runs` | 2 |
| Atomaton Validate PR | `api repos/:repo/compare/95d254049512f3035dd93781dcebe5569725f54d...34bbd9018157643465bd126ba5ff8221c62a5496` | 2 |
| Atomaton Validate PR | `api repos/:repo/compare/95d254049512f3035dd93781dcebe5569725f54d...98a0ec3f84fabf148cbad330f68bd26b70a9346a` | 2 |
| Atomaton Validate PR | `api rate_limit` | 1 |
| Atomaton Validate PR | `api repos/:repo/actions/runs` | 1 |
| Atomaton Validate PR | `api repos/:repo/compare/main...34bbd9018157643465bd126ba5ff8221c62a5496` | 1 |
| Atomaton Validate PR | `api repos/:repo/pulls` | 1 |
| Atomaton Validate PR | `api repos/:repo/pulls/:n/files` | 1 |
| Atomaton Validate PR | `issue list` | 1 |
| Atomaton Validate PR | `pr merge` | 1 |
| **Atomaton Manual Comment** | (all) | 29 |
| Atomaton Manual Comment | `run list` | 10 |
| Atomaton Manual Comment | `api repos/:repo/collaborators/yuma-seno/permission` | 4 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n/comments` | 4 |
| Atomaton Manual Comment | `api repos/:repo/issues/:n` | 2 |
| Atomaton Manual Comment | `api repos/:repo/issues/comments/:n` | 2 |
| Atomaton Manual Comment | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton Manual Comment | `pr view` | 2 |
| Atomaton Manual Comment | `workflow run` | 2 |
| Atomaton Manual Comment | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| **Atomaton PR Closed** | (all) | 27 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/comments` | 6 |
| Atomaton PR Closed | `pr view` | 6 |
| Atomaton PR Closed | `api repos/:repo/issues/:n` | 5 |
| Atomaton PR Closed | `api repos/:repo/rules/branches/main` | 3 |
| Atomaton PR Closed | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |
| Atomaton PR Closed | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 2 |
| Atomaton PR Closed | `api repos/:repo/commits/34bbd9018157643465bd126ba5ff8221c62a5496/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` | 1 |
| Atomaton PR Closed | `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` | 1 |
| **Atomaton Check** | (all) | 20 |
| Atomaton Check | `api repos/:repo/commits/:sha/branches-where-head` | 3 |
| Atomaton Check | `api repos/:repo/pulls/:n/files` | 3 |
| Atomaton Check | `pr view` | 3 |
| Atomaton Check | `run list` | 3 |
| Atomaton Check | `workflow run` | 3 |
| Atomaton Check | `api repos/:repo/actions/runs/:n/jobs` | 1 |
| Atomaton Check | `api repos/:repo/commits/34bbd9018157643465bd126ba5ff8221c62a5496/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` | 1 |
| Atomaton Check | `api repos/:repo/issues/:n/comments` | 1 |
| **Atomaton Sub-Issue Closed** | (all) | 18 |
| Atomaton Sub-Issue Closed | `api graphql` | 7 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n` | 4 |
| Atomaton Sub-Issue Closed | `api repos/:repo/issues/:n/comments` | 4 |
| Atomaton Sub-Issue Closed | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |
| Atomaton Sub-Issue Closed | `api repos/:repo/git/matching-refs/heads/atomaton/issue-346` | 1 |
| Atomaton Sub-Issue Closed | `pr list` | 1 |
| **Atomaton Deploy** | (all) | 12 |
| Atomaton Deploy | `api repos/:repo/git/matching-refs/tags` | 6 |
| Atomaton Deploy | `api repos/:repo/rules/branches/main` | 3 |
| Atomaton Deploy | `api repos/:repo/compare/46483c10a5373c6028cb199b7e38915b4f3415ab...fe12d1227fab86df7a53d299e655f648908ce5b4` | 1 |
| Atomaton Deploy | `api repos/:repo/compare/95d254049512f3035dd93781dcebe5569725f54d...46483c10a5373c6028cb199b7e38915b4f3415ab` | 1 |
| Atomaton Deploy | `api repos/:repo/compare/fe12d1227fab86df7a53d299e655f648908ce5b4...ca407908f31d5fbe6b02c20193a71f2db39af996` | 1 |
| **Atomaton PR Entry** | (all) | 10 |
| Atomaton PR Entry | `api repos/:repo/actions/runs/:n/jobs` | 2 |
| Atomaton PR Entry | `api repos/:repo/pulls/:n/files` | 2 |
| Atomaton PR Entry | `pr view` | 2 |
| Atomaton PR Entry | `run list` | 2 |
| Atomaton PR Entry | `workflow run` | 2 |
| **Atomaton Deploy Entry** | (all) | 3 |
| Atomaton Deploy Entry | `workflow run` | 3 |
| **Atomaton New Release** | (all) | 2 |
| Atomaton New Release | `api repos/:repo/releases/latest` | 1 |
| Atomaton New Release | `issue list` | 1 |

Total: 681 calls.

### By hour

| hour (UTC) | runs | calls | 304 | by workflow |
| --- | --- | --- | --- | --- |
| 2026-12-25 05:00 | 14 | 176 | 19 | Atomaton Validate PR: 31, Atomaton New Release: 2, Atomaton Patrol: 109, Atomaton PR Closed: 7, Atomaton Sub-Issue Closed: 17, Atomaton Check: 1, Atomaton Deploy Entry: 1, Atomaton Deploy: 4, Atomaton PR Entry: 4 |
| 2026-12-25 06:00 | 19 | 265 | 16 | Atomaton Validate PR: 78, Atomaton Entry: 1, Atomaton PR Closed: 7, Atomaton Sub-Issue Closed: 17, Atomaton Patrol: 124, Atomaton Check: 17, Atomaton Deploy: 18, Atomaton New Release: 2, Atomaton Deploy Entry: 1 |
| 2026-12-25 07:00 | 11 | 187 | 13 | Atomaton Patrol: 89, Atomaton Validate PR: 57, Atomaton Deploy Entry: 1, Atomaton New Release: 4, Atomaton Update: 18, Atomaton PR Closed: 7, Atomaton Deploy: 4, Atomaton Check: 7 |
| 2026-12-25 08:00 | 13 | 115 | 9 | Atomaton New Release: 2, Atomaton Patrol: 60, Atomaton Entry: 1, Atomaton Validate PR: 31, Atomaton Check: 12, Atomaton PR Entry: 9, Atomaton Deploy Entry: 0 |
| 2026-12-25 09:00 | 26 | 779 | 163 | Atomaton Validate PR: 148, Atomaton Manual Comment: 43, Atomaton Patrol: 209, Atomaton New Release: 4, Atomaton Update: 18, Atomaton Runner: 326, Atomaton Deploy Entry: 1, Atomaton PR Closed: 7, Atomaton Check: 14, Atomaton PR Entry: 5, Atomaton Deploy: 4 |
| 2026-12-25 10:00 | 18 | 172 | 14 | Atomaton Validate PR: 49, Atomaton Manual Comment: 14, Atomaton PR Closed: 20, Atomaton Sub-Issue Closed: 18, Atomaton Patrol: 48, Atomaton Deploy Entry: 2, Atomaton Check: 6, Atomaton PR Entry: 5, Atomaton Deploy: 8, Atomaton New Release: 2 |

### Quotas by hour

Lowest `remaining` / `limit` GitHub returned in the hour. Jobs read it now and then, not after every call, so the real low can be lower. `unknown`: not read in that hour. A quota is shared by everything that uses its token, so figures of two repositories are not to be added.

| hour (UTC) | github.token core | github.token graphql | github.token search | github.token code_search | ATOMATON_UPDATE_TOKEN core | ATOMATON_UPDATE_TOKEN graphql |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-25 05:00 | 4978 / 5000 | 4985 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 06:00 | 4893 / 5000 | 4971 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 07:00 | 4945 / 5000 | 4981 / 5000 | 30 / 30 | 10 / 10 | 4907 / 5000 | 4965 / 5000 |
| 2026-12-25 08:00 | 4989 / 5000 | 4993 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |
| 2026-12-25 09:00 | 4855 / 5000 | 4952 / 5000 | 30 / 30 | 10 / 10 | 4943 / 5000 | 4961 / 5000 |
| 2026-12-25 10:00 | 4795 / 5000 | 4940 / 5000 | 30 / 30 | 10 / 10 | unknown | unknown |

### By run (latest 20)

| run | workflow / job | endpoint | calls | 304 | core.used Δ | graphql.used Δ |
| --- | --- | --- | --- | --- | --- | --- |
| **51761682373#1** |  |  | 113 | 32 | 29 | 14 |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/issues/:n/comments` | 17 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/issues/:n` | 14 |  |  |  |
| 51761682373 | Atomaton Runner / run | `run list` | 12 |  |  |  |
| 51761682373 | Atomaton Runner / run | `pr view` | 11 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api graphql` | 9 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/collaborators/yuma-seno/permission` | 8 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` | 5 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/issues/comments/:n` | 5 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/rules/branches/main` | 5 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/actions/runs` | 3 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` | 3 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api rate_limit` | 2 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels` | 2 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/pulls/:n` | 2 |  |  |  |
| 51761682373 | Atomaton Runner / run | `issue view` | 2 |  |  |  |
| 51761682373 | Atomaton Runner / run | `label create` | 2 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/collaborators` | 1 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/issues/:n/labels/atomaton%2Fin-progress` | 1 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/pulls/:n/comments` | 1 |  |  |  |
| 51761682373 | Atomaton Runner / run | `api repos/:repo/pulls/:n/reviews` | 1 |  |  |  |
| **51763965586#1** |  |  | 105 | 17 | 62 | 9 |
| 51763965586 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51763965586 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 26 |  |  |  |
| 51763965586 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51763965586 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51763965586 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n/comments` | 18 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `pr view` | 11 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/actions/runs` | 4 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/issues` | 4 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `run list` | 4 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api graphql` | 3 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api rate_limit` | 3 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 3 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/pulls/:n/files` | 3 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/rules/branches/main` | 3 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/commits/98a0ec3f84fabf148cbad330f68bd26b70a9346a/check-runs` | 2 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` | 2 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` | 2 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `issue list` | 2 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...98a0ec3f84fabf148cbad330f68bd26b70a9346a` | 1 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...cf1db18033a19699820a1c62d70385b78c052611` | 1 |  |  |  |
| 51763965586 | Atomaton Patrol / patrol | `api repos/:repo/compare/main...e7e5b37fa85d968bf35e9c27a168e67f0048fe47` | 1 |  |  |  |
| 51763965586 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
| **51767101869#1** |  |  | 0 | 0 |  |  |
| **51767105398#1** |  |  | 5 | 0 |  |  |
| 51767105398 | Atomaton PR Entry / hand-off | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51767105398 | Atomaton PR Entry / hand-off | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51767105398 | Atomaton PR Entry / hand-off | `pr view` | 1 |  |  |  |
| 51767105398 | Atomaton PR Entry / hand-off | `run list` | 1 |  |  |  |
| 51767105398 | Atomaton PR Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51767142816#1** |  |  | 9 | 1 |  |  |
| 51767142816 | Atomaton Validate PR / validate | `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` | 2 |  |  |  |
| 51767142816 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51767142816 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51767142816 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51767142816 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51767142816 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51767142816 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51767142816 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51767242739#1** |  |  | 6 | 0 |  |  |
| 51767242739 | Atomaton Check / atomaton-check | `api repos/:repo/commits/:sha/branches-where-head` | 1 |  |  |  |
| 51767242739 | Atomaton Check / signal-validation | `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` | 1 |  |  |  |
| 51767242739 | Atomaton Check / signal-validation | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51767242739 | Atomaton Check / signal-validation | `pr view` | 1 |  |  |  |
| 51767242739 | Atomaton Check / signal-validation | `run list` | 1 |  |  |  |
| 51767242739 | Atomaton Check / signal-validation | `workflow run` | 1 |  |  |  |
| **51767532074#1** |  |  | 14 | 3 |  |  |
| 51767532074 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 3 |  |  |  |
| 51767532074 | Atomaton Validate PR / validate | `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` | 2 |  |  |  |
| 51767532074 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51767532074 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51767532074 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n` | 1 |  |  |  |
| 51767532074 | Atomaton Validate PR / validate | `api repos/:repo/actions/runs/:n/jobs` | 1 |  |  |  |
| 51767532074 | Atomaton Validate PR / validate | `api repos/:repo/check-runs/:n` | 1 |  |  |  |
| 51767532074 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51767532074 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| **51767750882#1** |  |  | 1 | 0 |  |  |
| 51767750882 | Atomaton Deploy Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51767751128#1** |  |  | 10 | 0 |  |  |
| 51767751128 | Atomaton PR Closed / stop-run | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51767751128 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51767751128 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51767751128 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/cf1db18033a19699820a1c62d70385b78c052611/check-runs` | 1 |  |  |  |
| 51767751128 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 51767751128 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51767751128 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| 51767751128 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51767751128 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| **51767772908#1** |  |  | 4 | 0 |  |  |
| 51767772908 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/46483c10a5373c6028cb199b7e38915b4f3415ab...fe12d1227fab86df7a53d299e655f648908ce5b4` | 1 |  |  |  |
| 51767772908 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 51767772908 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51767772908 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| **51767769658#1** |  |  | 1 | 0 |  |  |
| 51767769658 | Atomaton Deploy Entry / hand-off | `workflow run` | 1 |  |  |  |
| **51767738639#1** |  |  | 14 | 2 |  |  |
| 51767738639 | Atomaton Manual Comment / parse | `run list` | 5 |  |  |  |
| 51767738639 | Atomaton Manual Comment / parse | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51767738639 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51767738639 | Atomaton Manual Comment / parse | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51767738639 | Atomaton Manual Comment / parse | `api repos/:repo/issues/comments/:n` | 1 |  |  |  |
| 51767738639 | Atomaton Manual Comment / parse | `api repos/:repo/pulls/:n/files` | 1 |  |  |  |
| 51767738639 | Atomaton Manual Comment / parse | `pr view` | 1 |  |  |  |
| 51767738639 | Atomaton Manual Comment / parse | `workflow run` | 1 |  |  |  |
| **51767753188#1** |  |  | 18 | 0 |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / branch-guard | `api repos/:repo/git/matching-refs/heads/atomaton/issue-346` | 1 |  |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n` | 1 |  |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / resume-waiting | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / check | `api graphql` | 1 |  |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / dashboard | `api graphql` | 2 |  |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / stop-run | `api graphql` | 3 |  |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/issues/:n/comments` | 2 |  |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / stop-run | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / stop-run | `pr list` | 1 |  |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / prune | `api graphql` | 1 |  |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / prune | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51767753188 | Atomaton Sub-Issue Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 1 |  |  |  |
| **51767787055#1** |  |  | 17 | 7 |  |  |
| 51767787055 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n/comments` | 5 |  |  |  |
| 51767787055 | Atomaton Validate PR / validate | `api repos/:repo/issues/:n` | 3 |  |  |  |
| 51767787055 | Atomaton Validate PR / validate | `api repos/:repo/collaborators/yuma-seno/permission` | 2 |  |  |  |
| 51767787055 | Atomaton Validate PR / validate | `api repos/:repo/commits/417bca4d45c2278c6f879b8d31dbe29b573e3323/check-runs` | 2 |  |  |  |
| 51767787055 | Atomaton Validate PR / validate | `pr view` | 2 |  |  |  |
| 51767787055 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51767787055 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51767787055 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| **51767769860#1** |  |  | 10 | 0 |  |  |
| 51767769860 | Atomaton PR Closed / reinvoke-origin-agent | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51767769860 | Atomaton PR Closed / reinvoke-origin-agent | `pr view` | 1 |  |  |  |
| 51767769860 | Atomaton PR Closed / stop-run | `api repos/:repo/collaborators/yuma-seno/permission` | 1 |  |  |  |
| 51767769860 | Atomaton PR Closed / stop-run | `api repos/:repo/issues/:n/comments` | 1 |  |  |  |
| 51767769860 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n` | 2 |  |  |  |
| 51767769860 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/commits/e7e5b37fa85d968bf35e9c27a168e67f0048fe47/check-runs` | 1 |  |  |  |
| 51767769860 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/issues/:n/labels/atomaton%2Fwaiting-for-person` | 1 |  |  |  |
| 51767769860 | Atomaton PR Closed / strip-turn-labels | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51767769860 | Atomaton PR Closed / strip-turn-labels | `pr view` | 1 |  |  |  |
| **51767884852#1** |  |  | 9 | 1 |  |  |
| 51767884852 | Atomaton Validate PR / validate | `api repos/:repo/commits/a052f3c716b76969da5a69f54cb5645aadbfab18/check-runs` | 2 |  |  |  |
| 51767884852 | Atomaton Validate PR / validate | `api repos/:repo/actions/workflows/atomaton-check.yml/runs` | 1 |  |  |  |
| 51767884852 | Atomaton Validate PR / validate | `api repos/:repo/check-runs` | 1 |  |  |  |
| 51767884852 | Atomaton Validate PR / validate | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51767884852 | Atomaton Validate PR / validate | `issue comment` | 1 |  |  |  |
| 51767884852 | Atomaton Validate PR / validate | `pr view` | 1 |  |  |  |
| 51767884852 | Atomaton Validate PR / validate | `workflow run` | 1 |  |  |  |
| 51767884852 | Atomaton Validate PR / validate | `workflow view` | 1 |  |  |  |
| **51767916857#1** |  |  | 2 | 0 |  |  |
| 51767916857 | Atomaton New Release / notify | `api repos/:repo/releases/latest` | 1 |  |  |  |
| 51767916857 | Atomaton New Release / notify | `issue list` | 1 |  |  |  |
| **51767802744#1** |  |  | 4 | 0 |  |  |
| 51767802744 | Atomaton Deploy / plan-deploy | `api repos/:repo/compare/fe12d1227fab86df7a53d299e655f648908ce5b4...ca407908f31d5fbe6b02c20193a71f2db39af996` | 1 |  |  |  |
| 51767802744 | Atomaton Deploy / plan-deploy | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| 51767802744 | Atomaton Deploy / plan-deploy | `api repos/:repo/rules/branches/main` | 1 |  |  |  |
| 51767802744 | Atomaton Deploy / dispatch-new-tags | `api repos/:repo/git/matching-refs/tags` | 1 |  |  |  |
| **51767970610#1** |  |  | 0 | 0 |  |  |
| **51768086205#1** |  |  | 48 | 0 | 33 | 5 |
| 51768086205 | Atomaton Patrol / prune-rescue | `api repos/:repo/git/matching-refs/heads/atomaton/rescue/` | 1 |  |  |  |
| 51768086205 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts/:n/zip` | 25 |  |  |  |
| 51768086205 | Atomaton Patrol / collect | `api rate_limit` | 2 |  |  |  |
| 51768086205 | Atomaton Patrol / collect | `api repos/:repo/actions/artifacts` | 2 |  |  |  |
| 51768086205 | Atomaton Patrol / collect | `api repos/:repo/issues/comments` | 1 |  |  |  |
| 51768086205 | Atomaton Patrol / dashboard | `api graphql` | 15 |  |  |  |
| 51768086205 | Atomaton Patrol / dashboard | `api rate_limit` | 2 |  |  |  |
