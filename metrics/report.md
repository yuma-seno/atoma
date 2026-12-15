# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-15.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 341 | 3.8% | 98 | 1,714 | 10 | 8.6 |
| Last 30 days | 408 | 4.7% | 104 | 1,714 | 11 | 8.9 |
| Last year | 408 | 4.7% | 104 | 1,714 | 11 | 8.9 |
| All time | 408 | 4.7% | 104 | 1,714 | 11 | 8.9 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 389 |
| `failed` | 16 |
| `stopped` | 3 |

## Last 7 days

134 sessions.

**Ran to an end without a report:** 34 of 130 sessions whose last run the core recorded as `completed` — 26.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**303,522,376 tokens** over 154 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.1% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,628,112 | 18,554,626 | 25,491,973 | 303,522,376 |
| messages per session | 106 | 245 | 544 | 632 | 17,582 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 46 | 34.3% |
| `engineer` | 44 | 32.8% |
| `atomaton` | 37 | 27.6% |
| `architect` | 3 | 2.2% |
| `antigravity-engineer` | 2 | 1.5% |
| `antigravity-test` | 2 | 1.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,626 | 84 | 70 | 2.3% |
| `read` | 1,737 | 12 | 12 | 0.7% |
| `grep` | 854 | 5 | 0 | 0.6% |
| `edit` | 815 | 42 | 0 | 5.2% |
| `fetch` | 240 | 30 | 0 | 12.5% |
| `get_issue_comments` | 139 | 0 | 0 | 0% |
| `get_check_runs` | 134 | 4 | 0 | 3% |
| `get_pr` | 119 | 0 | 2 | 0% |
| `commit_and_push` | 108 | 7 | 0 | 6.5% |
| `get_issue` | 108 | 0 | 0 | 0% |
| `check_merge_readiness` | 101 | 0 | 0 | 0% |
| `get_branch` | 77 | 0 | 0 | 0% |
| `load_skill` | 76 | 0 | 0 | 0% |
| `create_pr` | 69 | 7 | 0 | 10.1% |
| `get_pr_diff` | 69 | 0 | 0 | 0% |
| `list` | 65 | 0 | 0 | 0% |
| `get_pr_reviews` | 54 | 0 | 0 | 0% |
| `request_close_issue` | 40 | 4 | 0 | 10% |
| `glob` | 38 | 0 | 0 | 0% |
| `update_pr` | 37 | 0 | 0 | 0% |
| `merge_pr` | 35 | 0 | 0 | 0% |
| `list_pr_review_comments` | 33 | 0 | 0 | 0% |
| `write` | 32 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 25 | 0 | 1 | 0% |
| `search_code` | 21 | 0 | 0 | 0% |
| `launch_sub_agent` | 17 | 0 | 0 | 0% |
| `list_prs` | 17 | 0 | 2 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 11 | 2 | 0 | 18.2% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `merge_base_into_branch` | 8 | 1 | 0 | 12.5% |
| `sync_branch` | 7 | 4 | 0 | 57.1% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly` | 4 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,275 | 62.7% |
| `search` | 497 | 13.7% |
| `edit` | 485 | 13.4% |
| `verify` | 186 | 5.1% |
| `open` | 183 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 65 | 85.5% |
| `web-search` | 9 | 11.8% |
| `pipeline-setup` | 2 | 2.6% |

## Last 30 days

173 sessions.

**Ran to an end without a report:** 43 of 168 sessions whose last run the core recorded as `completed` — 25.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**331,711,767 tokens** over 188 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 950,843 | 4,371,896 | 18,554,626 | 25,491,973 | 331,711,767 |
| messages per session | 90 | 241 | 544 | 632 | 20,885 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 64 | 37% |
| `engineer` | 55 | 31.8% |
| `atomaton` | 47 | 27.2% |
| `architect` | 3 | 1.7% |
| `antigravity-engineer` | 2 | 1.2% |
| `antigravity-test` | 2 | 1.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,282 | 99 | 80 | 2.3% |
| `read` | 2,114 | 14 | 12 | 0.7% |
| `grep` | 1,076 | 7 | 0 | 0.7% |
| `edit` | 920 | 43 | 0 | 4.7% |
| `fetch` | 288 | 31 | 0 | 10.8% |
| `get_check_runs` | 167 | 5 | 0 | 3% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `get_pr` | 156 | 0 | 2 | 0% |
| `commit_and_push` | 128 | 9 | 0 | 7% |
| `check_merge_readiness` | 125 | 0 | 0 | 0% |
| `get_issue` | 120 | 0 | 0 | 0% |
| `load_skill` | 100 | 0 | 0 | 0% |
| `list` | 96 | 1 | 0 | 1% |
| `get_pr_diff` | 86 | 4 | 0 | 4.7% |
| `create_pr` | 85 | 10 | 0 | 11.8% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `glob` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 52 | 4 | 0 | 7.7% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `merge_pr` | 41 | 0 | 0 | 0% |
| `write` | 40 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `search_code` | 34 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_issues` | 26 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_readonly` | 12 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `merge_base_into_branch` | 8 | 1 | 0 | 12.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,686 | 62.7% |
| `search` | 576 | 13.5% |
| `edit` | 535 | 12.5% |
| `open` | 273 | 6.4% |
| `verify` | 212 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 84 | 84% |
| `web-search` | 9 | 9% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |

## Last year

173 sessions.

**Ran to an end without a report:** 43 of 168 sessions whose last run the core recorded as `completed` — 25.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**331,711,767 tokens** over 188 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 950,843 | 4,371,896 | 18,554,626 | 25,491,973 | 331,711,767 |
| messages per session | 90 | 241 | 544 | 632 | 20,885 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 64 | 37% |
| `engineer` | 55 | 31.8% |
| `atomaton` | 47 | 27.2% |
| `architect` | 3 | 1.7% |
| `antigravity-engineer` | 2 | 1.2% |
| `antigravity-test` | 2 | 1.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,282 | 99 | 80 | 2.3% |
| `read` | 2,114 | 14 | 12 | 0.7% |
| `grep` | 1,076 | 7 | 0 | 0.7% |
| `edit` | 920 | 43 | 0 | 4.7% |
| `fetch` | 288 | 31 | 0 | 10.8% |
| `get_check_runs` | 167 | 5 | 0 | 3% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `get_pr` | 156 | 0 | 2 | 0% |
| `commit_and_push` | 128 | 9 | 0 | 7% |
| `check_merge_readiness` | 125 | 0 | 0 | 0% |
| `get_issue` | 120 | 0 | 0 | 0% |
| `load_skill` | 100 | 0 | 0 | 0% |
| `list` | 96 | 1 | 0 | 1% |
| `get_pr_diff` | 86 | 4 | 0 | 4.7% |
| `create_pr` | 85 | 10 | 0 | 11.8% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `glob` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 52 | 4 | 0 | 7.7% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `merge_pr` | 41 | 0 | 0 | 0% |
| `write` | 40 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `search_code` | 34 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_issues` | 26 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_readonly` | 12 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `merge_base_into_branch` | 8 | 1 | 0 | 12.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,686 | 62.7% |
| `search` | 576 | 13.5% |
| `edit` | 535 | 12.5% |
| `open` | 273 | 6.4% |
| `verify` | 212 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 84 | 84% |
| `web-search` | 9 | 9% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |

## All time

185 sessions.

**Ran to an end without a report:** 43 of 168 sessions whose last run the core recorded as `completed` — 25.6%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**331,711,767 tokens** over 188 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 950,843 | 4,371,896 | 18,554,626 | 25,491,973 | 331,711,767 |
| messages per session | 84 | 240 | 544 | 632 | 20,923 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 66 | 35.7% |
| `reviewer` | 64 | 34.6% |
| `atomaton` | 48 | 25.9% |
| `architect` | 3 | 1.6% |
| `antigravity-engineer` | 2 | 1.1% |
| `antigravity-test` | 2 | 1.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,282 | 99 | 80 | 2.3% |
| `read` | 2,114 | 14 | 12 | 0.7% |
| `grep` | 1,076 | 7 | 0 | 0.7% |
| `edit` | 920 | 43 | 0 | 4.7% |
| `fetch` | 288 | 31 | 0 | 10.8% |
| `get_check_runs` | 167 | 5 | 0 | 3% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `get_pr` | 156 | 0 | 2 | 0% |
| `commit_and_push` | 128 | 9 | 0 | 7% |
| `check_merge_readiness` | 125 | 0 | 0 | 0% |
| `get_issue` | 120 | 0 | 0 | 0% |
| `load_skill` | 100 | 0 | 0 | 0% |
| `list` | 96 | 1 | 0 | 1% |
| `get_pr_diff` | 86 | 4 | 0 | 4.7% |
| `create_pr` | 85 | 10 | 0 | 11.8% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `glob` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 52 | 4 | 0 | 7.7% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `merge_pr` | 41 | 0 | 0 | 0% |
| `write` | 40 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `search_code` | 34 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_issues` | 26 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_readonly` | 12 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `merge_base_into_branch` | 8 | 1 | 0 | 12.5% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,686 | 62.7% |
| `search` | 576 | 13.5% |
| `edit` | 535 | 12.5% |
| `open` | 273 | 6.4% |
| `verify` | 212 | 5% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 84 | 84% |
| `web-search` | 9 | 9% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |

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
- `reference-repos`
- `secrets-in-a-check`
- `vector-design`
- `visual-design`
