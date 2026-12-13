# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 168 | 3% | 132 | 1,714 | 17 | 8.9 |
| Last 30 days | 226 | 4.9% | 126 | 1,714 | 13 | 9.0 |
| Last year | 226 | 4.9% | 126 | 1,714 | 13 | 9.0 |
| All time | 226 | 4.9% | 126 | 1,714 | 13 | 9.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 215 |
| `failed` | 10 |
| `stopped` | 1 |

## Last 7 days

70 sessions.

**Ran to an end without a report:** 22 of 69 sessions whose last run the core recorded as `completed` — 31.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**161,968,619 tokens** over 70 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**95% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,318,883 | 5,466,997 | 18,554,626 | 18,554,626 | 161,968,619 |
| messages per session | 114 | 263 | 632 | 632 | 9,744 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 25 | 35.7% |
| `engineer` | 23 | 32.9% |
| `atomaton` | 20 | 28.6% |
| `antigravity-test` | 2 | 2.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,953 | 38 | 44 | 1.9% |
| `read` | 1,031 | 7 | 8 | 0.7% |
| `edit` | 543 | 31 | 0 | 5.7% |
| `grep` | 536 | 2 | 0 | 0.4% |
| `fetch` | 128 | 9 | 0 | 7% |
| `get_check_runs` | 84 | 4 | 0 | 4.8% |
| `get_issue_comments` | 66 | 0 | 0 | 0% |
| `get_pr` | 64 | 0 | 0 | 0% |
| `commit_and_push` | 52 | 4 | 0 | 7.7% |
| `get_branch` | 52 | 0 | 0 | 0% |
| `get_issue` | 52 | 0 | 0 | 0% |
| `load_skill` | 46 | 0 | 0 | 0% |
| `check_merge_readiness` | 42 | 0 | 0 | 0% |
| `list` | 39 | 0 | 0 | 0% |
| `create_pr` | 37 | 4 | 0 | 10.8% |
| `get_pr_diff` | 36 | 0 | 0 | 0% |
| `get_pr_reviews` | 33 | 0 | 0 | 0% |
| `glob` | 23 | 0 | 0 | 0% |
| `list_pr_review_comments` | 21 | 0 | 0 | 0% |
| `merge_pr` | 18 | 0 | 0 | 0% |
| `request_close_issue` | 18 | 1 | 0 | 5.6% |
| `write` | 15 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `delegate` | 9 | 0 | 0 | 0% |
| `list_prs` | 9 | 0 | 0 | 0% |
| `search_code` | 8 | 0 | 0 | 0% |
| `search_issues` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `search_remote_code` | 4 | 1 | 0 | 25% |
| `sync_branch` | 4 | 2 | 0 | 50% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,146 | 58.7% |
| `search` | 300 | 15.4% |
| `edit` | 280 | 14.3% |
| `verify` | 145 | 7.4% |
| `open` | 82 | 4.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 39 | 84.8% |
| `web-search` | 6 | 13% |
| `pipeline-setup` | 1 | 2.2% |

## Last 30 days

103 sessions.

