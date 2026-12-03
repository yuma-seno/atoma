# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-03.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 35 | 8.6% | 129 | 649 | 13 | 9.7 |
| Last 30 days | 49 | 12.2% | 109 | 665 | 13 | 8.9 |
| Last year | 49 | 12.2% | 109 | 665 | 13 | 8.9 |
| All time | 49 | 12.2% | 109 | 665 | 13 | 8.9 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 43 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

21 sessions.

**Ran to an end without a report:** 4 of 20 sessions whose last run the core recorded as `completed` — 20%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**18,147,339 tokens** over 20 runs that reported them, **97.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 789,461 | 1,923,038 | 2,080,636 | 2,080,636 | 18,147,339 |
| messages per session | 72 | 138 | 247 | 247 | 1,738 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 11 | 52.4% |
| `engineer` | 6 | 28.6% |
| `atomaton` | 4 | 19% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 319 | 10 | 3 | 3.1% |
| `read` | 192 | 2 | 0 | 1% |
| `grep` | 140 | 1 | 0 | 0.7% |
| `edit` | 51 | 1 | 0 | 2% |
| `fetch` | 44 | 1 | 0 | 2.3% |
| `list` | 25 | 1 | 0 | 4% |
| `glob` | 23 | 0 | 0 | 0% |
| `get_pr` | 22 | 0 | 0 | 0% |
| `get_check_runs` | 17 | 0 | 0 | 0% |
| `check_merge_readiness` | 15 | 0 | 0 | 0% |
| `get_issue_comments` | 12 | 0 | 0 | 0% |
| `get_pr_diff` | 12 | 4 | 0 | 33.3% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `commit_and_push` | 10 | 0 | 0 | 0% |
| `list_pr_review_comments` | 10 | 0 | 0 | 0% |
| `create_pr` | 9 | 3 | 0 | 33.3% |
| `search_code` | 9 | 0 | 0 | 0% |
| `load_skill` | 8 | 0 | 0 | 0% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `delegate_readonly` | 6 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 5 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `write` | 3 | 0 | 0 | 0% |
| `list_prs` | 2 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 191 | 59.9% |
| `open` | 55 | 17.2% |
| `search` | 36 | 11.3% |
| `edit` | 25 | 7.8% |
| `verify` | 12 | 3.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 7 | 87.5% |
| `environment` | 1 | 12.5% |

## Last 30 days

27 sessions.

**Ran to an end without a report:** 6 of 26 sessions whose last run the core recorded as `completed` — 23.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**21,759,169 tokens** over 25 runs that reported them, **98% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 789,461 | 1,500,019 | 2,080,636 | 2,080,636 | 21,759,169 |
| messages per session | 72 | 208 | 247 | 247 | 2,515 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 13 | 48.1% |
| `engineer` | 9 | 33.3% |
| `atomaton` | 5 | 18.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 555 | 13 | 6 | 2.3% |
| `read` | 273 | 2 | 0 | 0.7% |
| `grep` | 155 | 1 | 0 | 0.6% |
| `edit` | 74 | 1 | 0 | 1.4% |
| `fetch` | 46 | 1 | 0 | 2.2% |
| `list` | 28 | 1 | 0 | 3.6% |
| `get_pr` | 27 | 0 | 0 | 0% |
| `glob` | 25 | 0 | 0 | 0% |
| `get_check_runs` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 17 | 0 | 0 | 0% |
| `commit_and_push` | 14 | 0 | 0 | 0% |
| `get_pr_diff` | 14 | 4 | 0 | 28.6% |
| `get_pr_reviews` | 14 | 0 | 0 | 0% |
| `get_issue_comments` | 13 | 0 | 0 | 0% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `create_pr` | 12 | 3 | 0 | 25% |
| `list_pr_review_comments` | 12 | 0 | 0 | 0% |
| `search_code` | 10 | 0 | 0 | 0% |
| `get_issue` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `delegate_readonly` | 7 | 0 | 0 | 0% |
| `write` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 342 | 61.6% |
| `open` | 85 | 15.3% |
| `search` | 75 | 13.5% |
| `edit` | 40 | 7.2% |
| `verify` | 13 | 2.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 8 | 61.5% |
| `environment` | 2 | 15.4% |
| `writing/japanese` | 2 | 15.4% |
| `delivery/pipeline-setup` | 1 | 7.7% |

