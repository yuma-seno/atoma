# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-10.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 82 | 1.2% | 132 | 1,033 | 13 | 12.0 |
| Last 30 days | 131 | 5.3% | 126 | 1,033 | 13 | 11.0 |
| Last year | 131 | 5.3% | 126 | 1,033 | 13 | 11.0 |
| All time | 131 | 5.3% | 126 | 1,033 | 13 | 11.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 124 |
| `failed` | 6 |
| `stopped` | 1 |

## Last 7 days

38 sessions.

**Ran to an end without a report:** 13 of 37 sessions whose last run the core recorded as `completed` — 35.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**51,285,373 tokens** over 32 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,245,327 | 3,887,962 | 5,948,647 | 5,948,647 | 51,285,373 |
| messages per session | 90 | 245 | 287 | 287 | 4,337 |

| agent | sessions | share |
| --- | ---: | ---: |
| `atomaton` | 13 | 34.2% |
| `engineer` | 13 | 34.2% |
| `reviewer` | 12 | 31.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 792 | 6 | 31 | 0.8% |
| `read` | 475 | 3 | 8 | 0.6% |
| `grep` | 244 | 1 | 0 | 0.4% |
| `edit` | 238 | 6 | 0 | 2.5% |
| `fetch` | 71 | 2 | 0 | 2.8% |
| `get_check_runs` | 43 | 3 | 0 | 7% |
| `get_pr` | 31 | 0 | 0 | 0% |
| `commit_and_push` | 28 | 6 | 0 | 21.4% |
| `get_issue_comments` | 26 | 0 | 0 | 0% |
| `load_skill` | 25 | 0 | 0 | 0% |
| `get_issue` | 23 | 0 | 0 | 0% |
| `create_pr` | 19 | 2 | 0 | 10.5% |
| `get_pr_diff` | 19 | 1 | 0 | 5.3% |
| `glob` | 19 | 0 | 0 | 0% |
| `check_merge_readiness` | 17 | 0 | 0 | 0% |
| `get_branch` | 17 | 0 | 0 | 0% |
| `list` | 16 | 0 | 0 | 0% |
| `get_pr_reviews` | 14 | 0 | 0 | 0% |
| `request_close_issue` | 11 | 1 | 0 | 9.1% |
| `write` | 11 | 0 | 0 | 0% |
| `create_sub_issue` | 9 | 0 | 0 | 0% |
| `launch_sub_agent` | 9 | 0 | 0 | 0% |
| `list_pr_review_comments` | 9 | 0 | 0 | 0% |
| `merge_pr` | 8 | 0 | 0 | 0% |
| `search_code` | 7 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `search_issues` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `update_pr` | 5 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 2 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 544 | 68.7% |
| `search` | 97 | 12.2% |
| `edit` | 84 | 10.6% |
| `open` | 38 | 4.8% |
| `verify` | 29 | 3.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 22 | 88% |
| `web-search` | 2 | 8% |
| `pipeline-setup` | 1 | 4% |

## Last 30 days

64 sessions.

**Ran to an end without a report:** 19 of 62 sessions whose last run the core recorded as `completed` — 30.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**73,044,542 tokens** over 57 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 848,209 | 3,448,809 | 5,948,647 | 5,948,647 | 73,044,542 |
| messages per session | 78 | 229 | 287 | 287 | 6,778 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 25 | 39.1% |
| `engineer` | 22 | 34.4% |
| `atomaton` | 17 | 26.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,342 | 19 | 36 | 1.4% |
| `read` | 732 | 4 | 8 | 0.5% |
| `grep` | 392 | 2 | 0 | 0.5% |
| `edit` | 312 | 7 | 0 | 2.2% |
| `fetch` | 107 | 2 | 0 | 1.9% |
| `get_check_runs` | 64 | 3 | 0 | 4.7% |
| `get_pr` | 57 | 0 | 0 | 0% |
| `glob` | 43 | 0 | 0 | 0% |
| `commit_and_push` | 42 | 6 | 0 | 14.3% |
| `list` | 40 | 1 | 0 | 2.5% |
| `get_issue_comments` | 38 | 0 | 0 | 0% |
| `load_skill` | 38 | 0 | 0 | 0% |
| `check_merge_readiness` | 34 | 0 | 0 | 0% |
| `get_pr_diff` | 32 | 4 | 0 | 12.5% |
| `create_pr` | 31 | 5 | 0 | 16.1% |
| `get_issue` | 31 | 0 | 0 | 0% |
| `get_pr_reviews` | 28 | 0 | 0 | 0% |
| `get_branch` | 22 | 0 | 0 | 0% |
| `list_pr_review_comments` | 21 | 0 | 0 | 0% |
| `request_close_issue` | 19 | 1 | 0 | 5.3% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `create_sub_issue` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `launch_sub_agent` | 9 | 0 | 0 | 0% |
| `list_prs` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 2 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 882 | 65.7% |
| `search` | 172 | 12.8% |
| `edit` | 124 | 9.2% |
| `open` | 122 | 9.1% |
| `verify` | 42 | 3.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 30 | 78.9% |
| `environment` | 2 | 5.3% |
| `web-search` | 2 | 5.3% |
| `writing/japanese` | 2 | 5.3% |
| `delivery/pipeline-setup` | 1 | 2.6% |
| `pipeline-setup` | 1 | 2.6% |

