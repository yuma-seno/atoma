//! The loop guard (#35) on a provider whose CLI runs the tools itself.
//!
//! Atoma's guard sees every tool call because atoma dispatches them:
//! `execute_tool_calls` records each one before the run is asked anything else. A CLI
//! provider's calls are dispatched by the CLI, so nothing ever reaches that code, and
//! until this module the guard was silent for those runs -- a CLI agent could make the
//! same call forever and only the iteration and time ceilings would stop it (#181, from
//! the investigation in #179's D1).
//!
//! What replaces it is not a second rule. A provider reads the progress its CLI reports
//! (claude-code's `assistant`/`user` events, codex's completed items), turns each call
//! into the same signature the inference loop records -- [`signature`] -- and feeds one
//! [`LoopTracker`]. Thresholds, rules and the recovery note are the domain's, so both
//! loops are caught by the same counters and told the same sentence.
//!
//! # Where a verdict goes
//!
//! Nowhere in here. The tracker belongs to the provider because it has to outlive one
//! completion: a run told what it is repeating is judged on what it does next, so the
//! count keeps climbing across turns and the same call again reaches the next threshold.
//! The verdict leaves on [`LlmResponse::loop_verdict`] and the runner takes the branch it
//! already takes for its own loop -- one recovery note as a user message, or
//! `facts.loop_abort` and the run stops.
//!
//! # What a CLI does not say
//!
//! Some calls come back without the bytes of their answer. [`CliOutcome::Informative`] is
//! that call: it was made and something came back, so it counts for the cycle rule and
//! clears the counters a byte comparison keeps, but nothing climbs through it. An answer
//! read as an empty string instead would let [`MAX_EMPTY_RESULTS`] abort a run whose
//! results nobody could see.
//!
//! [`LlmResponse::loop_verdict`]: crate::domain::ports::LlmResponse::loop_verdict
//! [`MAX_EMPTY_RESULTS`]: crate::domain::tool_loop::MAX_EMPTY_RESULTS

use serde_json::Value;

use crate::domain::tool_loop::{signature, CallOutcome, LoopTracker, LoopVerdict};

/// What a CLI reported about one call it finished.
pub(crate) enum CliOutcome {
    /// The call answered, and this is the text the model was given.
    Answered(String),
    /// The call failed, and this is what the CLI said went wrong.
    Failed(String),
    /// The call answered with something that is not text: an image block, a payload whose
    /// whole body is its `_meta`.
    Informative,
}

/// One tool call a CLI reported, in the order it made them.
pub(crate) struct CliCall {
    /// The call in the inference loop's own spelling -- see [`signature`].
    signature: String,
    outcome: CliOutcome,
}

impl CliCall {
    pub(crate) fn new(name: &str, arguments: &Value, outcome: CliOutcome) -> Self {
        Self {
            signature: signature(name, arguments),
            outcome,
        }
    }
}

impl CliOutcome {
    /// A call the CLI said failed, with its own words for what went wrong when it had any.
    pub(crate) fn failed(detail: Option<&str>) -> Self {
        let detail = detail.map(str::trim).filter(|detail| !detail.is_empty());
        Self::Failed(match detail {
            Some(detail) => detail.to_string(),
            None => "the CLI reported the call failed and gave no detail".to_string(),
        })
    }

    /// A call whose outcome is the content it answered with: its words when it had any, and
    /// informative when it was only images or `_meta`.
    pub(crate) fn from_content(content: Option<&Value>) -> Self {
        match content.and_then(text_of_content) {
            Some(text) => Self::Answered(text),
            None => Self::Informative,
        }
    }
}

/// One run's sequence of tool calls, judged by the inference loop's own [`LoopTracker`].
#[derive(Default)]
pub(crate) struct CliLoopGuard {
    tracker: LoopTracker,
    /// The first verdict reached since the last [`Self::take_verdict`].
    verdict: Option<LoopVerdict>,
}

impl CliLoopGuard {
    /// Record the calls one completion reported, in the order the CLI made them.
    pub(crate) fn observe(&mut self, calls: &[CliCall]) {
        for call in calls {
            let (outcome, error) = match &call.outcome {
                CliOutcome::Answered(text) => (CallOutcome::Answered(text), None),
                CliOutcome::Failed(error) => (CallOutcome::Failed, Some(error)),
                CliOutcome::Informative => (CallOutcome::Informative, None),
            };
            let Some(verdict) = self.tracker.record(&call.signature, outcome) else {
                continue;
            };
            let verdict = match error {
                Some(error) => verdict.with_last_error(error.clone()),
                None => verdict,
            };
            // The FIRST verdict is the one kept, for the reason `execute_tool_calls`
            // gives: every call is recorded -- they all ran -- but a later call that trips
            // nothing must not overwrite a verdict an earlier one reached.
            if self.verdict.is_none() {
                self.verdict = Some(verdict);
            }
        }
    }

