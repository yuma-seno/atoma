# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-18.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 346 | 3.2% | 77 | 1,714 | 9 | 7.5 |
| Last 30 days | 496 | 4% | 91 | 1,714 | 10 | 8.0 |
| Last year | 496 | 4% | 91 | 1,714 | 10 | 8.0 |
| All time | 496 | 4% | 91 | 1,714 | 10 | 8.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 476 |
| `failed` | 16 |
| `stopped` | 4 |

## Last 7 days

139 sessions.

**Ran to an end without a report:** 28 of 136 sessions whose last run the core recorded as `completed` — 20.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**257,106,177 tokens** over 173 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the 172 of 173 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 556,550 | 3,914,454 | 18,554,626 | 25,491,973 | 257,106,177 |
| messages per session | 68 | 240 | 544 | 632 | 14,670 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 50 | 36% |
| `engineer` | 43 | 30.9% |
| `atomaton` | 35 | 25.2% |
| `architect` | 6 | 4.3% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `designer` | 1 | 0.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,957 | 80 | 52 | 2.7% |
| `read` | 1,335 | 13 | 5 | 1% |
| `grep` | 668 | 4 | 0 | 0.6% |
| `edit` | 566 | 35 | 0 | 6.2% |
| `fetch` | 183 | 29 | 0 | 15.8% |
| `get_issue_comments` | 113 | 0 | 0 | 0% |
| `check_merge_readiness` | 112 | 0 | 0 | 0% |
| `commit_and_push` | 110 | 3 | 0 | 2.7% |
| `get_check_runs` | 99 | 1 | 0 | 1% |
| `get_pr` | 98 | 0 | 2 | 0% |
| `get_issue` | 88 | 0 | 0 | 0% |
| `create_pr` | 82 | 12 | 0 | 14.6% |
| `get_branch` | 59 | 0 | 0 | 0% |
| `load_skill` | 59 | 0 | 0 | 0% |
| `list` | 58 | 0 | 0 | 0% |
| `get_pr_diff` | 52 | 0 | 0 | 0% |
| `merge_pr` | 48 | 0 | 0 | 0% |
| `request_close_issue` | 41 | 3 | 0 | 7.3% |
| `get_pr_reviews` | 40 | 0 | 0 | 0% |
| `glob` | 36 | 0 | 0 | 0% |
| `write` | 34 | 0 | 0 | 0% |
| `update_pr` | 30 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 2 | 0 | 7.1% |
| `list_pr_review_comments` | 24 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
| `list_prs` | 15 | 0 | 2 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `merge_base_into_branch` | 10 | 1 | 1 | 10% |
| `search_remote_code` | 9 | 1 | 0 | 11.1% |
| `delegate` | 8 | 0 | 0 | 0% |
| `delegate_readonly` | 7 | 0 | 1 | 0% |
| `sync_branch` | 6 | 4 | 0 | 66.7% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,780 | 60.2% |
| `edit` | 423 | 14.3% |
| `search` | 403 | 13.6% |
| `verify` | 180 | 6.1% |
| `open` | 171 | 5.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 50 | 84.7% |
| `web-search` | 7 | 11.9% |
| `pipeline-setup` | 1 | 1.7% |
| `vector-design` | 1 | 1.7% |

## Last 30 days

211 sessions.

**Ran to an end without a report:** 50 of 206 sessions whose last run the core recorded as `completed` — 24.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**343,785,312 tokens** over 236 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 235 of 236 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 664,766 | 3,702,669 | 12,145,033 | 25,491,973 | 343,785,312 |
| messages per session | 74 | 234 | 519 | 632 | 22,496 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 79 | 37.4% |
| `engineer` | 68 | 32.2% |
| `atomaton` | 53 | 25.1% |
| `architect` | 6 | 2.8% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,504 | 99 | 88 | 2.2% |
| `read` | 2,207 | 17 | 13 | 0.8% |
| `grep` | 1,127 | 7 | 0 | 0.6% |
| `edit` | 928 | 44 | 0 | 4.7% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 163 | 0 | 2 | 0% |
| `commit_and_push` | 157 | 9 | 0 | 5.7% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `check_merge_readiness` | 152 | 0 | 0 | 0% |
| `get_issue` | 122 | 0 | 0 | 0% |
| `create_pr` | 117 | 17 | 0 | 14.5% |
| `load_skill` | 104 | 0 | 0 | 0% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 89 | 4 | 0 | 4.5% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 81 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 64 | 4 | 0 | 6.3% |
| `merge_pr` | 63 | 0 | 0 | 0% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `search_code` | 35 | 0 | 0 | 0% |
| `search_issues` | 28 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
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
| `other` | 2,823 | 62.7% |
| `search` | 590 | 13.1% |
| `edit` | 571 | 12.7% |
| `open` | 298 | 6.6% |
| `verify` | 222 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 87 | 83.7% |
| `web-search` | 9 | 8.7% |
| `environment` | 2 | 1.9% |
| `pipeline-setup` | 2 | 1.9% |
| `writing/japanese` | 2 | 1.9% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

