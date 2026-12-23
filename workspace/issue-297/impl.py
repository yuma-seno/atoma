import re
def sub(p, old, new, count=1):
    s = open(p, encoding='utf-8').read()
    assert s.count(old) == count, (p, old, s.count(old))
    open(p, 'w', encoding='utf-8').write(s.replace(old, new))

p='src/domain/context_budget.rs'
sub(p, '''/// The estimated prompt of a session, in tokens, for''', '''/// The budget a compaction works to when the provider refused the prompt as too long.
///
/// The real window is unknown: the refusal says only that this prompt is past it. So
/// the limit is the refused prompt's own estimated size, which makes the replacement
/// smaller than what was refused, and a declared `context_limit` lowers it further
/// but never raises it.
pub fn refused_prompt(context_limit: Option<u64>, messages: &[Message]) -> BudgetExceeded {
    let prompt = estimated_prompt_tokens(messages).max(1);
    BudgetExceeded {
        prompt_tokens: prompt,
        context_limit: context_limit.map_or(prompt, |limit| limit.min(prompt)),
    }
}

/// The estimated prompt of a session, in tokens, for''')

p='src/application/runner/execution.rs'
sub(p, '''    } else if error.downcast_ref::<ContextBudgetExceeded>().is_some() {''', '''    } else if error.downcast_ref::<ContextBudgetExceeded>().is_some()
        // Both loops compact and ask again once before letting this one out.
        || error.downcast_ref::<PromptTooLong>().is_some()
    {''')
sub(p, '''        let mut attempt: u32 = 0;
        let response = loop {''', '''        let mut attempt: u32 = 0;
        // Once per turn: a prompt still refused after its compaction ends the run.
        let mut compacted_for_refusal = false;
        let response = loop {''')
sub(p, '''                    let Some(repetition) = e.downcast_ref::<Repetition>() else {''', '''                    if e.downcast_ref::<PromptTooLong>().is_some() {
                        if compacted_for_refusal {
                            return Err(e);
                        }
                        tracing::warn!("{:#}", e);
                        let refused =
                            context_budget::refused_prompt(context_limit, &session.messages);
                        if compact_session(
                            session,
                            out_session_path,
                            llm_client,
                            model,
                            extra_body,
                            agent_name,
                            compaction_hooks,
                            refused,
                            iteration,
                            facts,
                        )
                        .await
                        .is_err()
                        {
                            return Err(e);
                        }
                        compacted_for_refusal = true;
                        loop_tracker.reset_after_compaction();
                        continue;
                    }

                    let Some(repetition) = e.downcast_ref::<Repetition>() else {''')
s=open(p).read()
m=re.search(r'use crate::domain::ports::(\{[^}]*\}|\w+);', s)
print(m.group(0) if m else None)

p='src/application/runner/acp.rs'
sub(p, '''    // Set when a compaction below the window was refused.''', '''    // Set once a prompt refused as too long has been compacted, until a turn gets through.
    let mut compacted_for_refusal = false;
    // Set when a compaction below the window was refused.''')
sub(p, '''        let outcome = handle_slot
            .as_mut()
            .expect("handle open")
            .run_prompt(next_prompt.clone(), &mut observer, cancel_rx.clone())
            .await?;
''', '''        let outcome = handle_slot
            .as_mut()
            .expect("handle open")
            .run_prompt(next_prompt.clone(), &mut observer, cancel_rx.clone())
            .await;
        let outcome = match outcome {
            Ok(outcome) => outcome,
            Err(e) if e.downcast_ref::<PromptTooLong>().is_some() => {
                // What the turn did before the refusal is part of what gets compacted.
                host.drain_into_session_and_facts(session, facts);
                host.flush_partial_text(session);
                if host.session_ended() {
                    return Ok(InferenceResult::SessionEnded);
                }
                if compacted_for_refusal {
                    return Err(e);
                }
                tracing::warn!("{:#}", e);
                let refused =
                    context_budget::refused_prompt(agent.context_limit, &session.messages);
                if compact_session(
                    session,
                    session_path,
                    llm_for_summary,
                    &agent.model,
                    extra_empty_body,
                    &agent.name,
                    compaction_hooks,
                    refused,
                    host.current_iteration(),
                    facts,
                )
                .await
                .is_err()
                {
                    return Err(e);
                }
                compacted_for_refusal = true;
                host.reset_after_compaction();
                restart_session(acp_agent, agent, system_prompt, host, session, handle_slot)
                    .await?;
                // A fresh session holds no history, so the prompt carries the whole of it.
                next_prompt = format_prompt_from_slice(&session.messages, agent.vision);
                continue;
            }
            Err(e) => return Err(e),
        };
        compacted_for_refusal = false;
''')
s=open(p).read()
start=s.index('                    let covered_before = session\n', s.index('host.reset_after_compaction();\n                    let covered_before'))
end=s.index('                    next_prompt = vec![AcpPromptBlock::Text(\n                        "Continue from the compacted summary above."', start)
s=s[:start]+'                    restart_session(acp_agent, agent, system_prompt, host, session, handle_slot)\n                        .await?;\n'+s[end:]
start=s.index('                        let covered_before = session\n')
end=s.index('                        next_prompt = vec![AcpPromptBlock::Text(\n                            "Continue from the compacted summary above."', start)
s=s[:start]+'                        restart_session(\n                            acp_agent,\n                            agent,\n                            system_prompt,\n                            host,\n                            session,\n                            handle_slot,\n                        )\n                        .await?;\n'+s[end:]
s=s.replace('''#[allow(clippy::too_many_arguments)]
async fn drive_acp_turns(''','''/// Replace the provider's session with a fresh one, after the session was compacted:
/// the old one still holds the history the summary replaced.
async fn restart_session(
    acp_agent: &dyn AcpAgentPort,
    agent: &AgentDef,
    system_prompt: &str,
    host: &Arc<AcpPolicyHost>,
    session: &mut Session,
    handle_slot: &mut Option<Box<dyn AcpSessionHandle>>,
) -> Result<()> {
    let covered = session
        .messages
        .iter()
        .filter(|m| m.role != "system")
        .count();
    if let Some(old) = handle_slot.take() {
        let _ = old.shutdown(covered).await;
    }
    session.provider_session = None;
    let fresh = acp_agent
        .start_session(
            AcpSessionSpec {
                model: agent.model.clone(),
                system_prompt: system_prompt.to_string(),
                resume_state: None,
            },
            host.clone(),
        )
        .await?;
    *handle_slot = Some(fresh);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn drive_acp_turns(''')
