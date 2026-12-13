# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 229 | 3.1% | 118 | 1,714 | 13 | 9.5 |
| Last 30 days | 289 | 4.5% | 117 | 1,714 | 13 | 9.5 |
| Last year | 289 | 4.5% | 117 | 1,714 | 13 | 9.5 |
| All time | 289 | 4.5% | 117 | 1,714 | 13 | 9.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 276 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

102 sessions.

**Ran to an end without a report:** 28 of 99 sessions whose last run the core recorded as `completed` — 28.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**205,880,972 tokens** over 100 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,225,176 | 4,692,737 | 18,554,626 | 18,554,626 | 205,880,972 |
| messages per session | 100 | 244 | 519 | 632 | 12,461 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 33 | 32.4% |
| `reviewer` | 33 | 32.4% |
| `engineer` | 30 | 29.4% |
| `antigravity-engineer` | 2 | 2% |
| `antigravity-test` | 2 | 2% |
| `architect` | 2 | 2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,432 | 47 | 61 | 1.9% |
| `read` | 1,357 | 10 | 11 | 0.7% |
| `grep` | 666 | 3 | 0 | 0.5% |
| `edit` | 619 | 33 | 0 | 5.3% |
| `fetch` | 161 | 13 | 0 | 8.1% |
| `get_issue_comments` | 111 | 0 | 0 | 0% |
| `get_check_runs` | 97 | 5 | 0 | 5.2% |
| `get_pr` | 85 | 0 | 2 | 0% |
| `get_issue` | 83 | 0 | 0 | 0% |
| `load_skill` | 62 | 0 | 0 | 0% |
| `commit_and_push` | 61 | 4 | 0 | 6.6% |
| `check_merge_readiness` | 56 | 0 | 0 | 0% |
| `get_branch` | 56 | 0 | 0 | 0% |
| `list` | 51 | 0 | 0 | 0% |
| `create_pr` | 47 | 5 | 0 | 10.6% |
| `get_pr_diff` | 47 | 0 | 0 | 0% |
| `get_pr_reviews` | 42 | 0 | 0 | 0% |
| `request_close_issue` | 31 | 2 | 0 | 6.5% |
| `glob` | 28 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `list_pr_review_comments` | 27 | 0 | 0 | 0% |
| `merge_pr` | 25 | 0 | 0 | 0% |
| `write` | 24 | 0 | 0 | 0% |
| `search_code` | 21 | 0 | 0 | 0% |
| `search_issues` | 21 | 0 | 1 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `update_pr` | 18 | 0 | 0 | 0% |
| `list_prs` | 13 | 0 | 1 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `search_remote_code` | 7 | 1 | 0 | 14.3% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `sync_branch` | 4 | 2 | 0 | 50% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,487 | 61.1% |
| `search` | 371 | 15.3% |
| `edit` | 324 | 13.3% |
| `verify` | 142 | 5.8% |
| `open` | 108 | 4.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 53 | 85.5% |
| `web-search` | 8 | 12.9% |
| `pipeline-setup` | 1 | 1.6% |

## Last 30 days

137 sessions.

**Ran to an end without a report:** 35 of 133 sessions whose last run the core recorded as `completed` — 26.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**232,415,449 tokens** over 132 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 4,257,681 | 12,145,033 | 18,554,626 | 232,415,449 |
| messages per session | 87 | 229 | 519 | 632 | 15,430 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 35.8% |
| `atomaton` | 42 | 30.7% |
| `engineer` | 40 | 29.2% |
| `antigravity-engineer` | 2 | 1.5% |
| `antigravity-test` | 2 | 1.5% |
| `architect` | 2 | 1.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,053 | 61 | 70 | 2% |
| `read` | 1,688 | 12 | 11 | 0.7% |
| `grep` | 857 | 4 | 0 | 0.5% |
| `edit` | 705 | 34 | 0 | 4.8% |
| `fetch` | 208 | 14 | 0 | 6.7% |
| `get_issue_comments` | 126 | 0 | 0 | 0% |
| `get_check_runs` | 124 | 5 | 0 | 4% |
| `get_pr` | 118 | 0 | 2 | 0% |
| `get_issue` | 92 | 0 | 0 | 0% |
| `load_skill` | 83 | 0 | 0 | 0% |
| `list` | 81 | 1 | 0 | 1.2% |
| `commit_and_push` | 80 | 6 | 0 | 7.5% |
| `check_merge_readiness` | 78 | 0 | 0 | 0% |
| `get_pr_diff` | 64 | 4 | 0 | 6.3% |
| `get_branch` | 62 | 0 | 0 | 0% |
| `glob` | 62 | 0 | 0 | 0% |
| `create_pr` | 61 | 8 | 0 | 13.1% |
| `get_pr_reviews` | 59 | 0 | 0 | 0% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
| `request_close_issue` | 41 | 2 | 0 | 4.9% |
| `write` | 32 | 0 | 0 | 0% |
| `search_code` | 31 | 0 | 0 | 0% |
| `merge_pr` | 29 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 8 | 2 | 0 | 25% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,878 | 61.5% |
| `search` | 447 | 14.6% |
| `edit` | 372 | 12.2% |
| `open` | 195 | 6.4% |
| `verify` | 161 | 5.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 69 | 83.1% |
| `web-search` | 8 | 9.6% |
| `environment` | 2 | 2.4% |
| `writing/japanese` | 2 | 2.4% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## Last year

