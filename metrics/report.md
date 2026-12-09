# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-09.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 40 | 0% | 136 | 1,033 | 13 | 12.0 |
| Last 30 days | 83 | 7.2% | 129 | 1,033 | 13 | 11.0 |
| Last year | 83 | 7.2% | 129 | 1,033 | 13 | 11.0 |
| All time | 83 | 7.2% | 129 | 1,033 | 13 | 11.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 77 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

24 sessions.

**Ran to an end without a report:** 6 of 24 sessions whose last run the core recorded as `completed` — 25%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**22,172,786 tokens** over 22 runs that reported them, **98.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.1% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 771,435 | 1,500,019 | 3,887,962 | 3,887,962 | 22,172,786 |
| messages per session | 67 | 186 | 257 | 257 | 2,007 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 9 | 37.5% |
| `reviewer` | 8 | 33.3% |
| `engineer` | 7 | 29.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 353 | 5 | 13 | 1.4% |
| `read` | 234 | 1 | 2 | 0.4% |
| `grep` | 129 | 1 | 0 | 0.8% |
| `edit` | 80 | 0 | 0 | 0% |
| `fetch` | 36 | 1 | 0 | 2.8% |
| `get_check_runs` | 22 | 1 | 0 | 4.5% |
| `glob` | 22 | 0 | 0 | 0% |
| `get_pr` | 19 | 0 | 0 | 0% |
| `get_issue_comments` | 14 | 0 | 0 | 0% |
| `commit_and_push` | 13 | 2 | 0 | 15.4% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `list` | 12 | 0 | 0 | 0% |
| `check_merge_readiness` | 11 | 0 | 0 | 0% |
| `get_issue` | 11 | 0 | 0 | 0% |
| `get_pr_diff` | 10 | 4 | 0 | 40% |
| `create_pr` | 9 | 1 | 0 | 11.1% |
| `get_pr_reviews` | 9 | 0 | 0 | 0% |
| `get_branch` | 6 | 0 | 0 | 0% |
| `list_pr_review_comments` | 6 | 0 | 0 | 0% |
| `search_code` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 4 | 0 | 0 | 0% |
| `write` | 4 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `update_pr` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 207 | 58.6% |
| `search` | 54 | 15.3% |
| `edit` | 38 | 10.8% |
| `open` | 30 | 8.5% |
| `verify` | 24 | 6.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 12 | 92.3% |
| `web-search` | 1 | 7.7% |

## Last 30 days

46 sessions.

**Ran to an end without a report:** 12 of 45 sessions whose last run the core recorded as `completed` — 26.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,558,642 tokens** over 42 runs that reported them, **98.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**91% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 782,252 | 1,500,019 | 3,887,962 | 3,887,962 | 39,558,642 |
| messages per session | 72 | 208 | 257 | 257 | 4,200 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 19 | 41.3% |
| `engineer` | 14 | 30.4% |
| `atomaton` | 13 | 28.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 862 | 17 | 18 | 2% |
| `read` | 464 | 2 | 2 | 0.4% |
| `grep` | 263 | 2 | 0 | 0.8% |
| `edit` | 152 | 1 | 0 | 0.7% |
| `fetch` | 67 | 1 | 0 | 1.5% |
| `get_pr` | 41 | 0 | 0 | 0% |
| `get_check_runs` | 39 | 1 | 0 | 2.6% |
| `glob` | 35 | 0 | 0 | 0% |
| `list` | 32 | 1 | 0 | 3.1% |
| `load_skill` | 26 | 0 | 0 | 0% |
| `check_merge_readiness` | 25 | 0 | 0 | 0% |
| `commit_and_push` | 25 | 2 | 0 | 8% |
| `get_issue_comments` | 24 | 0 | 0 | 0% |
| `get_pr_reviews` | 21 | 0 | 0 | 0% |
| `create_pr` | 20 | 4 | 0 | 20% |
| `get_pr_diff` | 20 | 4 | 0 | 20% |
| `get_issue` | 18 | 0 | 0 | 0% |
| `list_pr_review_comments` | 16 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 12 | 0 | 0 | 0% |
| `get_branch` | 10 | 0 | 0 | 0% |
| `write` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `merge_pr` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `update_pr` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 506 | 58.7% |
| `search` | 129 | 15% |
| `open` | 112 | 13% |
| `edit` | 78 | 9% |
| `verify` | 37 | 4.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 20 | 76.9% |
| `environment` | 2 | 7.7% |
| `writing/japanese` | 2 | 7.7% |
| `delivery/pipeline-setup` | 1 | 3.8% |
| `web-search` | 1 | 3.8% |

## Last year

46 sessions.

