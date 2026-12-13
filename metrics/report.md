# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 236 | 3% | 119 | 1,714 | 13 | 9.4 |
| Last 30 days | 296 | 4.4% | 118 | 1,714 | 13 | 9.4 |
| Last year | 296 | 4.4% | 118 | 1,714 | 13 | 9.4 |
| All time | 296 | 4.4% | 118 | 1,714 | 13 | 9.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 283 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

107 sessions.

**Ran to an end without a report:** 31 of 104 sessions whose last run the core recorded as `completed` — 29.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**208,341,775 tokens** over 102 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,225,176 | 4,628,112 | 12,145,033 | 18,554,626 | 208,341,775 |
| messages per session | 100 | 246 | 519 | 632 | 13,520 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 35 | 32.7% |
| `reviewer` | 34 | 31.8% |
| `engineer` | 32 | 29.9% |
| `antigravity-engineer` | 2 | 1.9% |
| `antigravity-test` | 2 | 1.9% |
| `architect` | 2 | 1.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,714 | 49 | 64 | 1.8% |
| `read` | 1,432 | 10 | 11 | 0.7% |
| `edit` | 743 | 38 | 0 | 5.1% |
| `grep` | 684 | 3 | 0 | 0.4% |
| `fetch` | 169 | 15 | 0 | 8.9% |
| `get_issue_comments` | 114 | 0 | 0 | 0% |
| `get_check_runs` | 99 | 5 | 0 | 5.1% |
| `get_pr` | 87 | 0 | 2 | 0% |
| `get_issue` | 85 | 0 | 0 | 0% |
| `commit_and_push` | 65 | 4 | 0 | 6.2% |
| `load_skill` | 65 | 0 | 0 | 0% |
| `get_branch` | 60 | 0 | 0 | 0% |
| `check_merge_readiness` | 57 | 0 | 0 | 0% |
| `list` | 51 | 0 | 0 | 0% |
| `create_pr` | 50 | 5 | 0 | 10% |
| `get_pr_diff` | 48 | 0 | 0 | 0% |
| `get_pr_reviews` | 43 | 0 | 0 | 0% |
| `request_close_issue` | 32 | 2 | 0 | 6.3% |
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
| `search_remote_code` | 8 | 1 | 0 | 12.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `sync_branch` | 5 | 3 | 0 | 60% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,606 | 59.2% |
| `search` | 431 | 15.9% |
| `edit` | 338 | 12.5% |
| `verify` | 174 | 6.4% |
| `open` | 165 | 6.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 55 | 84.6% |
| `web-search` | 9 | 13.8% |
| `pipeline-setup` | 1 | 1.5% |

## Last 30 days

142 sessions.

**Ran to an end without a report:** 38 of 138 sessions whose last run the core recorded as `completed` — 27.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**234,876,252 tokens** over 134 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 4,257,681 | 12,145,033 | 18,554,626 | 234,876,252 |
| messages per session | 88 | 244 | 519 | 632 | 16,489 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 50 | 35.2% |
| `atomaton` | 44 | 31% |
| `engineer` | 42 | 29.6% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,335 | 63 | 73 | 1.9% |
| `read` | 1,763 | 12 | 11 | 0.7% |
| `grep` | 875 | 4 | 0 | 0.5% |
| `edit` | 829 | 39 | 0 | 4.7% |
| `fetch` | 216 | 16 | 0 | 7.4% |
| `get_issue_comments` | 129 | 0 | 0 | 0% |
| `get_check_runs` | 126 | 5 | 0 | 4% |
| `get_pr` | 120 | 0 | 2 | 0% |
| `get_issue` | 94 | 0 | 0 | 0% |
| `load_skill` | 86 | 0 | 0 | 0% |
| `commit_and_push` | 84 | 6 | 0 | 7.1% |
| `list` | 81 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 79 | 0 | 0 | 0% |
| `get_branch` | 66 | 0 | 0 | 0% |
| `get_pr_diff` | 65 | 4 | 0 | 6.2% |
| `create_pr` | 64 | 8 | 0 | 12.5% |
| `glob` | 62 | 0 | 0 | 0% |
| `get_pr_reviews` | 60 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 2 | 0 | 4.8% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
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
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `sync_branch` | 8 | 3 | 0 | 37.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,997 | 59.9% |
| `search` | 507 | 15.2% |
| `edit` | 386 | 11.6% |
| `open` | 252 | 7.6% |
| `verify` | 193 | 5.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 71 | 82.6% |
| `web-search` | 9 | 10.5% |
| `environment` | 2 | 2.3% |
| `writing/japanese` | 2 | 2.3% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## Last year