**Ran to an end without a report:** 29 of 101 sessions whose last run the core recorded as `completed` — 28.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**186,304,185 tokens** over 100 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 4,523,894 | 18,554,626 | 18,554,626 | 186,304,185 |
| messages per session | 90 | 244 | 519 | 632 | 12,590 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 40 | 38.8% |
| `engineer` | 33 | 32% |
| `atomaton` | 28 | 27.2% |
| `antigravity-test` | 2 | 1.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,565 | 52 | 53 | 2% |
| `read` | 1,343 | 9 | 8 | 0.7% |
| `grep` | 710 | 3 | 0 | 0.4% |
| `edit` | 628 | 32 | 0 | 5.1% |
| `fetch` | 175 | 10 | 0 | 5.7% |
| `get_check_runs` | 108 | 4 | 0 | 3.7% |
| `get_pr` | 96 | 0 | 0 | 0% |
| `get_issue_comments` | 80 | 0 | 0 | 0% |
| `commit_and_push` | 70 | 6 | 0 | 8.6% |
| `list` | 68 | 1 | 0 | 1.5% |
| `load_skill` | 65 | 0 | 0 | 0% |
| `check_merge_readiness` | 62 | 0 | 0 | 0% |
| `get_issue` | 61 | 0 | 0 | 0% |
| `get_branch` | 57 | 0 | 0 | 0% |
| `get_pr_diff` | 52 | 4 | 0 | 7.7% |
| `glob` | 52 | 0 | 0 | 0% |
| `create_pr` | 51 | 7 | 0 | 13.7% |
| `get_pr_reviews` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 34 | 0 | 0 | 0% |
| `request_close_issue` | 28 | 1 | 0 | 3.6% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_pr` | 22 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `update_pr` | 15 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `list_prs` | 12 | 0 | 0 | 0% |
| `create_root_issue` | 11 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `delegate` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 9 | 0 | 0 | 0% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,534 | 59.8% |
| `search` | 375 | 14.6% |
| `edit` | 328 | 12.8% |
| `open` | 168 | 6.5% |
| `verify` | 160 | 6.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 53 | 81.5% |
| `web-search` | 6 | 9.2% |
| `environment` | 2 | 3.1% |
| `writing/japanese` | 2 | 3.1% |
| `delivery/pipeline-setup` | 1 | 1.5% |
| `pipeline-setup` | 1 | 1.5% |

## Last year

103 sessions.

**Ran to an end without a report:** 29 of 101 sessions whose last run the core recorded as `completed` — 28.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**186,304,185 tokens** over 100 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 4,523,894 | 18,554,626 | 18,554,626 | 186,304,185 |
| messages per session | 90 | 244 | 519 | 632 | 12,590 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 40 | 38.8% |
| `engineer` | 33 | 32% |
| `atomaton` | 28 | 27.2% |
| `antigravity-test` | 2 | 1.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,565 | 52 | 53 | 2% |
| `read` | 1,343 | 9 | 8 | 0.7% |
| `grep` | 710 | 3 | 0 | 0.4% |
| `edit` | 628 | 32 | 0 | 5.1% |
| `fetch` | 175 | 10 | 0 | 5.7% |
| `get_check_runs` | 108 | 4 | 0 | 3.7% |
| `get_pr` | 96 | 0 | 0 | 0% |
| `get_issue_comments` | 80 | 0 | 0 | 0% |
| `commit_and_push` | 70 | 6 | 0 | 8.6% |
| `list` | 68 | 1 | 0 | 1.5% |
| `load_skill` | 65 | 0 | 0 | 0% |
| `check_merge_readiness` | 62 | 0 | 0 | 0% |
| `get_issue` | 61 | 0 | 0 | 0% |
| `get_branch` | 57 | 0 | 0 | 0% |
| `get_pr_diff` | 52 | 4 | 0 | 7.7% |
| `glob` | 52 | 0 | 0 | 0% |
| `create_pr` | 51 | 7 | 0 | 13.7% |
| `get_pr_reviews` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 34 | 0 | 0 | 0% |
| `request_close_issue` | 28 | 1 | 0 | 3.6% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_pr` | 22 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `update_pr` | 15 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `list_prs` | 12 | 0 | 0 | 0% |
| `create_root_issue` | 11 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `delegate` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 9 | 0 | 0 | 0% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,534 | 59.8% |
| `search` | 375 | 14.6% |
| `edit` | 328 | 12.8% |
| `open` | 168 | 6.5% |
| `verify` | 160 | 6.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 53 | 81.5% |
| `web-search` | 6 | 9.2% |
| `environment` | 2 | 3.1% |
| `writing/japanese` | 2 | 3.1% |
| `delivery/pipeline-setup` | 1 | 1.5% |
| `pipeline-setup` | 1 | 1.5% |

## All time

108 sessions.

**Ran to an end without a report:** 29 of 101 sessions whose last run the core recorded as `completed` — 28.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 5 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**186,304,185 tokens** over 100 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 4,523,894 | 18,554,626 | 18,554,626 | 186,304,185 |
| messages per session | 90 | 244 | 519 | 632 | 12,607 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 40 | 37% |
| `engineer` | 38 | 35.2% |
| `atomaton` | 28 | 25.9% |
| `antigravity-test` | 2 | 1.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,565 | 52 | 53 | 2% |
| `read` | 1,343 | 9 | 8 | 0.7% |
| `grep` | 710 | 3 | 0 | 0.4% |
| `edit` | 628 | 32 | 0 | 5.1% |
| `fetch` | 175 | 10 | 0 | 5.7% |
| `get_check_runs` | 108 | 4 | 0 | 3.7% |
| `get_pr` | 96 | 0 | 0 | 0% |
| `get_issue_comments` | 80 | 0 | 0 | 0% |
| `commit_and_push` | 70 | 6 | 0 | 8.6% |
| `list` | 68 | 1 | 0 | 1.5% |
| `load_skill` | 65 | 0 | 0 | 0% |
| `check_merge_readiness` | 62 | 0 | 0 | 0% |
| `get_issue` | 61 | 0 | 0 | 0% |
| `get_branch` | 57 | 0 | 0 | 0% |
| `get_pr_diff` | 52 | 4 | 0 | 7.7% |
| `glob` | 52 | 0 | 0 | 0% |
| `create_pr` | 51 | 7 | 0 | 13.7% |
| `get_pr_reviews` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 34 | 0 | 0 | 0% |
| `request_close_issue` | 28 | 1 | 0 | 3.6% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_pr` | 22 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `update_pr` | 15 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `list_prs` | 12 | 0 | 0 | 0% |
| `create_root_issue` | 11 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `delegate` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 9 | 0 | 0 | 0% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,534 | 59.8% |
| `search` | 375 | 14.6% |
| `edit` | 328 | 12.8% |
| `open` | 168 | 6.5% |
| `verify` | 160 | 6.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 53 | 81.5% |
| `web-search` | 6 | 9.2% |
| `environment` | 2 | 3.1% |
| `writing/japanese` | 2 | 3.1% |
| `delivery/pipeline-setup` | 1 | 1.5% |
| `pipeline-setup` | 1 | 1.5% |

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