**Ran to an end without a report:** 12 of 45 sessions whose last run the core recorded as `completed` — 26.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,558,642 tokens** over 42 runs that reported them, **98.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**91% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 782,252 | 1,500,019 | 3,887,962 | 3,887,962 | 39,558,642 |
| messages per session | 72 | 208 | 257 | 257 | 4,200 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 19 | 41.3% |
| `engineer` | 14 | 30.4% |
| `atomaton` | 13 | 28.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 862 | 17 | 18 | 2% |
| `read` | 464 | 2 | 2 | 0.4% |
| `grep` | 263 | 2 | 0 | 0.8% |
| `edit` | 152 | 1 | 0 | 0.7% |
| `fetch` | 67 | 1 | 0 | 1.5% |
| `get_pr` | 41 | 0 | 0 | 0% |
| `get_check_runs` | 39 | 1 | 0 | 2.6% |
| `glob` | 35 | 0 | 0 | 0% |
| `list` | 32 | 1 | 0 | 3.1% |
| `load_skill` | 26 | 0 | 0 | 0% |
| `check_merge_readiness` | 25 | 0 | 0 | 0% |
| `commit_and_push` | 25 | 2 | 0 | 8% |
| `get_issue_comments` | 24 | 0 | 0 | 0% |
| `get_pr_reviews` | 21 | 0 | 0 | 0% |
| `create_pr` | 20 | 4 | 0 | 20% |
| `get_pr_diff` | 20 | 4 | 0 | 20% |
| `get_issue` | 18 | 0 | 0 | 0% |
| `list_pr_review_comments` | 16 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 12 | 0 | 0 | 0% |
| `get_branch` | 10 | 0 | 0 | 0% |
| `write` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `merge_pr` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `update_pr` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 506 | 58.7% |
| `search` | 129 | 15% |
| `open` | 112 | 13% |
| `edit` | 78 | 9% |
| `verify` | 37 | 4.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 20 | 76.9% |
| `environment` | 2 | 7.7% |
| `writing/japanese` | 2 | 7.7% |
| `delivery/pipeline-setup` | 1 | 3.8% |
| `web-search` | 1 | 3.8% |

## All time

46 sessions.

**Ran to an end without a report:** 12 of 45 sessions whose last run the core recorded as `completed` — 26.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**39,558,642 tokens** over 42 runs that reported them, **98.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**91% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 782,252 | 1,500,019 | 3,887,962 | 3,887,962 | 39,558,642 |
| messages per session | 72 | 208 | 257 | 257 | 4,200 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 19 | 41.3% |
| `engineer` | 14 | 30.4% |
| `atomaton` | 13 | 28.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 862 | 17 | 18 | 2% |
| `read` | 464 | 2 | 2 | 0.4% |
| `grep` | 263 | 2 | 0 | 0.8% |
| `edit` | 152 | 1 | 0 | 0.7% |
| `fetch` | 67 | 1 | 0 | 1.5% |
| `get_pr` | 41 | 0 | 0 | 0% |
| `get_check_runs` | 39 | 1 | 0 | 2.6% |
| `glob` | 35 | 0 | 0 | 0% |
| `list` | 32 | 1 | 0 | 3.1% |
| `load_skill` | 26 | 0 | 0 | 0% |
| `check_merge_readiness` | 25 | 0 | 0 | 0% |
| `commit_and_push` | 25 | 2 | 0 | 8% |
| `get_issue_comments` | 24 | 0 | 0 | 0% |
| `get_pr_reviews` | 21 | 0 | 0 | 0% |
| `create_pr` | 20 | 4 | 0 | 20% |
| `get_pr_diff` | 20 | 4 | 0 | 20% |
| `get_issue` | 18 | 0 | 0 | 0% |
| `list_pr_review_comments` | 16 | 0 | 0 | 0% |
| `search_code` | 15 | 0 | 0 | 0% |
| `request_close_issue` | 12 | 0 | 0 | 0% |
| `get_branch` | 10 | 0 | 0 | 0% |
| `write` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `merge_pr` | 6 | 0 | 0 | 0% |
| `create_sub_issue` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `update_pr` | 3 | 0 | 0 | 0% |
| `delegate` | 2 | 0 | 0 | 0% |
| `launch_sub_agent` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 506 | 58.7% |
| `search` | 129 | 15% |
| `open` | 112 | 13% |
| `edit` | 78 | 9% |
| `verify` | 37 | 4.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 20 | 76.9% |
| `environment` | 2 | 7.7% |
| `writing/japanese` | 2 | 7.7% |
| `delivery/pipeline-setup` | 1 | 3.8% |
| `web-search` | 1 | 3.8% |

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