142 sessions.

**Ran to an end without a report:** 38 of 138 sessions whose last run the core recorded as `completed` — 27.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**234,876,252 tokens** over 134 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 4,257,681 | 12,145,033 | 18,554,626 | 234,876,252 |
| messages per session | 88 | 244 | 519 | 632 | 16,489 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 50 | 35.2% |
| `atomaton` | 44 | 31% |
| `engineer` | 42 | 29.6% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,335 | 63 | 73 | 1.9% |
| `read` | 1,763 | 12 | 11 | 0.7% |
| `grep` | 875 | 4 | 0 | 0.5% |
| `edit` | 829 | 39 | 0 | 4.7% |
| `fetch` | 216 | 16 | 0 | 7.4% |
| `get_issue_comments` | 129 | 0 | 0 | 0% |
| `get_check_runs` | 126 | 5 | 0 | 4% |
| `get_pr` | 120 | 0 | 2 | 0% |
| `get_issue` | 94 | 0 | 0 | 0% |
| `load_skill` | 86 | 0 | 0 | 0% |
| `commit_and_push` | 84 | 6 | 0 | 7.1% |
| `list` | 81 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 79 | 0 | 0 | 0% |
| `get_branch` | 66 | 0 | 0 | 0% |
| `get_pr_diff` | 65 | 4 | 0 | 6.2% |
| `create_pr` | 64 | 8 | 0 | 12.5% |
| `glob` | 62 | 0 | 0 | 0% |
| `get_pr_reviews` | 60 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 2 | 0 | 4.8% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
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
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `sync_branch` | 8 | 3 | 0 | 37.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,997 | 59.9% |
| `search` | 507 | 15.2% |
| `edit` | 386 | 11.6% |
| `open` | 252 | 7.6% |
| `verify` | 193 | 5.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 71 | 82.6% |
| `web-search` | 9 | 10.5% |
| `environment` | 2 | 2.3% |
| `writing/japanese` | 2 | 2.3% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## All time

150 sessions.

**Ran to an end without a report:** 38 of 138 sessions whose last run the core recorded as `completed` — 27.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 8 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**234,876,252 tokens** over 134 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,009,482 | 4,257,681 | 12,145,033 | 18,554,626 | 234,876,252 |
| messages per session | 80 | 244 | 519 | 632 | 16,515 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 50 | 33.3% |
| `engineer` | 49 | 32.7% |
| `atomaton` | 45 | 30% |
| `antigravity-engineer` | 2 | 1.3% |
| `antigravity-test` | 2 | 1.3% |
| `architect` | 2 | 1.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,335 | 63 | 73 | 1.9% |
| `read` | 1,763 | 12 | 11 | 0.7% |
| `grep` | 875 | 4 | 0 | 0.5% |
| `edit` | 829 | 39 | 0 | 4.7% |
| `fetch` | 216 | 16 | 0 | 7.4% |
| `get_issue_comments` | 129 | 0 | 0 | 0% |
| `get_check_runs` | 126 | 5 | 0 | 4% |
| `get_pr` | 120 | 0 | 2 | 0% |
| `get_issue` | 94 | 0 | 0 | 0% |
| `load_skill` | 86 | 0 | 0 | 0% |
| `commit_and_push` | 84 | 6 | 0 | 7.1% |
| `list` | 81 | 1 | 0 | 1.2% |
| `check_merge_readiness` | 79 | 0 | 0 | 0% |
| `get_branch` | 66 | 0 | 0 | 0% |
| `get_pr_diff` | 65 | 4 | 0 | 6.2% |
| `create_pr` | 64 | 8 | 0 | 12.5% |
| `glob` | 62 | 0 | 0 | 0% |
| `get_pr_reviews` | 60 | 0 | 0 | 0% |
| `request_close_issue` | 42 | 2 | 0 | 4.8% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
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
| `search_remote_code` | 9 | 2 | 0 | 22.2% |
| `sync_branch` | 8 | 3 | 0 | 37.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `merge_base_into_branch` | 4 | 1 | 0 | 25% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,997 | 59.9% |
| `search` | 507 | 15.2% |
| `edit` | 386 | 11.6% |
| `open` | 252 | 7.6% |
| `verify` | 193 | 5.8% |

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
