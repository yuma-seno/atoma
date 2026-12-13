# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 194 | 3.6% | 126 | 1,714 | 13 | 9.5 |
| Last 30 days | 253 | 5.1% | 121 | 1,714 | 13 | 9.5 |
| Last year | 253 | 5.1% | 121 | 1,714 | 13 | 9.5 |
| All time | 253 | 5.1% | 121 | 1,714 | 13 | 9.5 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 240 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

87 sessions.

**Ran to an end without a report:** 26 of 84 sessions whose last run the core recorded as `completed` — 31%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**170,329,470 tokens** over 80 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.3% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,281,928 | 5,382,247 | 18,554,626 | 18,554,626 | 170,329,470 |
| messages per session | 98 | 245 | 632 | 632 | 10,892 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 28 | 32.2% |
| `atomaton` | 27 | 31% |
| `engineer` | 26 | 29.9% |
| `antigravity-engineer` | 2 | 2.3% |
| `antigravity-test` | 2 | 2.3% |
| `architect` | 2 | 2.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,170 | 47 | 57 | 2.2% |
| `read` | 1,138 | 10 | 9 | 0.9% |
| `grep` | 595 | 2 | 0 | 0.3% |
| `edit` | 584 | 33 | 0 | 5.7% |
| `fetch` | 143 | 11 | 0 | 7.7% |
| `get_issue_comments` | 99 | 0 | 0 | 0% |
| `get_check_runs` | 84 | 4 | 0 | 4.8% |
| `get_pr` | 70 | 0 | 0 | 0% |
| `get_issue` | 69 | 0 | 0 | 0% |
| `commit_and_push` | 54 | 4 | 0 | 7.4% |
| `load_skill` | 54 | 0 | 0 | 0% |
| `get_branch` | 53 | 0 | 0 | 0% |
| `list` | 47 | 0 | 0 | 0% |
| `check_merge_readiness` | 44 | 0 | 0 | 0% |
| `create_pr` | 42 | 5 | 0 | 11.9% |
| `get_pr_diff` | 38 | 0 | 0 | 0% |
| `get_pr_reviews` | 36 | 0 | 0 | 0% |
| `glob` | 29 | 0 | 0 | 0% |
| `list_pr_review_comments` | 23 | 0 | 0 | 0% |
| `request_close_issue` | 22 | 1 | 0 | 4.5% |
| `search_issues` | 21 | 0 | 1 | 0% |
| `merge_pr` | 20 | 0 | 0 | 0% |
| `create_sub_issue` | 19 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `write` | 18 | 0 | 0 | 0% |
| `launch_sub_agent` | 16 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `list_prs` | 11 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `create_root_issue` | 8 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 1 | 0 | 20% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `sync_branch` | 4 | 2 | 0 | 50% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,289 | 59.4% |
| `search` | 351 | 16.2% |
| `edit` | 289 | 13.3% |
| `verify` | 142 | 6.5% |
| `open` | 99 | 4.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 46 | 85.2% |
| `web-search` | 7 | 13% |
| `pipeline-setup` | 1 | 1.9% |

## Last 30 days

121 sessions.

**Ran to an end without a report:** 33 of 117 sessions whose last run the core recorded as `completed` — 28.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**195,406,637 tokens** over 111 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,257,681 | 11,157,973 | 18,554,626 | 195,406,637 |
| messages per session | 80 | 229 | 519 | 632 | 13,781 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 43 | 35.5% |
| `atomaton` | 36 | 29.8% |
| `engineer` | 36 | 29.8% |
| `antigravity-engineer` | 2 | 1.7% |
| `antigravity-test` | 2 | 1.7% |
| `architect` | 2 | 1.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,791 | 61 | 66 | 2.2% |
| `read` | 1,453 | 12 | 9 | 0.8% |
| `grep` | 769 | 3 | 0 | 0.4% |
| `edit` | 670 | 34 | 0 | 5.1% |
| `fetch` | 190 | 12 | 0 | 6.3% |
| `get_issue_comments` | 113 | 0 | 0 | 0% |
| `get_check_runs` | 110 | 4 | 0 | 3.6% |
| `get_pr` | 102 | 0 | 0 | 0% |
| `get_issue` | 78 | 0 | 0 | 0% |
| `list` | 76 | 1 | 0 | 1.3% |
| `load_skill` | 74 | 0 | 0 | 0% |
| `commit_and_push` | 73 | 6 | 0 | 8.2% |
| `check_merge_readiness` | 65 | 0 | 0 | 0% |
| `get_branch` | 58 | 0 | 0 | 0% |
| `glob` | 58 | 0 | 0 | 0% |
| `create_pr` | 56 | 8 | 0 | 14.3% |
| `get_pr_diff` | 54 | 4 | 0 | 7.4% |
| `get_pr_reviews` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 36 | 0 | 0 | 0% |
| `request_close_issue` | 32 | 1 | 0 | 3.1% |
| `search_code` | 28 | 0 | 0 | 0% |
| `write` | 26 | 0 | 0 | 0% |
| `merge_pr` | 24 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `create_sub_issue` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 16 | 0 | 0 | 0% |
| `update_pr` | 15 | 0 | 0 | 0% |
| `list_prs` | 14 | 0 | 0 | 0% |
| `create_root_issue` | 13 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `search_remote_code` | 6 | 2 | 0 | 33.3% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,680 | 60.2% |
| `search` | 427 | 15.3% |
| `edit` | 337 | 12.1% |
| `open` | 186 | 6.7% |
| `verify` | 161 | 5.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 61 | 82.4% |
| `web-search` | 7 | 9.5% |
| `environment` | 2 | 2.7% |
| `writing/japanese` | 2 | 2.7% |
| `delivery/pipeline-setup` | 1 | 1.4% |
| `pipeline-setup` | 1 | 1.4% |