## Last year

211 sessions.

**Ran to an end without a report:** 50 of 206 sessions whose last run the core recorded as `completed` — 24.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**343,785,312 tokens** over 236 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 235 of 236 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 664,766 | 3,702,669 | 12,145,033 | 25,491,973 | 343,785,312 |
| messages per session | 74 | 234 | 519 | 632 | 22,496 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 79 | 37.4% |
| `engineer` | 68 | 32.2% |
| `atomaton` | 53 | 25.1% |
| `architect` | 6 | 2.8% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,504 | 99 | 88 | 2.2% |
| `read` | 2,207 | 17 | 13 | 0.8% |
| `grep` | 1,127 | 7 | 0 | 0.6% |
| `edit` | 928 | 44 | 0 | 4.7% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 163 | 0 | 2 | 0% |
| `commit_and_push` | 157 | 9 | 0 | 5.7% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `check_merge_readiness` | 152 | 0 | 0 | 0% |
| `get_issue` | 122 | 0 | 0 | 0% |
| `create_pr` | 117 | 17 | 0 | 14.5% |
| `load_skill` | 104 | 0 | 0 | 0% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 89 | 4 | 0 | 4.5% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 81 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 64 | 4 | 0 | 6.3% |
| `merge_pr` | 63 | 0 | 0 | 0% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `search_code` | 35 | 0 | 0 | 0% |
| `search_issues` | 28 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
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
| `other` | 2,823 | 62.7% |
| `search` | 590 | 13.1% |
| `edit` | 571 | 12.7% |
| `open` | 298 | 6.6% |
| `verify` | 222 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 87 | 83.7% |
| `web-search` | 9 | 8.7% |
| `environment` | 2 | 1.9% |
| `pipeline-setup` | 2 | 1.9% |
| `writing/japanese` | 2 | 1.9% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

## All time

223 sessions.

**Ran to an end without a report:** 50 of 206 sessions whose last run the core recorded as `completed` — 24.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**343,785,312 tokens** over 236 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.6% of that prompt was served from cache**, over the 235 of 236 runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 664,766 | 3,702,669 | 12,145,033 | 25,491,973 | 343,785,312 |
| messages per session | 70 | 229 | 519 | 632 | 22,534 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 79 | 35.4% |
| `reviewer` | 79 | 35.4% |
| `atomaton` | 54 | 24.2% |
| `architect` | 6 | 2.7% |
| `antigravity-engineer` | 2 | 0.9% |
| `antigravity-test` | 2 | 0.9% |
| `designer` | 1 | 0.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,504 | 99 | 88 | 2.2% |
| `read` | 2,207 | 17 | 13 | 0.8% |
| `grep` | 1,127 | 7 | 0 | 0.6% |
| `edit` | 928 | 44 | 0 | 4.7% |
| `fetch` | 294 | 31 | 0 | 10.5% |
| `get_check_runs` | 172 | 5 | 0 | 2.9% |
| `get_pr` | 163 | 0 | 2 | 0% |
| `commit_and_push` | 157 | 9 | 0 | 5.7% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `check_merge_readiness` | 152 | 0 | 0 | 0% |
| `get_issue` | 122 | 0 | 0 | 0% |
| `create_pr` | 117 | 17 | 0 | 14.5% |
| `load_skill` | 104 | 0 | 0 | 0% |
| `list` | 100 | 1 | 0 | 1% |
| `get_pr_diff` | 89 | 4 | 0 | 4.5% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 81 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 64 | 4 | 0 | 6.3% |
| `merge_pr` | 63 | 0 | 0 | 0% |
| `write` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `create_sub_issue` | 38 | 2 | 0 | 5.3% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `search_code` | 35 | 0 | 0 | 0% |
| `search_issues` | 28 | 0 | 1 | 0% |
| `launch_sub_agent` | 21 | 0 | 0 | 0% |
| `list_prs` | 21 | 0 | 2 | 0% |
| `delegate_readonly` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_large` | 15 | 0 | 0 | 0% |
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
| `other` | 2,823 | 62.7% |
| `search` | 590 | 13.1% |
| `edit` | 571 | 12.7% |
| `open` | 298 | 6.6% |
| `verify` | 222 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 87 | 83.7% |
| `web-search` | 9 | 8.7% |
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
