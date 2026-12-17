# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-17.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 348 | 3.2% | 79 | 1,714 | 9 | 7.5 |
| Last 30 days | 481 | 4.2% | 92 | 1,714 | 10 | 8.3 |
| Last year | 481 | 4.2% | 92 | 1,714 | 10 | 8.3 |
| All time | 481 | 4.2% | 92 | 1,714 | 10 | 8.3 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 461 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

137 sessions.

**Ran to an end without a report:** 31 of 134 sessions whose last run the core recorded as `completed` — 23.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**268,860,234 tokens** over 171 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 623,404 | 4,371,896 | 18,554,626 | 25,491,973 | 268,860,234 |
| messages per session | 84 | 241 | 544 | 632 | 15,504 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 50 | 36.5% |
| `engineer` | 44 | 32.1% |
| `atomaton` | 34 | 24.8% |
| `architect` | 4 | 2.9% |
| `antigravity-engineer` | 2 | 1.5% |
| `antigravity-test` | 2 | 1.5% |
| `designer` | 1 | 0.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,146 | 80 | 51 | 2.5% |
| `read` | 1,466 | 13 | 5 | 0.9% |
| `grep` | 720 | 5 | 0 | 0.7% |
| `edit` | 620 | 37 | 0 | 6% |
| `fetch` | 187 | 29 | 0 | 15.5% |
| `get_issue_comments` | 118 | 0 | 0 | 0% |
| `check_merge_readiness` | 114 | 0 | 0 | 0% |
| `commit_and_push` | 113 | 3 | 0 | 2.7% |
| `get_check_runs` | 108 | 2 | 0 | 1.9% |
| `get_pr` | 106 | 0 | 2 | 0% |
| `get_issue` | 91 | 0 | 0 | 0% |
| `create_pr` | 82 | 12 | 0 | 14.6% |
| `load_skill` | 64 | 0 | 0 | 0% |
| `get_branch` | 63 | 0 | 0 | 0% |
| `list` | 59 | 0 | 0 | 0% |
| `get_pr_diff` | 56 | 0 | 0 | 0% |
| `merge_pr` | 48 | 0 | 0 | 0% |
| `get_pr_reviews` | 45 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 3 | 0 | 7.1% |
| `glob` | 36 | 0 | 0 | 0% |
| `write` | 34 | 0 | 0 | 0% |
| `update_pr` | 32 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 2 | 0 | 7.4% |
| `list_pr_review_comments` | 27 | 0 | 0 | 0% |
| `search_issues` | 21 | 0 | 1 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `list_prs` | 15 | 0 | 2 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `search_remote_code` | 10 | 1 | 0 | 10% |
| `delegate` | 8 | 0 | 0 | 0% |
| `sync_branch` | 6 | 4 | 0 | 66.7% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `delegate_readonly` | 4 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,938 | 61.6% |
| `edit` | 442 | 14% |
| `search` | 415 | 13.2% |
| `verify` | 176 | 5.6% |
| `open` | 175 | 5.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 55 | 85.9% |
| `web-search` | 7 | 10.9% |
| `pipeline-setup` | 1 | 1.6% |
| `vector-design` | 1 | 1.6% |

## Last 30 days

200 sessions.

**Ran to an end without a report:** 49 of 195 sessions whose last run the core recorded as `completed` — 25.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**341,904,776 tokens** over 228 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 730,018 | 3,887,962 | 12,145,033 | 25,491,973 | 341,904,776 |
| messages per session | 80 | 240 | 544 | 632 | 22,203 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 75 | 37.5% |
| `engineer` | 65 | 32.5% |
| `atomaton` | 51 | 25.5% |
| `architect` | 4 | 2% |
| `antigravity-engineer` | 2 | 1% |
| `antigravity-test` | 2 | 1% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,477 | 99 | 87 | 2.2% |
| `read` | 2,185 | 17 | 13 | 0.8% |
| `grep` | 1,107 | 7 | 0 | 0.6% |
| `edit` | 923 | 44 | 0 | 4.8% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 163 | 0 | 2 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `commit_and_push` | 154 | 9 | 0 | 5.8% |
| `check_merge_readiness` | 148 | 0 | 0 | 0% |
| `get_issue` | 122 | 0 | 0 | 0% |
| `create_pr` | 111 | 16 | 0 | 14.4% |
| `load_skill` | 102 | 0 | 0 | 0% |
| `list` | 99 | 1 | 0 | 1% |
| `get_pr_diff` | 88 | 4 | 0 | 4.5% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 79 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 61 | 4 | 0 | 6.6% |
| `merge_pr` | 59 | 0 | 0 | 0% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `create_sub_issue` | 36 | 2 | 0 | 5.6% |
| `search_code` | 34 | 0 | 0 | 0% |
| `search_issues` | 27 | 0 | 1 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `launch_sub_agent` | 20 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `delegate_readonly` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `sync_branch` | 11 | 4 | 0 | 36.4% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `delegate_readonly_large` | 6 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,809 | 62.7% |
| `search` | 587 | 13.1% |
| `edit` | 566 | 12.6% |
| `open` | 297 | 6.6% |
| `verify` | 218 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 85 | 83.3% |
| `web-search` | 9 | 8.8% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