    /// Hand the verdict to the completion this turn returns, if the guard reached one.
    pub(crate) fn take_verdict(&mut self) -> Option<LoopVerdict> {
        self.verdict.take()
    }

    /// Forget what the CLI has already repeated, because compaction replaced it.
    ///
    /// The inference loop resets its own tracker there for the same reason: the session
    /// dropped the tool results the model was working from, so reading the same file
    /// again restores them rather than going round.
    pub(crate) fn reset_after_compaction(&mut self) {
        self.tracker.reset_after_compaction();
        self.verdict = None;
    }
}

/// The words of an MCP result's content, for the guard to compare two answers by.
///
/// MCP carries a result as content blocks, `{"type":"text","text":…}` for anything a model
/// reads as words with an image or an embedded resource beside it, and both CLIs hand that
/// array on. A result holding no text at all -- an image only, a payload whose whole body is
/// its `_meta` -- is `None` rather than an empty string, because "nothing to compare" and
/// "answered with nothing" are different answers: the first is informative, and the second
/// is what the emptiness rule counts.
pub(crate) fn text_of_content(content: &Value) -> Option<String> {
    let blocks = match content {
        Value::String(text) => return Some(text.clone()),
        Value::Array(blocks) => blocks,
        _ => return None,
    };
    let texts: Vec<&str> = blocks
        .iter()
        .filter_map(|block| block.get("text").and_then(Value::as_str))
        .collect();
    if texts.is_empty() {
        None
    } else {
        Some(texts.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tool_loop::{LoopRule, MAX_IDENTICAL_ANSWERS, MAX_IDENTICAL_TOOL_FAILURES};
    use serde_json::json;

    /// The loop guard compares nothing but this string, so a provider's spelling of a call
    /// has to be the inference loop's -- byte for byte, or the two loops are two rules.
    #[test]
    fn a_signature_is_the_tool_and_its_arguments_as_json() {
        let arguments = json!({"path": "src/x.ts", "start": 1});
        assert_eq!(
            signature("read", &arguments),
            format!("read:{}", serde_json::to_string(&arguments).unwrap()),
        );
    }

    fn call(name: &str, arguments: Value, answer: &str) -> CliCall {
        CliCall::new(name, &arguments, CliOutcome::Answered(answer.to_string()))
    }

    /// The main loop's `identical_answers` rule, reached from a CLI's own report: the same
    /// call returning the same bytes is going round, at the same threshold.
    #[test]
    fn the_same_call_and_answer_four_times_is_the_same_verdict_as_the_main_loop() {
        let mut guard = CliLoopGuard::default();
        let mut verdict = None;
        for _ in 0..MAX_IDENTICAL_ANSWERS {
            let calls = [call("read", json!({"path": "src/x.ts"}), "contents of x")];
            guard.observe(&calls);
            verdict = guard.take_verdict();
        }
        let verdict = verdict.expect("four identical answers is going round");
        assert_eq!(verdict.rule, LoopRule::IdenticalAnswers);
        assert_eq!(verdict.tool, "read");
        assert_eq!(verdict.count, MAX_IDENTICAL_ANSWERS);
        assert!(
            verdict.recovery_note().is_some_and(|note| note
                .contains("The loop guard has caught this run going round")),
            "the CLI's run is offered the same note the main loop's is"
        );
    }

    /// A repeat with a different answer is work, not a loop: the world moved between
    /// the calls, which is what most repeats are.
    #[test]
    fn the_same_call_returning_something_new_is_work() {
        let mut guard = CliLoopGuard::default();
        for i in 0..40 {
            let calls = [call(
                "shell",
                json!({"command": "cargo test"}),
                &format!("run {i}"),
            )];
            guard.observe(&calls);
            assert!(
                guard.take_verdict().is_none(),
                "the same call answering differently is a run consulting the world"
            );
        }
    }

    /// A cycle is A, B, A, B: every call differs from the one before it, which is why the
    /// tracker keeps a window rather than one slot.
    #[test]
    fn an_alternating_pair_is_a_cycle() {
        let mut guard = CliLoopGuard::default();
        let mut verdict = None;
        for i in 0..8 {
            let path = if i % 2 == 0 { "a.ts" } else { "b.ts" };
            let calls = [call("read", json!({"path": path}), &format!("answer {i}"))];
            guard.observe(&calls);
            verdict = guard.take_verdict().or(verdict);
        }
        assert_eq!(verdict.expect("A,B,A,B is a loop").rule, LoopRule::Cycle);
    }

    /// A CLI reports a tool that failed in the same place it reports one that answered,
    /// and the failure rule is the tracker's.
    #[test]
    fn the_same_call_failing_in_a_row_reaches_the_failure_threshold() {
        let mut guard = CliLoopGuard::default();
        let mut verdict = None;
        for _ in 0..MAX_IDENTICAL_TOOL_FAILURES {
            let calls = [CliCall::new(
                "mcp__stub__echo",
                &json!({"text": "hi"}),
                CliOutcome::Failed("Error: it broke".to_string()),
            )];
            guard.observe(&calls);
            verdict = guard.take_verdict();
        }
        let verdict = verdict.expect("three identical failures is a loop");
        assert_eq!(verdict.rule, LoopRule::IdenticalFailures);
        assert_eq!(verdict.last_error.as_deref(), Some("Error: it broke"));
        assert!(
            verdict.recovery_note().is_none(),
            "a failure that cannot change is never offered a recovery"
        );
    }

    /// Every call of a batch is recorded, and the verdict an earlier one reached is the
    /// one the run is stopped on -- the rule `execute_tool_calls` states for the same
    /// reason.
    #[test]
    fn the_first_verdict_is_the_one_kept() {
        let mut guard = CliLoopGuard::default();
        let identical: Vec<CliCall> = (0..MAX_IDENTICAL_ANSWERS)
            .map(|_| call("read", json!({"path": "src/x.ts"}), "contents"))
            .collect();
        let mut calls = identical;
        calls.push(call("read", json!({"path": "src/y.ts"}), "other contents"));
        guard.observe(&calls);

        let verdict = guard.take_verdict().expect("the batch tripped the rule");
        assert_eq!(verdict.tool, "read");
        assert_eq!(verdict.count, MAX_IDENTICAL_ANSWERS);
        assert!(
            verdict.arguments.contains("src/x.ts"),
            "the verdict names the call it was reached on: {verdict:?}"
        );
        assert!(
            guard.take_verdict().is_none(),
            "a verdict is handed to one completion, not replayed"
        );
    }

    /// Compaction replaced what the model had read, so reading it again is recovery. The
    /// counters are what is forgotten; the position the verdict names is not.
    #[test]
    fn a_reset_forgets_what_was_read_but_not_where_the_run_is() {
        let mut guard = CliLoopGuard::default();
        for _ in 0..MAX_IDENTICAL_ANSWERS {
            let calls = [call("read", json!({"path": "src/x.ts"}), "contents")];
            guard.observe(&calls);
        }
        assert!(guard.take_verdict().is_some());

        guard.reset_after_compaction();
        let calls = [call("read", json!({"path": "src/x.ts"}), "contents")];
        guard.observe(&calls);
        assert!(
            guard.take_verdict().is_none(),
            "the count restarts after a compaction"
        );

        for _ in 0..3 {
            let calls = [call("read", json!({"path": "src/x.ts"}), "contents")];
            guard.observe(&calls);
        }
        let verdict = guard.take_verdict().expect("four reads of the new session");
        assert_eq!(verdict.count, MAX_IDENTICAL_ANSWERS);
        assert_eq!(
            verdict.call,
            u64::from(MAX_IDENTICAL_ANSWERS) * 2,
            "the position counts the run's calls, not the counters"
        );
    }

    /// A call whose answer nobody could read is productive, not empty: the emptiness rule
    /// counts answers that came back with nothing, and a CLI that reports no bytes at all
    /// reports the same nothing however much work happened.
    #[test]
    fn an_answer_with_no_bytes_is_never_an_empty_result() {
        let mut guard = CliLoopGuard::default();
        for i in 0..40 {
            let calls = [CliCall::new(
                "mcp__stub__echo",
                &json!({"text": i}),
                CliOutcome::Informative,
            )];
            guard.observe(&calls);
            assert!(guard.take_verdict().is_none(), "informative at call {i}");
        }
    }

    /// The result shapes both CLIs hand on: MCP's block array, a bare string, and a result
    /// that is only an image.
    #[test]
    fn a_result_is_read_as_the_words_it_holds() {
        assert_eq!(
            text_of_content(&json!([{"type": "text", "text": "echo: hi"}])),
            Some("echo: hi".to_string())
        );
        assert_eq!(
            text_of_content(&json!("echo: hi")),
            Some("echo: hi".to_string())
        );
        assert_eq!(
            text_of_content(&json!([
                {"type": "text", "text": "one"},
                {"type": "text", "text": "two"},
            ])),
            Some("one\ntwo".to_string())
        );
        assert_eq!(
            text_of_content(&json!([{"type": "image", "data": "…"}])),
            None
        );
        assert_eq!(text_of_content(&json!([])), None);
    }
}
