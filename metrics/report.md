# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-07.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 33 | 0% | 136 | 1,033 | 14 | 12.2 |
| Last 30 days | 65 | 9.2% | 121 | 1,033 | 13 | 10.4 |
| Last year | 65 | 9.2% | 121 | 1,033 | 13 | 10.4 |
| All time | 65 | 9.2% | 121 | 1,033 | 13 | 10.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 59 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

24 sessions.

**Ran to an end without a report:** 5 of 24 sessions whose last run the core recorded as `completed` — 20.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**16,507,313 tokens** over 20 runs that reported them, **97.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 741,601 | 1,500,019 | 1,923,038 | 1,923,038 | 16,507,313 |
| messages per session | 64 | 123 | 208 | 208 | 1,755 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 12 | 50% |
| `atomaton` | 6 | 25% |
| `engineer` | 6 | 25% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 276 | 7 | 4 | 2.5% |
| `read` | 220 | 1 | 0 | 0.5% |
| `grep` | 148 | 0 | 0 | 0% |
| `edit` | 51 | 0 | 0 | 0% |
| `fetch` | 41 | 1 | 0 | 2.4% |
| `glob` | 28 | 0 | 0 | 0% |
| `list` | 26 | 0 | 0 | 0% |
| `get_check_runs` | 23 | 1 | 0 | 4.3% |
| `get_pr` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 16 | 0 | 0 | 0% |
| `get_issue_comments` | 14 | 0 | 0 | 0% |
| `load_skill` | 14 | 0 | 0 | 0% |
| `get_pr_reviews` | 13 | 0 | 0 | 0% |
| `get_pr_diff` | 12 | 4 | 0 | 33.3% |
| `list_pr_review_comments` | 11 | 0 | 0 | 0% |
| `commit_and_push` | 10 | 2 | 0 | 20% |
| `get_issue` | 10 | 0 | 0 | 0% |
| `create_pr` | 7 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 5 | 0 | 0 | 0% |
| `merge_pr` | 4 | 0 | 0 | 0% |
| `search_code` | 4 | 0 | 0 | 0% |
| `write` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `create_sub_issue` | 1 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `launch_sub_agent` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 183 | 66.3% |
| `search` | 26 | 9.4% |
| `open` | 23 | 8.3% |
| `edit` | 22 | 8% |
| `verify` | 22 | 8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 14 | 100% |

## Last 30 days

38 sessions.

**Ran to an end without a report:** 9 of 37 sessions whose last run the core recorded as `completed` — 24.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**26,944,064 tokens** over 33 runs that reported them, **97.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 741,601 | 1,497,289 | 2,080,636 | 2,080,636 | 26,944,064 |
| messages per session | 70 | 195 | 247 | 247 | 3,217 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 17 | 44.7% |
| `engineer` | 11 | 28.9% |
| `atomaton` | 10 | 26.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 655 | 15 | 9 | 2.3% |
| `read` | 359 | 2 | 0 | 0.6% |
| `grep` | 209 | 1 | 0 | 0.5% |
| `edit` | 105 | 1 | 0 | 1% |
| `fetch` | 48 | 1 | 0 | 2.1% |
| `get_pr` | 35 | 0 | 0 | 0% |
| `glob` | 34 | 0 | 0 | 0% |
| `get_check_runs` | 32 | 1 | 0 | 3.1% |
| `list` | 31 | 1 | 0 | 3.2% |
| `check_merge_readiness` | 23 | 0 | 0 | 0% |
| `load_skill` | 23 | 0 | 0 | 0% |
| `commit_and_push` | 20 | 2 | 0 | 10% |
| `get_pr_reviews` | 18 | 0 | 0 | 0% |
| `get_issue_comments` | 17 | 0 | 0 | 0% |
| `get_pr_diff` | 17 | 4 | 0 | 23.5% |
| `create_pr` | 16 | 3 | 0 | 18.8% |
| `list_pr_review_comments` | 15 | 0 | 0 | 0% |
| `search_code` | 13 | 0 | 0 | 0% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `request_close_issue` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 8 | 0 | 0 | 0% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `write` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `merge_pr` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `create_sub_issue` | 1 | 0 | 0 | 0% |
| `launch_sub_agent` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 410 | 62.6% |
| `open` | 90 | 13.7% |
| `search` | 79 | 12.1% |
| `edit` | 50 | 7.6% |
| `verify` | 26 | 4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 18 | 78.3% |
| `environment` | 2 | 8.7% |
| `writing/japanese` | 2 | 8.7% |
| `delivery/pipeline-setup` | 1 | 4.3% |

## Last year