## Last year

200 sessions.

**Ran to an end without a report:** 49 of 195 sessions whose last run the core recorded as `completed` — 25.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**341,904,776 tokens** over 228 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 730,018 | 3,887,962 | 12,145,033 | 25,491,973 | 341,904,776 |
| messages per session | 80 | 240 | 544 | 632 | 22,203 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 75 | 37.5% |
| `engineer` | 65 | 32.5% |
| `atomaton` | 51 | 25.5% |
| `architect` | 4 | 2% |
| `antigravity-engineer` | 2 | 1% |
| `antigravity-test` | 2 | 1% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,477 | 99 | 87 | 2.2% |
| `read` | 2,185 | 17 | 13 | 0.8% |
| `grep` | 1,107 | 7 | 0 | 0.6% |
| `edit` | 923 | 44 | 0 | 4.8% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 163 | 0 | 2 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `commit_and_push` | 154 | 9 | 0 | 5.8% |
| `check_merge_readiness` | 148 | 0 | 0 | 0% |
| `get_issue` | 122 | 0 | 0 | 0% |
| `create_pr` | 111 | 16 | 0 | 14.4% |
| `load_skill` | 102 | 0 | 0 | 0% |
| `list` | 99 | 1 | 0 | 1% |
| `get_pr_diff` | 88 | 4 | 0 | 4.5% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 79 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 61 | 4 | 0 | 6.6% |
| `merge_pr` | 59 | 0 | 0 | 0% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `create_sub_issue` | 36 | 2 | 0 | 5.6% |
| `search_code` | 34 | 0 | 0 | 0% |
| `search_issues` | 27 | 0 | 1 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `launch_sub_agent` | 20 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `delegate_readonly` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `sync_branch` | 11 | 4 | 0 | 36.4% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `delegate_readonly_large` | 6 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,809 | 62.7% |
| `search` | 587 | 13.1% |
| `edit` | 566 | 12.6% |
| `open` | 297 | 6.6% |
| `verify` | 218 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 85 | 83.3% |
| `web-search` | 9 | 8.8% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

## All time

212 sessions.

**Ran to an end without a report:** 49 of 195 sessions whose last run the core recorded as `completed` — 25.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**341,904,776 tokens** over 228 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 730,018 | 3,887,962 | 12,145,033 | 25,491,973 | 341,904,776 |
| messages per session | 74 | 234 | 519 | 632 | 22,241 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 76 | 35.8% |
| `reviewer` | 75 | 35.4% |
| `atomaton` | 52 | 24.5% |
| `architect` | 4 | 1.9% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,477 | 99 | 87 | 2.2% |
| `read` | 2,185 | 17 | 13 | 0.8% |
| `grep` | 1,107 | 7 | 0 | 0.6% |
| `edit` | 923 | 44 | 0 | 4.8% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 163 | 0 | 2 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `commit_and_push` | 154 | 9 | 0 | 5.8% |
| `check_merge_readiness` | 148 | 0 | 0 | 0% |
| `get_issue` | 122 | 0 | 0 | 0% |
| `create_pr` | 111 | 16 | 0 | 14.4% |
| `load_skill` | 102 | 0 | 0 | 0% |
| `list` | 99 | 1 | 0 | 1% |
| `get_pr_diff` | 88 | 4 | 0 | 4.5% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 79 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 61 | 4 | 0 | 6.6% |
| `merge_pr` | 59 | 0 | 0 | 0% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `create_sub_issue` | 36 | 2 | 0 | 5.6% |
| `search_code` | 34 | 0 | 0 | 0% |
| `search_issues` | 27 | 0 | 1 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `launch_sub_agent` | 20 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `delegate_readonly` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `sync_branch` | 11 | 4 | 0 | 36.4% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `delegate_readonly_large` | 6 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,809 | 62.7% |
| `search` | 587 | 13.1% |
| `edit` | 566 | 12.6% |
| `open` | 297 | 6.6% |
| `verify` | 218 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 85 | 83.3% |
| `web-search` | 9 | 8.8% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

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
- `reference-repos`
- `screenshot`
- `secrets-in-a-check`
- `visual-design`
