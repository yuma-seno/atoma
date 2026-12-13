# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-13.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 154 | 3.2% | 137 | 1,714 | 18 | 9.0 |
| Last 30 days | 212 | 5.2% | 132 | 1,714 | 14 | 9.0 |
| Last year | 212 | 5.2% | 132 | 1,714 | 14 | 9.0 |
| All time | 212 | 5.2% | 132 | 1,714 | 14 | 9.0 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 201 |
| `failed` | 10 |
| `stopped` | 1 |

## Last 7 days

66 sessions.

**Ran to an end without a report:** 21 of 65 sessions whose last run the core recorded as `completed` — 32.3%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**133,085,575 tokens** over 62 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,457,310 | 5,382,247 | 11,157,973 | 11,157,973 | 133,085,575 |
| messages per session | 114 | 256 | 515 | 515 | 8,867 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 23 | 34.8% |
| `reviewer` | 23 | 34.8% |
| `atomaton` | 18 | 27.3% |
| `antigravity-test` | 2 | 3% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 1,757 | 31 | 42 | 1.8% |
| `read` | 960 | 7 | 8 | 0.7% |
| `grep` | 509 | 2 | 0 | 0.4% |
| `edit` | 466 | 20 | 0 | 4.3% |
| `fetch` | 124 | 9 | 0 | 7.3% |
| `get_check_runs` | 76 | 4 | 0 | 5.3% |
| `get_issue_comments` | 64 | 0 | 0 | 0% |
| `get_pr` | 58 | 0 | 0 | 0% |
| `get_issue` | 51 | 0 | 0 | 0% |
| `get_branch` | 49 | 0 | 0 | 0% |
| `commit_and_push` | 47 | 4 | 0 | 8.5% |
| `load_skill` | 45 | 0 | 0 | 0% |
| `check_merge_readiness` | 39 | 0 | 0 | 0% |
| `create_pr` | 33 | 2 | 0 | 6.1% |
| `get_pr_diff` | 33 | 0 | 0 | 0% |
| `get_pr_reviews` | 29 | 0 | 0 | 0% |
| `list` | 28 | 0 | 0 | 0% |
| `glob` | 22 | 0 | 0 | 0% |
| `list_pr_review_comments` | 18 | 0 | 0 | 0% |
| `merge_pr` | 17 | 0 | 0 | 0% |
| `request_close_issue` | 16 | 1 | 0 | 6.3% |
| `write` | 15 | 0 | 0 | 0% |
| `update_pr` | 13 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `list_prs` | 9 | 0 | 0 | 0% |
| `delegate` | 8 | 0 | 0 | 0% |
| `search_code` | 8 | 0 | 0 | 0% |
| `search_issues` | 8 | 0 | 0 | 0% |
| `create_root_issue` | 6 | 0 | 0 | 0% |
| `search_remote_code` | 4 | 1 | 0 | 25% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `sync_branch` | 3 | 1 | 0 | 33.3% |
| `delegate_readonly` | 2 | 0 | 0 | 0% |
| `delegate_readonly_large` | 2 | 0 | 0 | 0% |
| `list_issues` | 2 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,114 | 63.4% |
| `search` | 259 | 14.7% |
| `edit` | 219 | 12.5% |
| `verify` | 90 | 5.1% |
| `open` | 75 | 4.3% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 38 | 84.4% |
| `web-search` | 6 | 13.3% |
| `pipeline-setup` | 1 | 2.2% |

## Last 30 days

99 sessions.

**Ran to an end without a report:** 28 of 97 sessions whose last run the core recorded as `completed` — 28.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**157,421,141 tokens** over 92 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 4,257,681 | 11,157,973 | 11,157,973 | 157,421,141 |
| messages per session | 90 | 244 | 515 | 515 | 11,713 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 38 | 38.4% |
| `engineer` | 33 | 33.3% |
| `atomaton` | 26 | 26.3% |
| `antigravity-test` | 2 | 2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,369 | 45 | 51 | 1.9% |
| `read` | 1,272 | 9 | 8 | 0.7% |
| `grep` | 683 | 3 | 0 | 0.4% |
| `edit` | 551 | 21 | 0 | 3.8% |
| `fetch` | 171 | 10 | 0 | 5.8% |
| `get_check_runs` | 100 | 4 | 0 | 4% |
| `get_pr` | 90 | 0 | 0 | 0% |
| `get_issue_comments` | 78 | 0 | 0 | 0% |
| `commit_and_push` | 65 | 6 | 0 | 9.2% |
| `load_skill` | 64 | 0 | 0 | 0% |
| `get_issue` | 60 | 0 | 0 | 0% |
| `check_merge_readiness` | 59 | 0 | 0 | 0% |
| `list` | 57 | 1 | 0 | 1.8% |
| `get_branch` | 54 | 0 | 0 | 0% |
| `glob` | 51 | 0 | 0 | 0% |
| `get_pr_diff` | 49 | 4 | 0 | 8.2% |
| `create_pr` | 47 | 5 | 0 | 10.6% |
| `get_pr_reviews` | 45 | 0 | 0 | 0% |
| `list_pr_review_comments` | 31 | 0 | 0 | 0% |
| `request_close_issue` | 26 | 1 | 0 | 3.8% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_pr` | 21 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `list_prs` | 12 | 0 | 0 | 0% |
| `create_root_issue` | 11 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 9 | 0 | 0 | 0% |
| `delegate` | 8 | 0 | 0 | 0% |
| `sync_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,502 | 63.4% |
| `search` | 334 | 14.1% |
| `edit` | 267 | 11.3% |
| `open` | 161 | 6.8% |
| `verify` | 105 | 4.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 52 | 81.3% |
| `web-search` | 6 | 9.4% |
| `environment` | 2 | 3.1% |
| `writing/japanese` | 2 | 3.1% |
| `delivery/pipeline-setup` | 1 | 1.6% |
| `pipeline-setup` | 1 | 1.6% |

