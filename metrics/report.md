# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 220 | 3.2% | 121 | 1,714 | 13 | 9.4 |
| Last 30 days | 280 | 4.6% | 119 | 1,714 | 13 | 9.4 |
| Last year | 280 | 4.6% | 119 | 1,714 | 13 | 9.4 |
| All time | 280 | 4.6% | 119 | 1,714 | 13 | 9.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 267 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

98 sessions.

**Ran to an end without a report:** 26 of 95 sessions whose last run the core recorded as `completed` — 27.4%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**203,676,916 tokens** over 95 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.4% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,252,304 | 4,692,737 | 18,554,626 | 18,554,626 | 203,676,916 |
| messages per session | 106 | 245 | 632 | 632 | 12,282 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 33 | 33.7% |
| `engineer` | 30 | 30.6% |
| `atomaton` | 29 | 29.6% |
| `antigravity-engineer` | 2 | 2% |
| `antigravity-test` | 2 | 2% |
| `architect` | 2 | 2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,419 | 47 | 61 | 1.9% |
| `read` | 1,321 | 10 | 10 | 0.8% |
| `grep` | 664 | 3 | 0 | 0.5% |
| `edit` | 619 | 33 | 0 | 5.3% |
| `fetch` | 160 | 13 | 0 | 8.1% |
| `get_issue_comments` | 110 | 0 | 0 | 0% |
| `get_check_runs` | 97 | 5 | 0 | 5.2% |
| `get_pr` | 84 | 0 | 2 | 0% |
| `get_issue` | 80 | 0 | 0 | 0% |
| `load_skill` | 62 | 0 | 0 | 0% |
| `commit_and_push` | 61 | 4 | 0 | 6.6% |
| `check_merge_readiness` | 55 | 0 | 0 | 0% |
| `get_branch` | 55 | 0 | 0 | 0% |
| `list` | 51 | 0 | 0 | 0% |
| `create_pr` | 47 | 5 | 0 | 10.6% |
| `get_pr_diff` | 46 | 0 | 0 | 0% |
| `get_pr_reviews` | 41 | 0 | 0 | 0% |
| `glob` | 28 | 0 | 0 | 0% |
| `request_close_issue` | 28 | 2 | 0 | 7.1% |
| `list_pr_review_comments` | 27 | 0 | 0 | 0% |
| `merge_pr` | 24 | 0 | 0 | 0% |
| `write` | 24 | 0 | 0 | 0% |
| `create_sub_issue` | 23 | 1 | 0 | 4.3% |
| `search_issues` | 21 | 0 | 1 | 0% |
| `search_code` | 20 | 0 | 0 | 0% |
| `update_pr` | 18 | 0 | 0 | 0% |
| `launch_sub_agent` | 17 | 0 | 0 | 0% |
| `list_prs` | 13 | 0 | 1 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `search_remote_code` | 6 | 1 | 0 | 16.7% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `sync_branch` | 4 | 2 | 0 | 50% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,481 | 61.2% |
| `search` | 364 | 15% |
| `edit` | 324 | 13.4% |
| `verify` | 142 | 5.9% |
| `open` | 108 | 4.5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 53 | 85.5% |
| `web-search` | 8 | 12.9% |
| `pipeline-setup` | 1 | 1.6% |

## Last 30 days

133 sessions.

**Ran to an end without a report:** 33 of 129 sessions whose last run the core recorded as `completed` — 25.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**230,211,393 tokens** over 127 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,512,469 | 12,145,033 | 18,554,626 | 230,211,393 |
| messages per session | 88 | 229 | 519 | 632 | 15,251 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 36.8% |
| `engineer` | 40 | 30.1% |
| `atomaton` | 38 | 28.6% |
| `antigravity-engineer` | 2 | 1.5% |
| `antigravity-test` | 2 | 1.5% |
| `architect` | 2 | 1.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,040 | 61 | 70 | 2% |
| `read` | 1,652 | 12 | 10 | 0.7% |
| `grep` | 855 | 4 | 0 | 0.5% |
| `edit` | 705 | 34 | 0 | 4.8% |
| `fetch` | 207 | 14 | 0 | 6.8% |
| `get_issue_comments` | 125 | 0 | 0 | 0% |
| `get_check_runs` | 124 | 5 | 0 | 4% |
| `get_pr` | 117 | 0 | 2 | 0% |
| `get_issue` | 89 | 0 | 0 | 0% |
| `load_skill` | 83 | 0 | 0 | 0% |
| `list` | 81 | 1 | 0 | 1.2% |
| `commit_and_push` | 80 | 6 | 0 | 7.5% |
| `check_merge_readiness` | 77 | 0 | 0 | 0% |
| `get_pr_diff` | 63 | 4 | 0 | 6.3% |
| `glob` | 62 | 0 | 0 | 0% |
| `create_pr` | 61 | 8 | 0 | 13.1% |
| `get_branch` | 61 | 0 | 0 | 0% |
| `get_pr_reviews` | 58 | 0 | 0 | 0% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
| `request_close_issue` | 38 | 2 | 0 | 5.3% |
| `write` | 32 | 0 | 0 | 0% |
| `search_code` | 30 | 0 | 0 | 0% |
| `merge_pr` | 28 | 0 | 0 | 0% |
| `create_sub_issue` | 23 | 1 | 0 | 4.3% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 17 | 0 | 0 | 0% |
| `list_prs` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 7 | 2 | 0 | 28.6% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,872 | 61.6% |
| `search` | 440 | 14.5% |
| `edit` | 372 | 12.2% |
| `open` | 195 | 6.4% |
| `verify` | 161 | 5.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 69 | 83.1% |
| `web-search` | 8 | 9.6% |
| `environment` | 2 | 2.4% |
| `writing/japanese` | 2 | 2.4% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## Last year

