# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-04.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 27 | 3.7% | 147 | 1,033 | 13 | 12.4 |
| Last 30 days | 51 | 11.8% | 110 | 1,033 | 12 | 9.0 |
| Last year | 51 | 11.8% | 110 | 1,033 | 12 | 9.0 |
| All time | 51 | 11.8% | 110 | 1,033 | 12 | 9.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 45 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

18 sessions.

**Ran to an end without a report:** 3 of 17 sessions whose last run the core recorded as `completed` — 17.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**13,854,894 tokens** over 17 runs that reported them, **97.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 596,583 | 1,500,019 | 1,923,038 | 1,923,038 | 13,854,894 |
| messages per session | 64 | 138 | 208 | 208 | 1,306 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 9 | 50% |
| `atomaton` | 5 | 27.8% |
| `engineer` | 4 | 22.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 214 | 8 | 4 | 3.7% |
| `read` | 158 | 1 | 0 | 0.6% |
| `grep` | 108 | 1 | 0 | 0.9% |
| `fetch` | 44 | 1 | 0 | 2.3% |
| `edit` | 24 | 0 | 0 | 0% |
| `list` | 24 | 0 | 0 | 0% |
| `glob` | 23 | 0 | 0 | 0% |
| `get_pr` | 19 | 0 | 0 | 0% |
| `get_check_runs` | 15 | 0 | 0 | 0% |
| `check_merge_readiness` | 13 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_pr_diff` | 10 | 4 | 0 | 40% |
| `get_pr_reviews` | 10 | 0 | 0 | 0% |
| `commit_and_push` | 9 | 1 | 0 | 11.1% |
| `list_pr_review_comments` | 9 | 0 | 0 | 0% |
| `load_skill` | 8 | 0 | 0 | 0% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `create_pr` | 6 | 1 | 0 | 16.7% |
| `get_branch` | 3 | 0 | 0 | 0% |
| `request_close_issue` | 3 | 0 | 0 | 0% |
| `write` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `merge_pr` | 2 | 0 | 0 | 0% |
| `search_code` | 2 | 0 | 0 | 0% |
| `sync_branch` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `list_prs` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 139 | 65% |
| `search` | 26 | 12.1% |
| `open` | 20 | 9.3% |
| `edit` | 16 | 7.5% |
| `verify` | 13 | 6.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 8 | 100% |

## Last 30 days

28 sessions.

**Ran to an end without a report:** 7 of 27 sessions whose last run the core recorded as `completed` — 25.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**22,541,421 tokens** over 26 runs that reported them, **97.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 789,461 | 1,500,019 | 2,080,636 | 2,080,636 | 22,541,421 |
| messages per session | 72 | 208 | 247 | 247 | 2,577 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 13 | 46.4% |
| `engineer` | 9 | 32.1% |
| `atomaton` | 6 | 21.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 571 | 13 | 8 | 2.3% |
| `read` | 277 | 2 | 0 | 0.7% |
| `grep` | 156 | 1 | 0 | 0.6% |
| `edit` | 75 | 1 | 0 | 1.3% |
| `fetch` | 47 | 1 | 0 | 2.1% |
| `get_pr` | 28 | 0 | 0 | 0% |
| `list` | 28 | 1 | 0 | 3.6% |
| `glob` | 26 | 0 | 0 | 0% |
| `get_check_runs` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 17 | 0 | 0 | 0% |
| `commit_and_push` | 16 | 1 | 0 | 6.3% |
| `get_pr_diff` | 15 | 4 | 0 | 26.7% |
| `get_pr_reviews` | 14 | 0 | 0 | 0% |
| `load_skill` | 14 | 0 | 0 | 0% |
| `create_pr` | 13 | 3 | 0 | 23.1% |
| `get_issue_comments` | 13 | 0 | 0 | 0% |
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
| `sync_branch` | 2 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 353 | 61.8% |
| `open` | 86 | 15.1% |
| `search` | 75 | 13.1% |
| `edit` | 43 | 7.5% |
| `verify` | 14 | 2.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 9 | 64.3% |
| `environment` | 2 | 14.3% |
| `writing/japanese` | 2 | 14.3% |
| `delivery/pipeline-setup` | 1 | 7.1% |

## Last year

28 sessions.

**Ran to an end without a report:** 7 of 27 sessions whose last run the core recorded as `completed` — 25.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**22,541,421 tokens** over 26 runs that reported them, **97.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 789,461 | 1,500,019 | 2,080,636 | 2,080,636 | 22,541,421 |
| messages per session | 72 | 208 | 247 | 247 | 2,577 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 13 | 46.4% |
| `engineer` | 9 | 32.1% |
| `atomaton` | 6 | 21.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 571 | 13 | 8 | 2.3% |
| `read` | 277 | 2 | 0 | 0.7% |
| `grep` | 156 | 1 | 0 | 0.6% |
| `edit` | 75 | 1 | 0 | 1.3% |
| `fetch` | 47 | 1 | 0 | 2.1% |
| `get_pr` | 28 | 0 | 0 | 0% |
| `list` | 28 | 1 | 0 | 3.6% |
| `glob` | 26 | 0 | 0 | 0% |
| `get_check_runs` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 17 | 0 | 0 | 0% |
| `commit_and_push` | 16 | 1 | 0 | 6.3% |
| `get_pr_diff` | 15 | 4 | 0 | 26.7% |
| `get_pr_reviews` | 14 | 0 | 0 | 0% |
| `load_skill` | 14 | 0 | 0 | 0% |
| `create_pr` | 13 | 3 | 0 | 23.1% |
| `get_issue_comments` | 13 | 0 | 0 | 0% |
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
| `sync_branch` | 2 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 353 | 61.8% |
| `open` | 86 | 15.1% |
| `search` | 75 | 13.1% |
| `edit` | 43 | 7.5% |
| `verify` | 14 | 2.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 9 | 64.3% |
| `environment` | 2 | 14.3% |
| `writing/japanese` | 2 | 14.3% |
| `delivery/pipeline-setup` | 1 | 7.1% |

## All time

28 sessions.

**Ran to an end without a report:** 7 of 27 sessions whose last run the core recorded as `completed` — 25.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**22,541,421 tokens** over 26 runs that reported them, **97.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 789,461 | 1,500,019 | 2,080,636 | 2,080,636 | 22,541,421 |
| messages per session | 72 | 208 | 247 | 247 | 2,577 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 13 | 46.4% |
| `engineer` | 9 | 32.1% |
| `atomaton` | 6 | 21.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 571 | 13 | 8 | 2.3% |
| `read` | 277 | 2 | 0 | 0.7% |
| `grep` | 156 | 1 | 0 | 0.6% |
| `edit` | 75 | 1 | 0 | 1.3% |
| `fetch` | 47 | 1 | 0 | 2.1% |
| `get_pr` | 28 | 0 | 0 | 0% |
| `list` | 28 | 1 | 0 | 3.6% |
| `glob` | 26 | 0 | 0 | 0% |
| `get_check_runs` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 17 | 0 | 0 | 0% |
| `commit_and_push` | 16 | 1 | 0 | 6.3% |
| `get_pr_diff` | 15 | 4 | 0 | 26.7% |
| `get_pr_reviews` | 14 | 0 | 0 | 0% |
| `load_skill` | 14 | 0 | 0 | 0% |
| `create_pr` | 13 | 3 | 0 | 23.1% |
| `get_issue_comments` | 13 | 0 | 0 | 0% |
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
| `sync_branch` | 2 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 353 | 61.8% |
| `open` | 86 | 15.1% |
| `search` | 75 | 13.1% |
| `edit` | 43 | 7.5% |
| `verify` | 14 | 2.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 9 | 64.3% |
| `environment` | 2 | 14.3% |
| `writing/japanese` | 2 | 14.3% |
| `delivery/pipeline-setup` | 1 | 7.1% |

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
