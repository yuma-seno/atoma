# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-14.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 281 | 3.2% | 116 | 1,714 | 13 | 8.9 |
| Last 30 days | 341 | 4.4% | 116 | 1,714 | 13 | 9.0 |
| Last year | 341 | 4.4% | 116 | 1,714 | 13 | 9.0 |
| All time | 341 | 4.4% | 116 | 1,714 | 13 | 9.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 326 |
| `failed` | 13 |
| `stopped` | 2 |

## Last 7 days

120 sessions.

**Ran to an end without a report:** 31 of 116 sessions whose last run the core recorded as `completed` — 26.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**274,287,378 tokens** over 128 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,183,116 | 4,692,737 | 18,554,626 | 25,491,973 | 274,287,378 |
| messages per session | 106 | 255 | 544 | 632 | 15,778 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 40 | 33.3% |
| `engineer` | 38 | 31.7% |
| `atomaton` | 36 | 30% |
| `antigravity-engineer` | 2 | 1.7% |
| `antigravity-test` | 2 | 1.7% |
| `architect` | 2 | 1.7% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,199 | 70 | 70 | 2.2% |
| `read` | 1,615 | 10 | 12 | 0.6% |
| `edit` | 792 | 41 | 0 | 5.2% |
| `grep` | 779 | 4 | 0 | 0.5% |
| `fetch` | 231 | 27 | 0 | 11.7% |
| `get_check_runs` | 126 | 5 | 0 | 4% |
| `get_issue_comments` | 124 | 0 | 0 | 0% |
| `get_pr` | 111 | 0 | 2 | 0% |
| `get_issue` | 100 | 0 | 0 | 0% |
| `commit_and_push` | 86 | 6 | 0 | 7% |
| `check_merge_readiness` | 81 | 0 | 0 | 0% |
| `get_branch` | 74 | 0 | 0 | 0% |
| `load_skill` | 74 | 0 | 0 | 0% |
| `list` | 62 | 0 | 0 | 0% |
| `create_pr` | 58 | 5 | 0 | 8.6% |
| `get_pr_diff` | 58 | 0 | 0 | 0% |
| `get_pr_reviews` | 50 | 0 | 0 | 0% |
| `request_close_issue` | 36 | 4 | 0 | 11.1% |
| `glob` | 34 | 0 | 0 | 0% |
| `list_pr_review_comments` | 33 | 0 | 0 | 0% |
| `merge_pr` | 30 | 0 | 0 | 0% |
| `update_pr` | 30 | 0 | 0 | 0% |
| `write` | 30 | 0 | 0 | 0% |
| `create_sub_issue` | 28 | 1 | 0 | 3.6% |
| `search_code` | 22 | 0 | 0 | 0% |
| `search_issues` | 22 | 0 | 1 | 0% |
| `launch_sub_agent` | 18 | 0 | 0 | 0% |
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
| `other` | 1,931 | 60.4% |
| `search` | 486 | 15.2% |
| `edit` | 420 | 13.1% |
| `open` | 181 | 5.7% |
| `verify` | 181 | 5.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 63 | 85.1% |
| `web-search` | 9 | 12.2% |
| `pipeline-setup` | 2 | 2.7% |

## Last 30 days

155 sessions.

**Ran to an end without a report:** 38 of 150 sessions whose last run the core recorded as `completed` — 25.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**300,821,855 tokens** over 160 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.1% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,512,469 | 18,554,626 | 25,491,973 | 300,821,855 |
| messages per session | 90 | 244 | 544 | 632 | 18,747 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 56 | 36.1% |
| `engineer` | 48 | 31% |
| `atomaton` | 45 | 29% |
| `antigravity-engineer` | 2 | 1.3% |
| `antigravity-test` | 2 | 1.3% |
| `architect` | 2 | 1.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,820 | 84 | 79 | 2.2% |
| `read` | 1,946 | 12 | 12 | 0.6% |
| `grep` | 970 | 5 | 0 | 0.5% |
| `edit` | 878 | 42 | 0 | 4.8% |
| `fetch` | 278 | 28 | 0 | 10.1% |
| `get_check_runs` | 153 | 5 | 0 | 3.3% |
| `get_pr` | 144 | 0 | 2 | 0% |
| `get_issue_comments` | 139 | 0 | 0 | 0% |
| `get_issue` | 109 | 0 | 0 | 0% |
| `commit_and_push` | 105 | 8 | 0 | 7.6% |
| `check_merge_readiness` | 103 | 0 | 0 | 0% |
| `load_skill` | 95 | 0 | 0 | 0% |
| `list` | 92 | 1 | 0 | 1.1% |
| `get_branch` | 80 | 0 | 0 | 0% |
| `get_pr_diff` | 75 | 4 | 0 | 5.3% |
| `create_pr` | 72 | 8 | 0 | 11.1% |
| `glob` | 68 | 0 | 0 | 0% |
| `get_pr_reviews` | 67 | 0 | 0 | 0% |
| `list_pr_review_comments` | 47 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 4 | 0 | 8.7% |
| `write` | 38 | 0 | 0 | 0% |
| `merge_pr` | 34 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `update_pr` | 31 | 0 | 0 | 0% |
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
| `other` | 2,322 | 60.8% |
| `search` | 562 | 14.7% |
| `edit` | 468 | 12.3% |
| `open` | 268 | 7% |
| `verify` | 200 | 5.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 79 | 83.2% |
| `web-search` | 9 | 9.5% |
| `environment` | 2 | 2.1% |
| `pipeline-setup` | 2 | 2.1% |
| `writing/japanese` | 2 | 2.1% |
| `delivery/pipeline-setup` | 1 | 1.1% |

