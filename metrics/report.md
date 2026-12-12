# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-12.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 147 | 3.4% | 137 | 967 | 18 | 9.4 |
| Last 30 days | 205 | 5.4% | 132 | 1,033 | 14 | 9.4 |
| Last year | 205 | 5.4% | 132 | 1,033 | 14 | 9.4 |
| All time | 205 | 5.4% | 132 | 1,033 | 14 | 9.4 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 194 |
| `failed` | 10 |
| `stopped` | 1 |

## Last 7 days

61 sessions.

**Ran to an end without a report:** 19 of 60 sessions whose last run the core recorded as `completed` — 31.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**124,848,036 tokens** over 59 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.5% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,457,310 | 5,382,247 | 11,157,973 | 11,157,973 | 124,848,036 |
| messages per session | 114 | 245 | 304 | 304 | 7,983 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 23 | 37.7% |
| `reviewer` | 22 | 36.1% |
| `atomaton` | 15 | 24.6% |
| `antigravity-test` | 1 | 1.6% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,495 | 18 | 35 | 1.2% |
| `read` | 892 | 7 | 8 | 0.8% |
| `grep` | 469 | 2 | 0 | 0.4% |
| `edit` | 428 | 12 | 0 | 2.8% |
| `fetch` | 124 | 9 | 0 | 7.3% |
| `get_check_runs` | 76 | 4 | 0 | 5.3% |
| `get_issue_comments` | 58 | 0 | 0 | 0% |
| `get_pr` | 57 | 0 | 0 | 0% |
| `get_branch` | 47 | 0 | 0 | 0% |
| `get_issue` | 47 | 0 | 0 | 0% |
| `commit_and_push` | 45 | 4 | 0 | 8.9% |
| `load_skill` | 43 | 0 | 0 | 0% |
| `check_merge_readiness` | 38 | 0 | 0 | 0% |
| `get_pr_diff` | 33 | 0 | 0 | 0% |
| `create_pr` | 31 | 2 | 0 | 6.5% |
| `get_pr_reviews` | 28 | 0 | 0 | 0% |
| `glob` | 22 | 0 | 0 | 0% |
| `list` | 22 | 0 | 0 | 0% |
| `list_pr_review_comments` | 17 | 0 | 0 | 0% |
| `merge_pr` | 17 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 1 | 0 | 6.3% |
| `write` | 15 | 0 | 0 | 0% |
| `update_pr` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `list_prs` | 9 | 0 | 0 | 0% |
| `search_code` | 8 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `search_issues` | 6 | 0 | 0 | 0% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 4 | 1 | 0 | 25% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |
| `sync_branch` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,087 | 72.7% |
| `edit` | 167 | 11.2% |
| `search` | 131 | 8.8% |
| `verify` | 62 | 4.1% |
| `open` | 48 | 3.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 36 | 83.7% |
| `web-search` | 6 | 14% |
| `pipeline-setup` | 1 | 2.3% |

## Last 30 days

94 sessions.

