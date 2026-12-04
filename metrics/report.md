# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-04.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 28 | 3.6% | 147 | 1,033 | 13 | 12.4 |
| Last 30 days | 52 | 11.5% | 110 | 1,033 | 13 | 9.0 |
| Last year | 52 | 11.5% | 110 | 1,033 | 13 | 9.0 |
| All time | 52 | 11.5% | 110 | 1,033 | 13 | 9.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 46 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

19 sessions.

**Ran to an end without a report:** 3 of 18 sessions whose last run the core recorded as `completed` — 16.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**14,330,085 tokens** over 18 runs that reported them, **97.4% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**88.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 596,583 | 1,500,019 | 1,923,038 | 1,923,038 | 14,330,085 |
| messages per session | 63 | 138 | 208 | 208 | 1,351 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 10 | 52.6% |
| `atomaton` | 5 | 26.3% |
| `engineer` | 4 | 21.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 214 | 8 | 4 | 3.7% |
| `read` | 167 | 1 | 0 | 0.6% |
| `grep` | 117 | 1 | 0 | 0.9% |
| `fetch` | 44 | 1 | 0 | 2.3% |
| `glob` | 25 | 0 | 0 | 0% |
| `list` | 25 | 0 | 0 | 0% |
| `edit` | 24 | 0 | 0 | 0% |
| `get_pr` | 20 | 0 | 0 | 0% |
| `get_check_runs` | 15 | 0 | 0 | 0% |
| `check_merge_readiness` | 14 | 0 | 0 | 0% |
| `get_issue_comments` | 11 | 0 | 0 | 0% |
| `get_pr_reviews` | 11 | 0 | 0 | 0% |
| `get_pr_diff` | 10 | 4 | 0 | 40% |
| `commit_and_push` | 9 | 1 | 0 | 11.1% |
| `list_pr_review_comments` | 9 | 0 | 0 | 0% |
| `load_skill` | 9 | 0 | 0 | 0% |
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
| `japanese` | 9 | 100% |

## Last 30 days

29 sessions.

**Ran to an end without a report:** 7 of 28 sessions whose last run the core recorded as `completed` — 25%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**23,016,612 tokens** over 27 runs that reported them, **97.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 782,252 | 1,500,019 | 2,080,636 | 2,080,636 | 23,016,612 |
| messages per session | 70 | 208 | 247 | 247 | 2,622 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 14 | 48.3% |
| `engineer` | 9 | 31% |
| `atomaton` | 6 | 20.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 571 | 13 | 8 | 2.3% |
| `read` | 286 | 2 | 0 | 0.7% |
| `grep` | 165 | 1 | 0 | 0.6% |
| `edit` | 75 | 1 | 0 | 1.3% |
| `fetch` | 47 | 1 | 0 | 2.1% |
| `get_pr` | 29 | 0 | 0 | 0% |
| `list` | 29 | 1 | 0 | 3.4% |
| `glob` | 28 | 0 | 0 | 0% |
| `get_check_runs` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 18 | 0 | 0 | 0% |
| `commit_and_push` | 16 | 1 | 0 | 6.3% |
| `get_pr_diff` | 15 | 4 | 0 | 26.7% |
| `get_pr_reviews` | 15 | 0 | 0 | 0% |
| `load_skill` | 15 | 0 | 0 | 0% |
| `get_issue_comments` | 14 | 0 | 0 | 0% |
| `create_pr` | 13 | 3 | 0 | 23.1% |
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
| `japanese` | 10 | 66.7% |
| `environment` | 2 | 13.3% |
| `writing/japanese` | 2 | 13.3% |
| `delivery/pipeline-setup` | 1 | 6.7% |

## Last year

29 sessions.

**Ran to an end without a report:** 7 of 28 sessions whose last run the core recorded as `completed` — 25%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**23,016,612 tokens** over 27 runs that reported them, **97.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 782,252 | 1,500,019 | 2,080,636 | 2,080,636 | 23,016,612 |
| messages per session | 70 | 208 | 247 | 247 | 2,622 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 14 | 48.3% |
| `engineer` | 9 | 31% |
| `atomaton` | 6 | 20.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 571 | 13 | 8 | 2.3% |
| `read` | 286 | 2 | 0 | 0.7% |
| `grep` | 165 | 1 | 0 | 0.6% |
| `edit` | 75 | 1 | 0 | 1.3% |
| `fetch` | 47 | 1 | 0 | 2.1% |
| `get_pr` | 29 | 0 | 0 | 0% |
| `list` | 29 | 1 | 0 | 3.4% |
| `glob` | 28 | 0 | 0 | 0% |
| `get_check_runs` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 18 | 0 | 0 | 0% |
| `commit_and_push` | 16 | 1 | 0 | 6.3% |
| `get_pr_diff` | 15 | 4 | 0 | 26.7% |
| `get_pr_reviews` | 15 | 0 | 0 | 0% |
| `load_skill` | 15 | 0 | 0 | 0% |
| `get_issue_comments` | 14 | 0 | 0 | 0% |
| `create_pr` | 13 | 3 | 0 | 23.1% |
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
| `japanese` | 10 | 66.7% |
| `environment` | 2 | 13.3% |
| `writing/japanese` | 2 | 13.3% |
| `delivery/pipeline-setup` | 1 | 6.7% |

## All time

29 sessions.

**Ran to an end without a report:** 7 of 28 sessions whose last run the core recorded as `completed` — 25%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**23,016,612 tokens** over 27 runs that reported them, **97.8% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 782,252 | 1,500,019 | 2,080,636 | 2,080,636 | 23,016,612 |
| messages per session | 70 | 208 | 247 | 247 | 2,622 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 14 | 48.3% |
| `engineer` | 9 | 31% |
| `atomaton` | 6 | 20.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 571 | 13 | 8 | 2.3% |
| `read` | 286 | 2 | 0 | 0.7% |
| `grep` | 165 | 1 | 0 | 0.6% |
| `edit` | 75 | 1 | 0 | 1.3% |
| `fetch` | 47 | 1 | 0 | 2.1% |
| `get_pr` | 29 | 0 | 0 | 0% |
| `list` | 29 | 1 | 0 | 3.4% |
| `glob` | 28 | 0 | 0 | 0% |
| `get_check_runs` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 18 | 0 | 0 | 0% |
| `commit_and_push` | 16 | 1 | 0 | 6.3% |
| `get_pr_diff` | 15 | 4 | 0 | 26.7% |
| `get_pr_reviews` | 15 | 0 | 0 | 0% |
| `load_skill` | 15 | 0 | 0 | 0% |
| `get_issue_comments` | 14 | 0 | 0 | 0% |
| `create_pr` | 13 | 3 | 0 | 23.1% |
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
| `japanese` | 10 | 66.7% |
| `environment` | 2 | 13.3% |
| `writing/japanese` | 2 | 13.3% |
| `delivery/pipeline-setup` | 1 | 6.7% |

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
