# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 183 | 3.8% | 129 | 1,714 | 14 | 9.4 |
| Last 30 days | 241 | 5.4% | 122 | 1,714 | 13 | 9.4 |
| Last year | 241 | 5.4% | 122 | 1,714 | 13 | 9.4 |
| All time | 241 | 5.4% | 122 | 1,714 | 13 | 9.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 228 |
| `failed` | 11 |
| `stopped` | 2 |

## Last 7 days

81 sessions.

**Ran to an end without a report:** 23 of 78 sessions whose last run the core recorded as `completed` — 29.5%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**165,031,600 tokens** over 76 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.6% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,292,462 | 5,382,247 | 18,554,626 | 18,554,626 | 165,031,600 |
| messages per session | 98 | 245 | 632 | 632 | 10,335 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 27 | 33.3% |
| `atomaton` | 25 | 30.9% |
| `engineer` | 24 | 29.6% |
| `antigravity-engineer` | 2 | 2.5% |
| `antigravity-test` | 2 | 2.5% |
| `architect` | 1 | 1.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,057 | 46 | 49 | 2.2% |
| `read` | 1,093 | 8 | 8 | 0.7% |
| `grep` | 570 | 2 | 0 | 0.4% |
| `edit` | 548 | 31 | 0 | 5.7% |
| `fetch` | 128 | 9 | 0 | 7% |
| `get_issue_comments` | 96 | 0 | 0 | 0% |
| `get_check_runs` | 85 | 4 | 0 | 4.7% |
| `get_pr` | 68 | 0 | 0 | 0% |
| `get_issue` | 65 | 0 | 0 | 0% |
| `commit_and_push` | 53 | 4 | 0 | 7.5% |
| `get_branch` | 52 | 0 | 0 | 0% |
| `load_skill` | 49 | 0 | 0 | 0% |
| `check_merge_readiness` | 44 | 0 | 0 | 0% |
| `list` | 44 | 0 | 0 | 0% |
| `create_pr` | 38 | 4 | 0 | 10.5% |
| `get_pr_diff` | 37 | 0 | 0 | 0% |
| `get_pr_reviews` | 35 | 0 | 0 | 0% |
| `glob` | 26 | 0 | 0 | 0% |
| `list_pr_review_comments` | 22 | 0 | 0 | 0% |
| `request_close_issue` | 21 | 1 | 0 | 4.8% |
| `merge_pr` | 19 | 0 | 0 | 0% |
| `search_issues` | 19 | 0 | 1 | 0% |
| `create_sub_issue` | 15 | 0 | 0 | 0% |
| `write` | 15 | 0 | 0 | 0% |
| `launch_sub_agent` | 14 | 0 | 0 | 0% |
| `search_code` | 14 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `list_prs` | 10 | 0 | 0 | 0% |
| `delegate` | 9 | 0 | 0 | 0% |
| `create_root_issue` | 7 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 1 | 0 | 20% |
| `sync_branch` | 4 | 2 | 0 | 50% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 3 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,199 | 58.3% |
| `search` | 336 | 16.3% |
| `edit` | 281 | 13.7% |
| `verify` | 146 | 7.1% |
| `open` | 95 | 4.6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 42 | 85.7% |
| `web-search` | 6 | 12.2% |
| `pipeline-setup` | 1 | 2% |

## Last 30 days

114 sessions.

