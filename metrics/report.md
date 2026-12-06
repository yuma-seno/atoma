# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-06.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 27 | 0% | 135 | 1,033 | 14 | 9.8 |
| Last 30 days | 59 | 10.2% | 110 | 1,033 | 13 | 9.4 |
| Last year | 59 | 10.2% | 110 | 1,033 | 13 | 9.4 |
| All time | 59 | 10.2% | 110 | 1,033 | 13 | 9.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 53 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

20 sessions.

**Ran to an end without a report:** 3 of 20 sessions whose last run the core recorded as `completed` — 15%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**14,640,416 tokens** over 18 runs that reported them, **97.5% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 741,601 | 1,500,019 | 1,923,038 | 1,923,038 | 14,640,416 |
| messages per session | 63 | 138 | 208 | 208 | 1,427 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 10 | 50% |
| `atomaton` | 5 | 25% |
| `engineer` | 5 | 25% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 242 | 6 | 4 | 2.5% |
| `read` | 176 | 1 | 0 | 0.6% |
| `grep` | 113 | 0 | 0 | 0% |
| `fetch` | 40 | 1 | 0 | 2.5% |
| `edit` | 32 | 0 | 0 | 0% |
| `list` | 24 | 0 | 0 | 0% |
| `glob` | 23 | 0 | 0 | 0% |
| `get_pr` | 18 | 0 | 0 | 0% |
| `get_check_runs` | 17 | 0 | 0 | 0% |
| `check_merge_readiness` | 14 | 0 | 0 | 0% |
| `get_issue_comments` | 11 | 0 | 0 | 0% |
| `get_pr_diff` | 11 | 4 | 0 | 36.4% |
| `get_pr_reviews` | 11 | 0 | 0 | 0% |
| `load_skill` | 11 | 0 | 0 | 0% |
| `commit_and_push` | 9 | 2 | 0 | 22.2% |
| `list_pr_review_comments` | 9 | 0 | 0 | 0% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `create_pr` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 4 | 0 | 0 | 0% |
| `write` | 4 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `get_branch` | 2 | 0 | 0 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `search_code` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 164 | 67.8% |
| `search` | 23 | 9.5% |
| `edit` | 20 | 8.3% |
| `open` | 20 | 8.3% |
| `verify` | 15 | 6.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 11 | 100% |

## Last 30 days

34 sessions.

**Ran to an end without a report:** 7 of 33 sessions whose last run the core recorded as `completed` — 21.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**25,077,167 tokens** over 31 runs that reported them, **97.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 741,601 | 1,497,289 | 2,080,636 | 2,080,636 | 25,077,167 |
| messages per session | 64 | 195 | 247 | 247 | 2,889 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 15 | 44.1% |
| `engineer` | 10 | 29.4% |
| `atomaton` | 9 | 26.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 621 | 14 | 9 | 2.3% |
| `read` | 315 | 2 | 0 | 0.6% |
| `grep` | 174 | 1 | 0 | 0.6% |
| `edit` | 86 | 1 | 0 | 1.2% |
| `fetch` | 47 | 1 | 0 | 2.1% |
| `get_pr` | 32 | 0 | 0 | 0% |
| `glob` | 29 | 0 | 0 | 0% |
| `list` | 29 | 1 | 0 | 3.4% |
| `get_check_runs` | 26 | 0 | 0 | 0% |
| `check_merge_readiness` | 21 | 0 | 0 | 0% |
| `load_skill` | 20 | 0 | 0 | 0% |
| `commit_and_push` | 19 | 2 | 0 | 10.5% |
| `get_pr_diff` | 16 | 4 | 0 | 25% |
| `get_pr_reviews` | 16 | 0 | 0 | 0% |
| `create_pr` | 14 | 3 | 0 | 21.4% |
| `get_issue_comments` | 14 | 0 | 0 | 0% |
| `list_pr_review_comments` | 13 | 0 | 0 | 0% |
| `request_close_issue` | 10 | 0 | 0 | 0% |
| `search_code` | 10 | 0 | 0 | 0% |
| `get_issue` | 9 | 0 | 0 | 0% |
| `write` | 8 | 0 | 0 | 0% |
| `delegate_readonly` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `merge_pr` | 4 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 391 | 63% |
| `open` | 87 | 14% |
| `search` | 76 | 12.2% |
| `edit` | 48 | 7.7% |
| `verify` | 19 | 3.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 15 | 75% |
| `environment` | 2 | 10% |
| `writing/japanese` | 2 | 10% |
| `delivery/pipeline-setup` | 1 | 5% |

