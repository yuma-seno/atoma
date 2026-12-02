# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-02.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 26 | 11.5% | 129 | 649 | 13 | 9.7 |
| Last 30 days | 40 | 15% | 108 | 665 | 11 | 8.9 |
| Last year | 40 | 15% | 108 | 665 | 11 | 8.9 |
| All time | 40 | 15% | 108 | 665 | 11 | 8.9 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 34 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

14 sessions.

**Ran to an end without a report:** 4 of 13 sessions whose last run the core recorded as `completed` — 30.8%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**11,388,493 tokens** over 12 runs that reported them, **98.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.1% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 1,923,038 | 2,080,636 | 2,080,636 | 11,388,493 |
| messages per session | 73 | 208 | 247 | 247 | 1,287 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 7 | 50% |
| `engineer` | 4 | 28.6% |
| `atomaton` | 3 | 21.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 273 | 9 | 2 | 3.3% |
| `read` | 130 | 1 | 0 | 0.8% |
| `grep` | 93 | 1 | 0 | 1.1% |
| `edit` | 49 | 1 | 0 | 2% |
| `fetch` | 25 | 0 | 0 | 0% |
| `get_pr` | 14 | 0 | 0 | 0% |
| `get_check_runs` | 10 | 0 | 0 | 0% |
| `check_merge_readiness` | 9 | 0 | 0 | 0% |
| `list` | 9 | 1 | 0 | 11.1% |
| `commit_and_push` | 8 | 0 | 0 | 0% |
| `create_pr` | 8 | 3 | 0 | 37.5% |
| `get_issue_comments` | 8 | 0 | 0 | 0% |
| `glob` | 8 | 0 | 0 | 0% |
| `load_skill` | 8 | 0 | 0 | 0% |
| `search_code` | 8 | 0 | 0 | 0% |
| `get_pr_reviews` | 7 | 0 | 0 | 0% |
| `get_issue` | 6 | 0 | 0 | 0% |
| `get_pr_diff` | 6 | 0 | 0 | 0% |
| `delegate_readonly` | 5 | 0 | 0 | 0% |
| `list_pr_review_comments` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 5 | 0 | 0 | 0% |
| `get_branch` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `create_root_issue` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_prs` | 2 | 0 | 0 | 0% |
| `write` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 148 | 54.2% |
| `open` | 52 | 19% |
| `search` | 36 | 13.2% |
| `edit` | 25 | 9.2% |
| `verify` | 12 | 4.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 7 | 87.5% |
| `environment` | 1 | 12.5% |

## Last 30 days

20 sessions.

**Ran to an end without a report:** 6 of 19 sessions whose last run the core recorded as `completed` — 31.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**15,000,323 tokens** over 17 runs that reported them, **98.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.6% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 1,923,038 | 2,080,636 | 2,080,636 | 15,000,323 |
| messages per session | 73 | 240 | 247 | 247 | 2,064 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 9 | 45% |
| `engineer` | 7 | 35% |
| `atomaton` | 4 | 20% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 509 | 12 | 5 | 2.4% |
| `read` | 211 | 1 | 0 | 0.5% |
| `grep` | 108 | 1 | 0 | 0.9% |
| `edit` | 72 | 1 | 0 | 1.4% |
| `fetch` | 27 | 0 | 0 | 0% |
| `get_pr` | 19 | 0 | 0 | 0% |
| `get_check_runs` | 14 | 0 | 0 | 0% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `commit_and_push` | 12 | 0 | 0 | 0% |
| `list` | 12 | 1 | 0 | 8.3% |
| `check_merge_readiness` | 11 | 0 | 0 | 0% |
| `create_pr` | 11 | 3 | 0 | 27.3% |
| `glob` | 10 | 0 | 0 | 0% |
| `get_issue_comments` | 9 | 0 | 0 | 0% |
| `get_pr_reviews` | 9 | 0 | 0 | 0% |
| `search_code` | 9 | 0 | 0 | 0% |
| `get_pr_diff` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `list_pr_review_comments` | 7 | 0 | 0 | 0% |
| `delegate_readonly` | 6 | 0 | 0 | 0% |
| `write` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 4 | 0 | 0 | 0% |
| `get_branch` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 299 | 58.7% |
| `open` | 82 | 16.1% |
| `search` | 75 | 14.7% |
| `edit` | 40 | 7.9% |
| `verify` | 13 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 8 | 61.5% |
| `environment` | 2 | 15.4% |
| `writing/japanese` | 2 | 15.4% |
| `delivery/pipeline-setup` | 1 | 7.7% |

## Last year

20 sessions.

**Ran to an end without a report:** 6 of 19 sessions whose last run the core recorded as `completed` — 31.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**15,000,323 tokens** over 17 runs that reported them, **98.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.6% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 1,923,038 | 2,080,636 | 2,080,636 | 15,000,323 |
| messages per session | 73 | 240 | 247 | 247 | 2,064 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 9 | 45% |
| `engineer` | 7 | 35% |
| `atomaton` | 4 | 20% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 509 | 12 | 5 | 2.4% |
| `read` | 211 | 1 | 0 | 0.5% |
| `grep` | 108 | 1 | 0 | 0.9% |
| `edit` | 72 | 1 | 0 | 1.4% |
| `fetch` | 27 | 0 | 0 | 0% |
| `get_pr` | 19 | 0 | 0 | 0% |
| `get_check_runs` | 14 | 0 | 0 | 0% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `commit_and_push` | 12 | 0 | 0 | 0% |
| `list` | 12 | 1 | 0 | 8.3% |
| `check_merge_readiness` | 11 | 0 | 0 | 0% |
| `create_pr` | 11 | 3 | 0 | 27.3% |
| `glob` | 10 | 0 | 0 | 0% |
| `get_issue_comments` | 9 | 0 | 0 | 0% |
| `get_pr_reviews` | 9 | 0 | 0 | 0% |
| `search_code` | 9 | 0 | 0 | 0% |
| `get_pr_diff` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `list_pr_review_comments` | 7 | 0 | 0 | 0% |
| `delegate_readonly` | 6 | 0 | 0 | 0% |
| `write` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 4 | 0 | 0 | 0% |
| `get_branch` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 299 | 58.7% |
| `open` | 82 | 16.1% |
| `search` | 75 | 14.7% |
| `edit` | 40 | 7.9% |
| `verify` | 13 | 2.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 8 | 61.5% |
| `environment` | 2 | 15.4% |
| `writing/japanese` | 2 | 15.4% |
| `delivery/pipeline-setup` | 1 | 7.7% |

## All time

20 sessions.

**Ran to an end without a report:** 6 of 19 sessions whose last run the core recorded as `completed` — 31.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**15,000,323 tokens** over 17 runs that reported them, **98.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**89.6% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 793,169 | 1,923,038 | 2,080,636 | 2,080,636 | 15,000,323 |
| messages per session | 73 | 240 | 247 | 247 | 2,064 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 9 | 45% |
| `engineer` | 7 | 35% |
| `atomaton` | 4 | 20% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 509 | 12 | 5 | 2.4% |
| `read` | 211 | 1 | 0 | 0.5% |
| `grep` | 108 | 1 | 0 | 0.9% |
| `edit` | 72 | 1 | 0 | 1.4% |
| `fetch` | 27 | 0 | 0 | 0% |
| `get_pr` | 19 | 0 | 0 | 0% |
| `get_check_runs` | 14 | 0 | 0 | 0% |
| `load_skill` | 13 | 0 | 0 | 0% |
| `commit_and_push` | 12 | 0 | 0 | 0% |
| `list` | 12 | 1 | 0 | 8.3% |
| `check_merge_readiness` | 11 | 0 | 0 | 0% |
| `create_pr` | 11 | 3 | 0 | 27.3% |
| `glob` | 10 | 0 | 0 | 0% |
| `get_issue_comments` | 9 | 0 | 0 | 0% |
| `get_pr_reviews` | 9 | 0 | 0 | 0% |
| `search_code` | 9 | 0 | 0 | 0% |
| `get_pr_diff` | 8 | 0 | 0 | 0% |
| `request_close_issue` | 8 | 0 | 0 | 0% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `list_pr_review_comments` | 7 | 0 | 0 | 0% |
| `delegate_readonly` | 6 | 0 | 0 | 0% |
| `write` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 4 | 0 | 0 | 0% |
| `get_branch` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 299 | 58.7% |
| `open` | 82 | 16.1% |
| `search` | 75 | 14.7% |
| `edit` | 40 | 7.9% |
| `verify` | 13 | 2.6% |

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