## Last year

121 sessions.

**Ran to an end without a report:** 33 of 117 sessions whose last run the core recorded as `completed` — 28.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**195,406,637 tokens** over 111 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,257,681 | 11,157,973 | 18,554,626 | 195,406,637 |
| messages per session | 80 | 229 | 519 | 632 | 13,781 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 43 | 35.5% |
| `atomaton` | 36 | 29.8% |
| `engineer` | 36 | 29.8% |
| `antigravity-engineer` | 2 | 1.7% |
| `antigravity-test` | 2 | 1.7% |
| `architect` | 2 | 1.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,791 | 61 | 66 | 2.2% |
| `read` | 1,453 | 12 | 9 | 0.8% |
| `grep` | 769 | 3 | 0 | 0.4% |
| `edit` | 670 | 34 | 0 | 5.1% |
| `fetch` | 190 | 12 | 0 | 6.3% |
| `get_issue_comments` | 113 | 0 | 0 | 0% |
| `get_check_runs` | 110 | 4 | 0 | 3.6% |
| `get_pr` | 102 | 0 | 0 | 0% |
| `get_issue` | 78 | 0 | 0 | 0% |
| `list` | 76 | 1 | 0 | 1.3% |
| `load_skill` | 74 | 0 | 0 | 0% |
| `commit_and_push` | 73 | 6 | 0 | 8.2% |
| `check_merge_readiness` | 65 | 0 | 0 | 0% |
| `get_branch` | 58 | 0 | 0 | 0% |
| `glob` | 58 | 0 | 0 | 0% |
| `create_pr` | 56 | 8 | 0 | 14.3% |
| `get_pr_diff` | 54 | 4 | 0 | 7.4% |
| `get_pr_reviews` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 36 | 0 | 0 | 0% |
| `request_close_issue` | 32 | 1 | 0 | 3.1% |
| `search_code` | 28 | 0 | 0 | 0% |
| `write` | 26 | 0 | 0 | 0% |
| `merge_pr` | 24 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `create_sub_issue` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 16 | 0 | 0 | 0% |
| `update_pr` | 15 | 0 | 0 | 0% |
| `list_prs` | 14 | 0 | 0 | 0% |
| `create_root_issue` | 13 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `search_remote_code` | 6 | 2 | 0 | 33.3% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,680 | 60.2% |
| `search` | 427 | 15.3% |
| `edit` | 337 | 12.1% |
| `open` | 186 | 6.7% |
| `verify` | 161 | 5.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 61 | 82.4% |
| `web-search` | 7 | 9.5% |
| `environment` | 2 | 2.7% |
| `writing/japanese` | 2 | 2.7% |
| `delivery/pipeline-setup` | 1 | 1.4% |
| `pipeline-setup` | 1 | 1.4% |

## All time

127 sessions.

**Ran to an end without a report:** 33 of 117 sessions whose last run the core recorded as `completed` — 28.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 6 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**195,406,637 tokens** over 111 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,257,681 | 11,157,973 | 18,554,626 | 195,406,637 |
| messages per session | 79 | 229 | 519 | 632 | 13,801 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 43 | 33.9% |
| `engineer` | 42 | 33.1% |
| `atomaton` | 36 | 28.3% |
| `antigravity-engineer` | 2 | 1.6% |
| `antigravity-test` | 2 | 1.6% |
| `architect` | 2 | 1.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,791 | 61 | 66 | 2.2% |
| `read` | 1,453 | 12 | 9 | 0.8% |
| `grep` | 769 | 3 | 0 | 0.4% |
| `edit` | 670 | 34 | 0 | 5.1% |
| `fetch` | 190 | 12 | 0 | 6.3% |
| `get_issue_comments` | 113 | 0 | 0 | 0% |
| `get_check_runs` | 110 | 4 | 0 | 3.6% |
| `get_pr` | 102 | 0 | 0 | 0% |
| `get_issue` | 78 | 0 | 0 | 0% |
| `list` | 76 | 1 | 0 | 1.3% |
| `load_skill` | 74 | 0 | 0 | 0% |
| `commit_and_push` | 73 | 6 | 0 | 8.2% |
| `check_merge_readiness` | 65 | 0 | 0 | 0% |
| `get_branch` | 58 | 0 | 0 | 0% |
| `glob` | 58 | 0 | 0 | 0% |
| `create_pr` | 56 | 8 | 0 | 14.3% |
| `get_pr_diff` | 54 | 4 | 0 | 7.4% |
| `get_pr_reviews` | 52 | 0 | 0 | 0% |
| `list_pr_review_comments` | 36 | 0 | 0 | 0% |
| `request_close_issue` | 32 | 1 | 0 | 3.1% |
| `search_code` | 28 | 0 | 0 | 0% |
| `write` | 26 | 0 | 0 | 0% |
| `merge_pr` | 24 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `create_sub_issue` | 19 | 0 | 0 | 0% |
| `launch_sub_agent` | 16 | 0 | 0 | 0% |
| `update_pr` | 15 | 0 | 0 | 0% |
| `list_prs` | 14 | 0 | 0 | 0% |
| `create_root_issue` | 13 | 0 | 0 | 0% |
| `delegate` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `search_remote_code` | 6 | 2 | 0 | 33.3% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 4 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,680 | 60.2% |
| `search` | 427 | 15.3% |
| `edit` | 337 | 12.1% |
| `open` | 186 | 6.7% |
| `verify` | 161 | 5.8% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 61 | 82.4% |
| `web-search` | 7 | 9.5% |
| `environment` | 2 | 2.7% |
| `writing/japanese` | 2 | 2.7% |
| `delivery/pipeline-setup` | 1 | 1.4% |
| `pipeline-setup` | 1 | 1.4% |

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
