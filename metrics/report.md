# Agent metrics

Read from the sessions stored on this branch. Nothing here is recorded specially: every number is something the agents already wrote down while working.

Generated 2026-12-17.

A session appears in a dated window only if it recorded when its runs ended. Sessions from before run recording existed are counted under All time alone, so the dated windows are thinner than the project was — that gap closes as new sessions arrive, not by anything changing here.

## Runs

| window | runs | gave up | median seconds | longest | median round trips | median seconds each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Last 7 days | 310 | 4.2% | 84 | 1,714 | 10 | 7.8 |
| Last 30 days | 438 | 4.3% | 98 | 1,714 | 10 | 8.7 |
| Last year | 438 | 4.3% | 98 | 1,714 | 10 | 8.7 |
| All time | 438 | 4.3% | 98 | 1,714 | 10 | 8.7 |

**Gave up** is every ending that is not `completed` — a ceiling reached, a person asking, a provider hanging up, a loop cut short. Each one is a mechanism deciding the run should not continue, which is worth watching whether or not it was right.

What is left over is not the same as work delivered. `completed` is the core saying its own loop ended rather than being stopped — it says nothing about whether the run produced a report. **Ran to an end without a report**, in each window below, is that question asked separately.

| ended because | runs |
| --- | ---: |
| `completed` | 419 |
| `failed` | 16 |
| `stopped` | 3 |

## Last 7 days

130 sessions.

**Ran to an end without a report:** 28 of 126 sessions whose last run the core recorded as `completed` — 22.2%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**263,298,993 tokens** over 144 runs that reported them, **99.3% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**94% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 865,837 | 4,628,112 | 18,554,626 | 25,491,973 | 263,298,993 |
| messages per session | 88 | 241 | 544 | 632 | 15,027 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 48 | 36.9% |
| `engineer` | 42 | 32.3% |
| `atomaton` | 32 | 24.6% |
| `architect` | 3 | 2.3% |
| `antigravity-engineer` | 2 | 1.5% |
| `antigravity-test` | 2 | 1.5% |
| `designer` | 1 | 0.8% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 3,067 | 80 | 50 | 2.6% |
| `read` | 1,488 | 13 | 5 | 0.9% |
| `grep` | 722 | 5 | 0 | 0.7% |
| `edit` | 620 | 37 | 0 | 6% |
| `fetch` | 186 | 29 | 0 | 15.6% |
| `get_issue_comments` | 119 | 0 | 0 | 0% |
| `get_check_runs` | 105 | 2 | 0 | 1.9% |
| `get_pr` | 102 | 0 | 2 | 0% |
| `check_merge_readiness` | 100 | 0 | 0 | 0% |
| `commit_and_push` | 97 | 3 | 0 | 3.1% |
| `get_issue` | 92 | 0 | 0 | 0% |
| `create_pr` | 69 | 11 | 0 | 15.9% |
| `get_branch` | 64 | 0 | 0 | 0% |
| `load_skill` | 64 | 0 | 0 | 0% |
| `list` | 60 | 0 | 0 | 0% |
| `get_pr_diff` | 57 | 0 | 0 | 0% |
| `get_pr_reviews` | 46 | 0 | 0 | 0% |
| `request_close_issue` | 41 | 3 | 0 | 7.3% |
| `merge_pr` | 38 | 0 | 0 | 0% |
| `write` | 34 | 0 | 0 | 0% |
| `glob` | 33 | 0 | 0 | 0% |
| `update_pr` | 32 | 0 | 0 | 0% |
| `list_pr_review_comments` | 28 | 0 | 0 | 0% |
| `create_sub_issue` | 26 | 2 | 0 | 7.7% |
| `search_issues` | 20 | 0 | 1 | 0% |
| `search_code` | 18 | 0 | 0 | 0% |
| `list_prs` | 15 | 0 | 2 | 0% |
| `launch_sub_agent` | 10 | 0 | 0 | 0% |
| `search_remote_code` | 10 | 1 | 0 | 10% |
| `merge_base_into_branch` | 9 | 1 | 1 | 11.1% |
| `delegate` | 8 | 0 | 0 | 0% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `sync_branch` | 6 | 4 | 0 | 66.7% |
| `create_root_issue` | 5 | 0 | 0 | 0% |
| `delegate_readonly` | 4 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 1,900 | 61.9% |
| `edit` | 422 | 13.8% |
| `search` | 415 | 13.5% |
| `verify` | 171 | 5.6% |
| `open` | 159 | 5.2% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 55 | 85.9% |
| `web-search` | 7 | 10.9% |
| `pipeline-setup` | 1 | 1.6% |
| `vector-design` | 1 | 1.6% |

## Last 30 days

191 sessions.

