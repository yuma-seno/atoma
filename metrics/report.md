# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-14.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 302 | 3.3% | 100 | 1,714 | 11 | 8.6 |
| Last 30 days | 369 | 4.3% | 106 | 1,714 | 11 | 9.0 |
| Last year | 369 | 4.3% | 106 | 1,714 | 11 | 9.0 |
| All time | 369 | 4.3% | 106 | 1,714 | 11 | 9.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 353 |
| `failed` | 14 |
| `stopped` | 2 |

## Last 7 days

118 sessions.

**Ran to an end without a report:** 30 of 114 sessions whose last run the core recorded as `completed` — 26.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**276,596,281 tokens** over 132 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,147,642 | 4,628,112 | 18,554,626 | 25,491,973 | 276,596,281 |
| messages per session | 110 | 255 | 544 | 632 | 15,901 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 39 | 33.1% |
| `engineer` | 38 | 32.2% |
| `atomaton` | 35 | 29.7% |
| `antigravity-engineer` | 2 | 1.7% |
| `antigravity-test` | 2 | 1.7% |
| `architect` | 2 | 1.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,231 | 76 | 69 | 2.4% |
| `read` | 1,587 | 10 | 12 | 0.6% |
| `edit` | 774 | 41 | 0 | 5.3% |
| `grep` | 759 | 3 | 0 | 0.4% |
| `fetch` | 235 | 28 | 0 | 11.9% |
| `get_check_runs` | 129 | 4 | 0 | 3.1% |
| `get_issue_comments` | 126 | 0 | 0 | 0% |
| `get_pr` | 113 | 0 | 2 | 0% |
| `get_issue` | 103 | 0 | 0 | 0% |
| `commit_and_push` | 93 | 6 | 0 | 6.5% |
| `check_merge_readiness` | 88 | 0 | 0 | 0% |
| `get_branch` | 72 | 0 | 0 | 0% |
| `load_skill` | 71 | 0 | 0 | 0% |
| `get_pr_diff` | 61 | 0 | 0 | 0% |
| `list` | 61 | 0 | 0 | 0% |
| `create_pr` | 60 | 5 | 0 | 8.3% |
| `get_pr_reviews` | 49 | 0 | 0 | 0% |
| `glob` | 35 | 0 | 0 | 0% |
| `request_close_issue` | 35 | 4 | 0 | 11.4% |
| `update_pr` | 34 | 0 | 0 | 0% |
| `list_pr_review_comments` | 32 | 0 | 0 | 0% |
| `merge_pr` | 31 | 0 | 0 | 0% |
| `write` | 30 | 0 | 0 | 0% |
| `create_sub_issue` | 27 | 1 | 0 | 3.7% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `search_code` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 17 | 0 | 0 | 0% |
| `list_prs` | 17 | 0 | 2 | 0% |
| `delegate` | 11 | 0 | 0 | 0% |
| `search_remote_code` | 11 | 2 | 0 | 18.2% |
| `create_root_issue` | 9 | 0 | 0 | 0% |
| `merge_base_into_branch` | 7 | 1 | 0 | 14.3% |
| `sync_branch` | 7 | 4 | 0 | 57.1% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,960 | 60.7% |
| `search` | 484 | 15% |
| `edit` | 435 | 13.5% |
| `open` | 178 | 5.5% |
| `verify` | 174 | 5.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 60 | 84.5% |
| `web-search` | 9 | 12.7% |
| `pipeline-setup` | 2 | 2.8% |

## Last 30 days

157 sessions.

