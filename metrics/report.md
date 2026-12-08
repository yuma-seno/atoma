# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-08.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 33 | 0% | 135 | 1,033 | 13 | 12.2 |
| Last 30 days | 71 | 8.5% | 121 | 1,033 | 12 | 12.0 |
| Last year | 71 | 8.5% | 121 | 1,033 | 12 | 12.0 |
| All time | 71 | 8.5% | 121 | 1,033 | 12 | 12.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 65 |
| `failed` | 5 |
| `stopped` | 1 |

## Last 7 days

22 sessions.

**Ran to an end without a report:** 3 of 22 sessions whose last run the core recorded as `completed` — 13.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**18,818,859 tokens** over 21 runs that reported them, **97.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**91.2% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 741,601 | 1,497,289 | 3,448,809 | 3,448,809 | 18,818,859 |
| messages per session | 64 | 115 | 123 | 123 | 1,479 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 11 | 50% |
| `atomaton` | 7 | 31.8% |
| `engineer` | 4 | 18.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `read` | 200 | 1 | 0 | 0.5% |
| `bash` | 160 | 3 | 5 | 1.9% |
| `grep` | 145 | 1 | 0 | 0.7% |
| `fetch` | 44 | 1 | 0 | 2.3% |
| `edit` | 33 | 0 | 0 | 0% |
| `glob` | 26 | 0 | 0 | 0% |
| `list` | 25 | 0 | 0 | 0% |
| `get_check_runs` | 22 | 1 | 0 | 4.5% |
| `get_pr` | 21 | 0 | 0 | 0% |
| `check_merge_readiness` | 15 | 0 | 0 | 0% |
| `load_skill` | 15 | 0 | 0 | 0% |
| `get_pr_reviews` | 12 | 0 | 0 | 0% |
| `get_issue_comments` | 10 | 0 | 0 | 0% |
| `get_pr_diff` | 10 | 4 | 0 | 40% |
| `list_pr_review_comments` | 10 | 0 | 0 | 0% |
| `commit_and_push` | 8 | 2 | 0 | 25% |
| `get_issue` | 7 | 0 | 0 | 0% |
| `create_pr` | 5 | 0 | 0 | 0% |
| `get_branch` | 5 | 0 | 0 | 0% |
| `search_code` | 5 | 0 | 0 | 0% |
| `request_close_issue` | 4 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `merge_pr` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `write` | 2 | 0 | 0 | 0% |
| `create_root_issue` | 1 | 0 | 0 | 0% |
| `create_sub_issue` | 1 | 0 | 0 | 0% |
| `delegate` | 1 | 0 | 0 | 0% |
| `delegate_readonly_large` | 1 | 0 | 0 | 0% |
| `launch_sub_agent` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 114 | 71.3% |
| `edit` | 14 | 8.8% |
| `verify` | 13 | 8.1% |
| `search` | 10 | 6.3% |
| `open` | 9 | 5.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 14 | 93.3% |
| `web-search` | 1 | 6.7% |

## Last 30 days

40 sessions.

**Ran to an end without a report:** 9 of 39 sessions whose last run the core recorded as `completed` — 23.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**31,743,031 tokens** over 36 runs that reported them, **98.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 771,435 | 1,500,019 | 3,448,809 | 3,448,809 | 31,743,031 |
| messages per session | 70 | 195 | 247 | 247 | 3,426 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 18 | 45% |
| `atomaton` | 11 | 27.5% |
| `engineer` | 11 | 27.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 669 | 15 | 10 | 2.2% |
| `read` | 393 | 2 | 0 | 0.5% |
| `grep` | 233 | 2 | 0 | 0.9% |
| `edit` | 105 | 1 | 0 | 1% |
| `fetch` | 62 | 1 | 0 | 1.6% |
| `get_pr` | 37 | 0 | 0 | 0% |
| `glob` | 35 | 0 | 0 | 0% |
| `get_check_runs` | 33 | 1 | 0 | 3% |
| `list` | 31 | 1 | 0 | 3.2% |
| `load_skill` | 26 | 0 | 0 | 0% |
| `check_merge_readiness` | 24 | 0 | 0 | 0% |
| `commit_and_push` | 20 | 2 | 0 | 10% |
| `get_pr_reviews` | 19 | 0 | 0 | 0% |
| `get_issue_comments` | 17 | 0 | 0 | 0% |
| `get_pr_diff` | 17 | 4 | 0 | 23.5% |
| `create_pr` | 16 | 3 | 0 | 18.8% |
| `list_pr_review_comments` | 15 | 0 | 0 | 0% |
| `search_code` | 14 | 0 | 0 | 0% |
| `get_issue` | 13 | 0 | 0 | 0% |
| `request_close_issue` | 12 | 0 | 0 | 0% |
| `delegate_readonly` | 8 | 0 | 0 | 0% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `write` | 8 | 0 | 0 | 0% |
| `merge_pr` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `create_sub_issue` | 1 | 0 | 0 | 0% |
| `delegate` | 1 | 0 | 0 | 0% |
| `launch_sub_agent` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 413 | 61.7% |
| `open` | 91 | 13.6% |
| `search` | 85 | 12.7% |
| `edit` | 54 | 8.1% |
| `verify` | 26 | 3.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 20 | 76.9% |
| `environment` | 2 | 7.7% |
| `writing/japanese` | 2 | 7.7% |
| `delivery/pipeline-setup` | 1 | 3.8% |
| `web-search` | 1 | 3.8% |