**Ran to an end without a report:** 30 of 110 sessions whose last run the core recorded as `completed` — 27.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**189,367,166 tokens** over 106 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,111,215 | 4,257,681 | 11,157,973 | 18,554,626 | 189,367,166 |
| messages per session | 88 | 240 | 519 | 632 | 13,181 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 42 | 36.8% |
| `engineer` | 34 | 29.8% |
| `atomaton` | 33 | 28.9% |
| `antigravity-engineer` | 2 | 1.8% |
| `antigravity-test` | 2 | 1.8% |
| `architect` | 1 | 0.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,669 | 60 | 58 | 2.2% |
| `read` | 1,405 | 10 | 8 | 0.7% |
| `grep` | 744 | 3 | 0 | 0.4% |
| `edit` | 633 | 32 | 0 | 5.1% |
| `fetch` | 175 | 10 | 0 | 5.7% |
| `get_issue_comments` | 110 | 0 | 0 | 0% |
| `get_check_runs` | 109 | 4 | 0 | 3.7% |
| `get_pr` | 100 | 0 | 0 | 0% |
| `get_issue` | 74 | 0 | 0 | 0% |
| `list` | 73 | 1 | 0 | 1.4% |
| `commit_and_push` | 71 | 6 | 0 | 8.5% |
| `load_skill` | 68 | 0 | 0 | 0% |
| `check_merge_readiness` | 64 | 0 | 0 | 0% |
| `get_branch` | 57 | 0 | 0 | 0% |
| `glob` | 55 | 0 | 0 | 0% |
| `get_pr_diff` | 53 | 4 | 0 | 7.5% |
| `create_pr` | 52 | 7 | 0 | 13.5% |
| `get_pr_reviews` | 51 | 0 | 0 | 0% |
| `list_pr_review_comments` | 35 | 0 | 0 | 0% |
| `request_close_issue` | 31 | 1 | 0 | 3.2% |
| `search_code` | 24 | 0 | 0 | 0% |
| `merge_pr` | 23 | 0 | 0 | 0% |
| `write` | 23 | 0 | 0 | 0% |
| `search_issues` | 20 | 0 | 1 | 0% |
| `create_sub_issue` | 15 | 0 | 0 | 0% |
| `update_pr` | 15 | 0 | 0 | 0% |
| `launch_sub_agent` | 14 | 0 | 0 | 0% |
| `list_prs` | 13 | 0 | 0 | 0% |
| `create_root_issue` | 12 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `delegate` | 9 | 0 | 0 | 0% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `search_remote_code` | 6 | 2 | 0 | 33.3% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,587 | 59.5% |
| `search` | 411 | 15.4% |
| `edit` | 329 | 12.3% |
| `open` | 181 | 6.8% |
| `verify` | 161 | 6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 56 | 82.4% |
| `web-search` | 6 | 8.8% |
| `environment` | 2 | 2.9% |
| `writing/japanese` | 2 | 2.9% |
| `delivery/pipeline-setup` | 1 | 1.5% |
| `pipeline-setup` | 1 | 1.5% |

## Last year

114 sessions.

**Ran to an end without a report:** 30 of 110 sessions whose last run the core recorded as `completed` — 27.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**189,367,166 tokens** over 106 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,111,215 | 4,257,681 | 11,157,973 | 18,554,626 | 189,367,166 |
| messages per session | 88 | 240 | 519 | 632 | 13,181 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 42 | 36.8% |
| `engineer` | 34 | 29.8% |
| `atomaton` | 33 | 28.9% |
| `antigravity-engineer` | 2 | 1.8% |
| `antigravity-test` | 2 | 1.8% |
| `architect` | 1 | 0.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,669 | 60 | 58 | 2.2% |
| `read` | 1,405 | 10 | 8 | 0.7% |
| `grep` | 744 | 3 | 0 | 0.4% |
| `edit` | 633 | 32 | 0 | 5.1% |
| `fetch` | 175 | 10 | 0 | 5.7% |
| `get_issue_comments` | 110 | 0 | 0 | 0% |
| `get_check_runs` | 109 | 4 | 0 | 3.7% |
| `get_pr` | 100 | 0 | 0 | 0% |
| `get_issue` | 74 | 0 | 0 | 0% |
| `list` | 73 | 1 | 0 | 1.4% |
| `commit_and_push` | 71 | 6 | 0 | 8.5% |
| `load_skill` | 68 | 0 | 0 | 0% |
| `check_merge_readiness` | 64 | 0 | 0 | 0% |
| `get_branch` | 57 | 0 | 0 | 0% |
| `glob` | 55 | 0 | 0 | 0% |
| `get_pr_diff` | 53 | 4 | 0 | 7.5% |
| `create_pr` | 52 | 7 | 0 | 13.5% |
| `get_pr_reviews` | 51 | 0 | 0 | 0% |
| `list_pr_review_comments` | 35 | 0 | 0 | 0% |
| `request_close_issue` | 31 | 1 | 0 | 3.2% |
| `search_code` | 24 | 0 | 0 | 0% |
| `merge_pr` | 23 | 0 | 0 | 0% |
| `write` | 23 | 0 | 0 | 0% |
| `search_issues` | 20 | 0 | 1 | 0% |
| `create_sub_issue` | 15 | 0 | 0 | 0% |
| `update_pr` | 15 | 0 | 0 | 0% |
| `launch_sub_agent` | 14 | 0 | 0 | 0% |
| `list_prs` | 13 | 0 | 0 | 0% |
| `create_root_issue` | 12 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `delegate` | 9 | 0 | 0 | 0% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `search_remote_code` | 6 | 2 | 0 | 33.3% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,587 | 59.5% |
| `search` | 411 | 15.4% |
| `edit` | 329 | 12.3% |
| `open` | 181 | 6.8% |
| `verify` | 161 | 6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 56 | 82.4% |
| `web-search` | 6 | 8.8% |
| `environment` | 2 | 2.9% |
| `writing/japanese` | 2 | 2.9% |
| `delivery/pipeline-setup` | 1 | 1.5% |
| `pipeline-setup` | 1 | 1.5% |

