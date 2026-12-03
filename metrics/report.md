# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-03.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 30 | 10% | 147 | 649 | 13 | 9.8 |
| Last 30 days | 44 | 13.6% | 109 | 665 | 12 | 9.0 |
| Last year | 44 | 13.6% | 109 | 665 | 12 | 9.0 |
| All time | 44 | 13.6% | 109 | 665 | 12 | 9.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 38 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

17 sessions.

**Ran to an end without a report:** 4 of 16 sessions whose last run the core recorded as `completed` — 25%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**15,135,817 tokens** over 16 runs that reported them, **98.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 1,923,038 | 2,080,636 | 2,080,636 | 15,135,817 |
| messages per session | 73 | 208 | 247 | 247 | 1,491 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 9 | 52.9% |
| `engineer` | 5 | 29.4% |
| `atomaton` | 3 | 17.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 300 | 10 | 2 | 3.3% |
| `read` | 149 | 1 | 0 | 0.7% |
| `grep` | 119 | 1 | 0 | 0.8% |
| `edit` | 50 | 1 | 0 | 2% |
| `fetch` | 30 | 0 | 0 | 0% |
| `get_pr` | 18 | 0 | 0 | 0% |
| `list` | 17 | 1 | 0 | 5.9% |
| `get_check_runs` | 16 | 0 | 0 | 0% |
| `check_merge_readiness` | 13 | 0 | 0 | 0% |
| `glob` | 11 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_pr_reviews` | 10 | 0 | 0 | 0% |
| `commit_and_push` | 9 | 0 | 0 | 0% |
| `create_pr` | 8 | 3 | 0 | 37.5% |
| `get_pr_diff` | 8 | 0 | 0 | 0% |
| `list_pr_review_comments` | 8 | 0 | 0 | 0% |
| `load_skill` | 8 | 0 | 0 | 0% |
| `search_code` | 8 | 0 | 0 | 0% |
| `get_issue` | 6 | 0 | 0 | 0% |
| `delegate_readonly` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 5 | 0 | 0 | 0% |
| `get_branch` | 4 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_prs` | 2 | 0 | 0 | 0% |
| `write` | 2 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 173 | 57.7% |
| `open` | 54 | 18% |
| `search` | 36 | 12% |
| `edit` | 25 | 8.3% |
| `verify` | 12 | 4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 7 | 87.5% |
| `environment` | 1 | 12.5% |

## Last 30 days

23 sessions.

**Ran to an end without a report:** 6 of 22 sessions whose last run the core recorded as `completed` — 27.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**18,747,647 tokens** over 21 runs that reported them, **98.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 1,497,289 | 2,080,636 | 2,080,636 | 18,747,647 |
| messages per session | 73 | 208 | 247 | 247 | 2,268 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 11 | 47.8% |
| `engineer` | 8 | 34.8% |
| `atomaton` | 4 | 17.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 536 | 13 | 5 | 2.4% |
| `read` | 230 | 1 | 0 | 0.4% |
| `grep` | 134 | 1 | 0 | 0.7% |
| `edit` | 73 | 1 | 0 | 1.4% |
| `fetch` | 32 | 0 | 0 | 0% |
| `get_pr` | 23 | 0 | 0 | 0% |
| `get_check_runs` | 20 | 0 | 0 | 0% |
| `list` | 20 | 1 | 0 | 5% |
| `check_merge_readiness` | 15 | 0 | 0 | 0% |
| `commit_and_push` | 13 | 0 | 0 | 0% |
| `glob` | 13 | 0 | 0 | 0% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `create_pr` | 11 | 3 | 0 | 27.3% |
| `get_issue_comments` | 11 | 0 | 0 | 0% |
| `get_pr_diff` | 10 | 0 | 0 | 0% |
| `list_pr_review_comments` | 10 | 0 | 0 | 0% |
| `search_code` | 9 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `delegate_readonly` | 6 | 0 | 0 | 0% |
| `write` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 4 | 0 | 0 | 0% |
| `get_branch` | 4 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 324 | 60.4% |
| `open` | 84 | 15.7% |
| `search` | 75 | 14% |
| `edit` | 40 | 7.5% |
| `verify` | 13 | 2.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 8 | 61.5% |
| `environment` | 2 | 15.4% |
| `writing/japanese` | 2 | 15.4% |
| `delivery/pipeline-setup` | 1 | 7.7% |

