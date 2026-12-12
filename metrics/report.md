# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-12.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 102 | 2.9% | 134 | 967 | 17 | 11.5 |
| Last 30 days | 160 | 5.6% | 129 | 1,033 | 13 | 10.9 |
| Last year | 160 | 5.6% | 129 | 1,033 | 13 | 10.9 |
| All time | 160 | 5.6% | 129 | 1,033 | 13 | 10.9 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 151 |
| `failed` | 8 |
| `stopped` | 1 |

## Last 7 days

45 sessions.

**Ran to an end without a report:** 15 of 44 sessions whose last run the core recorded as `completed` — 34.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**73,502,619 tokens** over 39 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,449,032 | 4,257,681 | 5,948,647 | 5,948,647 | 73,502,619 |
| messages per session | 106 | 245 | 294 | 294 | 5,534 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 16 | 35.6% |
| `reviewer` | 16 | 35.6% |
| `atomaton` | 13 | 28.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,013 | 6 | 27 | 0.6% |
| `read` | 627 | 2 | 8 | 0.3% |
| `grep` | 328 | 2 | 0 | 0.6% |
| `edit` | 285 | 8 | 0 | 2.8% |
| `fetch` | 100 | 6 | 0 | 6% |
| `get_check_runs` | 51 | 4 | 0 | 7.8% |
| `get_pr` | 35 | 0 | 0 | 0% |
| `get_issue_comments` | 33 | 0 | 0 | 0% |
| `load_skill` | 33 | 0 | 0 | 0% |
| `commit_and_push` | 31 | 4 | 0 | 12.9% |
| `get_issue` | 31 | 0 | 0 | 0% |
| `get_branch` | 24 | 0 | 0 | 0% |
| `create_pr` | 23 | 2 | 0 | 8.7% |
| `get_pr_diff` | 23 | 0 | 0 | 0% |
| `check_merge_readiness` | 22 | 0 | 0 | 0% |
| `get_pr_reviews` | 19 | 0 | 0 | 0% |
| `glob` | 17 | 0 | 0 | 0% |
| `list` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 1 | 0 | 7.1% |
| `merge_pr` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `list_pr_review_comments` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `write` | 11 | 0 | 0 | 0% |
| `search_code` | 7 | 0 | 0 | 0% |
| `update_pr` | 7 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 1 | 0 | 50% |
| `sync_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 724 | 71.5% |
| `search` | 114 | 11.3% |
| `edit` | 106 | 10.5% |
| `open` | 41 | 4% |
| `verify` | 28 | 2.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 27 | 81.8% |
| `web-search` | 5 | 15.2% |
| `pipeline-setup` | 1 | 3% |

## Last 30 days

78 sessions.

**Ran to an end without a report:** 22 of 76 sessions whose last run the core recorded as `completed` — 28.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**97,838,185 tokens** over 69 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 3,702,669 | 5,948,647 | 5,948,647 | 97,838,185 |
| messages per session | 80 | 229 | 294 | 294 | 8,380 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 31 | 39.7% |
| `engineer` | 26 | 33.3% |
| `atomaton` | 21 | 26.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,625 | 20 | 36 | 1.2% |
| `read` | 939 | 4 | 8 | 0.4% |
| `grep` | 502 | 3 | 0 | 0.6% |
| `edit` | 370 | 9 | 0 | 2.4% |
| `fetch` | 147 | 7 | 0 | 4.8% |
| `get_check_runs` | 75 | 4 | 0 | 5.3% |
| `get_pr` | 67 | 0 | 0 | 0% |
| `load_skill` | 52 | 0 | 0 | 0% |
| `commit_and_push` | 49 | 6 | 0 | 12.2% |
| `get_issue_comments` | 47 | 0 | 0 | 0% |
| `glob` | 46 | 0 | 0 | 0% |
| `list` | 44 | 1 | 0 | 2.3% |
| `check_merge_readiness` | 42 | 0 | 0 | 0% |
| `get_issue` | 40 | 0 | 0 | 0% |
| `get_pr_diff` | 39 | 4 | 0 | 10.3% |
| `create_pr` | 37 | 5 | 0 | 13.5% |
| `get_pr_reviews` | 35 | 0 | 0 | 0% |
| `get_branch` | 29 | 0 | 0 | 0% |
| `list_pr_review_comments` | 25 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_pr` | 17 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `list_prs` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 3 | 2 | 0 | 66.7% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,112 | 68.4% |
| `search` | 189 | 11.6% |
| `edit` | 154 | 9.5% |
| `open` | 127 | 7.8% |
| `verify` | 43 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 41 | 78.8% |
| `web-search` | 5 | 9.6% |
| `environment` | 2 | 3.8% |
| `writing/japanese` | 2 | 3.8% |
| `delivery/pipeline-setup` | 1 | 1.9% |
| `pipeline-setup` | 1 | 1.9% |

