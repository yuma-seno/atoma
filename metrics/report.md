# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-12.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 123 | 2.4% | 139 | 967 | 18 | 10.5 |
| Last 30 days | 181 | 5% | 132 | 1,033 | 13 | 9.9 |
| Last year | 181 | 5% | 132 | 1,033 | 13 | 9.9 |
| All time | 181 | 5% | 132 | 1,033 | 13 | 9.9 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 172 |
| `failed` | 8 |
| `stopped` | 1 |

## Last 7 days

51 sessions.

**Ran to an end without a report:** 16 of 50 sessions whose last run the core recorded as `completed` — 32%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**106,472,436 tokens** over 48 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.6% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,558,237 | 5,382,247 | 11,157,973 | 11,157,973 | 106,472,436 |
| messages per session | 114 | 256 | 294 | 294 | 6,899 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 19 | 37.3% |
| `reviewer` | 19 | 37.3% |
| `atomaton` | 13 | 25.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,247 | 15 | 33 | 1.2% |
| `read` | 785 | 7 | 8 | 0.9% |
| `grep` | 404 | 2 | 0 | 0.5% |
| `edit` | 386 | 11 | 0 | 2.8% |
| `fetch` | 108 | 7 | 0 | 6.5% |
| `get_check_runs` | 72 | 4 | 0 | 5.6% |
| `get_pr` | 51 | 0 | 0 | 0% |
| `get_branch` | 43 | 0 | 0 | 0% |
| `get_issue_comments` | 41 | 0 | 0 | 0% |
| `get_issue` | 40 | 0 | 0 | 0% |
| `commit_and_push` | 39 | 4 | 0 | 10.3% |
| `load_skill` | 39 | 0 | 0 | 0% |
| `check_merge_readiness` | 33 | 0 | 0 | 0% |
| `get_pr_diff` | 28 | 0 | 0 | 0% |
| `create_pr` | 27 | 2 | 0 | 7.4% |
| `get_pr_reviews` | 24 | 0 | 0 | 0% |
| `glob` | 22 | 0 | 0 | 0% |
| `list` | 21 | 0 | 0 | 0% |
| `list_pr_review_comments` | 16 | 0 | 0 | 0% |
| `merge_pr` | 16 | 0 | 0 | 0% |
| `request_close_issue` | 14 | 1 | 0 | 7.1% |
| `write` | 14 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `update_pr` | 11 | 0 | 0 | 0% |
| `list_prs` | 7 | 0 | 0 | 0% |
| `search_code` | 7 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `search_remote_code` | 4 | 1 | 0 | 25% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `sync_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 921 | 73.9% |
| `edit` | 138 | 11.1% |
| `search` | 116 | 9.3% |
| `open` | 44 | 3.5% |
| `verify` | 28 | 2.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 33 | 84.6% |
| `web-search` | 5 | 12.8% |
| `pipeline-setup` | 1 | 2.6% |

## Last 30 days

84 sessions.

**Ran to an end without a report:** 23 of 82 sessions whose last run the core recorded as `completed` — 28%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**130,808,002 tokens** over 78 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,220,221 | 3,933,307 | 11,157,973 | 11,157,973 | 130,808,002 |
| messages per session | 93 | 244 | 294 | 294 | 9,745 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 34 | 40.5% |
| `engineer` | 29 | 34.5% |
| `atomaton` | 21 | 25% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,859 | 29 | 42 | 1.6% |
| `read` | 1,097 | 9 | 8 | 0.8% |
| `grep` | 578 | 3 | 0 | 0.5% |
| `edit` | 471 | 12 | 0 | 2.5% |
| `fetch` | 155 | 8 | 0 | 5.2% |
| `get_check_runs` | 96 | 4 | 0 | 4.2% |
| `get_pr` | 83 | 0 | 0 | 0% |
| `load_skill` | 58 | 0 | 0 | 0% |
| `commit_and_push` | 57 | 6 | 0 | 10.5% |
| `get_issue_comments` | 55 | 0 | 0 | 0% |
| `check_merge_readiness` | 53 | 0 | 0 | 0% |
| `glob` | 51 | 0 | 0 | 0% |
| `list` | 50 | 1 | 0 | 2% |
| `get_issue` | 49 | 0 | 0 | 0% |
| `get_branch` | 48 | 0 | 0 | 0% |
| `get_pr_diff` | 44 | 4 | 0 | 9.1% |
| `create_pr` | 41 | 5 | 0 | 12.2% |
| `get_pr_reviews` | 40 | 0 | 0 | 0% |
| `list_pr_review_comments` | 29 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 22 | 0 | 0 | 0% |
| `merge_pr` | 20 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `update_pr` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `list_prs` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,309 | 70.4% |
| `search` | 191 | 10.3% |
| `edit` | 186 | 10% |
| `open` | 130 | 7% |
| `verify` | 43 | 2.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 47 | 81% |
| `web-search` | 5 | 8.6% |
| `environment` | 2 | 3.4% |
| `writing/japanese` | 2 | 3.4% |
| `delivery/pipeline-setup` | 1 | 1.7% |
| `pipeline-setup` | 1 | 1.7% |

## Last year

84 sessions.

**Ran to an end without a report:** 23 of 82 sessions whose last run the core recorded as `completed` — 28%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**130,808,002 tokens** over 78 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,220,221 | 3,933,307 | 11,157,973 | 11,157,973 | 130,808,002 |
| messages per session | 93 | 244 | 294 | 294 | 9,745 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 34 | 40.5% |
| `engineer` | 29 | 34.5% |
| `atomaton` | 21 | 25% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,859 | 29 | 42 | 1.6% |
| `read` | 1,097 | 9 | 8 | 0.8% |
| `grep` | 578 | 3 | 0 | 0.5% |
| `edit` | 471 | 12 | 0 | 2.5% |
| `fetch` | 155 | 8 | 0 | 5.2% |
| `get_check_runs` | 96 | 4 | 0 | 4.2% |
| `get_pr` | 83 | 0 | 0 | 0% |
| `load_skill` | 58 | 0 | 0 | 0% |
| `commit_and_push` | 57 | 6 | 0 | 10.5% |
| `get_issue_comments` | 55 | 0 | 0 | 0% |
| `check_merge_readiness` | 53 | 0 | 0 | 0% |
| `glob` | 51 | 0 | 0 | 0% |
| `list` | 50 | 1 | 0 | 2% |
| `get_issue` | 49 | 0 | 0 | 0% |
| `get_branch` | 48 | 0 | 0 | 0% |
| `get_pr_diff` | 44 | 4 | 0 | 9.1% |
| `create_pr` | 41 | 5 | 0 | 12.2% |
| `get_pr_reviews` | 40 | 0 | 0 | 0% |
| `list_pr_review_comments` | 29 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 22 | 0 | 0 | 0% |
| `merge_pr` | 20 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `update_pr` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `list_prs` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,309 | 70.4% |
| `search` | 191 | 10.3% |
| `edit` | 186 | 10% |
| `open` | 130 | 7% |
| `verify` | 43 | 2.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 47 | 81% |
| `web-search` | 5 | 8.6% |
| `environment` | 2 | 3.4% |
| `writing/japanese` | 2 | 3.4% |
| `delivery/pipeline-setup` | 1 | 1.7% |
| `pipeline-setup` | 1 | 1.7% |

## All time

89 sessions.

**Ran to an end without a report:** 23 of 82 sessions whose last run the core recorded as `completed` — 28%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 5 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**130,808,002 tokens** over 78 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,220,221 | 3,933,307 | 11,157,973 | 11,157,973 | 130,808,002 |
| messages per session | 90 | 244 | 294 | 294 | 9,762 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 34 | 38.2% |
| `reviewer` | 34 | 38.2% |
| `atomaton` | 21 | 23.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,859 | 29 | 42 | 1.6% |
| `read` | 1,097 | 9 | 8 | 0.8% |
| `grep` | 578 | 3 | 0 | 0.5% |
| `edit` | 471 | 12 | 0 | 2.5% |
| `fetch` | 155 | 8 | 0 | 5.2% |
| `get_check_runs` | 96 | 4 | 0 | 4.2% |
| `get_pr` | 83 | 0 | 0 | 0% |
| `load_skill` | 58 | 0 | 0 | 0% |
| `commit_and_push` | 57 | 6 | 0 | 10.5% |
| `get_issue_comments` | 55 | 0 | 0 | 0% |
| `check_merge_readiness` | 53 | 0 | 0 | 0% |
| `glob` | 51 | 0 | 0 | 0% |
| `list` | 50 | 1 | 0 | 2% |
| `get_issue` | 49 | 0 | 0 | 0% |
| `get_branch` | 48 | 0 | 0 | 0% |
| `get_pr_diff` | 44 | 4 | 0 | 9.1% |
| `create_pr` | 41 | 5 | 0 | 12.2% |
| `get_pr_reviews` | 40 | 0 | 0 | 0% |
| `list_pr_review_comments` | 29 | 0 | 0 | 0% |
| `request_close_issue` | 24 | 1 | 0 | 4.2% |
| `write` | 22 | 0 | 0 | 0% |
| `merge_pr` | 20 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `update_pr` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `list_prs` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 4 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,309 | 70.4% |
| `search` | 191 | 10.3% |
| `edit` | 186 | 10% |
| `open` | 130 | 7% |
| `verify` | 43 | 2.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 47 | 81% |
| `web-search` | 5 | 8.6% |
| `environment` | 2 | 3.4% |
| `writing/japanese` | 2 | 3.4% |
| `delivery/pipeline-setup` | 1 | 1.7% |
| `pipeline-setup` | 1 | 1.7% |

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