## Last year

40 sessions.

**Ran to an end without a report:** 9 of 39 sessions whose last run the core recorded as `completed` — 23.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**31,743,031 tokens** over 36 runs that reported them, **98.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 771,435 | 1,500,019 | 3,448,809 | 3,448,809 | 31,743,031 |
| messages per session | 70 | 195 | 247 | 247 | 3,426 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 18 | 45% |
| `atomaton` | 11 | 27.5% |
| `engineer` | 11 | 27.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 669 | 15 | 10 | 2.2% |
| `read` | 393 | 2 | 0 | 0.5% |
| `grep` | 233 | 2 | 0 | 0.9% |
| `edit` | 105 | 1 | 0 | 1% |
| `fetch` | 62 | 1 | 0 | 1.6% |
| `get_pr` | 37 | 0 | 0 | 0% |
| `glob` | 35 | 0 | 0 | 0% |
| `get_check_runs` | 33 | 1 | 0 | 3% |
| `list` | 31 | 1 | 0 | 3.2% |
| `load_skill` | 26 | 0 | 0 | 0% |
| `check_merge_readiness` | 24 | 0 | 0 | 0% |
| `commit_and_push` | 20 | 2 | 0 | 10% |
| `get_pr_reviews` | 19 | 0 | 0 | 0% |
| `get_issue_comments` | 17 | 0 | 0 | 0% |
| `get_pr_diff` | 17 | 4 | 0 | 23.5% |
| `create_pr` | 16 | 3 | 0 | 18.8% |
| `list_pr_review_comments` | 15 | 0 | 0 | 0% |
| `search_code` | 14 | 0 | 0 | 0% |
| `get_issue` | 13 | 0 | 0 | 0% |
| `request_close_issue` | 12 | 0 | 0 | 0% |
| `delegate_readonly` | 8 | 0 | 0 | 0% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `write` | 8 | 0 | 0 | 0% |
| `merge_pr` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `create_sub_issue` | 1 | 0 | 0 | 0% |
| `delegate` | 1 | 0 | 0 | 0% |
| `launch_sub_agent` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 413 | 61.7% |
| `open` | 91 | 13.6% |
| `search` | 85 | 12.7% |
| `edit` | 54 | 8.1% |
| `verify` | 26 | 3.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 20 | 76.9% |
| `environment` | 2 | 7.7% |
| `writing/japanese` | 2 | 7.7% |
| `delivery/pipeline-setup` | 1 | 3.8% |
| `web-search` | 1 | 3.8% |

## All time

40 sessions.

**Ran to an end without a report:** 9 of 39 sessions whose last run the core recorded as `completed` — 23.1%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**31,743,031 tokens** over 36 runs that reported them, **98.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**90.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 771,435 | 1,500,019 | 3,448,809 | 3,448,809 | 31,743,031 |
| messages per session | 70 | 195 | 247 | 247 | 3,426 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 18 | 45% |
| `atomaton` | 11 | 27.5% |
| `engineer` | 11 | 27.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 669 | 15 | 10 | 2.2% |
| `read` | 393 | 2 | 0 | 0.5% |
| `grep` | 233 | 2 | 0 | 0.9% |
| `edit` | 105 | 1 | 0 | 1% |
| `fetch` | 62 | 1 | 0 | 1.6% |
| `get_pr` | 37 | 0 | 0 | 0% |
| `glob` | 35 | 0 | 0 | 0% |
| `get_check_runs` | 33 | 1 | 0 | 3% |
| `list` | 31 | 1 | 0 | 3.2% |
| `load_skill` | 26 | 0 | 0 | 0% |
| `check_merge_readiness` | 24 | 0 | 0 | 0% |
| `commit_and_push` | 20 | 2 | 0 | 10% |
| `get_pr_reviews` | 19 | 0 | 0 | 0% |
| `get_issue_comments` | 17 | 0 | 0 | 0% |
| `get_pr_diff` | 17 | 4 | 0 | 23.5% |
| `create_pr` | 16 | 3 | 0 | 18.8% |
| `list_pr_review_comments` | 15 | 0 | 0 | 0% |
| `search_code` | 14 | 0 | 0 | 0% |
| `get_issue` | 13 | 0 | 0 | 0% |
| `request_close_issue` | 12 | 0 | 0 | 0% |
| `delegate_readonly` | 8 | 0 | 0 | 0% |
| `get_branch` | 8 | 0 | 0 | 0% |
| `write` | 8 | 0 | 0 | 0% |
| `merge_pr` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `delegate_readonly_large` | 3 | 0 | 0 | 0% |
| `list_prs` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 0 | 0 | 0% |
| `search_issues` | 2 | 0 | 0 | 0% |
| `create_sub_issue` | 1 | 0 | 0 | 0% |
| `delegate` | 1 | 0 | 0 | 0% |
| `launch_sub_agent` | 1 | 0 | 0 | 0% |
| `list_issues` | 1 | 0 | 0 | 0% |
| `search_remote_code` | 1 | 1 | 0 | 100% |
| `update_pr` | 1 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 413 | 61.7% |
| `open` | 91 | 13.6% |
| `search` | 85 | 12.7% |
| `edit` | 54 | 8.1% |
| `verify` | 26 | 3.9% |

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
