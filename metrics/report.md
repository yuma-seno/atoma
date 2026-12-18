# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-18.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 365 | 3% | 75 | 1,714 | 9 | 7.5 |
| Last 30 days | 515 | 3.9% | 87 | 1,714 | 9 | 8.0 |
| Last year | 515 | 3.9% | 87 | 1,714 | 9 | 8.0 |
| All time | 515 | 3.9% | 87 | 1,714 | 9 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 495 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

148 sessions.

**Ran to an end without a report:** 25 of 145 sessions whose last run the core recorded as `completed` — 17.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**259,108,506 tokens** over 183 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the 181 of 183 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 524,085 | 3,702,669 | 18,554,626 | 25,491,973 | 259,108,506 |
| messages per session | 61 | 234 | 544 | 632 | 14,993 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 54 | 36.5% |
| `engineer` | 45 | 30.4% |
| `atomaton` | 37 | 25% |
| `architect` | 7 | 4.7% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `designer` | 1 | 0.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,996 | 82 | 52 | 2.7% |
| `read` | 1,359 | 17 | 6 | 1.3% |
| `grep` | 682 | 4 | 0 | 0.6% |
| `edit` | 566 | 35 | 0 | 6.2% |
| `fetch` | 183 | 29 | 0 | 15.8% |
| `check_merge_readiness` | 117 | 0 | 0 | 0% |
| `commit_and_push` | 114 | 3 | 0 | 2.6% |
| `get_issue_comments` | 113 | 0 | 0 | 0% |
| `get_check_runs` | 99 | 1 | 0 | 1% |
| `get_pr` | 99 | 0 | 2 | 0% |
| `create_pr` | 88 | 13 | 0 | 14.8% |
| `get_issue` | 88 | 0 | 0 | 0% |
| `load_skill` | 60 | 0 | 0 | 0% |
| `get_branch` | 59 | 0 | 0 | 0% |
| `list` | 58 | 0 | 0 | 0% |
| `get_pr_diff` | 53 | 0 | 0 | 0% |
| `merge_pr` | 53 | 0 | 0 | 0% |
| `request_close_issue` | 45 | 3 | 0 | 6.7% |
| `get_pr_reviews` | 40 | 0 | 0 | 0% |
| `glob` | 37 | 1 | 0 | 2.7% |
| `write` | 34 | 0 | 0 | 0% |
| `update_pr` | 31 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 2 | 0 | 7.1% |
| `list_pr_review_comments` | 24 | 0 | 0 | 0% |
| `search_issues` | 23 | 0 | 1 | 0% |
| `search_code` | 20 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `list_prs` | 15 | 0 | 2 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `search_remote_code` | 9 | 1 | 0 | 11.1% |
| `delegate` | 8 | 0 | 0 | 0% |
| `sync_branch` | 8 | 5 | 0 | 62.5% |
| `delegate_readonly` | 7 | 0 | 1 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,801 | 60.1% |
| `edit` | 429 | 14.3% |
| `search` | 410 | 13.7% |
| `verify` | 183 | 6.1% |
| `open` | 173 | 5.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 51 | 85% |
| `web-search` | 7 | 11.7% |
| `pipeline-setup` | 1 | 1.7% |
| `vector-design` | 1 | 1.7% |

## Last 30 days

220 sessions.

**Ran to an end without a report:** 47 of 215 sessions whose last run the core recorded as `completed` — 21.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**345,787,641 tokens** over 246 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 244 of 246 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 623,404 | 3,530,286 | 12,145,033 | 25,491,973 | 345,787,641 |
| messages per session | 72 | 234 | 519 | 632 | 22,819 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 83 | 37.7% |
| `engineer` | 70 | 31.8% |
| `atomaton` | 55 | 25% |
| `architect` | 7 | 3.2% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,543 | 101 | 88 | 2.2% |
| `read` | 2,231 | 21 | 14 | 0.9% |
| `grep` | 1,141 | 7 | 0 | 0.6% |
| `edit` | 928 | 44 | 0 | 4.7% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 164 | 0 | 2 | 0% |
| `commit_and_push` | 161 | 9 | 0 | 5.6% |
| `check_merge_readiness` | 157 | 0 | 0 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `create_pr` | 123 | 18 | 0 | 14.6% |
| `get_issue` | 122 | 0 | 0 | 0% |
| `load_skill` | 105 | 0 | 0 | 0% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 90 | 4 | 0 | 4.4% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 68 | 0 | 0 | 0% |
| `request_close_issue` | 68 | 4 | 0 | 5.9% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 37 | 0 | 0 | 0% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,844 | 62.6% |
| `search` | 597 | 13.1% |
| `edit` | 577 | 12.7% |
| `open` | 300 | 6.6% |
| `verify` | 225 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 88 | 83.8% |
| `web-search` | 9 | 8.6% |
| `environment` | 2 | 1.9% |
| `pipeline-setup` | 2 | 1.9% |
| `writing/japanese` | 2 | 1.9% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