133 sessions.

**Ran to an end without a report:** 33 of 129 sessions whose last run the core recorded as `completed` — 25.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**230,211,393 tokens** over 127 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,512,469 | 12,145,033 | 18,554,626 | 230,211,393 |
| messages per session | 88 | 229 | 519 | 632 | 15,251 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 36.8% |
| `engineer` | 40 | 30.1% |
| `atomaton` | 38 | 28.6% |
| `antigravity-engineer` | 2 | 1.5% |
| `antigravity-test` | 2 | 1.5% |
| `architect` | 2 | 1.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,040 | 61 | 70 | 2% |
| `read` | 1,652 | 12 | 10 | 0.7% |
| `grep` | 855 | 4 | 0 | 0.5% |
| `edit` | 705 | 34 | 0 | 4.8% |
| `fetch` | 207 | 14 | 0 | 6.8% |
| `get_issue_comments` | 125 | 0 | 0 | 0% |
| `get_check_runs` | 124 | 5 | 0 | 4% |
| `get_pr` | 117 | 0 | 2 | 0% |
| `get_issue` | 89 | 0 | 0 | 0% |
| `load_skill` | 83 | 0 | 0 | 0% |
| `list` | 81 | 1 | 0 | 1.2% |
| `commit_and_push` | 80 | 6 | 0 | 7.5% |
| `check_merge_readiness` | 77 | 0 | 0 | 0% |
| `get_pr_diff` | 63 | 4 | 0 | 6.3% |
| `glob` | 62 | 0 | 0 | 0% |
| `create_pr` | 61 | 8 | 0 | 13.1% |
| `get_branch` | 61 | 0 | 0 | 0% |
| `get_pr_reviews` | 58 | 0 | 0 | 0% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
| `request_close_issue` | 38 | 2 | 0 | 5.3% |
| `write` | 32 | 0 | 0 | 0% |
| `search_code` | 30 | 0 | 0 | 0% |
| `merge_pr` | 28 | 0 | 0 | 0% |
| `create_sub_issue` | 23 | 1 | 0 | 4.3% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 17 | 0 | 0 | 0% |
| `list_prs` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 7 | 2 | 0 | 28.6% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,872 | 61.6% |
| `search` | 440 | 14.5% |
| `edit` | 372 | 12.2% |
| `open` | 195 | 6.4% |
| `verify` | 161 | 5.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 69 | 83.1% |
| `web-search` | 8 | 9.6% |
| `environment` | 2 | 2.4% |
| `writing/japanese` | 2 | 2.4% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

## All time

139 sessions.

**Ran to an end without a report:** 33 of 129 sessions whose last run the core recorded as `completed` — 25.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 6 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**230,211,393 tokens** over 127 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.8% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,512,469 | 12,145,033 | 18,554,626 | 230,211,393 |
| messages per session | 80 | 229 | 519 | 632 | 15,271 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 49 | 35.3% |
| `engineer` | 46 | 33.1% |
| `atomaton` | 38 | 27.3% |
| `antigravity-engineer` | 2 | 1.4% |
| `antigravity-test` | 2 | 1.4% |
| `architect` | 2 | 1.4% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,040 | 61 | 70 | 2% |
| `read` | 1,652 | 12 | 10 | 0.7% |
| `grep` | 855 | 4 | 0 | 0.5% |
| `edit` | 705 | 34 | 0 | 4.8% |
| `fetch` | 207 | 14 | 0 | 6.8% |
| `get_issue_comments` | 125 | 0 | 0 | 0% |
| `get_check_runs` | 124 | 5 | 0 | 4% |
| `get_pr` | 117 | 0 | 2 | 0% |
| `get_issue` | 89 | 0 | 0 | 0% |
| `load_skill` | 83 | 0 | 0 | 0% |
| `list` | 81 | 1 | 0 | 1.2% |
| `commit_and_push` | 80 | 6 | 0 | 7.5% |
| `check_merge_readiness` | 77 | 0 | 0 | 0% |
| `get_pr_diff` | 63 | 4 | 0 | 6.3% |
| `glob` | 62 | 0 | 0 | 0% |
| `create_pr` | 61 | 8 | 0 | 13.1% |
| `get_branch` | 61 | 0 | 0 | 0% |
| `get_pr_reviews` | 58 | 0 | 0 | 0% |
| `list_pr_review_comments` | 41 | 0 | 0 | 0% |
| `request_close_issue` | 38 | 2 | 0 | 5.3% |
| `write` | 32 | 0 | 0 | 0% |
| `search_code` | 30 | 0 | 0 | 0% |
| `merge_pr` | 28 | 0 | 0 | 0% |
| `create_sub_issue` | 23 | 1 | 0 | 4.3% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `update_pr` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 17 | 0 | 0 | 0% |
| `list_prs` | 16 | 0 | 1 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 7 | 2 | 0 | 28.6% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `merge_base_into_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,872 | 61.6% |
| `search` | 440 | 14.5% |
| `edit` | 372 | 12.2% |
| `open` | 195 | 6.4% |
| `verify` | 161 | 5.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 69 | 83.1% |
| `web-search` | 8 | 9.6% |
| `environment` | 2 | 2.4% |
| `writing/japanese` | 2 | 2.4% |
| `delivery/pipeline-setup` | 1 | 1.2% |
| `pipeline-setup` | 1 | 1.2% |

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
