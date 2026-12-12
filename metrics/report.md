# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-12.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 135 | 2.2% | 141 | 967 | 19 | 9.9 |
| Last 30 days | 193 | 4.7% | 134 | 1,033 | 14 | 9.8 |
| Last year | 193 | 4.7% | 134 | 1,033 | 14 | 9.8 |
| All time | 193 | 4.7% | 134 | 1,033 | 14 | 9.8 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 184 |
| `failed` | 8 |
| `stopped` | 1 |

## Last 7 days

56 sessions.

**Ran to an end without a report:** 17 of 55 sessions whose last run the core recorded as `completed` — 30.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**118,597,182 tokens** over 54 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.6% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,511,012 | 5,382,247 | 11,157,973 | 11,157,973 | 118,597,182 |
| messages per session | 121 | 256 | 304 | 304 | 7,608 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 21 | 37.5% |
| `reviewer` | 21 | 37.5% |
| `atomaton` | 14 | 25% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,420 | 17 | 34 | 1.2% |
| `read` | 848 | 7 | 8 | 0.8% |
| `grep` | 448 | 2 | 0 | 0.4% |
| `edit` | 413 | 12 | 0 | 2.9% |
| `fetch` | 124 | 9 | 0 | 7.3% |
| `get_check_runs` | 74 | 4 | 0 | 5.4% |
| `get_pr` | 55 | 0 | 0 | 0% |
| `get_issue_comments` | 48 | 0 | 0 | 0% |
| `get_branch` | 46 | 0 | 0 | 0% |
| `get_issue` | 43 | 0 | 0 | 0% |
| `commit_and_push` | 42 | 4 | 0 | 9.5% |
| `load_skill` | 42 | 0 | 0 | 0% |
| `check_merge_readiness` | 35 | 0 | 0 | 0% |
| `get_pr_diff` | 31 | 0 | 0 | 0% |
| `create_pr` | 29 | 2 | 0 | 6.9% |
| `get_pr_reviews` | 27 | 0 | 0 | 0% |
| `glob` | 22 | 0 | 0 | 0% |
| `list` | 22 | 0 | 0 | 0% |
| `list_pr_review_comments` | 17 | 0 | 0 | 0% |
| `merge_pr` | 16 | 0 | 0 | 0% |
| `write` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 1 | 0 | 7.1% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `update_pr` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `list_prs` | 8 | 0 | 0 | 0% |
| `search_code` | 8 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 4 | 1 | 0 | 25% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `sync_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,021 | 71.9% |
| `edit` | 159 | 11.2% |
| `search` | 130 | 9.2% |
| `verify` | 62 | 4.4% |
| `open` | 48 | 3.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 35 | 83.3% |
| `web-search` | 6 | 14.3% |
| `pipeline-setup` | 1 | 2.4% |

## Last 30 days

89 sessions.

**Ran to an end without a report:** 24 of 87 sessions whose last run the core recorded as `completed` — 27.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**142,932,748 tokens** over 84 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,152,247 | 4,257,681 | 11,157,973 | 11,157,973 | 142,932,748 |
| messages per session | 93 | 244 | 304 | 304 | 10,454 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 36 | 40.4% |
| `engineer` | 31 | 34.8% |
| `atomaton` | 22 | 24.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,032 | 31 | 43 | 1.5% |
| `read` | 1,160 | 9 | 8 | 0.8% |
| `grep` | 622 | 3 | 0 | 0.5% |
| `edit` | 498 | 13 | 0 | 2.6% |
| `fetch` | 171 | 10 | 0 | 5.8% |
| `get_check_runs` | 98 | 4 | 0 | 4.1% |
| `get_pr` | 87 | 0 | 0 | 0% |
| `get_issue_comments` | 62 | 0 | 0 | 0% |
| `load_skill` | 61 | 0 | 0 | 0% |
| `commit_and_push` | 60 | 6 | 0 | 10% |
| `check_merge_readiness` | 55 | 0 | 0 | 0% |
| `get_issue` | 52 | 0 | 0 | 0% |
| `get_branch` | 51 | 0 | 0 | 0% |
| `glob` | 51 | 0 | 0 | 0% |
| `list` | 51 | 1 | 0 | 2% |
| `get_pr_diff` | 47 | 4 | 0 | 8.5% |
| `create_pr` | 43 | 5 | 0 | 11.6% |
| `get_pr_reviews` | 43 | 0 | 0 | 0% |
| `list_pr_review_comments` | 30 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_pr` | 20 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `update_pr` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `list_prs` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,409 | 69.3% |
| `edit` | 207 | 10.2% |
| `search` | 205 | 10.1% |
| `open` | 134 | 6.6% |
| `verify` | 77 | 3.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 49 | 80.3% |
| `web-search` | 6 | 9.8% |
| `environment` | 2 | 3.3% |
| `writing/japanese` | 2 | 3.3% |
| `delivery/pipeline-setup` | 1 | 1.6% |
| `pipeline-setup` | 1 | 1.6% |