## Last year

34 sessions.

**Ran to an end without a report:** 7 of 33 sessions whose last run the core recorded as `completed` — 21.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**25,077,167 tokens** over 31 runs that reported them, **97.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 741,601 | 1,497,289 | 2,080,636 | 2,080,636 | 25,077,167 |
| messages per session | 64 | 195 | 247 | 247 | 2,889 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 15 | 44.1% |
| `engineer` | 10 | 29.4% |
| `atomaton` | 9 | 26.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 621 | 14 | 9 | 2.3% |
| `read` | 315 | 2 | 0 | 0.6% |
| `grep` | 174 | 1 | 0 | 0.6% |
| `edit` | 86 | 1 | 0 | 1.2% |
| `fetch` | 47 | 1 | 0 | 2.1% |
| `get_pr` | 32 | 0 | 0 | 0% |
| `glob` | 29 | 0 | 0 | 0% |
| `list` | 29 | 1 | 0 | 3.4% |
| `get_check_runs` | 26 | 0 | 0 | 0% |
| `check_merge_readiness` | 21 | 0 | 0 | 0% |
| `load_skill` | 20 | 0 | 0 | 0% |
| `commit_and_push` | 19 | 2 | 0 | 10.5% |
| `get_pr_diff` | 16 | 4 | 0 | 25% |
| `get_pr_reviews` | 16 | 0 | 0 | 0% |
| `create_pr` | 14 | 3 | 0 | 21.4% |
| `get_issue_comments` | 14 | 0 | 0 | 0% |
| `list_pr_review_comments` | 13 | 0 | 0 | 0% |
| `request_close_issue` | 10 | 0 | 0 | 0% |
| `search_code` | 10 | 0 | 0 | 0% |
| `get_issue` | 9 | 0 | 0 | 0% |
| `write` | 8 | 0 | 0 | 0% |
| `delegate_readonly` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `merge_pr` | 4 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 391 | 63% |
| `open` | 87 | 14% |
| `search` | 76 | 12.2% |
| `edit` | 48 | 7.7% |
| `verify` | 19 | 3.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 15 | 75% |
| `environment` | 2 | 10% |
| `writing/japanese` | 2 | 10% |
| `delivery/pipeline-setup` | 1 | 5% |

## All time

34 sessions.

**Ran to an end without a report:** 7 of 33 sessions whose last run the core recorded as `completed` — 21.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**25,077,167 tokens** over 31 runs that reported them, **97.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 741,601 | 1,497,289 | 2,080,636 | 2,080,636 | 25,077,167 |
| messages per session | 64 | 195 | 247 | 247 | 2,889 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 15 | 44.1% |
| `engineer` | 10 | 29.4% |
| `atomaton` | 9 | 26.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 621 | 14 | 9 | 2.3% |
| `read` | 315 | 2 | 0 | 0.6% |
| `grep` | 174 | 1 | 0 | 0.6% |
| `edit` | 86 | 1 | 0 | 1.2% |
| `fetch` | 47 | 1 | 0 | 2.1% |
| `get_pr` | 32 | 0 | 0 | 0% |
| `glob` | 29 | 0 | 0 | 0% |
| `list` | 29 | 1 | 0 | 3.4% |
| `get_check_runs` | 26 | 0 | 0 | 0% |
| `check_merge_readiness` | 21 | 0 | 0 | 0% |
| `load_skill` | 20 | 0 | 0 | 0% |
| `commit_and_push` | 19 | 2 | 0 | 10.5% |
| `get_pr_diff` | 16 | 4 | 0 | 25% |
| `get_pr_reviews` | 16 | 0 | 0 | 0% |
| `create_pr` | 14 | 3 | 0 | 21.4% |
| `get_issue_comments` | 14 | 0 | 0 | 0% |
| `list_pr_review_comments` | 13 | 0 | 0 | 0% |
| `request_close_issue` | 10 | 0 | 0 | 0% |
| `search_code` | 10 | 0 | 0 | 0% |
| `get_issue` | 9 | 0 | 0 | 0% |
| `write` | 8 | 0 | 0 | 0% |
| `delegate_readonly` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `merge_pr` | 4 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 391 | 63% |
| `open` | 87 | 14% |
| `search` | 76 | 12.2% |
| `edit` | 48 | 7.7% |
| `verify` | 19 | 3.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 15 | 75% |
| `environment` | 2 | 10% |
| `writing/japanese` | 2 | 10% |
| `delivery/pipeline-setup` | 1 | 5% |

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
- `web-search`