## Last year

78 sessions.

**Ran to an end without a report:** 22 of 76 sessions whose last run the core recorded as `completed` — 28.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**97,838,185 tokens** over 69 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 3,702,669 | 5,948,647 | 5,948,647 | 97,838,185 |
| messages per session | 80 | 229 | 294 | 294 | 8,380 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 31 | 39.7% |
| `engineer` | 26 | 33.3% |
| `atomaton` | 21 | 26.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,625 | 20 | 36 | 1.2% |
| `read` | 939 | 4 | 8 | 0.4% |
| `grep` | 502 | 3 | 0 | 0.6% |
| `edit` | 370 | 9 | 0 | 2.4% |
| `fetch` | 147 | 7 | 0 | 4.8% |
| `get_check_runs` | 75 | 4 | 0 | 5.3% |
| `get_pr` | 67 | 0 | 0 | 0% |
| `load_skill` | 52 | 0 | 0 | 0% |
| `commit_and_push` | 49 | 6 | 0 | 12.2% |
| `get_issue_comments` | 47 | 0 | 0 | 0% |
| `glob` | 46 | 0 | 0 | 0% |
| `list` | 44 | 1 | 0 | 2.3% |
| `check_merge_readiness` | 42 | 0 | 0 | 0% |
| `get_issue` | 40 | 0 | 0 | 0% |
| `get_pr_diff` | 39 | 4 | 0 | 10.3% |
| `create_pr` | 37 | 5 | 0 | 13.5% |
| `get_pr_reviews` | 35 | 0 | 0 | 0% |
| `get_branch` | 29 | 0 | 0 | 0% |
| `list_pr_review_comments` | 25 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_pr` | 17 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `list_prs` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 3 | 2 | 0 | 66.7% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,112 | 68.4% |
| `search` | 189 | 11.6% |
| `edit` | 154 | 9.5% |
| `open` | 127 | 7.8% |
| `verify` | 43 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 41 | 78.8% |
| `web-search` | 5 | 9.6% |
| `environment` | 2 | 3.8% |
| `writing/japanese` | 2 | 3.8% |
| `delivery/pipeline-setup` | 1 | 1.9% |
| `pipeline-setup` | 1 | 1.9% |

## All time

82 sessions.

**Ran to an end without a report:** 22 of 76 sessions whose last run the core recorded as `completed` — 28.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 4 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**97,838,185 tokens** over 69 runs that reported them, **98.7% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,035,121 | 3,702,669 | 5,948,647 | 5,948,647 | 97,838,185 |
| messages per session | 80 | 228 | 294 | 294 | 8,392 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 31 | 37.8% |
| `engineer` | 30 | 36.6% |
| `atomaton` | 21 | 25.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,625 | 20 | 36 | 1.2% |
| `read` | 939 | 4 | 8 | 0.4% |
| `grep` | 502 | 3 | 0 | 0.6% |
| `edit` | 370 | 9 | 0 | 2.4% |
| `fetch` | 147 | 7 | 0 | 4.8% |
| `get_check_runs` | 75 | 4 | 0 | 5.3% |
| `get_pr` | 67 | 0 | 0 | 0% |
| `load_skill` | 52 | 0 | 0 | 0% |
| `commit_and_push` | 49 | 6 | 0 | 12.2% |
| `get_issue_comments` | 47 | 0 | 0 | 0% |
| `glob` | 46 | 0 | 0 | 0% |
| `list` | 44 | 1 | 0 | 2.3% |
| `check_merge_readiness` | 42 | 0 | 0 | 0% |
| `get_issue` | 40 | 0 | 0 | 0% |
| `get_pr_diff` | 39 | 4 | 0 | 10.3% |
| `create_pr` | 37 | 5 | 0 | 13.5% |
| `get_pr_reviews` | 35 | 0 | 0 | 0% |
| `get_branch` | 29 | 0 | 0 | 0% |
| `list_pr_review_comments` | 25 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 19 | 0 | 0 | 0% |
| `merge_pr` | 17 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `update_pr` | 8 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `list_prs` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 3 | 2 | 0 | 66.7% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,112 | 68.4% |
| `search` | 189 | 11.6% |
| `edit` | 154 | 9.5% |
| `open` | 127 | 7.8% |
| `verify` | 43 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 41 | 78.8% |
| `web-search` | 5 | 9.6% |
| `environment` | 2 | 3.8% |
| `writing/japanese` | 2 | 3.8% |
| `delivery/pipeline-setup` | 1 | 1.9% |
| `pipeline-setup` | 1 | 1.9% |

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