**Ran to an end without a report:** 39 of 152 sessions whose last run the core recorded as `completed` — 25.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**304,785,672 tokens** over 166 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,010,189 | 4,371,896 | 18,554,626 | 25,491,973 | 304,785,672 |
| messages per session | 93 | 244 | 544 | 632 | 19,204 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 57 | 36.3% |
| `engineer` | 49 | 31.2% |
| `atomaton` | 45 | 28.7% |
| `antigravity-engineer` | 2 | 1.3% |
| `antigravity-test` | 2 | 1.3% |
| `architect` | 2 | 1.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,887 | 91 | 79 | 2.3% |
| `read` | 1,964 | 12 | 12 | 0.6% |
| `grep` | 981 | 5 | 0 | 0.5% |
| `edit` | 879 | 42 | 0 | 4.8% |
| `fetch` | 283 | 29 | 0 | 10.2% |
| `get_check_runs` | 162 | 5 | 0 | 3.1% |
| `get_pr` | 150 | 0 | 2 | 0% |
| `get_issue_comments` | 143 | 0 | 0 | 0% |
| `get_issue` | 115 | 0 | 0 | 0% |
| `commit_and_push` | 113 | 8 | 0 | 7.1% |
| `check_merge_readiness` | 112 | 0 | 0 | 0% |
| `load_skill` | 95 | 0 | 0 | 0% |
| `list` | 92 | 1 | 0 | 1.1% |
| `get_branch` | 80 | 0 | 0 | 0% |
| `get_pr_diff` | 78 | 4 | 0 | 5.1% |
| `create_pr` | 76 | 8 | 0 | 10.5% |
| `glob` | 70 | 0 | 0 | 0% |
| `get_pr_reviews` | 68 | 0 | 0 | 0% |
| `list_pr_review_comments` | 47 | 0 | 0 | 0% |
| `request_close_issue` | 47 | 4 | 0 | 8.5% |
| `write` | 38 | 0 | 0 | 0% |
| `merge_pr` | 37 | 0 | 0 | 0% |
| `update_pr` | 35 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_issues` | 23 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `merge_base_into_branch` | 7 | 1 | 0 | 14.3% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,371 | 61% |
| `search` | 563 | 14.5% |
| `edit` | 485 | 12.5% |
| `open` | 268 | 6.9% |
| `verify` | 200 | 5.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 79 | 83.2% |
| `web-search` | 9 | 9.5% |
| `environment` | 2 | 2.1% |
| `pipeline-setup` | 2 | 2.1% |
| `writing/japanese` | 2 | 2.1% |
| `delivery/pipeline-setup` | 1 | 1.1% |

## Last year

157 sessions.

**Ran to an end without a report:** 39 of 152 sessions whose last run the core recorded as `completed` — 25.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**304,785,672 tokens** over 166 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,010,189 | 4,371,896 | 18,554,626 | 25,491,973 | 304,785,672 |
| messages per session | 93 | 244 | 544 | 632 | 19,204 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 57 | 36.3% |
| `engineer` | 49 | 31.2% |
| `atomaton` | 45 | 28.7% |
| `antigravity-engineer` | 2 | 1.3% |
| `antigravity-test` | 2 | 1.3% |
| `architect` | 2 | 1.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,887 | 91 | 79 | 2.3% |
| `read` | 1,964 | 12 | 12 | 0.6% |
| `grep` | 981 | 5 | 0 | 0.5% |
| `edit` | 879 | 42 | 0 | 4.8% |
| `fetch` | 283 | 29 | 0 | 10.2% |
| `get_check_runs` | 162 | 5 | 0 | 3.1% |
| `get_pr` | 150 | 0 | 2 | 0% |
| `get_issue_comments` | 143 | 0 | 0 | 0% |
| `get_issue` | 115 | 0 | 0 | 0% |
| `commit_and_push` | 113 | 8 | 0 | 7.1% |
| `check_merge_readiness` | 112 | 0 | 0 | 0% |
| `load_skill` | 95 | 0 | 0 | 0% |
| `list` | 92 | 1 | 0 | 1.1% |
| `get_branch` | 80 | 0 | 0 | 0% |
| `get_pr_diff` | 78 | 4 | 0 | 5.1% |
| `create_pr` | 76 | 8 | 0 | 10.5% |
| `glob` | 70 | 0 | 0 | 0% |
| `get_pr_reviews` | 68 | 0 | 0 | 0% |
| `list_pr_review_comments` | 47 | 0 | 0 | 0% |
| `request_close_issue` | 47 | 4 | 0 | 8.5% |
| `write` | 38 | 0 | 0 | 0% |
| `merge_pr` | 37 | 0 | 0 | 0% |
| `update_pr` | 35 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_issues` | 23 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `merge_base_into_branch` | 7 | 1 | 0 | 14.3% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,371 | 61% |
| `search` | 563 | 14.5% |
| `edit` | 485 | 12.5% |
| `open` | 268 | 6.9% |
| `verify` | 200 | 5.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 79 | 83.2% |
| `web-search` | 9 | 9.5% |
| `environment` | 2 | 2.1% |
| `pipeline-setup` | 2 | 2.1% |
| `writing/japanese` | 2 | 2.1% |
| `delivery/pipeline-setup` | 1 | 1.1% |

