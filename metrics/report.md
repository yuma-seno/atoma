# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-03.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 31 | 9.7% | 135 | 649 | 13 | 9.8 |
| Last 30 days | 45 | 13.3% | 109 | 665 | 12 | 9.0 |
| Last year | 45 | 13.3% | 109 | 665 | 12 | 9.0 |
| All time | 45 | 13.3% | 109 | 665 | 12 | 9.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 39 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

18 sessions.

**Ran to an end without a report:** 4 of 17 sessions whose last run the core recorded as `completed` — 23.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**15,732,400 tokens** over 17 runs that reported them, **98.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 789,461 | 1,923,038 | 2,080,636 | 2,080,636 | 15,732,400 |
| messages per session | 73 | 208 | 247 | 247 | 1,555 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 10 | 55.6% |
| `engineer` | 5 | 27.8% |
| `atomaton` | 3 | 16.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 300 | 10 | 2 | 3.3% |
| `read` | 165 | 1 | 0 | 0.6% |
| `grep` | 126 | 1 | 0 | 0.8% |
| `edit` | 50 | 1 | 0 | 2% |
| `fetch` | 30 | 0 | 0 | 0% |
| `get_pr` | 19 | 0 | 0 | 0% |
| `list` | 19 | 1 | 0 | 5.3% |
| `glob` | 18 | 0 | 0 | 0% |
| `get_check_runs` | 17 | 0 | 0 | 0% |
| `check_merge_readiness` | 14 | 0 | 0 | 0% |
| `get_pr_reviews` | 11 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `commit_and_push` | 9 | 0 | 0 | 0% |
| `get_pr_diff` | 9 | 1 | 0 | 11.1% |
| `list_pr_review_comments` | 9 | 0 | 0 | 0% |
| `create_pr` | 8 | 3 | 0 | 37.5% |
| `load_skill` | 8 | 0 | 0 | 0% |
| `search_code` | 8 | 0 | 0 | 0% |
| `delegate_readonly` | 6 | 0 | 0 | 0% |
| `get_issue` | 6 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 5 | 0 | 0 | 0% |
| `create_root_issue` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `list_prs` | 2 | 0 | 0 | 0% |
| `write` | 2 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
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

24 sessions.

**Ran to an end without a report:** 6 of 23 sessions whose last run the core recorded as `completed` — 26.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**19,344,230 tokens** over 22 runs that reported them, **98.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 1,497,289 | 2,080,636 | 2,080,636 | 19,344,230 |
| messages per session | 73 | 208 | 247 | 247 | 2,332 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 12 | 50% |
| `engineer` | 8 | 33.3% |
| `atomaton` | 4 | 16.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 536 | 13 | 5 | 2.4% |
| `read` | 246 | 1 | 0 | 0.4% |
| `grep` | 141 | 1 | 0 | 0.7% |
| `edit` | 73 | 1 | 0 | 1.4% |
| `fetch` | 32 | 0 | 0 | 0% |
| `get_pr` | 24 | 0 | 0 | 0% |
| `list` | 22 | 1 | 0 | 4.5% |
| `get_check_runs` | 21 | 0 | 0 | 0% |
| `glob` | 20 | 0 | 0 | 0% |
| `check_merge_readiness` | 16 | 0 | 0 | 0% |
| `commit_and_push` | 13 | 0 | 0 | 0% |
| `get_pr_reviews` | 13 | 0 | 0 | 0% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `create_pr` | 11 | 3 | 0 | 27.3% |
| `get_issue_comments` | 11 | 0 | 0 | 0% |
| `get_pr_diff` | 11 | 1 | 0 | 9.1% |
| `list_pr_review_comments` | 11 | 0 | 0 | 0% |
| `search_code` | 9 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `delegate_readonly` | 7 | 0 | 0 | 0% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `write` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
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

24 sessions.

**Ran to an end without a report:** 6 of 23 sessions whose last run the core recorded as `completed` — 26.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**19,344,230 tokens** over 22 runs that reported them, **98.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 1,497,289 | 2,080,636 | 2,080,636 | 19,344,230 |
| messages per session | 73 | 208 | 247 | 247 | 2,332 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 12 | 50% |
| `engineer` | 8 | 33.3% |
| `atomaton` | 4 | 16.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 536 | 13 | 5 | 2.4% |
| `read` | 246 | 1 | 0 | 0.4% |
| `grep` | 141 | 1 | 0 | 0.7% |
| `edit` | 73 | 1 | 0 | 1.4% |
| `fetch` | 32 | 0 | 0 | 0% |
| `get_pr` | 24 | 0 | 0 | 0% |
| `list` | 22 | 1 | 0 | 4.5% |
| `get_check_runs` | 21 | 0 | 0 | 0% |
| `glob` | 20 | 0 | 0 | 0% |
| `check_merge_readiness` | 16 | 0 | 0 | 0% |
| `commit_and_push` | 13 | 0 | 0 | 0% |
| `get_pr_reviews` | 13 | 0 | 0 | 0% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `create_pr` | 11 | 3 | 0 | 27.3% |
| `get_issue_comments` | 11 | 0 | 0 | 0% |
| `get_pr_diff` | 11 | 1 | 0 | 9.1% |
| `list_pr_review_comments` | 11 | 0 | 0 | 0% |
| `search_code` | 9 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `delegate_readonly` | 7 | 0 | 0 | 0% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `write` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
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

24 sessions.

**Ran to an end without a report:** 6 of 23 sessions whose last run the core recorded as `completed` — 26.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**19,344,230 tokens** over 22 runs that reported them, **98.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 1,497,289 | 2,080,636 | 2,080,636 | 19,344,230 |
| messages per session | 73 | 208 | 247 | 247 | 2,332 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 12 | 50% |
| `engineer` | 8 | 33.3% |
| `atomaton` | 4 | 16.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 536 | 13 | 5 | 2.4% |
| `read` | 246 | 1 | 0 | 0.4% |
| `grep` | 141 | 1 | 0 | 0.7% |
| `edit` | 73 | 1 | 0 | 1.4% |
| `fetch` | 32 | 0 | 0 | 0% |
| `get_pr` | 24 | 0 | 0 | 0% |
| `list` | 22 | 1 | 0 | 4.5% |
| `get_check_runs` | 21 | 0 | 0 | 0% |
| `glob` | 20 | 0 | 0 | 0% |
| `check_merge_readiness` | 16 | 0 | 0 | 0% |
| `commit_and_push` | 13 | 0 | 0 | 0% |
| `get_pr_reviews` | 13 | 0 | 0 | 0% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `create_pr` | 11 | 3 | 0 | 27.3% |
| `get_issue_comments` | 11 | 0 | 0 | 0% |
| `get_pr_diff` | 11 | 1 | 0 | 9.1% |
| `list_pr_review_comments` | 11 | 0 | 0 | 0% |
| `search_code` | 9 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `delegate_readonly` | 7 | 0 | 0 | 0% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `write` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_issues` | 1 | 0 | 0 | 0% |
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