**Ran to an end without a report:** 26 of 92 sessions whose last run the core recorded as `completed` — 28.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**149,183,602 tokens** over 89 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 4,257,681 | 11,157,973 | 11,157,973 | 149,183,602 |
| messages per session | 90 | 240 | 304 | 304 | 10,829 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 37 | 39.4% |
| `engineer` | 33 | 35.1% |
| `atomaton` | 23 | 24.5% |
| `antigravity-test` | 1 | 1.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,107 | 32 | 44 | 1.5% |
| `read` | 1,204 | 9 | 8 | 0.7% |
| `grep` | 643 | 3 | 0 | 0.5% |
| `edit` | 513 | 13 | 0 | 2.5% |
| `fetch` | 171 | 10 | 0 | 5.8% |
| `get_check_runs` | 100 | 4 | 0 | 4% |
| `get_pr` | 89 | 0 | 0 | 0% |
| `get_issue_comments` | 72 | 0 | 0 | 0% |
| `commit_and_push` | 63 | 6 | 0 | 9.5% |
| `load_skill` | 62 | 0 | 0 | 0% |
| `check_merge_readiness` | 58 | 0 | 0 | 0% |
| `get_issue` | 56 | 0 | 0 | 0% |
| `get_branch` | 52 | 0 | 0 | 0% |
| `glob` | 51 | 0 | 0 | 0% |
| `list` | 51 | 1 | 0 | 2% |
| `get_pr_diff` | 49 | 4 | 0 | 8.2% |
| `create_pr` | 45 | 5 | 0 | 11.1% |
| `get_pr_reviews` | 44 | 0 | 0 | 0% |
| `list_pr_review_comments` | 30 | 0 | 0 | 0% |
| `request_close_issue` | 26 | 1 | 0 | 3.8% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_pr` | 21 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `list_prs` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,475 | 70% |
| `edit` | 215 | 10.2% |
| `search` | 206 | 9.8% |
| `open` | 134 | 6.4% |
| `verify` | 77 | 3.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 50 | 80.6% |
| `web-search` | 6 | 9.7% |
| `environment` | 2 | 3.2% |
| `writing/japanese` | 2 | 3.2% |
| `delivery/pipeline-setup` | 1 | 1.6% |
| `pipeline-setup` | 1 | 1.6% |

## Last year

94 sessions.

**Ran to an end without a report:** 26 of 92 sessions whose last run the core recorded as `completed` — 28.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**149,183,602 tokens** over 89 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 4,257,681 | 11,157,973 | 11,157,973 | 149,183,602 |
| messages per session | 90 | 240 | 304 | 304 | 10,829 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 37 | 39.4% |
| `engineer` | 33 | 35.1% |
| `atomaton` | 23 | 24.5% |
| `antigravity-test` | 1 | 1.1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,107 | 32 | 44 | 1.5% |
| `read` | 1,204 | 9 | 8 | 0.7% |
| `grep` | 643 | 3 | 0 | 0.5% |
| `edit` | 513 | 13 | 0 | 2.5% |
| `fetch` | 171 | 10 | 0 | 5.8% |
| `get_check_runs` | 100 | 4 | 0 | 4% |
| `get_pr` | 89 | 0 | 0 | 0% |
| `get_issue_comments` | 72 | 0 | 0 | 0% |
| `commit_and_push` | 63 | 6 | 0 | 9.5% |
| `load_skill` | 62 | 0 | 0 | 0% |
| `check_merge_readiness` | 58 | 0 | 0 | 0% |
| `get_issue` | 56 | 0 | 0 | 0% |
| `get_branch` | 52 | 0 | 0 | 0% |
| `glob` | 51 | 0 | 0 | 0% |
| `list` | 51 | 1 | 0 | 2% |
| `get_pr_diff` | 49 | 4 | 0 | 8.2% |
| `create_pr` | 45 | 5 | 0 | 11.1% |
| `get_pr_reviews` | 44 | 0 | 0 | 0% |
| `list_pr_review_comments` | 30 | 0 | 0 | 0% |
| `request_close_issue` | 26 | 1 | 0 | 3.8% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_pr` | 21 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `list_prs` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,475 | 70% |
| `edit` | 215 | 10.2% |
| `search` | 206 | 9.8% |
| `open` | 134 | 6.4% |
| `verify` | 77 | 3.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 50 | 80.6% |
| `web-search` | 6 | 9.7% |
| `environment` | 2 | 3.2% |
| `writing/japanese` | 2 | 3.2% |
| `delivery/pipeline-setup` | 1 | 1.6% |
| `pipeline-setup` | 1 | 1.6% |

## All time

99 sessions.

**Ran to an end without a report:** 26 of 92 sessions whose last run the core recorded as `completed` — 28.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 5 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**149,183,602 tokens** over 89 runs that reported them, **98.9% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 4,257,681 | 11,157,973 | 11,157,973 | 149,183,602 |
| messages per session | 87 | 240 | 304 | 304 | 10,846 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 38 | 38.4% |
| `reviewer` | 37 | 37.4% |
| `atomaton` | 23 | 23.2% |
| `antigravity-test` | 1 | 1% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,107 | 32 | 44 | 1.5% |
| `read` | 1,204 | 9 | 8 | 0.7% |
| `grep` | 643 | 3 | 0 | 0.5% |
| `edit` | 513 | 13 | 0 | 2.5% |
| `fetch` | 171 | 10 | 0 | 5.8% |
| `get_check_runs` | 100 | 4 | 0 | 4% |
| `get_pr` | 89 | 0 | 0 | 0% |
| `get_issue_comments` | 72 | 0 | 0 | 0% |
| `commit_and_push` | 63 | 6 | 0 | 9.5% |
| `load_skill` | 62 | 0 | 0 | 0% |
| `check_merge_readiness` | 58 | 0 | 0 | 0% |
| `get_issue` | 56 | 0 | 0 | 0% |
| `get_branch` | 52 | 0 | 0 | 0% |
| `glob` | 51 | 0 | 0 | 0% |
| `list` | 51 | 1 | 0 | 2% |
| `get_pr_diff` | 49 | 4 | 0 | 8.2% |
| `create_pr` | 45 | 5 | 0 | 11.1% |
| `get_pr_reviews` | 44 | 0 | 0 | 0% |
| `list_pr_review_comments` | 30 | 0 | 0 | 0% |
| `request_close_issue` | 26 | 1 | 0 | 3.8% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_pr` | 21 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `list_prs` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `create_root_issue` | 10 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 7 | 0 | 0 | 0% |
| `delegate` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `sync_branch` | 5 | 0 | 0 | 0% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,475 | 70% |
| `edit` | 215 | 10.2% |
| `search` | 206 | 9.8% |
| `open` | 134 | 6.4% |
| `verify` | 77 | 3.7% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 50 | 80.6% |
| `web-search` | 6 | 9.7% |
| `environment` | 2 | 3.2% |
| `writing/japanese` | 2 | 3.2% |
| `delivery/pipeline-setup` | 1 | 1.6% |
| `pipeline-setup` | 1 | 1.6% |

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