**Ran to an end without a report:** 46 of 186 sessions whose last run the core recorded as `completed` — 24.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**334,894,503 tokens** over 200 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 848,209 | 4,257,681 | 18,554,626 | 25,491,973 | 334,894,503 |
| messages per session | 80 | 240 | 544 | 632 | 21,571 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 72 | 37.7% |
| `engineer` | 62 | 32.5% |
| `atomaton` | 49 | 25.7% |
| `architect` | 3 | 1.6% |
| `antigravity-engineer` | 2 | 1% |
| `antigravity-test` | 2 | 1% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,381 | 99 | 86 | 2.3% |
| `read` | 2,178 | 17 | 13 | 0.8% |
| `grep` | 1,090 | 7 | 0 | 0.6% |
| `edit` | 923 | 44 | 0 | 4.8% |
| `fetch` | 290 | 31 | 0 | 10.7% |
| `get_check_runs` | 168 | 5 | 0 | 3% |
| `get_pr` | 158 | 0 | 2 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `commit_and_push` | 138 | 9 | 0 | 6.5% |
| `check_merge_readiness` | 133 | 0 | 0 | 0% |
| `get_issue` | 121 | 0 | 0 | 0% |
| `load_skill` | 101 | 0 | 0 | 0% |
| `create_pr` | 98 | 15 | 0 | 15.3% |
| `list` | 98 | 1 | 0 | 1% |
| `get_pr_diff` | 88 | 4 | 0 | 4.5% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 75 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 60 | 4 | 0 | 6.7% |
| `write` | 52 | 0 | 0 | 0% |
| `merge_pr` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `create_sub_issue` | 35 | 2 | 0 | 5.7% |
| `search_code` | 34 | 0 | 0 | 0% |
| `search_issues` | 26 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 19 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_readonly` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `sync_branch` | 11 | 4 | 0 | 36.4% |
| `merge_base_into_branch` | 9 | 1 | 1 | 11.1% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,768 | 63.2% |
| `search` | 577 | 13.2% |
| `edit` | 546 | 12.5% |
| `open` | 277 | 6.3% |
| `verify` | 213 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 84 | 83.2% |
| `web-search` | 9 | 8.9% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

## Last year

191 sessions.

**Ran to an end without a report:** 46 of 186 sessions whose last run the core recorded as `completed` — 24.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

**334,894,503 tokens** over 200 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 848,209 | 4,257,681 | 18,554,626 | 25,491,973 | 334,894,503 |
| messages per session | 80 | 240 | 544 | 632 | 21,571 |

| agent | sessions | share |
| --- | ---: | ---: |
| `reviewer` | 72 | 37.7% |
| `engineer` | 62 | 32.5% |
| `atomaton` | 49 | 25.7% |
| `architect` | 3 | 1.6% |
| `antigravity-engineer` | 2 | 1% |
| `antigravity-test` | 2 | 1% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,381 | 99 | 86 | 2.3% |
| `read` | 2,178 | 17 | 13 | 0.8% |
| `grep` | 1,090 | 7 | 0 | 0.6% |
| `edit` | 923 | 44 | 0 | 4.8% |
| `fetch` | 290 | 31 | 0 | 10.7% |
| `get_check_runs` | 168 | 5 | 0 | 3% |
| `get_pr` | 158 | 0 | 2 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `commit_and_push` | 138 | 9 | 0 | 6.5% |
| `check_merge_readiness` | 133 | 0 | 0 | 0% |
| `get_issue` | 121 | 0 | 0 | 0% |
| `load_skill` | 101 | 0 | 0 | 0% |
| `create_pr` | 98 | 15 | 0 | 15.3% |
| `list` | 98 | 1 | 0 | 1% |
| `get_pr_diff` | 88 | 4 | 0 | 4.5% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 75 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 60 | 4 | 0 | 6.7% |
| `write` | 52 | 0 | 0 | 0% |
| `merge_pr` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `create_sub_issue` | 35 | 2 | 0 | 5.7% |
| `search_code` | 34 | 0 | 0 | 0% |
| `search_issues` | 26 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 19 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_readonly` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `sync_branch` | 11 | 4 | 0 | 36.4% |
| `merge_base_into_branch` | 9 | 1 | 1 | 11.1% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,768 | 63.2% |
| `search` | 577 | 13.2% |
| `edit` | 546 | 12.5% |
| `open` | 277 | 6.3% |
| `verify` | 213 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 84 | 83.2% |
| `web-search` | 9 | 8.9% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

## All time

203 sessions.

**Ran to an end without a report:** 46 of 186 sessions whose last run the core recorded as `completed` — 24.7%. These are not runs that gave up: nothing stopped them, they simply ended without writing a closing line, so the work is in a saved session and nowhere a person or the next agent reads.

Neither figure covers 12 sessions with no run record at all — without one, neither question can be asked. Everything from before atoma recorded its runs is in there.