## All time

166 sessions.

**Ran to an end without a report:** 39 of 152 sessions whose last run the core recorded as `completed` — 25.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 9 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**304,785,672 tokens** over 166 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,010,189 | 4,371,896 | 18,554,626 | 25,491,973 | 304,785,672 |
| messages per session | 89 | 241 | 544 | 632 | 19,233 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 57 | 34.3% |
| `reviewer` | 57 | 34.3% |
| `atomaton` | 46 | 27.7% |
| `antigravity-engineer` | 2 | 1.2% |
| `antigravity-test` | 2 | 1.2% |
| `architect` | 2 | 1.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,887 | 91 | 79 | 2.3% |
| `read` | 1,964 | 12 | 12 | 0.6% |
| `grep` | 981 | 5 | 0 | 0.5% |
| `edit` | 879 | 42 | 0 | 4.8% |
| `fetch` | 283 | 29 | 0 | 10.2% |
| `get_check_runs` | 162 | 5 | 0 | 3.1% |
| `get_pr` | 150 | 0 | 2 | 0% |
| `get_issue_comments` | 143 | 0 | 0 | 0% |
| `get_issue` | 115 | 0 | 0 | 0% |
| `commit_and_push` | 113 | 8 | 0 | 7.1% |
| `check_merge_readiness` | 112 | 0 | 0 | 0% |
| `load_skill` | 95 | 0 | 0 | 0% |
| `list` | 92 | 1 | 0 | 1.1% |
| `get_branch` | 80 | 0 | 0 | 0% |
| `get_pr_diff` | 78 | 4 | 0 | 5.1% |
| `create_pr` | 76 | 8 | 0 | 10.5% |
| `glob` | 70 | 0 | 0 | 0% |
| `get_pr_reviews` | 68 | 0 | 0 | 0% |
| `list_pr_review_comments` | 47 | 0 | 0 | 0% |
| `request_close_issue` | 47 | 4 | 0 | 8.5% |
| `write` | 38 | 0 | 0 | 0% |
| `merge_pr` | 37 | 0 | 0 | 0% |
| `update_pr` | 35 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_issues` | 23 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
| `create_root_issue` | 14 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 11 | 0 | 0 | 0% |
| `sync_branch` | 10 | 4 | 0 | 40% |
| `merge_base_into_branch` | 7 | 1 | 0 | 14.3% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,371 | 61% |
| `search` | 563 | 14.5% |
| `edit` | 485 | 12.5% |
| `open` | 268 | 6.9% |
| `verify` | 200 | 5.1% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 79 | 83.2% |
| `web-search` | 9 | 9.5% |
| `environment` | 2 | 2.1% |
| `pipeline-setup` | 2 | 2.1% |
| `writing/japanese` | 2 | 2.1% |
| `delivery/pipeline-setup` | 1 | 1.1% |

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
