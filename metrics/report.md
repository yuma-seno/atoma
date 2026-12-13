# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 234 | 3% | 119 | 1,714 | 13 | 9.4 |
| Last 30 days | 294 | 4.4% | 118 | 1,714 | 13 | 9.4 |
| Last year | 294 | 4.4% | 118 | 1,714 | 13 | 9.4 |
| All time | 294 | 4.4% | 118 | 1,714 | 13 | 9.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 281 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

106 sessions.

**Ran to an end without a report:** 30 of 103 sessions whose last run the core recorded as `completed` — 29.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**208,341,775 tokens** over 102 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,225,176 | 4,628,112 | 12,145,033 | 18,554,626 | 208,341,775 |
| messages per session | 100 | 245 | 519 | 632 | 13,094 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 34 | 32.1% |
| `reviewer` | 34 | 32.1% |
| `engineer` | 32 | 30.2% |
| `antigravity-engineer` | 2 | 1.9% |
| `antigravity-test` | 2 | 1.9% |
| `architect` | 2 | 1.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,594 | 49 | 62 | 1.9% |
| `read` | 1,432 | 10 | 11 | 0.7% |
| `edit` | 681 | 34 | 0 | 5% |
| `grep` | 677 | 3 | 0 | 0.4% |
| `fetch` | 163 | 13 | 0 | 8% |
| `get_issue_comments` | 113 | 0 | 0 | 0% |
| `get_check_runs` | 98 | 5 | 0 | 5.1% |
| `get_pr` | 86 | 0 | 2 | 0% |
| `get_issue` | 84 | 0 | 0 | 0% |
| `load_skill` | 65 | 0 | 0 | 0% |
| `commit_and_push` | 63 | 4 | 0 | 6.3% |
| `check_merge_readiness` | 57 | 0 | 0 | 0% |
| `get_branch` | 57 | 0 | 0 | 0% |
| `list` | 51 | 0 | 0 | 0% |
| `create_pr` | 49 | 5 | 0 | 10.2% |
| `get_pr_diff` | 48 | 0 | 0 | 0% |
| `get_pr_reviews` | 43 | 0 | 0 | 0% |
| `request_close_issue` | 31 | 2 | 0 | 6.5% |
| `glob` | 28 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `list_pr_review_comments` | 27 | 0 | 0 | 0% |
| `merge_pr` | 26 | 0 | 0 | 0% |
| `write` | 25 | 0 | 0 | 0% |
| `search_code` | 22 | 0 | 0 | 0% |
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
| `other` | 1,595 | 61.5% |
| `search` | 398 | 15.3% |
| `edit` | 336 | 13% |
| `verify` | 143 | 5.5% |
| `open` | 122 | 4.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 55 | 84.6% |
| `web-search` | 9 | 13.8% |
| `pipeline-setup` | 1 | 1.5% |

## Last 30 days

141 sessions.

**Ran to an end without a report:** 37 of 137 sessions whose last run the core recorded as `completed` — 27%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**234,876,252 tokens** over 134 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 4,257,681 | 12,145,033 | 18,554,626 | 234,876,252 |
| messages per session | 87 | 240 | 519 | 632 | 16,063 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 50 | 35.5% |
| `atomaton` | 43 | 30.5% |
| `engineer` | 42 | 29.8% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,215 | 63 | 71 | 2% |
| `read` | 1,763 | 12 | 11 | 0.7% |
| `grep` | 868 | 4 | 0 | 0.5% |
| `edit` | 767 | 35 | 0 | 4.6% |
| `fetch` | 210 | 14 | 0 | 6.7% |
| `get_issue_comments` | 128 | 0 | 0 | 0% |
| `get_check_runs` | 125 | 5 | 0 | 4% |
| `get_pr` | 119 | 0 | 2 | 0% |
| `get_issue` | 93 | 0 | 0 | 0% |
| `load_skill` | 86 | 0 | 0 | 0% |
| `commit_and_push` | 82 | 6 | 0 | 7.3% |
| `list` | 81 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 79 | 0 | 0 | 0% |
| `get_pr_diff` | 65 | 4 | 0 | 6.2% |
| `create_pr` | 63 | 8 | 0 | 12.7% |
| `get_branch` | 63 | 0 | 0 | 0% |
| `glob` | 62 | 0 | 0 | 0% |
| `get_pr_reviews` | 60 | 0 | 0 | 0% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
| `request_close_issue` | 41 | 2 | 0 | 4.9% |
| `write` | 33 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `merge_pr` | 30 | 0 | 0 | 0% |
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
| `other` | 1,986 | 61.8% |
| `search` | 474 | 14.7% |
| `edit` | 384 | 11.9% |
| `open` | 209 | 6.5% |
| `verify` | 162 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 71 | 82.6% |
| `web-search` | 9 | 10.5% |
| `environment` | 2 | 2.3% |
| `writing/japanese` | 2 | 2.3% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## Last year