open(p,'w').write(s)

p='src/infra/llm/shared.rs'
sub(p, '''            anyhow::bail!(
                "{} API error ({}){}: {}",
                label,
                status,
                attribution,
                error_text
            );
        }

        let body = match''', '''            let report = format!("{label} API error ({status}){attribution}: {error_text}");
            return Err(refused_status(report, status, &error_text));
        }

        let body = match''')
sub(p, '''            anyhow::bail!(
                "{} API error ({}){}: {}",
                label,
                status,
                attribution,
                error_text
            );
        }

        // The abort''', '''            let report = format!("{label} API error ({status}){attribution}: {error_text}");
            return Err(refused_status(report, status, &error_text));
        }

        // The abort''')
sub(p, '''                anyhow::bail!("LLM provider error{}: {}", failure.summary(), msg);''', '''                let report = format!("LLM provider error{}: {}", failure.summary(), msg);
                return Err(provider_refusal(report, None, Some(error_obj)));''')
sub(p, '''            anyhow::bail!("LLM provider error{}: {}", failure.summary(), msg);''', '''            let report = format!("LLM provider error{}: {}", failure.summary(), msg);
            return Err(provider_refusal(report, None, Some(error_obj)));''')
sub(p, '''/// POST a request and read its SSE body, gathering''' , '''/// POST a request and read its SSE body, gathering''') if False else None
s=open(p).read()
i=s.index('pub(crate) async fn send_json_with_retry')
i=s.rindex('\n\n', 0, i)+2
s=s[:i]+'''/// The error codes providers use for a prompt that does not fit the model:
/// OpenAI's `context_length_exceeded` (OpenRouter sends the same word as its
/// `error_type`) and Copilot's `model_max_prompt_tokens_exceeded`.
pub(crate) fn is_too_long_code(code: &str) -> bool {
    matches!(
        code,
        "context_length_exceeded" | "model_max_prompt_tokens_exceeded"
    )
}

/// A provider's refusal as an error: [`PromptTooLong`] when its structure says the
/// prompt did not fit, an ordinary one otherwise. The message text is never read.
fn provider_refusal(
    report: String,
    status: Option<reqwest::StatusCode>,
    error_obj: Option<&Value>,
) -> anyhow::Error {
    let codes = error_obj.into_iter().flat_map(|error| {
        [
            error.get("code"),
            error.pointer("/metadata/error_type"),
        ]
    });
    if status == Some(reqwest::StatusCode::PAYLOAD_TOO_LARGE)
        || codes
            .flatten()
            .filter_map(Value::as_str)
            .any(is_too_long_code)
    {
        PromptTooLong(report).into()
    } else {
        anyhow::anyhow!(report)
    }
}

/// [`provider_refusal`] for a non-2xx reply, whose `error` object is in the body.
fn refused_status(report: String, status: reqwest::StatusCode, body: &str) -> anyhow::Error {
    let parsed = serde_json::from_str::<Value>(body).ok();
    let error_obj = parsed.as_ref().and_then(|v| v.get("error"));
    provider_refusal(report, Some(status), error_obj)
}

'''+s[i:]
open(p,'w').write(s)

p='src/infra/llm/openai_responses.rs'
sub(p, '''    let status = status.unwrap_or("failed");
    match error {
        Some(error) => anyhow::anyhow!(
            "the Responses API reported a failed response (status '{status}'): {}",
            error.describe(error_type)
        ),''', '''    let status = status.unwrap_or("failed");
    match error {
        Some(error) => {
            let report = format!(
                "the Responses API reported a failed response (status '{status}'): {}",
                error.describe(error_type)
            );
            let mut codes = [error.code.as_deref(), error_type].into_iter().flatten();
            if codes.any(is_too_long_code) {
                PromptTooLong(report).into()
            } else {
                anyhow::anyhow!(report)
            }
        }''')
sub(p, 'merge_extra_body, report_unread_usage,', 'is_too_long_code, merge_extra_body, report_unread_usage,')

p='src/infra/acp.rs'
sub(p, '''                } = res.map_err(|e| anyhow::anyhow!("ACP prompt failed: {e}"))?;''', '''                } = res.map_err(prompt_error)?;''')
sub(p, '''async fn execute_prompt_turn(''', '''/// A failed `session/prompt` as an error. `codex-acp` names an exceeded context
/// window in the error's `data`; the other adapters name nothing that does.
fn prompt_error(error: agent_client_protocol::Error) -> anyhow::Error {
    let report = format!("ACP prompt failed: {error}");
    let info = error.data.as_ref().and_then(|d| d.get("codexErrorInfo"));
    if info.and_then(serde_json::Value::as_str) == Some("contextWindowExceeded") {
        PromptTooLong(report).into()
    } else {
        anyhow::anyhow!(report)
    }
}

async fn execute_prompt_turn(''')