## Last year

23 sessions.

**Ran to an end without a report:** 6 of 22 sessions whose last run the core recorded as `completed` — 27.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**18,747,647 tokens** over 21 runs that reported them, **98.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 1,497,289 | 2,080,636 | 2,080,636 | 18,747,647 |
| messages per session | 73 | 208 | 247 | 247 | 2,268 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 11 | 47.8% |
| `engineer` | 8 | 34.8% |
| `atomaton` | 4 | 17.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 536 | 13 | 5 | 2.4% |
| `read` | 230 | 1 | 0 | 0.4% |
| `grep` | 134 | 1 | 0 | 0.7% |
| `edit` | 73 | 1 | 0 | 1.4% |
| `fetch` | 32 | 0 | 0 | 0% |
| `get_pr` | 23 | 0 | 0 | 0% |
| `get_check_runs` | 20 | 0 | 0 | 0% |
| `list` | 20 | 1 | 0 | 5% |
| `check_merge_readiness` | 15 | 0 | 0 | 0% |
| `commit_and_push` | 13 | 0 | 0 | 0% |
| `glob` | 13 | 0 | 0 | 0% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `create_pr` | 11 | 3 | 0 | 27.3% |
| `get_issue_comments` | 11 | 0 | 0 | 0% |
| `get_pr_diff` | 10 | 0 | 0 | 0% |
| `list_pr_review_comments` | 10 | 0 | 0 | 0% |
| `search_code` | 9 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `delegate_readonly` | 6 | 0 | 0 | 0% |
| `write` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 4 | 0 | 0 | 0% |
| `get_branch` | 4 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 324 | 60.4% |
| `open` | 84 | 15.7% |
| `search` | 75 | 14% |
| `edit` | 40 | 7.5% |
| `verify` | 13 | 2.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 8 | 61.5% |
| `environment` | 2 | 15.4% |
| `writing/japanese` | 2 | 15.4% |
| `delivery/pipeline-setup` | 1 | 7.7% |

## All time

23 sessions.

**Ran to an end without a report:** 6 of 22 sessions whose last run the core recorded as `completed` — 27.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**18,747,647 tokens** over 21 runs that reported them, **98.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 1,497,289 | 2,080,636 | 2,080,636 | 18,747,647 |
| messages per session | 73 | 208 | 247 | 247 | 2,268 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 11 | 47.8% |
| `engineer` | 8 | 34.8% |
| `atomaton` | 4 | 17.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 536 | 13 | 5 | 2.4% |
| `read` | 230 | 1 | 0 | 0.4% |
| `grep` | 134 | 1 | 0 | 0.7% |
| `edit` | 73 | 1 | 0 | 1.4% |
| `fetch` | 32 | 0 | 0 | 0% |
| `get_pr` | 23 | 0 | 0 | 0% |
| `get_check_runs` | 20 | 0 | 0 | 0% |
| `list` | 20 | 1 | 0 | 5% |
| `check_merge_readiness` | 15 | 0 | 0 | 0% |
| `commit_and_push` | 13 | 0 | 0 | 0% |
| `glob` | 13 | 0 | 0 | 0% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `create_pr` | 11 | 3 | 0 | 27.3% |
| `get_issue_comments` | 11 | 0 | 0 | 0% |
| `get_pr_diff` | 10 | 0 | 0 | 0% |
| `list_pr_review_comments` | 10 | 0 | 0 | 0% |
| `search_code` | 9 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `delegate_readonly` | 6 | 0 | 0 | 0% |
| `write` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 4 | 0 | 0 | 0% |
| `get_branch` | 4 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 324 | 60.4% |
| `open` | 84 | 15.7% |
| `search` | 75 | 14% |
| `edit` | 40 | 7.5% |
| `verify` | 13 | 2.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 8 | 61.5% |
| `environment` | 2 | 15.4% |
| `writing/japanese` | 2 | 15.4% |
| `delivery/pipeline-setup` | 1 | 7.7% |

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
- `on-demand-audit`
- `pipeline-setup`
- `secrets-in-a-check`
- `web-search`