**334,894,503 tokens** over 200 runs that reported them, **99.2% of it prompt** — what the agents were made to read, not what they wrote. Anything spent on making runs cheaper belongs on that side. No money here, deliberately: of the four providers only one reports a cost, and a price table goes quietly stale and then prints confident wrong numbers.

**93.7% of that prompt was served from cache**, over the runs whose provider reported it. A cached prompt token costs a fraction of a fresh one, so this is most of what separates the counts above from the bill — and it is the figure that moves when what gets resent changes.

| | p50 | p90 | p99 | max | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| tokens per run | 848,209 | 4,257,681 | 18,554,626 | 25,491,973 | 334,894,503 |
| messages per session | 75 | 234 | 519 | 632 | 21,609 |

| agent | sessions | share |
| --- | ---: | ---: |
| `engineer` | 73 | 36% |
| `reviewer` | 72 | 35.5% |
| `atomaton` | 50 | 24.6% |
| `architect` | 3 | 1.5% |
| `antigravity-engineer` | 2 | 1% |
| `antigravity-test` | 2 | 1% |
| `designer` | 1 | 0.5% |

**Refused** is the machinery saying no — a denylist, an allowlist, a hook. A guard working is not a tool breaking, and a reader cannot act on the two the same way, so they are counted apart. **Failed** is everything else that came back as an error, by string match, so it is an estimate.

| tool | calls | failed | refused | failure rate |
| --- | ---: | ---: | ---: | ---: |
| `bash` | 4,381 | 99 | 86 | 2.3% |
| `read` | 2,178 | 17 | 13 | 0.8% |
| `grep` | 1,090 | 7 | 0 | 0.6% |
| `edit` | 923 | 44 | 0 | 4.8% |
| `fetch` | 290 | 31 | 0 | 10.7% |
| `get_check_runs` | 168 | 5 | 0 | 3% |
| `get_pr` | 158 | 0 | 2 | 0% |
| `get_issue_comments` | 156 | 0 | 0 | 0% |
| `commit_and_push` | 138 | 9 | 0 | 6.5% |
| `check_merge_readiness` | 133 | 0 | 0 | 0% |
| `get_issue` | 121 | 0 | 0 | 0% |
| `load_skill` | 101 | 0 | 0 | 0% |
| `create_pr` | 98 | 15 | 0 | 15.3% |
| `list` | 98 | 1 | 0 | 1% |
| `get_pr_diff` | 88 | 4 | 0 | 4.5% |
| `get_branch` | 85 | 0 | 0 | 0% |
| `glob` | 75 | 0 | 0 | 0% |
| `get_pr_reviews` | 73 | 0 | 0 | 0% |
| `request_close_issue` | 60 | 4 | 0 | 6.7% |
| `write` | 52 | 0 | 0 | 0% |
| `merge_pr` | 49 | 0 | 0 | 0% |
| `list_pr_review_comments` | 48 | 0 | 0 | 0% |
| `update_pr` | 38 | 0 | 0 | 0% |
| `create_sub_issue` | 35 | 2 | 0 | 5.7% |
| `search_code` | 34 | 0 | 0 | 0% |
| `search_issues` | 26 | 0 | 1 | 0% |
| `list_prs` | 20 | 0 | 2 | 0% |
| `launch_sub_agent` | 19 | 0 | 0 | 0% |
| `create_root_issue` | 15 | 0 | 0 | 0% |
| `delegate_readonly` | 13 | 0 | 0 | 0% |
| `search_remote_code` | 12 | 3 | 0 | 25% |
| `delegate` | 11 | 0 | 0 | 0% |
| `sync_branch` | 11 | 4 | 0 | 36.4% |
| `merge_base_into_branch` | 9 | 1 | 1 | 11.1% |
| `delegate_large` | 6 | 0 | 0 | 0% |
| `delegate_readonly_large` | 5 | 0 | 0 | 0% |
| `list_issues` | 3 | 0 | 0 | 0% |
| `open_base_edit_pr` | 3 | 1 | 0 | 33.3% |
| `read_public_thread` | 2 | 0 | 1 | 0% |

What the agents do when they reach for a shell. `search` without a matching `open` is the shape that produced this project's most expensive runs; `edit` against `verify` is the shape that turned out not to occur at all.

| act | calls | share |
| --- | ---: | ---: |
| `other` | 2,768 | 63.2% |
| `search` | 577 | 13.2% |
| `edit` | 546 | 12.5% |
| `open` | 277 | 6.3% |
| `verify` | 213 | 4.9% |

| skill | loads | share |
| --- | ---: | ---: |
| `japanese` | 84 | 83.2% |
| `web-search` | 9 | 8.9% |
| `environment` | 2 | 2% |
| `pipeline-setup` | 2 | 2% |
| `writing/japanese` | 2 | 2% |
| `delivery/pipeline-setup` | 1 | 1% |
| `vector-design` | 1 | 1% |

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
- `visual-design`