## Last year

99 sessions.

**Ran to an end without a report:** 28 of 97 sessions whose last run the core recorded as `completed` — 28.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**157,421,141 tokens** over 92 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 4,257,681 | 11,157,973 | 11,157,973 | 157,421,141 |
| messages per session | 90 | 244 | 515 | 515 | 11,713 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 38 | 38.4% |
| `engineer` | 33 | 33.3% |
| `atomaton` | 26 | 26.3% |
| `antigravity-test` | 2 | 2% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,369 | 45 | 51 | 1.9% |
| `read` | 1,272 | 9 | 8 | 0.7% |
| `grep` | 683 | 3 | 0 | 0.4% |
| `edit` | 551 | 21 | 0 | 3.8% |
| `fetch` | 171 | 10 | 0 | 5.8% |
| `get_check_runs` | 100 | 4 | 0 | 4% |
| `get_pr` | 90 | 0 | 0 | 0% |
| `get_issue_comments` | 78 | 0 | 0 | 0% |
| `commit_and_push` | 65 | 6 | 0 | 9.2% |
| `load_skill` | 64 | 0 | 0 | 0% |
| `get_issue` | 60 | 0 | 0 | 0% |
| `check_merge_readiness` | 59 | 0 | 0 | 0% |
| `list` | 57 | 1 | 0 | 1.8% |
| `get_branch` | 54 | 0 | 0 | 0% |
| `glob` | 51 | 0 | 0 | 0% |
| `get_pr_diff` | 49 | 4 | 0 | 8.2% |
| `create_pr` | 47 | 5 | 0 | 10.6% |
| `get_pr_reviews` | 45 | 0 | 0 | 0% |
| `list_pr_review_comments` | 31 | 0 | 0 | 0% |
| `request_close_issue` | 26 | 1 | 0 | 3.8% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_pr` | 21 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `list_prs` | 12 | 0 | 0 | 0% |
| `create_root_issue` | 11 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 9 | 0 | 0 | 0% |
| `delegate` | 8 | 0 | 0 | 0% |
| `sync_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,502 | 63.4% |
| `search` | 334 | 14.1% |
| `edit` | 267 | 11.3% |
| `open` | 161 | 6.8% |
| `verify` | 105 | 4.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 52 | 81.3% |
| `web-search` | 6 | 9.4% |
| `environment` | 2 | 3.1% |
| `writing/japanese` | 2 | 3.1% |
| `delivery/pipeline-setup` | 1 | 1.6% |
| `pipeline-setup` | 1 | 1.6% |

## All time

104 sessions.

**Ran to an end without a report:** 28 of 97 sessions whose last run the core recorded as `completed` — 28.9%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 5 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**157,421,141 tokens** over 92 runs that reported them, **99% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.9% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 1,143,984 | 4,257,681 | 11,157,973 | 11,157,973 | 157,421,141 |
| messages per session | 90 | 240 | 304 | 515 | 11,730 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 38 | 36.5% |
| `reviewer` | 38 | 36.5% |
| `atomaton` | 26 | 25% |
| `antigravity-test` | 2 | 1.9% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 2,369 | 45 | 51 | 1.9% |
| `read` | 1,272 | 9 | 8 | 0.7% |
| `grep` | 683 | 3 | 0 | 0.4% |
| `edit` | 551 | 21 | 0 | 3.8% |
| `fetch` | 171 | 10 | 0 | 5.8% |
| `get_check_runs` | 100 | 4 | 0 | 4% |
| `get_pr` | 90 | 0 | 0 | 0% |
| `get_issue_comments` | 78 | 0 | 0 | 0% |
| `commit_and_push` | 65 | 6 | 0 | 9.2% |
| `load_skill` | 64 | 0 | 0 | 0% |
| `get_issue` | 60 | 0 | 0 | 0% |
| `check_merge_readiness` | 59 | 0 | 0 | 0% |
| `list` | 57 | 1 | 0 | 1.8% |
| `get_branch` | 54 | 0 | 0 | 0% |
| `glob` | 51 | 0 | 0 | 0% |
| `get_pr_diff` | 49 | 4 | 0 | 8.2% |
| `create_pr` | 47 | 5 | 0 | 10.6% |
| `get_pr_reviews` | 45 | 0 | 0 | 0% |
| `list_pr_review_comments` | 31 | 0 | 0 | 0% |
| `request_close_issue` | 26 | 1 | 0 | 3.8% |
| `write` | 23 | 0 | 0 | 0% |
| `merge_pr` | 21 | 0 | 0 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `update_pr` | 14 | 0 | 0 | 0% |
| `create_sub_issue` | 12 | 0 | 0 | 0% |
| `list_prs` | 12 | 0 | 0 | 0% |
| `create_root_issue` | 11 | 0 | 0 | 0% |
| `launch_sub_agent` | 11 | 0 | 0 | 0% |
| `delegate_readonly` | 9 | 0 | 0 | 0% |
| `search_issues` | 9 | 0 | 0 | 0% |
| `delegate` | 8 | 0 | 0 | 0% |
| `sync_branch` | 6 | 1 | 0 | 16.7% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `search_remote_code` | 5 | 2 | 0 | 40% |
| `delegate_large` | 3 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,502 | 63.4% |
| `search` | 334 | 14.1% |
| `edit` | 267 | 11.3% |
| `open` | 161 | 6.8% |
| `verify` | 105 | 4.4% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 52 | 81.3% |
| `web-search` | 6 | 9.4% |
| `environment` | 2 | 3.1% |
| `writing/japanese` | 2 | 3.1% |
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