38 sessions.

**Ran to an end without a report:** 9 of 37 sessions whose last run the core recorded as `completed` — 24.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**26,944,064 tokens** over 33 runs that reported them, **97.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 741,601 | 1,497,289 | 2,080,636 | 2,080,636 | 26,944,064 |
| messages per session | 70 | 195 | 247 | 247 | 3,217 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 17 | 44.7% |
| `engineer` | 11 | 28.9% |
| `atomaton` | 10 | 26.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 655 | 15 | 9 | 2.3% |
| `read` | 359 | 2 | 0 | 0.6% |
| `grep` | 209 | 1 | 0 | 0.5% |
| `edit` | 105 | 1 | 0 | 1% |
| `fetch` | 48 | 1 | 0 | 2.1% |
| `get_pr` | 35 | 0 | 0 | 0% |
| `glob` | 34 | 0 | 0 | 0% |
| `get_check_runs` | 32 | 1 | 0 | 3.1% |
| `list` | 31 | 1 | 0 | 3.2% |
| `check_merge_readiness` | 23 | 0 | 0 | 0% |
| `load_skill` | 23 | 0 | 0 | 0% |
| `commit_and_push` | 20 | 2 | 0 | 10% |
| `get_pr_reviews` | 18 | 0 | 0 | 0% |
| `get_issue_comments` | 17 | 0 | 0 | 0% |
| `get_pr_diff` | 17 | 4 | 0 | 23.5% |
| `create_pr` | 16 | 3 | 0 | 18.8% |
| `list_pr_review_comments` | 15 | 0 | 0 | 0% |
| `search_code` | 13 | 0 | 0 | 0% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `request_close_issue` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 8 | 0 | 0 | 0% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `write` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `merge_pr` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `create_sub_issue` | 1 | 0 | 0 | 0% |
| `launch_sub_agent` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 410 | 62.6% |
| `open` | 90 | 13.7% |
| `search` | 79 | 12.1% |
| `edit` | 50 | 7.6% |
| `verify` | 26 | 4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 18 | 78.3% |
| `environment` | 2 | 8.7% |
| `writing/japanese` | 2 | 8.7% |
| `delivery/pipeline-setup` | 1 | 4.3% |

## All time

38 sessions.

**Ran to an end without a report:** 9 of 37 sessions whose last run the core recorded as `completed` — 24.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**26,944,064 tokens** over 33 runs that reported them, **97.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 741,601 | 1,497,289 | 2,080,636 | 2,080,636 | 26,944,064 |
| messages per session | 70 | 195 | 247 | 247 | 3,217 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 17 | 44.7% |
| `engineer` | 11 | 28.9% |
| `atomaton` | 10 | 26.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 655 | 15 | 9 | 2.3% |
| `read` | 359 | 2 | 0 | 0.6% |
| `grep` | 209 | 1 | 0 | 0.5% |
| `edit` | 105 | 1 | 0 | 1% |
| `fetch` | 48 | 1 | 0 | 2.1% |
| `get_pr` | 35 | 0 | 0 | 0% |
| `glob` | 34 | 0 | 0 | 0% |
| `get_check_runs` | 32 | 1 | 0 | 3.1% |
| `list` | 31 | 1 | 0 | 3.2% |
| `check_merge_readiness` | 23 | 0 | 0 | 0% |
| `load_skill` | 23 | 0 | 0 | 0% |
| `commit_and_push` | 20 | 2 | 0 | 10% |
| `get_pr_reviews` | 18 | 0 | 0 | 0% |
| `get_issue_comments` | 17 | 0 | 0 | 0% |
| `get_pr_diff` | 17 | 4 | 0 | 23.5% |
| `create_pr` | 16 | 3 | 0 | 18.8% |
| `list_pr_review_comments` | 15 | 0 | 0 | 0% |
| `search_code` | 13 | 0 | 0 | 0% |
| `get_issue` | 12 | 0 | 0 | 0% |
| `request_close_issue` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 8 | 0 | 0 | 0% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `write` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `merge_pr` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `create_sub_issue` | 1 | 0 | 0 | 0% |
| `launch_sub_agent` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 410 | 62.6% |
| `open` | 90 | 13.7% |
| `search` | 79 | 12.1% |
| `edit` | 50 | 7.6% |
| `verify` | 26 | 4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 18 | 78.3% |
| `environment` | 2 | 8.7% |
| `writing/japanese` | 2 | 8.7% |
| `delivery/pipeline-setup` | 1 | 4.3% |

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
- `pipeline-setup`
- `secrets-in-a-check`
- `vector-design`
- `visual-design`
- `web-search`