## Last year

220 sessions.

**Ran to an end without a report:** 47 of 215 sessions whose last run the core recorded as `completed` — 21.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**345,787,641 tokens** over 246 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 244 of 246 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 623,404 | 3,530,286 | 12,145,033 | 25,491,973 | 345,787,641 |
| messages per session | 72 | 234 | 519 | 632 | 22,819 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 83 | 37.7% |
| `engineer` | 70 | 31.8% |
| `atomaton` | 55 | 25% |
| `architect` | 7 | 3.2% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,543 | 101 | 88 | 2.2% |
| `read` | 2,231 | 21 | 14 | 0.9% |
| `grep` | 1,141 | 7 | 0 | 0.6% |
| `edit` | 928 | 44 | 0 | 4.7% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 164 | 0 | 2 | 0% |
| `commit_and_push` | 161 | 9 | 0 | 5.6% |
| `check_merge_readiness` | 157 | 0 | 0 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `create_pr` | 123 | 18 | 0 | 14.6% |
| `get_issue` | 122 | 0 | 0 | 0% |
| `load_skill` | 105 | 0 | 0 | 0% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 90 | 4 | 0 | 4.4% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 68 | 0 | 0 | 0% |
| `request_close_issue` | 68 | 4 | 0 | 5.9% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 37 | 0 | 0 | 0% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,844 | 62.6% |
| `search` | 597 | 13.1% |
| `edit` | 577 | 12.7% |
| `open` | 300 | 6.6% |
| `verify` | 225 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 88 | 83.8% |
| `web-search` | 9 | 8.6% |
| `environment` | 2 | 1.9% |
| `pipeline-setup` | 2 | 1.9% |
| `writing/japanese` | 2 | 1.9% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

## All time

232 sessions.

**Ran to an end without a report:** 47 of 215 sessions whose last run the core recorded as `completed` — 21.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**345,787,641 tokens** over 246 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.5% of that prompt was served from cache**, over the 244 of 246 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 623,404 | 3,530,286 | 12,145,033 | 25,491,973 | 345,787,641 |
| messages per session | 68 | 228 | 519 | 632 | 22,857 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 83 | 35.8% |
| `engineer` | 81 | 34.9% |
| `atomaton` | 56 | 24.1% |
| `architect` | 7 | 3% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,543 | 101 | 88 | 2.2% |
| `read` | 2,231 | 21 | 14 | 0.9% |
| `grep` | 1,141 | 7 | 0 | 0.6% |
| `edit` | 928 | 44 | 0 | 4.7% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 164 | 0 | 2 | 0% |
| `commit_and_push` | 161 | 9 | 0 | 5.6% |
| `check_merge_readiness` | 157 | 0 | 0 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `create_pr` | 123 | 18 | 0 | 14.6% |
| `get_issue` | 122 | 0 | 0 | 0% |
| `load_skill` | 105 | 0 | 0 | 0% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 90 | 4 | 0 | 4.4% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 82 | 1 | 0 | 1.2% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `merge_pr` | 68 | 0 | 0 | 0% |
| `request_close_issue` | 68 | 4 | 0 | 5.9% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 39 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `search_code` | 37 | 0 | 0 | 0% |
| `search_issues` | 29 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `sync_branch` | 13 | 5 | 0 | 38.5% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `delegate_readonly_large` | 7 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,844 | 62.6% |
| `search` | 597 | 13.1% |
| `edit` | 577 | 12.7% |
| `open` | 300 | 6.6% |
| `verify` | 225 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 88 | 83.8% |
| `web-search` | 9 | 8.6% |
| `environment` | 2 | 1.9% |
| `pipeline-setup` | 2 | 1.9% |
| `writing/japanese` | 2 | 1.9% |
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