137 sessions.

**Ran to an end without a report:** 35 of 133 sessions whose last run the core recorded as `completed` — 26.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**232,415,449 tokens** over 132 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 4,257,681 | 12,145,033 | 18,554,626 | 232,415,449 |
| messages per session | 87 | 229 | 519 | 632 | 15,430 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 35.8% |
| `atomaton` | 42 | 30.7% |
| `engineer` | 40 | 29.2% |
| `antigravity-engineer` | 2 | 1.5% |
| `antigravity-test` | 2 | 1.5% |
| `architect` | 2 | 1.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,053 | 61 | 70 | 2% |
| `read` | 1,688 | 12 | 11 | 0.7% |
| `grep` | 857 | 4 | 0 | 0.5% |
| `edit` | 705 | 34 | 0 | 4.8% |
| `fetch` | 208 | 14 | 0 | 6.7% |
| `get_issue_comments` | 126 | 0 | 0 | 0% |
| `get_check_runs` | 124 | 5 | 0 | 4% |
| `get_pr` | 118 | 0 | 2 | 0% |
| `get_issue` | 92 | 0 | 0 | 0% |
| `load_skill` | 83 | 0 | 0 | 0% |
| `list` | 81 | 1 | 0 | 1.2% |
| `commit_and_push` | 80 | 6 | 0 | 7.5% |
| `check_merge_readiness` | 78 | 0 | 0 | 0% |
| `get_pr_diff` | 64 | 4 | 0 | 6.3% |
| `get_branch` | 62 | 0 | 0 | 0% |
| `glob` | 62 | 0 | 0 | 0% |
| `create_pr` | 61 | 8 | 0 | 13.1% |
| `get_pr_reviews` | 59 | 0 | 0 | 0% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
| `request_close_issue` | 41 | 2 | 0 | 4.9% |
| `write` | 32 | 0 | 0 | 0% |
| `search_code` | 31 | 0 | 0 | 0% |
| `merge_pr` | 29 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 8 | 2 | 0 | 25% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,878 | 61.5% |
| `search` | 447 | 14.6% |
| `edit` | 372 | 12.2% |
| `open` | 195 | 6.4% |
| `verify` | 161 | 5.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 69 | 83.1% |
| `web-search` | 8 | 9.6% |
| `environment` | 2 | 2.4% |
| `writing/japanese` | 2 | 2.4% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## All time

143 sessions.

**Ran to an end without a report:** 35 of 133 sessions whose last run the core recorded as `completed` — 26.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 6 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**232,415,449 tokens** over 132 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 4,257,681 | 12,145,033 | 18,554,626 | 232,415,449 |
| messages per session | 80 | 228 | 519 | 632 | 15,450 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 34.3% |
| `engineer` | 46 | 32.2% |
| `atomaton` | 42 | 29.4% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,053 | 61 | 70 | 2% |
| `read` | 1,688 | 12 | 11 | 0.7% |
| `grep` | 857 | 4 | 0 | 0.5% |
| `edit` | 705 | 34 | 0 | 4.8% |
| `fetch` | 208 | 14 | 0 | 6.7% |
| `get_issue_comments` | 126 | 0 | 0 | 0% |
| `get_check_runs` | 124 | 5 | 0 | 4% |
| `get_pr` | 118 | 0 | 2 | 0% |
| `get_issue` | 92 | 0 | 0 | 0% |
| `load_skill` | 83 | 0 | 0 | 0% |
| `list` | 81 | 1 | 0 | 1.2% |
| `commit_and_push` | 80 | 6 | 0 | 7.5% |
| `check_merge_readiness` | 78 | 0 | 0 | 0% |
| `get_pr_diff` | 64 | 4 | 0 | 6.3% |
| `get_branch` | 62 | 0 | 0 | 0% |
| `glob` | 62 | 0 | 0 | 0% |
| `create_pr` | 61 | 8 | 0 | 13.1% |
| `get_pr_reviews` | 59 | 0 | 0 | 0% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
| `request_close_issue` | 41 | 2 | 0 | 4.9% |
| `write` | 32 | 0 | 0 | 0% |
| `search_code` | 31 | 0 | 0 | 0% |
| `merge_pr` | 29 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `list_prs` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 8 | 2 | 0 | 25% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,878 | 61.5% |
| `search` | 447 | 14.6% |
| `edit` | 372 | 12.2% |
| `open` | 195 | 6.4% |
| `verify` | 161 | 5.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 69 | 83.1% |
| `web-search` | 8 | 9.6% |
| `environment` | 2 | 2.4% |
| `writing/japanese` | 2 | 2.4% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## Degraded answers

A tool can answer and report that it answered badly — a search that came back unranked, a log that went nowhere. The call succeeded, so it is neither a failure nor a refusal, and it is easy for one of these to run for months with nobody reading it. **Read `last seen` before `reports`**: an old count is a fixed fault. That date is when the session file was last written, which is the run that touched it last and not necessarily the run that reported the problem — so it errs recent.

Nothing reported a problem alongside an answer.

## Never used

Over all time, because something used once a year is still used. Each of these sits in the prompt of every run and returns nothing.

Every declared server has been called at least once.

Skills never loaded:

- `agent-prompt-surface`
- `customer-doc`
- `gh-actions-surface`
- `invariant-shape`
- `on-demand-audit`
- `secrets-in-a-check`
- `vector-design`
- `visual-design`