## Last year

155 sessions.

**Ran to an end without a report:** 38 of 150 sessions whose last run the core recorded as `completed` — 25.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**300,821,855 tokens** over 160 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.1% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,512,469 | 18,554,626 | 25,491,973 | 300,821,855 |
| messages per session | 90 | 244 | 544 | 632 | 18,747 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 56 | 36.1% |
| `engineer` | 48 | 31% |
| `atomaton` | 45 | 29% |
| `antigravity-engineer` | 2 | 1.3% |
| `antigravity-test` | 2 | 1.3% |
| `architect` | 2 | 1.3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,820 | 84 | 79 | 2.2% |
| `read` | 1,946 | 12 | 12 | 0.6% |
| `grep` | 970 | 5 | 0 | 0.5% |
| `edit` | 878 | 42 | 0 | 4.8% |
| `fetch` | 278 | 28 | 0 | 10.1% |
| `get_check_runs` | 153 | 5 | 0 | 3.3% |
| `get_pr` | 144 | 0 | 2 | 0% |
| `get_issue_comments` | 139 | 0 | 0 | 0% |
| `get_issue` | 109 | 0 | 0 | 0% |
| `commit_and_push` | 105 | 8 | 0 | 7.6% |
| `check_merge_readiness` | 103 | 0 | 0 | 0% |
| `load_skill` | 95 | 0 | 0 | 0% |
| `list` | 92 | 1 | 0 | 1.1% |
| `get_branch` | 80 | 0 | 0 | 0% |
| `get_pr_diff` | 75 | 4 | 0 | 5.3% |
| `create_pr` | 72 | 8 | 0 | 11.1% |
| `glob` | 68 | 0 | 0 | 0% |
| `get_pr_reviews` | 67 | 0 | 0 | 0% |
| `list_pr_review_comments` | 47 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 4 | 0 | 8.7% |
| `write` | 38 | 0 | 0 | 0% |
| `merge_pr` | 34 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `update_pr` | 31 | 0 | 0 | 0% |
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
| `other` | 2,322 | 60.8% |
| `search` | 562 | 14.7% |
| `edit` | 468 | 12.3% |
| `open` | 268 | 7% |
| `verify` | 200 | 5.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 79 | 83.2% |
| `web-search` | 9 | 9.5% |
| `environment` | 2 | 2.1% |
| `pipeline-setup` | 2 | 2.1% |
| `writing/japanese` | 2 | 2.1% |
| `delivery/pipeline-setup` | 1 | 1.1% |

## All time

164 sessions.

**Ran to an end without a report:** 38 of 150 sessions whose last run the core recorded as `completed` — 25.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 9 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**300,821,855 tokens** over 160 runs that reported them, **99.1% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.1% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,049,909 | 4,512,469 | 18,554,626 | 25,491,973 | 300,821,855 |
| messages per session | 87 | 241 | 544 | 632 | 18,776 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 56 | 34.1% |
| `reviewer` | 56 | 34.1% |
| `atomaton` | 46 | 28% |
| `antigravity-engineer` | 2 | 1.2% |
| `antigravity-test` | 2 | 1.2% |
| `architect` | 2 | 1.2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,820 | 84 | 79 | 2.2% |
| `read` | 1,946 | 12 | 12 | 0.6% |
| `grep` | 970 | 5 | 0 | 0.5% |
| `edit` | 878 | 42 | 0 | 4.8% |
| `fetch` | 278 | 28 | 0 | 10.1% |
| `get_check_runs` | 153 | 5 | 0 | 3.3% |
| `get_pr` | 144 | 0 | 2 | 0% |
| `get_issue_comments` | 139 | 0 | 0 | 0% |
| `get_issue` | 109 | 0 | 0 | 0% |
| `commit_and_push` | 105 | 8 | 0 | 7.6% |
| `check_merge_readiness` | 103 | 0 | 0 | 0% |
| `load_skill` | 95 | 0 | 0 | 0% |
| `list` | 92 | 1 | 0 | 1.1% |
| `get_branch` | 80 | 0 | 0 | 0% |
| `get_pr_diff` | 75 | 4 | 0 | 5.3% |
| `create_pr` | 72 | 8 | 0 | 11.1% |
| `glob` | 68 | 0 | 0 | 0% |
| `get_pr_reviews` | 67 | 0 | 0 | 0% |
| `list_pr_review_comments` | 47 | 0 | 0 | 0% |
| `request_close_issue` | 46 | 4 | 0 | 8.7% |
| `write` | 38 | 0 | 0 | 0% |
| `merge_pr` | 34 | 0 | 0 | 0% |
| `search_code` | 32 | 0 | 0 | 0% |
| `update_pr` | 31 | 0 | 0 | 0% |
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
| `other` | 2,322 | 60.8% |
| `search` | 562 | 14.7% |
| `edit` | 468 | 12.3% |
| `open` | 268 | 7% |
| `verify` | 200 | 5.2% |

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