141 sessions.

**Ran to an end without a report:** 37 of 137 sessions whose last run the core recorded as `completed` — 27%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**234,876,252 tokens** over 134 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 4,257,681 | 12,145,033 | 18,554,626 | 234,876,252 |
| messages per session | 87 | 240 | 519 | 632 | 16,063 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 50 | 35.5% |
| `atomaton` | 43 | 30.5% |
| `engineer` | 42 | 29.8% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,215 | 63 | 71 | 2% |
| `read` | 1,763 | 12 | 11 | 0.7% |
| `grep` | 868 | 4 | 0 | 0.5% |
| `edit` | 767 | 35 | 0 | 4.6% |
| `fetch` | 210 | 14 | 0 | 6.7% |
| `get_issue_comments` | 128 | 0 | 0 | 0% |
| `get_check_runs` | 125 | 5 | 0 | 4% |
| `get_pr` | 119 | 0 | 2 | 0% |
| `get_issue` | 93 | 0 | 0 | 0% |
| `load_skill` | 86 | 0 | 0 | 0% |
| `commit_and_push` | 82 | 6 | 0 | 7.3% |
| `list` | 81 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 79 | 0 | 0 | 0% |
| `get_pr_diff` | 65 | 4 | 0 | 6.2% |
| `create_pr` | 63 | 8 | 0 | 12.7% |
| `get_branch` | 63 | 0 | 0 | 0% |
| `glob` | 62 | 0 | 0 | 0% |
| `get_pr_reviews` | 60 | 0 | 0 | 0% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
| `request_close_issue` | 41 | 2 | 0 | 4.9% |
| `write` | 33 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `merge_pr` | 30 | 0 | 0 | 0% |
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
| `other` | 1,986 | 61.8% |
| `search` | 474 | 14.7% |
| `edit` | 384 | 11.9% |
| `open` | 209 | 6.5% |
| `verify` | 162 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 71 | 82.6% |
| `web-search` | 9 | 10.5% |
| `environment` | 2 | 2.3% |
| `writing/japanese` | 2 | 2.3% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## All time

148 sessions.

**Ran to an end without a report:** 37 of 137 sessions whose last run the core recorded as `completed` — 27%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 7 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**234,876,252 tokens** over 134 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 4,257,681 | 12,145,033 | 18,554,626 | 234,876,252 |
| messages per session | 80 | 240 | 519 | 632 | 16,086 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 50 | 33.8% |
| `engineer` | 49 | 33.1% |
| `atomaton` | 43 | 29.1% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,215 | 63 | 71 | 2% |
| `read` | 1,763 | 12 | 11 | 0.7% |
| `grep` | 868 | 4 | 0 | 0.5% |
| `edit` | 767 | 35 | 0 | 4.6% |
| `fetch` | 210 | 14 | 0 | 6.7% |
| `get_issue_comments` | 128 | 0 | 0 | 0% |
| `get_check_runs` | 125 | 5 | 0 | 4% |
| `get_pr` | 119 | 0 | 2 | 0% |
| `get_issue` | 93 | 0 | 0 | 0% |
| `load_skill` | 86 | 0 | 0 | 0% |
| `commit_and_push` | 82 | 6 | 0 | 7.3% |
| `list` | 81 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 79 | 0 | 0 | 0% |
| `get_pr_diff` | 65 | 4 | 0 | 6.2% |
| `create_pr` | 63 | 8 | 0 | 12.7% |
| `get_branch` | 63 | 0 | 0 | 0% |
| `glob` | 62 | 0 | 0 | 0% |
| `get_pr_reviews` | 60 | 0 | 0 | 0% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
| `request_close_issue` | 41 | 2 | 0 | 4.9% |
| `write` | 33 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `merge_pr` | 30 | 0 | 0 | 0% |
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
| `other` | 1,986 | 61.8% |
| `search` | 474 | 14.7% |
| `edit` | 384 | 11.9% |
| `open` | 209 | 6.5% |
| `verify` | 162 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 71 | 82.6% |
| `web-search` | 9 | 10.5% |
| `environment` | 2 | 2.3% |
| `writing/japanese` | 2 | 2.3% |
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