## Last year

89 sessions.

**Ran to an end without a report:** 24 of 87 sessions whose last run the core recorded as `completed` — 27.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**142,932,748 tokens** over 84 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,152,247 | 4,257,681 | 11,157,973 | 11,157,973 | 142,932,748 |
| messages per session | 93 | 244 | 304 | 304 | 10,454 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 36 | 40.4% |
| `engineer` | 31 | 34.8% |
| `atomaton` | 22 | 24.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,032 | 31 | 43 | 1.5% |
| `read` | 1,160 | 9 | 8 | 0.8% |
| `grep` | 622 | 3 | 0 | 0.5% |
| `edit` | 498 | 13 | 0 | 2.6% |
| `fetch` | 171 | 10 | 0 | 5.8% |
| `get_check_runs` | 98 | 4 | 0 | 4.1% |
| `get_pr` | 87 | 0 | 0 | 0% |
| `get_issue_comments` | 62 | 0 | 0 | 0% |
| `load_skill` | 61 | 0 | 0 | 0% |
| `commit_and_push` | 60 | 6 | 0 | 10% |
| `check_merge_readiness` | 55 | 0 | 0 | 0% |
| `get_issue` | 52 | 0 | 0 | 0% |
| `get_branch` | 51 | 0 | 0 | 0% |
| `glob` | 51 | 0 | 0 | 0% |
| `list` | 51 | 1 | 0 | 2% |
| `get_pr_diff` | 47 | 4 | 0 | 8.5% |
| `create_pr` | 43 | 5 | 0 | 11.6% |
| `get_pr_reviews` | 43 | 0 | 0 | 0% |
| `list_pr_review_comments` | 30 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_pr` | 20 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `update_pr` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `list_prs` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,409 | 69.3% |
| `edit` | 207 | 10.2% |
| `search` | 205 | 10.1% |
| `open` | 134 | 6.6% |
| `verify` | 77 | 3.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 49 | 80.3% |
| `web-search` | 6 | 9.8% |
| `environment` | 2 | 3.3% |
| `writing/japanese` | 2 | 3.3% |
| `delivery/pipeline-setup` | 1 | 1.6% |
| `pipeline-setup` | 1 | 1.6% |

## All time

94 sessions.

**Ran to an end without a report:** 24 of 87 sessions whose last run the core recorded as `completed` — 27.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 5 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**142,932,748 tokens** over 84 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,152,247 | 4,257,681 | 11,157,973 | 11,157,973 | 142,932,748 |
| messages per session | 90 | 240 | 304 | 304 | 10,471 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 36 | 38.3% |
| `reviewer` | 36 | 38.3% |
| `atomaton` | 22 | 23.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,032 | 31 | 43 | 1.5% |
| `read` | 1,160 | 9 | 8 | 0.8% |
| `grep` | 622 | 3 | 0 | 0.5% |
| `edit` | 498 | 13 | 0 | 2.6% |
| `fetch` | 171 | 10 | 0 | 5.8% |
| `get_check_runs` | 98 | 4 | 0 | 4.1% |
| `get_pr` | 87 | 0 | 0 | 0% |
| `get_issue_comments` | 62 | 0 | 0 | 0% |
| `load_skill` | 61 | 0 | 0 | 0% |
| `commit_and_push` | 60 | 6 | 0 | 10% |
| `check_merge_readiness` | 55 | 0 | 0 | 0% |
| `get_issue` | 52 | 0 | 0 | 0% |
| `get_branch` | 51 | 0 | 0 | 0% |
| `glob` | 51 | 0 | 0 | 0% |
| `list` | 51 | 1 | 0 | 2% |
| `get_pr_diff` | 47 | 4 | 0 | 8.5% |
| `create_pr` | 43 | 5 | 0 | 11.6% |
| `get_pr_reviews` | 43 | 0 | 0 | 0% |
| `list_pr_review_comments` | 30 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_pr` | 20 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `update_pr` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `list_prs` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,409 | 69.3% |
| `edit` | 207 | 10.2% |
| `search` | 205 | 10.1% |
| `open` | 134 | 6.6% |
| `verify` | 77 | 3.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 49 | 80.3% |
| `web-search` | 6 | 9.8% |
| `environment` | 2 | 3.3% |
| `writing/japanese` | 2 | 3.3% |
| `delivery/pipeline-setup` | 1 | 1.6% |
| `pipeline-setup` | 1 | 1.6% |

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