## Last year

64 sessions.

**Ran to an end without a report:** 19 of 62 sessions whose last run the core recorded as `completed` — 30.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**73,044,542 tokens** over 57 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 848,209 | 3,448,809 | 5,948,647 | 5,948,647 | 73,044,542 |
| messages per session | 78 | 229 | 287 | 287 | 6,778 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 25 | 39.1% |
| `engineer` | 22 | 34.4% |
| `atomaton` | 17 | 26.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,342 | 19 | 36 | 1.4% |
| `read` | 732 | 4 | 8 | 0.5% |
| `grep` | 392 | 2 | 0 | 0.5% |
| `edit` | 312 | 7 | 0 | 2.2% |
| `fetch` | 107 | 2 | 0 | 1.9% |
| `get_check_runs` | 64 | 3 | 0 | 4.7% |
| `get_pr` | 57 | 0 | 0 | 0% |
| `glob` | 43 | 0 | 0 | 0% |
| `commit_and_push` | 42 | 6 | 0 | 14.3% |
| `list` | 40 | 1 | 0 | 2.5% |
| `get_issue_comments` | 38 | 0 | 0 | 0% |
| `load_skill` | 38 | 0 | 0 | 0% |
| `check_merge_readiness` | 34 | 0 | 0 | 0% |
| `get_pr_diff` | 32 | 4 | 0 | 12.5% |
| `create_pr` | 31 | 5 | 0 | 16.1% |
| `get_issue` | 31 | 0 | 0 | 0% |
| `get_pr_reviews` | 28 | 0 | 0 | 0% |
| `get_branch` | 22 | 0 | 0 | 0% |
| `list_pr_review_comments` | 21 | 0 | 0 | 0% |
| `request_close_issue` | 19 | 1 | 0 | 5.3% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `create_sub_issue` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `launch_sub_agent` | 9 | 0 | 0 | 0% |
| `list_prs` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 2 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 882 | 65.7% |
| `search` | 172 | 12.8% |
| `edit` | 124 | 9.2% |
| `open` | 122 | 9.1% |
| `verify` | 42 | 3.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 30 | 78.9% |
| `environment` | 2 | 5.3% |
| `web-search` | 2 | 5.3% |
| `writing/japanese` | 2 | 5.3% |
| `delivery/pipeline-setup` | 1 | 2.6% |
| `pipeline-setup` | 1 | 2.6% |

## All time

67 sessions.

**Ran to an end without a report:** 19 of 62 sessions whose last run the core recorded as `completed` — 30.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 3 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**73,044,542 tokens** over 57 runs that reported them, **98.6% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**92.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 848,209 | 3,448,809 | 5,948,647 | 5,948,647 | 73,044,542 |
| messages per session | 75 | 229 | 287 | 287 | 6,787 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 25 | 37.3% |
| `reviewer` | 25 | 37.3% |
| `atomaton` | 17 | 25.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,342 | 19 | 36 | 1.4% |
| `read` | 732 | 4 | 8 | 0.5% |
| `grep` | 392 | 2 | 0 | 0.5% |
| `edit` | 312 | 7 | 0 | 2.2% |
| `fetch` | 107 | 2 | 0 | 1.9% |
| `get_check_runs` | 64 | 3 | 0 | 4.7% |
| `get_pr` | 57 | 0 | 0 | 0% |
| `glob` | 43 | 0 | 0 | 0% |
| `commit_and_push` | 42 | 6 | 0 | 14.3% |
| `list` | 40 | 1 | 0 | 2.5% |
| `get_issue_comments` | 38 | 0 | 0 | 0% |
| `load_skill` | 38 | 0 | 0 | 0% |
| `check_merge_readiness` | 34 | 0 | 0 | 0% |
| `get_pr_diff` | 32 | 4 | 0 | 12.5% |
| `create_pr` | 31 | 5 | 0 | 16.1% |
| `get_issue` | 31 | 0 | 0 | 0% |
| `get_pr_reviews` | 28 | 0 | 0 | 0% |
| `get_branch` | 22 | 0 | 0 | 0% |
| `list_pr_review_comments` | 21 | 0 | 0 | 0% |
| `request_close_issue` | 19 | 1 | 0 | 5.3% |
| `write` | 18 | 0 | 0 | 0% |
| `search_code` | 17 | 0 | 0 | 0% |
| `merge_pr` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `create_sub_issue` | 9 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `launch_sub_agent` | 9 | 0 | 0 | 0% |
| `list_prs` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `update_pr` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `search_remote_code` | 2 | 2 | 0 | 100% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 882 | 65.7% |
| `search` | 172 | 12.8% |
| `edit` | 124 | 9.2% |
| `open` | 122 | 9.1% |
| `verify` | 42 | 3.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 30 | 78.9% |
| `environment` | 2 | 5.3% |
| `web-search` | 2 | 5.3% |
| `writing/japanese` | 2 | 5.3% |
| `delivery/pipeline-setup` | 1 | 2.6% |
| `pipeline-setup` | 1 | 2.6% |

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