## Last year

27 sessions.

**Ran to an end without a report:** 6 of 26 sessions whose last run the core recorded as `completed` — 23.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**21,759,169 tokens** over 25 runs that reported them, **98% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 789,461 | 1,500,019 | 2,080,636 | 2,080,636 | 21,759,169 |
| messages per session | 72 | 208 | 247 | 247 | 2,515 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 13 | 48.1% |
| `engineer` | 9 | 33.3% |
| `atomaton` | 5 | 18.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 555 | 13 | 6 | 2.3% |
| `read` | 273 | 2 | 0 | 0.7% |
| `grep` | 155 | 1 | 0 | 0.6% |
| `edit` | 74 | 1 | 0 | 1.4% |
| `fetch` | 46 | 1 | 0 | 2.2% |
| `list` | 28 | 1 | 0 | 3.6% |
| `get_pr` | 27 | 0 | 0 | 0% |
| `glob` | 25 | 0 | 0 | 0% |
| `get_check_runs` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 17 | 0 | 0 | 0% |
| `commit_and_push` | 14 | 0 | 0 | 0% |
| `get_pr_diff` | 14 | 4 | 0 | 28.6% |
| `get_pr_reviews` | 14 | 0 | 0 | 0% |
| `get_issue_comments` | 13 | 0 | 0 | 0% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `create_pr` | 12 | 3 | 0 | 25% |
| `list_pr_review_comments` | 12 | 0 | 0 | 0% |
| `search_code` | 10 | 0 | 0 | 0% |
| `get_issue` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `delegate_readonly` | 7 | 0 | 0 | 0% |
| `write` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 342 | 61.6% |
| `open` | 85 | 15.3% |
| `search` | 75 | 13.5% |
| `edit` | 40 | 7.2% |
| `verify` | 13 | 2.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 8 | 61.5% |
| `environment` | 2 | 15.4% |
| `writing/japanese` | 2 | 15.4% |
| `delivery/pipeline-setup` | 1 | 7.7% |

## All time

27 sessions.

**Ran to an end without a report:** 6 of 26 sessions whose last run the core recorded as `completed` — 23.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**21,759,169 tokens** over 25 runs that reported them, **98% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 789,461 | 1,500,019 | 2,080,636 | 2,080,636 | 21,759,169 |
| messages per session | 72 | 208 | 247 | 247 | 2,515 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 13 | 48.1% |
| `engineer` | 9 | 33.3% |
| `atomaton` | 5 | 18.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 555 | 13 | 6 | 2.3% |
| `read` | 273 | 2 | 0 | 0.7% |
| `grep` | 155 | 1 | 0 | 0.6% |
| `edit` | 74 | 1 | 0 | 1.4% |
| `fetch` | 46 | 1 | 0 | 2.2% |
| `list` | 28 | 1 | 0 | 3.6% |
| `get_pr` | 27 | 0 | 0 | 0% |
| `glob` | 25 | 0 | 0 | 0% |
| `get_check_runs` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 17 | 0 | 0 | 0% |
| `commit_and_push` | 14 | 0 | 0 | 0% |
| `get_pr_diff` | 14 | 4 | 0 | 28.6% |
| `get_pr_reviews` | 14 | 0 | 0 | 0% |
| `get_issue_comments` | 13 | 0 | 0 | 0% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `create_pr` | 12 | 3 | 0 | 25% |
| `list_pr_review_comments` | 12 | 0 | 0 | 0% |
| `search_code` | 10 | 0 | 0 | 0% |
| `get_issue` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `delegate_readonly` | 7 | 0 | 0 | 0% |
| `write` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `sync_branch` | 1 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 342 | 61.6% |
| `open` | 85 | 15.3% |
| `search` | 75 | 13.5% |
| `edit` | 40 | 7.2% |
| `verify` | 13 | 2.3% |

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
- `invariant-shape`
- `on-demand-audit`
- `pipeline-setup`
- `review-large-pull-request`
- `secrets-in-a-check`
- `web-search`