## All time

119 sessions.

**Ran to an end without a report:** 30 of 110 sessions whose last run the core recorded as `completed` — 27.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 5 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**189,367,166 tokens** over 106 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,111,215 | 4,257,681 | 11,157,973 | 18,554,626 | 189,367,166 |
| messages per session | 80 | 240 | 519 | 632 | 13,198 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 42 | 35.3% |
| `engineer` | 39 | 32.8% |
| `atomaton` | 33 | 27.7% |
| `antigravity-engineer` | 2 | 1.7% |
| `antigravity-test` | 2 | 1.7% |
| `architect` | 1 | 0.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,669 | 60 | 58 | 2.2% |
| `read` | 1,405 | 10 | 8 | 0.7% |
| `grep` | 744 | 3 | 0 | 0.4% |
| `edit` | 633 | 32 | 0 | 5.1% |
| `fetch` | 175 | 10 | 0 | 5.7% |
| `get_issue_comments` | 110 | 0 | 0 | 0% |
| `get_check_runs` | 109 | 4 | 0 | 3.7% |
| `get_pr` | 100 | 0 | 0 | 0% |
| `get_issue` | 74 | 0 | 0 | 0% |
| `list` | 73 | 1 | 0 | 1.4% |
| `commit_and_push` | 71 | 6 | 0 | 8.5% |
| `load_skill` | 68 | 0 | 0 | 0% |
| `check_merge_readiness` | 64 | 0 | 0 | 0% |
| `get_branch` | 57 | 0 | 0 | 0% |
| `glob` | 55 | 0 | 0 | 0% |
| `get_pr_diff` | 53 | 4 | 0 | 7.5% |
| `create_pr` | 52 | 7 | 0 | 13.5% |
| `get_pr_reviews` | 51 | 0 | 0 | 0% |
| `list_pr_review_comments` | 35 | 0 | 0 | 0% |
| `request_close_issue` | 31 | 1 | 0 | 3.2% |
| `search_code` | 24 | 0 | 0 | 0% |
| `merge_pr` | 23 | 0 | 0 | 0% |
| `write` | 23 | 0 | 0 | 0% |
| `search_issues` | 20 | 0 | 1 | 0% |
| `create_sub_issue` | 15 | 0 | 0 | 0% |
| `update_pr` | 15 | 0 | 0 | 0% |
| `launch_sub_agent` | 14 | 0 | 0 | 0% |
| `list_prs` | 13 | 0 | 0 | 0% |
| `create_root_issue` | 12 | 0 | 0 | 0% |
| `delegate_readonly` | 10 | 0 | 0 | 0% |
| `delegate` | 9 | 0 | 0 | 0% |
| `sync_branch` | 7 | 2 | 0 | 28.6% |
| `search_remote_code` | 6 | 2 | 0 | 33.3% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,587 | 59.5% |
| `search` | 411 | 15.4% |
| `edit` | 329 | 12.3% |
| `open` | 181 | 6.8% |
| `verify` | 161 | 6% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 56 | 82.4% |
| `web-search` | 6 | 8.8% |
| `environment` | 2 | 2.9% |
| `writing/japanese` | 2 | 2.9% |
| `delivery/pipeline-setup` | 1 | 1.5% |
| `pipeline-setup` | 1 | 1.5% |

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
