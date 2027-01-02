//! The context budget: when a session's prompt has grown past what its model's
//! window holds, and what a compaction does about it.
//!
//! # The failure this exists for
//!
//! A prompt token is resent on every turn, and tool results are most of it. Past
//! the model's window the provider answers 400 and nothing retries it -- so a long
//! run dies mid-work, and the session it saved can only be resumed after whoever
//! embeds atoma rebuilds it by hand.
//!
//! # A compaction REPLACES the session, and the replacement is saved
//!
//! Summarize-and-project (keep the full session, shrink what one request carries)
//! was considered and rejected: the summary is generated once and its cost is
//! paid again on every later turn, while the truth of the conversation now lives
//! in two places. A compaction here instead issues a NEW session -- a summary and
//! the most recent turns -- and saves it to the SAME path: the session file stays
//! the one truth, and the summary is paid for once.
//!
//! Whoever embedded atoma keeps the old state: a `before_compaction` hook (see
//! `infra::hooks`) receives the session's path before the replacement is written,
//! and archiving it there is that caller's decision, not this crate's -- atoma is
//! a stateless CLI and does not know where archives live.
//!
//! One message is NOT replaced: the system prompt. It is the agent's instructions
//! rather than conversation, and dropping it left the rest of a compacted run
//! without its report contract and dispatch rules (#436). It stays at the head of
//! the replacement, and the summary is told it is preserved.
//!
//! Nor are the skills the run loaded. A skill is a rule the agent was told to follow,
//! loaded once with `load_skill`, and its answer sat in the history like any tool
//! result -- so a compaction summarized it away, and the run went on without the rule
//! unless it thought to load it again. Measured on one review: five skills, loaded
//! again after each of four compactions. Each skill the replaced part loaded, and the
//! kept part did not, follows the summary as the call and the answer that loaded it,
//! verbatim -- the same shape, so the next compaction finds it again. The carried
//! skills are paid from the recent-turns budget (up to half of it, never into the
//! newest batch's share), so a compacted session is no larger than one without them;
//! a skill that does not fit is left to the summary like any replaced message.
//!
//! # Turn boundaries only
//!
//! The check runs at the top of the inference loop's iteration, beside the three
//! existing stops. A session is saved whole between exchanges, so cutting there
//! is what leaves a resumable state; cutting inside a tool batch is what leaves
//! an unanswered call.
//!
//! # Tokens, estimated, for the recent-turns window
//!
//! The summary is the model's; the recent turns are selected by an estimate of
//! the tokens they cost -- four ASCII characters to the token, and about one
//! token per character for everything else. Bytes are the wrong measurement for
//! a window in tokens (#87): a Japanese character is three bytes and about one
//! token, so dividing a byte count by four measured it at three quarters of a
//! token, and kept a recent window a third larger than the share it claims.
//!
//! The estimate is not a measurement. What decides whether to compact is the
//! provider's own count of the last prompt ([`budget_exceeded`]), and the estimate
//! stands in only before the first inference of a resumed session, when no count
//! exists yet ([`estimated_prompt_tokens`]). It also sizes the window that survives.
//!
//! # Compacting before the window is full
//!
//! A compaction starts at [`TRIGGER_SHARE`] of the window, not at the window's edge.
//! At the edge the summary request itself is the prompt that overflows, and a
//! session with a single large exchange has nothing to shed but that exchange.
use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::domain::session::{Message, ToolCall, ToolCallFunction};
use crate::domain::skill::{LOADED_SKILL_HEADING, LOAD_SKILL_ARGUMENT, LOAD_SKILL_TOOL};

/// Four ASCII characters to a token -- the estimate the delivery template
/// measured with, and the scale a message's size is measured on.
///
/// A size is counted in quarters of a token: an ASCII character is one, so four
/// of them are a token, while any other character is [`CHARS_PER_TOKEN`], a token
/// on its own, which is the Japanese case (#87). A window of `context_limit`
/// tokens is `context_limit` times this constant in those quarters.
pub const CHARS_PER_TOKEN: usize = 4;

/// How much of the window a compacted prompt keeps besides its summary, as a share.
///
/// A third: the summary holds the story, the recent turns hold where the story
/// stopped. Most of the budget goes to the summary because "what was decided and
/// why" is what a resumed run cannot reconstruct from tool results alone -- and
/// because the turns nearest the cut are the ones the summary has seen least of.
///
/// The share is of the whole prompt, not of the messages: what the provider sends
/// beyond them (its own instructions and tools) and the system prompt come out of
/// it before the recent turns do ([`select`]). Counting only the messages left a
/// provider that sends a large prompt of its own (an ACP CLI) back at the trigger
/// within a few turns of a compaction, and compacting again.
pub const RECENT_SHARE: f64 = 1.0 / 3.0;

/// Why a compaction ran: the usage the provider last reported, against the
/// definition's limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetExceeded {
    /// The prompt tokens the provider reported for the last inference.
    pub prompt_tokens: u64,
    /// The limit the agent definition declared.
    pub context_limit: u64,
}

/// The share of the window at which a compaction starts.
///
/// Four fifths: the summary request is a prefix of the prompt that triggered it,
/// so it must fit the window with room to spare, and the replacement must be
/// well under the window for the next turn to have room. Waiting for the edge
/// (`prompt >= limit`) left both without room, and left a session whose tail
/// filled the window with nothing older to summarize.
pub const TRIGGER_SHARE: f64 = 0.8;

/// Whether the last inference's prompt has crossed the trigger for the declared limit.
///
/// `None` when the definition declares no limit -- every agent written before
/// this field existed runs unchanged -- or when no usage was reported, which is
/// Copilot's case: per-request billing and no token counts. A limit with no
/// measurement behind it must never fire, and it never does here.
pub fn budget_exceeded(
    context_limit: Option<u64>,
    last_prompt_tokens: Option<u64>,
) -> Option<BudgetExceeded> {
    let limit = context_limit?;
    let prompt = last_prompt_tokens?;
    let trigger = (limit as f64 * TRIGGER_SHARE) as u64;
    (prompt >= trigger).then_some(BudgetExceeded {
        prompt_tokens: prompt,
        context_limit: limit,
    })
}

/// The budget a compaction works to when the provider refused the prompt as too long.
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

/// The estimated prompt of a session, in tokens, for the one inference that has no
/// measured count yet: the first one of a session resumed from disk.
///
/// It counts what the provider is sent, so it is the same measurement the recent
/// window uses. An estimate can run low; it is used only where nothing better exists.
pub fn estimated_prompt_tokens(messages: &[Message]) -> u64 {
    let units: usize = messages.iter().map(message_units).sum();
    (units / CHARS_PER_TOKEN) as u64
}

/// The message that opens a compacted session: what happened to the history.
///
/// A user message, because that is the role the model reads as a fact about the
/// world rather than as one of its own thoughts. It states what was replaced and
/// what stands in for it, so a model reading the compacted session does not take
/// the summary for the whole conversation or wonder where the beginning went.
pub fn compaction_notice(dropped_messages: usize, kept_messages: usize) -> String {
    format!(
        "[session compacted: the {dropped_messages} earliest messages were replaced by the \
         summary below; the {kept_messages} most recent messages after it are verbatim.]"
    )
}

/// The instruction the summarizing inference is asked with.
///
/// Addressed to the model that has just been reading the conversation: it names
/// what a resuming run needs and cannot recover any other way -- decisions and
/// their reasons, open threads, the state of the work -- and forbids narration
/// of the transcript, which is what a summary prompt otherwise produces.
///
/// It also states the two things the summary must not spend words on: the system
/// prompt survives (so it need not restate the role) and the final `kept_messages`
/// are carried verbatim (so it need not summarize them). The number is measured by
/// [`select`] before this is asked, which is why the request can say it exactly.
///
/// The skills it loaded are carried over too ([`Selection::carried_skills`]), and the
/// request names them, so the summary does not spend words restating them either.
pub fn summary_prompt(kept_messages: usize, carried_skills: &[&str]) -> String {
    summary_request(
        &format!(
            "The final {kept_messages} messages are not shown here; they continue verbatim \
             after your summary."
        ),
        carried_skills,
    )
}

/// [`summary_prompt`] for a request sent as the next turn of the session itself.
///
/// The model has the whole conversation in front of it there, the kept tail included,
/// so the request cannot say the tail is not shown. It says instead that the most
/// recent part continues after the summary, and that no tool can be called: the
/// request is a turn of a session that has tools, and a call made in it is refused.
pub fn summary_prompt_in_session(kept_messages: usize, carried_skills: &[&str]) -> String {
    summary_request(
        &format!(
            "The most recent {kept_messages} messages continue verbatim after your summary, \
             so concentrate on what came before them. Do not call any tool: tools are \
             unavailable for this answer, and the answer is the summary itself."
        ),
        carried_skills,
    )
}

fn summary_request(tail: &str, carried_skills: &[&str]) -> String {
    let skills = if carried_skills.is_empty() {
        String::new()
    } else {
        format!(
            " The skills it loaded ({}) are carried verbatim after your summary as well, \
             so do not restate them.",
            carried_skills.join(", ")
        )
    };
    format!(
        "This conversation is about to be compacted: everything before your answer \
         will be replaced by your summary, and the run continues from it. The agent's \
         system prompt is preserved, so do not restate the role or its instructions.{skills} \
         {tail} Write the state of the work: what the work is, what has \
         been decided and why, what is done, what is still open, and anything a \
         continuing run must not redo or must not forget. Do not narrate the transcript; \
         write the state of the work."
    )
}

/// What the summary message adds when skills follow it.
fn carried_skills_note(names: &[&str]) -> String {
    format!(
        "[the skills loaded before this compaction follow, as they were loaded: {}. \
         They are still in force; there is no need to load them again.]",
        names.join(", ")
    )
}

/// A skill a compaction carries over: its name and the answer that loaded it.
struct CarriedSkill<'a> {
    name: String,
    text: &'a str,
}

/// The skills `messages` loaded, in the order they were answered: each `load_skill`
/// call whose answer is a loaded skill. An answer that is an error loaded nothing.
fn loaded_skills(messages: &[Message]) -> Vec<CarriedSkill<'_>> {
    skill_loads(messages)
        .into_iter()
        .map(|(_, skill)| skill)
        .collect()
}

/// [`loaded_skills`], each with the index of the answer that loaded it.
fn skill_loads(messages: &[Message]) -> Vec<(usize, CarriedSkill<'_>)> {
    let mut called: HashMap<&str, String> = HashMap::new();
    let mut loaded = Vec::new();
    for (index, message) in messages.iter().enumerate() {
        for call in message.tool_calls.iter().flatten() {
            if call.function.name != LOAD_SKILL_TOOL {
                continue;
            }
            let name = serde_json::from_str::<Value>(&call.function.arguments)
                .ok()
                .and_then(|args| Some(args.get(LOAD_SKILL_ARGUMENT)?.as_str()?.to_string()));
            if let Some(name) = name {
                called.insert(call.id.as_str(), name);
            }
        }
        let (Some(id), Some(Value::String(text))) = (&message.tool_call_id, &message.content)
        else {
            continue;
        };
        if message.role != "tool" || !text.starts_with(LOADED_SKILL_HEADING) {
            continue;
        }
        if let Some(name) = called.get(id.as_str()) {
            loaded.push((
                index,
                CarriedSkill {
                    name: name.clone(),
                    text,
                },
            ));
        }
    }
    loaded
}

/// The skills a compaction carries over: those the replaced part loaded and the kept
/// part does not, each once with its latest answer, in the order of those answers.
fn skills_in_force<'a>(replaced: &'a [Message], kept: &[Message]) -> Vec<CarriedSkill<'a>> {
    let in_kept: HashSet<String> = loaded_skills(kept).into_iter().map(|s| s.name).collect();
    let mut carried: Vec<CarriedSkill<'a>> = Vec::new();
    for skill in loaded_skills(replaced) {
        if in_kept.contains(&skill.name) {
            continue;
        }
        carried.retain(|c| c.name != skill.name);
        carried.push(skill);
    }
    carried
}

/// The carried skills as the call and the answers that load them.
///
/// The shape a run produces when it loads them itself, so a model reads them as loaded,
/// and the next compaction finds them by the same rule as any other load. The ids are
/// this compaction's own: the calls they would collide with are the replaced ones.
fn carried_skill_messages(skills: &[CarriedSkill<'_>]) -> Vec<Message> {
    if skills.is_empty() {
        return Vec::new();
    }
    let id = |i: usize| format!("carried_skill_{i}");
    let calls = skills
        .iter()
        .enumerate()
        .map(|(i, skill)| ToolCall {
            id: id(i),
            type_: "function".to_string(),
            function: ToolCallFunction {
                name: LOAD_SKILL_TOOL.to_string(),
                arguments: serde_json::json!({ LOAD_SKILL_ARGUMENT: skill.name }).to_string(),
            },
        })
        .collect();
    let mut out = vec![Message::assistant(None, Some(calls))];
    out.extend(
        skills
            .iter()
            .enumerate()
            .map(|(i, skill)| Message::tool(&id(i), skill.text)),
    );
    out
}

/// One compacted session, ready to save over the old one.
#[derive(Debug)]
pub struct Compacted {
    pub messages: Vec<Message>,
    /// How many messages the summary replaced. Recorded, so the run's report can
    /// say what was lost without anyone counting again.
    pub dropped_messages: usize,
}

/// The part of a session a compaction keeps, chosen before the summary is asked for.
///
/// The choice and the summary used to happen in the opposite order: the summary
/// request carried the whole session, and the recent turns were measured after it
/// answered. That made the request pay for the tail it was about to keep (a third
/// or more of the window) and left [`summary_prompt`] unable to say how many
/// messages survive. Choosing first fixes both, and gives the request exactly the
/// part that is being replaced.
pub struct Selection<'a> {
    system: Option<&'a Message>,
    replaced: &'a [Message],
    kept: &'a [Message],
    /// The kept tail's size, in the units [`message_units`] counts.
    kept_units: usize,
    /// The skills the replaced part loaded that must survive it.
    skills: Vec<CarriedSkill<'a>>,
    /// What the summary request leaves below the trigger share of the window, in the
    /// same units and counted at the dense end: the room for the thinking the replaced
    /// messages carry.
    thinking_room: usize,
}

impl<'a> Selection<'a> {
    /// The system prompt, when the session has one. It is never summarized.
    pub fn system(&self) -> Option<&'a Message> {
        self.system
    }

    /// The messages the summary replaces, in order. Never includes the system
    /// prompt or the kept tail.
    pub fn replaced(&self) -> &'a [Message] {
        self.replaced
    }

    /// How many recent messages continue verbatim after the summary.
    pub fn kept_messages(&self) -> usize {
        self.kept.len()
    }

    /// How many messages the summary replaces. The system prompt is not one of
    /// them -- it survives, so counting it would misreport what was lost.
    pub fn dropped_messages(&self) -> usize {
        self.replaced.len()
    }

    /// The names of the skills that follow the summary, loaded as they were.
    pub fn carried_skills(&self) -> Vec<&str> {
        self.skills.iter().map(|s| s.name.as_str()).collect()
    }

    /// The replaced messages as the summary request carries them.
    ///
    /// Their thinking is counted in no prompt size, so it is held to the room the
    /// request leaves below the trigger: the newest first, because it is where a model
    /// that thinks silently noted how far the work had got. The newest thinking that
    /// does not fit whole keeps its end; any older is dropped.
    pub fn replaced_for_summary(&self) -> Vec<Message> {
        let mut out = self.replaced.to_vec();
        let mut room = self.thinking_room;
        for message in out.iter_mut().rev() {
            let Some(thought) = message.thought.take() else {
                continue;
            };
            let units = text_units(&thought);
            if units <= room {
                room -= units;
                message.thought = Some(thought);
                continue;
            }
            let tail = tail_within(&thought, room);
            room = 0;
            if !tail.trim().is_empty() {
                message.thought = Some(tail.to_string());
            }
        }
        out
    }
}

/// Choose the recent turns a compaction keeps, before any summary is asked for.
///
/// The recent-turns budget is spent on the messages THEMSELVES, newest first, so
/// whatever the session's shape, the kept suffix is the part nearest the work.
/// A system prompt, when present, is set aside first: it is never part of the
/// suffix and never counted as dropped.
///
/// The suffix never splits a tool batch: a `tool` message answers an assistant
/// message's `tool_calls`, and a selection that kept the call and dropped its
/// answer would be a session no provider accepts. The kept range extends back to
/// the assistant message that opened the oldest kept batch.
///
/// `None` when there is nothing to compact: a keep that reaches back to the
/// session's own opening (after the system prompt) has nothing before it to
/// summarize. Whether the replacement fits is [`assemble`]'s check, because only
/// the summary's size can answer it.
pub fn select(
    messages: &[Message],
    context_limit: u64,
    prompt_tokens: u64,
) -> Option<Selection<'_>> {
    if messages.is_empty() {
        return None;
    }
    let has_system = messages[0].role == "system";
    let system = has_system.then(|| &messages[0]);
    let body = &messages[usize::from(has_system)..];

    // The whole window, in measurement units: `context_limit` is in tokens and a
    // token is `CHARS_PER_TOKEN` units, so this multiplies. The window is shrunk by
    // however far the estimate ran below the provider's count. Never grown.
    let limit_units = (context_limit as usize).saturating_mul(CHARS_PER_TOKEN);
    let estimated = estimated_prompt_tokens(messages);
    let scale = (estimated as f64 / prompt_tokens.max(1) as f64).min(1.0);
    let window_units = (limit_units as f64 * scale) as usize;
    // The recent turns get what the share leaves once the rest of the compacted
    // prompt is counted: what the provider counted beyond the messages (its own
    // instructions and tools, and however far the estimate ran low -- both stay
    // after the compaction, so keeping less for them is the safe side) and the
    // system prompt.
    let outside_tokens = prompt_tokens.saturating_sub(estimated);
    let budget_tokens =
        ((context_limit as f64 * RECENT_SHARE) as u64).saturating_sub(outside_tokens);
    let budget_units = (budget_tokens as usize)
        .saturating_mul(CHARS_PER_TOKEN)
        .saturating_sub(system.map(message_units).unwrap_or(0));

    // The skills the summary will not restate are spent from the same budget, so a
    // compacted session is no larger than one without them and does not reach the
    // trigger again at once. They come first, up to half of it and never into what
    // the newest batch needs: a skill that does not fit is left to the summary, as
    // any other replaced message. Only the skills a keep would carry are spent: one
    // the kept turns load is there already, and counted as part of them.
    let newest_units: usize = match body.len() {
        0 => 0,
        n => body[batch_start(body, n - 1)..]
            .iter()
            .map(message_units)
            .sum(),
    };
    let skill_budget = (budget_units / 2).min(budget_units.saturating_sub(newest_units));
    let loads = skill_loads(body);

    let mut keep_from = body.len();
    let mut kept_units = 0usize;
    let mut batches = 0usize;
    while keep_from > 0 {
        let start = batch_start(body, keep_from - 1);
        let batch_units: usize = body[start..keep_from].iter().map(message_units).sum();
        // The first batch is kept whatever it costs -- a session whose newest
        // exchange alone exceeds the budget has no smaller selection to offer.
        // Whether that selection can be compacted at all is the fit check in
        // `assemble`, not a reason to walk further back.
        let (_, skill_units) = carried_within(&loads, start, skill_budget);
        if batches > 0 && kept_units + batch_units + skill_units > budget_units {
            break;
        }
        keep_from = start;
        kept_units += batch_units;
        batches += 1;
    }

    // The estimate can say the whole session fits the recent window while the
    // provider has measured it past the trigger: it does not count everything the
    // provider is sent, and a Japanese token is measured at one character. That
    // disagreement is not a reason to refuse. Keep only the newest batch, which is
    // the anchor the resumed run continues from, and summarize the rest. A session
    // with a single batch has nothing before it, and is still refused below.
    if keep_from == 0 && !body.is_empty() {
        keep_from = batch_start(body, body.len() - 1);
        kept_units = body[keep_from..].iter().map(message_units).sum();
    }

    // A compaction must DROP at least one whole batch: a keep that reaches back
    // to the session's own opening has nothing before it to summarize (the
    // summary would restate the kept turns).
    if keep_from == 0 {
        return None;
    }

    let replaced = &body[..keep_from];
    let kept = &body[keep_from..];
    let (carriable, _) = carried_within(&loads, keep_from, skill_budget);
    let mut skills = skills_in_force(replaced, kept);
    skills.retain(|skill| carriable.contains(&skill.name));
    // The thinking the summary request carries is counted in no prompt size, so its
    // room is what the request leaves below the trigger share of the window -- the
    // rest is the summary's own output -- and it is measured at the dense end of a
    // Japanese character, a token and a half (see `text_units`), so that thinking
    // the estimate undercounts still leaves the request within that share.
    let names: Vec<&str> = skills.iter().map(|s| s.name.as_str()).collect();
    let request_units = system.map(message_units).unwrap_or(0)
        + replaced.iter().map(message_units).sum::<usize>()
        + text_units(&summary_prompt(kept.len(), &names));
    let request_ceiling = (window_units as f64 * TRIGGER_SHARE) as usize;
    Some(Selection {
        system,
        replaced,
        kept,
        kept_units,
        skills,
        thinking_room: request_ceiling.saturating_sub(request_units) * 2 / 3,
    })
}

/// The skills a keep of `body[keep_from..]` would carry within `budget`, and what
/// carrying them costs: the ones `loads` answered before `keep_from` and not again
/// after it, each as last loaded, the most recently loaded first.
fn carried_within(
    loads: &[(usize, CarriedSkill<'_>)],
    keep_from: usize,
    budget: usize,
) -> (HashSet<String>, usize) {
    let mut seen = HashSet::new();
    let mut chosen = HashSet::new();
    let mut used = 0usize;
    for (index, skill) in loads.iter().rev() {
        // The newest load of a name is the one that counts; if the kept turns hold
        // it, the skill is there verbatim and nothing is carried.
        if !seen.insert(skill.name.as_str()) || *index >= keep_from {
            continue;
        }
        let units = carried_skill_units(skill);
        if used + units <= budget {
            used += units;
            chosen.insert(skill.name.clone());
        }
    }
    (chosen, used)
}

/// What one carried skill adds to the session: its call's arguments and its text.
fn carried_skill_units(skill: &CarriedSkill<'_>) -> usize {
    text_units(&serde_json::json!({ LOAD_SKILL_ARGUMENT: skill.name }).to_string())
        + text_units(skill.text)
}

/// The end of `text` that fits `room` units: the part nearest what came next.
fn tail_within(text: &str, room: usize) -> &str {
    let mut used = 0usize;
    let mut start = text.len();
    for (index, c) in text.char_indices().rev() {
        let units = if c.is_ascii() { 1 } else { CHARS_PER_TOKEN };
        if used + units > room {
            break;
        }
        used += units;
        start = index;
    }
    &text[start..]
}

/// Build the replacement session around `summary`.
///
/// `selection` was chosen before the summary was asked for. The replacement keeps
/// the system prompt at its head, then the notice and the summary, then the skills
/// the replaced part loaded, then the kept tail verbatim.
///
/// Returns `None` when the replacement would not fit the window: the summary is
/// the model's output, so its size is not ours to assume, and a summary paid for
/// a session the next turn exceeds again is worse than no compaction. The caller
/// ends the run with the session intact instead.
pub fn assemble(selection: Selection<'_>, summary: &str, context_limit: u64) -> Option<Compacted> {
    let dropped_messages = selection.dropped_messages();
    let kept = selection.kept;
    let notice = compaction_notice(dropped_messages, kept.len());
    let limit_units = (context_limit as usize).saturating_mul(CHARS_PER_TOKEN);
    let system_units = selection.system.map(message_units).unwrap_or(0);
    // The replacement has to fit the window it replaces, and the summary is the
    // model's output: its size is not ours to assume. If the system prompt, the
    // notice, the summary and the newest batch -- the smallest keep there is --
    // overflow the limit, a summary would be paid for a session the next turn
    // exceeds again, so the caller ends the run with the session intact instead.
    // Every piece is measured the way `select` measured the kept turns: a notice
    // and a summary written in Japanese cost a token a character too, and a fit
    // check that judged them by their characters would be the looser of two
    // measurements of one window.
    // The carried skills count the same way: they are part of the replacement.
    const NOTICE_JOINER: &str = "\n\n---\n\n";
    let mut summary_text = format!("{notice}{NOTICE_JOINER}{summary}");
    if !selection.skills.is_empty() {
        let note = carried_skills_note(&selection.carried_skills());
        summary_text.push_str(NOTICE_JOINER);
        summary_text.push_str(&note);
    }
    let carried = carried_skill_messages(&selection.skills);
    let carried_units: usize = carried.iter().map(message_units).sum();
    if system_units + text_units(&summary_text) + carried_units + selection.kept_units > limit_units
    {
        return None;
    }

    let mut out = Vec::with_capacity(kept.len() + carried.len() + 2);
    if let Some(system) = selection.system {
        out.push(system.clone());
    }
    out.push(Message::user(&summary_text));
    out.extend(carried);
    out.extend(kept.iter().cloned());
    Some(Compacted {
        messages: out,
        dropped_messages,
    })
}

/// Where the exchange containing `index` begins: the assistant message whose
/// `tool_calls` the tool messages after it answer, or `index` itself when it is
/// not part of a batch.
fn batch_start(messages: &[Message], index: usize) -> usize {
    let mut start = index;
    while start > 0 {
        let previous = &messages[start - 1];
        let previous_is_part = previous.tool_calls.is_some()
            || (previous.role == "tool" && messages[start].role == "tool");
        if !previous_is_part {
            break;
        }
        start -= 1;
    }
    start
}

/// The size of `text`, in [`CHARS_PER_TOKEN`]ths of a token -- the one
/// measurement the recent-turns window and its fit check both use.
///
/// ASCII characters count one each, so four of them are a token. Every other
/// character counts [`CHARS_PER_TOKEN`], which makes it a token on its own.
/// Japanese runs at about one to one and a half tokens a character, so counting a
/// character as one token is the optimistic end of that range: the window is the
/// share it claims at one token a character, and up to half again for denser
/// text. A quarter of a token a character -- what counting bytes came to -- is
/// the error #87 was about.
fn text_units(text: &str) -> usize {
    text.chars()
        .map(|c| if c.is_ascii() { 1 } else { CHARS_PER_TOKEN })
        .sum()
}

/// What one picture costs, in tokens. A provider charges by its pixels, not by the
/// length of its base64, which read as text is larger than whole windows.
const IMAGE_TOKENS: usize = 1_600;

fn block_units(block: &Value) -> usize {
    match block.get("type").and_then(Value::as_str) {
        Some("image" | "image_url") => IMAGE_TOKENS * CHARS_PER_TOKEN,
        _ => text_units(&block.to_string()),
    }
}

/// The size of a message in the units of [`text_units`]: everything the provider is
/// sent with it -- its content, the arguments of any calls it makes, its reasoning,
/// and the provider items a dialect requires back. A thinking-mode provider's
/// reasoning is resent on every turn, so leaving it out made the estimate run far
/// below the prompt the provider measured.
fn message_units(message: &Message) -> usize {
    let text = message.content.as_ref().map(|content| match content {
        Value::String(text) => text_units(text),
        Value::Array(blocks) => blocks.iter().map(block_units).sum(),
        other => text_units(&other.to_string()),
    });
    let calls = message
        .tool_calls
        .as_ref()
        .map(|calls| {
            calls
                .iter()
                .map(|c| text_units(&c.function.arguments))
                .sum::<usize>()
        })
        .unwrap_or(0);
    let reasoning = message.reasoning_content.as_deref().map_or(0, text_units);
    let items: usize = message
        .provider_items
        .iter()
        .flatten()
        .map(|item| text_units(&item.to_string()))
        .sum();
    text.unwrap_or(0) + calls + reasoning + items
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::session::ToolCallFunction;

    /// Module-scope helpers, named for the tests that read them: the session
    /// shapes below are built from these three constructors alone.
    fn user(text: &str) -> Message {
        Message::user(text)
    }

    fn tool(id: &str, text: &str) -> Message {
        Message::tool(id, text)
    }

    /// The two-step fold, in one call. The runner keeps `select` and `assemble`
    /// apart so the summary request can carry only the replaced part; the tests
    /// below have a summary already, so they compose them here.
    fn compact(messages: &[Message], summary: &str, context_limit: u64) -> Option<Compacted> {
        assemble(select(messages, context_limit, 0)?, summary, context_limit)
    }

    fn assistant_with_calls(id: &str, args: &str) -> Message {
        Message::assistant(
            None,
            Some(vec![crate::domain::session::ToolCall {
                id: id.to_string(),
                type_: "function".to_string(),
                function: ToolCallFunction {
                    name: "read".to_string(),
                    arguments: args.to_string(),
                },
            }]),
        )
    }

    /// The recent-turns budget `select` spends when nothing was measured: the
    /// share of the window less the system prompt.
    fn recent_budget_units(messages: &[Message], context_limit: u64) -> usize {
        let system = messages
            .first()
            .filter(|m| m.role == "system")
            .map(message_units)
            .unwrap_or(0);
        (context_limit as f64 * RECENT_SHARE) as usize * CHARS_PER_TOKEN - system
    }

    /// A compaction measured with a large prompt outside the messages -- an ACP CLI's
    /// own instructions and tools -- keeps few enough turns that the compacted prompt,
    /// that share counted, is a third of the window and its summary: the next
    /// compaction is most of the window away, not a few turns (a 200k window, 50k of
    /// the measured prompt outside the messages).
    #[test]
    fn a_large_prompt_outside_the_messages_is_taken_from_the_kept_turns() {
        let mut messages = vec![Message::system("the role"), user("the task")];
        for i in 0..100 {
            messages.extend(turn(i, 4_000));
        }
        let estimated = estimated_prompt_tokens(&messages);
        let outside = 50_000;
        let selection = select(&messages, 200_000, estimated + outside).expect("selects");
        let out = assemble(selection, "summary", 200_000).expect("fits");
        let compacted = estimated_prompt_tokens(&out.messages) + outside;
        assert!(
            (compacted as f64) <= 200_000.0 * RECENT_SHARE + 1_000.0,
            "compacted prompt {compacted}"
        );
        assert!(out.messages.len() > 10, "the recent turns are still kept");
    }

    /// When the provider's own share leaves nothing for the recent turns, the newest
    /// batch is still kept: it is where the resumed run continues from.
    #[test]
    fn the_newest_batch_is_kept_when_nothing_is_left_for_recent_turns() {
        let mut messages = vec![Message::system("the role"), user("the task")];
        for i in 0..20 {
            messages.extend(turn(i, 2_000));
        }
        let estimated = estimated_prompt_tokens(&messages);
        let selection = select(&messages, 100_000, estimated + 90_000).expect("selects");
        assert_eq!(selection.kept.len(), 2, "the newest call and its answer");
        assert_eq!(selection.kept[1].tool_call_id.as_deref(), Some("call-19"));
    }

    /// A session shaped like a real one: turns of [user, assistant+calls, tool].
    fn turn(turn_index: usize, result_chars: usize) -> Vec<Message> {
        vec![
            user(&format!(
                "turn {turn_index}: please look at file {turn_index}"
            )),
            assistant_with_calls(
                &format!("call-{turn_index}"),
                &format!("{{\"path\":\"f{turn_index}\"}}"),
            ),
            tool(&format!("call-{turn_index}"), &"x".repeat(result_chars)),
        ]
    }

    #[test]
    fn no_limit_never_fires() {
        assert!(budget_exceeded(None, Some(1_000_000)).is_none());
        // A limit with no usage reported never fires either: Copilot reports no
        // token counts, and a limit with no measurement must not guess.
        assert!(budget_exceeded(Some(1_000), None).is_none());
    }

    /// Compaction starts at the trigger share of the window, not at its edge: a
    /// prompt that has reached 80% of the limit is compacted before the next turn
    /// has no room left (#299).
    #[test]
    fn the_trigger_fires_at_the_trigger_share_and_past_it() {
        let hit = budget_exceeded(Some(100_000), Some(80_000)).unwrap();
        assert_eq!(hit.prompt_tokens, 80_000);
        assert!(budget_exceeded(Some(100_000), Some(79_999)).is_none());
        assert!(budget_exceeded(Some(100_000), Some(100_000)).is_some());
    }

    /// The second run of #299 in miniature: the provider measured the session
    /// past the limit, and the estimate could not see why. Reasoning is resent on
    /// every turn and was left out of the estimate, so the recent window looked
    /// like it fitted and nothing was summarized. The session must compact.
    #[test]
    fn a_session_measured_past_the_limit_with_reasoning_is_compacted() {
        let mut messages = vec![user("the task")];
        for i in 0..3 {
            let mut turn_messages = turn(i, 100);
            turn_messages[1].reasoning_content = Some("r".repeat(5_000));
            messages.extend(turn_messages);
        }
        let compacted = compact(&messages, "summary", 4_000)
            .expect("the session must compact, not report nothing to summarize");
        assert!(compacted.dropped_messages > 0);
        assert_eq!(
            compacted.messages.len() - 1,
            3,
            "only the newest batch is kept"
        );
    }

    /// Reasoning and provider items are sent to the provider, so they are counted.
    #[test]
    fn the_estimate_counts_reasoning_and_provider_items() {
        let mut message = turn(0, 0).remove(1);
        let plain = estimated_prompt_tokens(std::slice::from_ref(&message));
        message.reasoning_content = Some("r".repeat(4_000));
        message.provider_items = Some(vec![serde_json::json!({ "blob": "b".repeat(4_000) })]);
        let counted = estimated_prompt_tokens(std::slice::from_ref(&message));
        assert!(counted >= plain + 2_000, "plain {plain}, counted {counted}");
    }

    /// A session that is one batch long has nothing before its newest exchange,
    /// so there is nothing to summarize and the compaction is refused.
    #[test]
    fn a_session_of_one_batch_has_nothing_to_summarize() {
        let messages = vec![user(&"x".repeat(20_000))];
        assert!(select(&messages, 1_000, 0).is_none());
    }

    #[test]
    fn a_compaction_keeps_the_recent_turns_and_replaces_the_rest() {
        let mut messages = vec![user("the task")];
        for i in 0..60 {
            messages.extend(turn(i, 100));
        }
        let limit = 4_000; // tokens → 16k units of ASCII text; a third is ~5.3k, about 37 turns
        let out = compact(&messages, "the work so far", limit).unwrap();
        assert!(out.dropped_messages > 0);
        assert_eq!(
            out.messages.len(),
            1 + (messages.len() - out.dropped_messages)
        );
        let text = out.messages[0].content.as_ref().unwrap().as_str().unwrap();
        assert!(text.contains("[session compacted:"));
        assert!(text.contains("the work so far"));
        // The kept suffix is VERBATIM: it is the tail of the original.
        assert_eq!(
            out.messages
                .last()
                .unwrap()
                .content
                .as_ref()
                .unwrap()
                .as_str()
                .unwrap(),
            messages
                .last()
                .unwrap()
                .content
                .as_ref()
                .unwrap()
                .as_str()
                .unwrap()
        );
    }

    /// The system prompt is instructions, not history: a compaction keeps it at the
    /// head and does not count it as replaced (#436). Without it, the rest of the
    /// compacted run has no report contract or dispatch rules.
    #[test]
    fn the_system_prompt_survives_and_is_not_counted_as_dropped() {
        let mut messages = vec![Message::system("You are the agent.")];
        for i in 0..60 {
            messages.extend(turn(i, 100));
        }
        let selection = select(&messages, 4_000, 0).unwrap();
        assert_eq!(selection.system().unwrap().role, "system");
        assert_eq!(
            selection.dropped_messages(),
            selection.replaced().len(),
            "the system prompt is not one of the replaced messages"
        );
        assert!(
            !selection.replaced().iter().any(|m| m.role == "system"),
            "the summary is never asked to rewrite the system prompt"
        );

        let out = assemble(selection, "the work so far", 4_000).unwrap();
        assert_eq!(out.messages[0].role, "system");
        assert_eq!(
            out.messages[0].content.as_ref().unwrap().as_str().unwrap(),
            "You are the agent."
        );
        let notice = out.messages[1].content.as_ref().unwrap().as_str().unwrap();
        assert!(notice.contains("[session compacted:"));
        assert!(notice.contains("the work so far"));
    }

    /// One `load_skill` exchange: the call and its answer.
    fn load(id: &str, name: &str, answer: &str) -> Vec<Message> {
        vec![
            Message::assistant(
                None,
                Some(vec![crate::domain::session::ToolCall {
                    id: id.to_string(),
                    type_: "function".to_string(),
                    function: ToolCallFunction {
                        name: LOAD_SKILL_TOOL.to_string(),
                        arguments: format!("{{\"{LOAD_SKILL_ARGUMENT}\":\"{name}\"}}"),
                    },
                }]),
            ),
            tool(id, answer),
        ]
    }

    fn skill(name: &str, rule: &str) -> String {
        crate::domain::skill::loaded_skill_text(name, rule)
    }

    /// A session that loads `early` skills first and then works long enough that
    /// a 100k-token compaction replaces them: 100 turns of 2,000 characters.
    fn session_loading(early: &[Vec<Message>]) -> Vec<Message> {
        let mut messages = vec![Message::system("the role"), user("the task")];
        for exchange in early {
            messages.extend(exchange.iter().cloned());
        }
        for i in 0..100 {
            messages.extend(turn(i, 2_000));
        }
        messages
    }

    /// The skill answers that follow a compacted session's summary, in order.
    fn carried_answers(compacted: &Compacted) -> Vec<String> {
        let after_summary = &compacted.messages[2..];
        let Some(call) = after_summary.first().and_then(|m| m.tool_calls.as_ref()) else {
            return Vec::new();
        };
        assert!(call.iter().all(|c| c.function.name == LOAD_SKILL_TOOL));
        after_summary[1..=call.len()]
            .iter()
            .map(|m| m.content.as_ref().unwrap().as_str().unwrap().to_string())
            .collect()
    }

    /// A skill is a rule the agent must keep following, so a compaction does not
    /// summarize it away: it follows the summary as the call and the answer that
    /// loaded it, and the summary says so.
    #[test]
    fn a_skill_loaded_before_the_cut_follows_the_summary_verbatim() {
        let messages =
            session_loading(&[load("s1", "conventions", &skill("conventions", "RULE-1"))]);
        let out = compact(&messages, "the work so far", 100_000).expect("compacts");

        assert_eq!(out.messages[0].role, "system");
        let summary = out.messages[1].content.as_ref().unwrap().as_str().unwrap();
        assert!(summary.contains("the skills loaded before this compaction follow"));
        assert!(summary.contains("conventions"));
        assert_eq!(carried_answers(&out), vec![skill("conventions", "RULE-1")]);
        let call = &out.messages[2].tool_calls.as_ref().unwrap()[0];
        assert_eq!(call.function.arguments, r#"{"skill_name":"conventions"}"#);
        assert_eq!(
            out.messages[3].tool_call_id.as_deref(),
            Some(call.id.as_str())
        );
    }

    /// A skill loaded twice is carried once, as it was last loaded.
    #[test]
    fn a_skill_loaded_twice_is_carried_once_as_last_loaded() {
        let messages = session_loading(&[
            load("s1", "conventions", &skill("conventions", "OLD")),
            load("s2", "testing", &skill("testing", "T")),
            load("s3", "conventions", &skill("conventions", "NEW")),
        ]);
        let out = compact(&messages, "summary", 100_000).expect("compacts");

        assert_eq!(
            carried_answers(&out),
            vec![skill("testing", "T"), skill("conventions", "NEW")]
        );
    }

    /// A skill the kept turns loaded is already there verbatim; an answer that is
    /// an error loaded nothing. Neither is carried.
    #[test]
    fn a_skill_still_in_the_kept_turns_or_never_loaded_is_not_carried() {
        let mut messages = session_loading(&[
            load("s1", "conventions", &skill("conventions", "RULE-1")),
            load("s2", "missing", "Error: unknown skill 'missing'"),
        ]);
        messages.extend(load("s3", "conventions", &skill("conventions", "RULE-1")));
        let out = compact(&messages, "summary", 100_000).expect("compacts");

        assert!(
            carried_answers(&out).is_empty(),
            "{:?}",
            carried_answers(&out)
        );
        let summary = out.messages[1].content.as_ref().unwrap().as_str().unwrap();
        assert!(!summary.contains("the skills loaded before this compaction"));
    }

    /// A carried skill survives the next compaction too: it has the shape of a load.
    #[test]
    fn a_carried_skill_survives_the_next_compaction() {
        let messages =
            session_loading(&[load("s1", "conventions", &skill("conventions", "RULE-1"))]);
        let mut once = compact(&messages, "first", 100_000)
            .expect("compacts")
            .messages;
        for i in 100..200 {
            once.extend(turn(i, 2_000));
        }
        let twice = compact(&once, "second", 100_000).expect("compacts again");

        assert_eq!(
            carried_answers(&twice),
            vec![skill("conventions", "RULE-1")]
        );
    }

    /// A carried skill is spent from the recent-turns budget, so the compacted session
    /// is no larger than one that carried none and is not at the trigger again at once
    /// (a 40k-character skill against a 100k-token window).
    #[test]
    fn carried_skills_shrink_the_kept_tail() {
        let rule = "r".repeat(40_000);
        let messages = session_loading(&[load("s1", "big", &skill("big", &rule))]);
        let without = session_loading(&[]);
        let selection = select(&messages, 100_000, 0).expect("selects");
        let plain = select(&without, 100_000, 0).expect("selects");
        assert_eq!(selection.carried_skills(), vec!["big"]);
        let budget = recent_budget_units(&messages, 100_000) as f64;
        let skill_units: usize = selection.skills.iter().map(carried_skill_units).sum();
        assert!((selection.kept_units + skill_units) as f64 <= budget);
        assert!(selection.kept_units + skill_units <= plain.kept_units);

        let out = assemble(selection, "summary", 100_000).expect("fits");
        assert!(
            (estimated_prompt_tokens(&out.messages) as f64) < 100_000.0 * TRIGGER_SHARE,
            "the compacted session must not ask for the next compaction at once"
        );
    }

    /// A skill larger than half the recent-turns budget is not carried: the summary
    /// covers it as any other replaced message, and the compaction goes ahead instead
    /// of being refused for not fitting.
    #[test]
    fn a_skill_too_large_to_carry_is_left_to_the_summary() {
        let messages = session_loading(&[load("s1", "big", &skill("big", &"r".repeat(100_000)))]);
        let selection = select(&messages, 100_000, 0).expect("selects");
        assert!(selection.carried_skills().is_empty());
        let out = assemble(selection, "summary", 100_000).expect("compacts");
        assert!(carried_answers(&out).is_empty());
        let summary = out.messages[1].content.as_ref().unwrap().as_str().unwrap();
        assert!(!summary.contains("the skills loaded before this compaction follow"));
    }

    /// The newest batch is kept whatever it costs; a skill is not carried into the room
    /// that batch already takes.
    #[test]
    fn no_skill_is_carried_into_the_newest_batchs_room() {
        let mut messages =
            session_loading(&[load("s1", "conventions", &skill("conventions", "RULE-1"))]);
        messages.extend(turn(999, 140_000));
        let selection = select(&messages, 100_000, 0).expect("selects");
        assert!(selection.carried_skills().is_empty());
    }

    /// The thinking the summary request carries is held to the room the request leaves
    /// of the window: the newest whole, the next cut to its end, older dropped.
    #[test]
    fn the_summary_request_holds_thinking_to_the_room_newest_first() {
        let mut messages = session_loading(&[]);
        let thoughts = [
            (3, format!("OLDEST{}", "a".repeat(200_000))),
            (6, format!("{}MIDDLE-END", "b".repeat(200_000))),
            (9, format!("{}NEWEST", "c".repeat(150_000))),
        ];
        for (index, thought) in &thoughts {
            assert!(messages[*index].tool_calls.is_some());
            messages[*index].thought = Some(thought.clone());
        }
        let selection = select(&messages, 100_000, 0).expect("selects");
        let room = selection.thinking_room;
        assert!(room > 150_006 && room < 350_000, "room {room}");
        let request = selection.replaced_for_summary();
        let carried: usize = request
            .iter()
            .filter_map(|m| m.thought.as_deref())
            .map(text_units)
            .sum();
        assert!(carried <= room);
        assert_eq!(
            request[9 - 1].thought.as_deref(),
            Some(thoughts[2].1.as_str())
        );
        let middle = request[6 - 1].thought.as_deref().expect("cut, not dropped");
        assert!(middle.ends_with("MIDDLE-END") && middle.len() < thoughts[1].1.len());
        assert_eq!(request[3 - 1].thought, None);
    }

    /// The room for thinking ends where the request, thinking counted at a token and a
    /// half a character, reaches the trigger share: a thought of exactly the room is
    /// carried whole, one character more is cut, and even Japanese thinking leaves the
    /// summary's output its share of the window.
    #[test]
    fn the_thinking_room_stops_the_request_at_the_trigger() {
        let messages = session_loading(&[]);
        let selection = select(&messages, 100_000, 0).expect("selects");
        let request_units = message_units(&messages[0])
            + selection.replaced.iter().map(message_units).sum::<usize>()
            + text_units(&summary_prompt(selection.kept.len(), &[]));
        let ceiling = (100_000.0 * CHARS_PER_TOKEN as f64 * TRIGGER_SHARE) as usize;
        let room = selection.thinking_room;
        assert_eq!(room, (ceiling - request_units) * 2 / 3);

        let carried = |thought: String| {
            let mut messages = messages.clone();
            messages[3].thought = Some(thought);
            let selection = select(&messages, 100_000, 0).expect("selects");
            selection.replaced_for_summary()[3 - 1]
                .thought
                .clone()
                .unwrap_or_default()
        };
        assert_eq!(carried("t".repeat(room)).len(), room);
        assert_eq!(carried(format!("X{}", "t".repeat(room))), "t".repeat(room));

        let japanese = carried("読".repeat(room));
        let japanese_tokens = japanese.chars().count() as f64 * 1.5;
        let request_tokens = request_units as f64 / CHARS_PER_TOKEN as f64 + japanese_tokens;
        assert!(
            request_tokens <= 100_000.0 * TRIGGER_SHARE,
            "request {request_tokens}"
        );
    }

    /// A skill the kept turns load takes nothing from the budget for carried skills:
    /// it is counted once, as part of the turns that hold it, and the kept tail fills
    /// the recent-turns share to within one turn.
    #[test]
    fn a_skill_in_the_kept_turns_is_not_counted_twice() {
        let mut messages = session_loading(&[]);
        messages.extend(load("s1", "big", &skill("big", &"r".repeat(40_000))));
        messages.extend(turn(200, 2_000));
        let selection = select(&messages, 100_000, 0).expect("selects");
        assert!(selection.carried_skills().is_empty());
        assert!(
            selection
                .kept
                .iter()
                .any(|m| m.tool_call_id.as_deref() == Some("s1")),
            "the load is kept"
        );
        let budget = recent_budget_units(&messages, 100_000);
        let one_turn: usize = turn(0, 2_000).iter().map(message_units).sum();
        assert!(
            selection.kept_units + one_turn > budget,
            "kept {} of {budget}",
            selection.kept_units
        );
    }

    /// The end of a thought kept within a room counts a non-ASCII character as a token.
    #[test]
    fn a_thoughts_end_is_measured_like_the_window() {
        assert_eq!(tail_within("abc読了def", 3), "def");
        assert_eq!(tail_within("abc読了def", 7), "了def");
        assert_eq!(tail_within("abc", 0), "");
    }

    /// The summary request names the carried skills, so the summary does not restate them.
    #[test]
    fn the_summary_prompt_names_the_carried_skills() {
        let prompt = summary_prompt(3, &["conventions", "testing"]);
        assert!(prompt.contains("(conventions, testing) are carried verbatim"));
        assert!(!summary_prompt(3, &[]).contains("carried verbatim"));
    }

    /// The summary prompt names the kept count, which is only knowable because the
    /// selection is made before the summary is asked for (#436).
    #[test]
    fn the_summary_prompt_names_the_kept_count() {
        let prompt = summary_prompt(7, &[]);
        assert!(prompt.contains("The final 7 messages"));
        assert!(prompt.contains("system prompt is preserved"));
    }

    /// A `tool` message answers its assistant message's `tool_calls`, and a
    /// selection that kept the call and dropped the answer (or the reverse) is a
    /// conversation no provider accepts. The kept range extends back to the
    /// assistant that opened the oldest kept batch.
    #[test]
    fn the_kept_suffix_never_splits_a_tool_batch() {
        // Limit 100_000 tokens → 400k units; a third is ~133k of recent budget:
        // with 2,000-character results, several turns are kept and several are
        // dropped -- both sides of the boundary exist, which is what this test
        // needs.
        let mut messages = vec![user("the task")];
        for i in 0..100 {
            messages.extend(turn(i, 2_000));
        }
        let out = compact(&messages, "summary", 100_000).unwrap();
        let kept = &out.messages[1..];
        // Every tool message in the kept suffix is preceded (possibly across other
        // tool messages) by the assistant carrying its tool_call id.
        for (i, m) in kept.iter().enumerate() {
            if m.role != "tool" {
                continue;
            }
            let id = m.tool_call_id.as_ref().unwrap();
            let answered = kept[..i].iter().rev().any(|earlier| {
                earlier
                    .tool_calls
                    .as_ref()
                    .is_some_and(|calls| calls.iter().any(|c| &c.id == id))
            });
            assert!(
                answered,
                "tool message answering {id} kept without its call"
            );
        }
        // And the first kept message opens a batch: an assistant with calls, or a
        // user turn -- never a bare tool result whose call was dropped.
        assert_ne!(kept.first().unwrap().role, "tool");
    }

    /// A session whose smallest replacement still overflows the window has no
    /// compaction to offer: a summary would be paid for a session the next turn
    /// exceeds again. `None` is the caller's signal to end the run with the
    /// session intact.
    #[test]
    fn a_session_whose_smallest_replacement_overflows_is_not_compacted() {
        // Limit 1_000 tokens → 4k units total → ~1.3k of recent budget.
        // Every turn below is larger than that budget on its own, so the walk
        // keeps the newest batch; the notice and summary on top of it still
        // exceed the 4k window, so there is nothing to offer.
        let mut messages = vec![user("the task")];
        for i in 0..3 {
            messages.extend(turn(i, 5_000));
        }
        assert!(compact(&messages, "summary", 1_000).is_none());
    }

    /// A session whose estimate fits the recent window is still compacted when the
    /// trigger has fired: only the newest batch is kept, and the older turns are
    /// summarized. Refusing here left a measured overflow with nothing to do (#299).
    #[test]
    fn a_session_that_fits_the_recent_window_keeps_only_its_newest_batch() {
        let mut messages = vec![user("the task")];
        for i in 0..3 {
            messages.extend(turn(i, 100));
        }
        // ~430 units, far under a third of 4,000 tokens (16k units). The newest
        // batch is the assistant call and its answer: two messages.
        let out = compact(&messages, "summary", 4_000).unwrap();
        assert!(out.dropped_messages > 0);
        assert_eq!(out.messages.len() - 1, 2, "only the newest batch is kept");
    }

    /// The observed failure (#441): the summary succeeded, only the newest batch
    /// fit the recent budget, and the old `batches <= 1` refusal threw the work
    /// away. One batch is the anchor the resumed run needs; the replacement fits
    /// the window, so it is a compaction.
    #[test]
    fn a_single_kept_batch_is_enough_when_the_replacement_fits() {
        let mut messages = vec![user("the task")];
        for i in 0..3 {
            messages.extend(turn(i, 100));
        }
        messages.extend(turn(3, 5_300));

        // 4,000 tokens → 16k units, ~5.3k of recent budget: the newest batch
        // (~5.3k) is the only one that fits, and everything older is dropped.
        let out = compact(&messages, "summary", 4_000).unwrap();
        assert!(out.dropped_messages > 0);
        assert_eq!(out.messages.len() - 1, 2, "only the newest batch is kept");
    }

    /// The recent window is a third of the FULL window. The budget used to divide
    /// by `CHARS_PER_TOKEN` instead of multiplying it, making the window a
    /// forty-eighth -- the observed session then kept one batch where it should
    /// have kept dozens.
    #[test]
    fn the_recent_window_is_a_third_of_the_full_window() {
        let mut messages = vec![user("the task")];
        for i in 0..40 {
            messages.extend(turn(i, 100));
        }
        // 4,000 tokens → 16k units; a third is ~5.3k, about 37 turns.
        let out = compact(&messages, "s", 4_000).unwrap();
        let kept = out.messages.len() - 1;
        assert!(out.dropped_messages > 0);
        assert!(kept > 60, "kept {kept} messages; expected dozens of turns");
    }

    /// The one measurement the recent window and its fit check share: four ASCII
    /// characters are a token, and a character of anything else is one.
    #[test]
    fn the_estimate_counts_ascii_at_four_characters_to_the_token() {
        assert_eq!(text_units("abcd"), CHARS_PER_TOKEN);
        assert_eq!(text_units("あa"), CHARS_PER_TOKEN + 1);
        // Bytes are not the measurement: these four Japanese characters are twelve
        // bytes, and a count of bytes would measure them as three tokens.
        assert_eq!("あいうえ".len(), 12);
        assert_eq!(text_units("あいうえ"), CHARS_PER_TOKEN * 4);
        assert_eq!(message_units(&user("あいうえ")), CHARS_PER_TOKEN * 4);
    }

    /// The measured failure (#86, #87): a session written in Japanese. A character
    /// there is about a token, so a window sized by characters kept several times
    /// the third it claims -- a third of a 20,000-token window was 26,667
    /// characters, which is 26,667 tokens of Japanese.
    #[test]
    fn a_japanese_session_keeps_a_third_of_the_window_in_tokens() {
        let mut messages = vec![user("the task")];
        for i in 0..60 {
            messages.push(user(&format!("{i}:{}", "あ".repeat(1_000))));
        }
        let selection = select(&messages, 20_000, 0).unwrap();
        // What was kept, in tokens rather than in the estimate's units: Japanese
        // is about a token a character, so here the characters ARE the tokens.
        // The third of the window is 6,667 of them, and measuring these in bytes
        // -- the way this used to -- left 8,000 tokens of them inside the budget.
        let kept_tokens: usize = selection
            .kept
            .iter()
            .map(|m| {
                m.content
                    .as_ref()
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .chars()
                    .count()
            })
            .sum();
        assert!(
            kept_tokens <= 20_000 / 3,
            "kept {kept_tokens} tokens of Japanese against the {}-token share",
            20_000 / 3
        );
        assert!(
            selection.kept_messages() > 1,
            "the recent window still keeps the turns the run continues from"
        );
    }

    /// `assemble` judges the replacement with the same measurement `select` sized
    /// the kept turns with. The same number of characters is a quarter of the
    /// window in ASCII and the whole of it in Japanese, so a Japanese summary the
    /// character arithmetic would have accepted is refused.
    #[test]
    fn the_fit_check_measures_japanese_the_way_the_selection_does() {
        let mut messages = vec![user("the task")];
        for i in 0..60 {
            messages.push(user(&format!("{i}:{}", "あ".repeat(1_000))));
        }
        // 20,000 tokens → 80k units of window, ~24k of it the six kept messages.
        let japanese = "あ".repeat(20_000); // 80k units on its own
        assert!(assemble(select(&messages, 20_000, 0).unwrap(), &japanese, 20_000).is_none());
        let ascii = "a".repeat(20_000); // 20k units: a quarter of the window
        assert!(assemble(select(&messages, 20_000, 0).unwrap(), &ascii, 20_000).is_some());
    }

    /// The summary is the model's output, so its size is not ours to assume. One
    /// that does not fit the window is not a compaction -- the caller ends with
    /// the session intact instead.
    #[test]
    fn a_summary_that_does_not_fit_the_window_is_not_compacted() {
        let mut messages = vec![user("the task")];
        for i in 0..60 {
            messages.extend(turn(i, 100));
        }
        let summary = "x".repeat(20_000);
        assert!(compact(&messages, &summary, 4_000).is_none());
    }

    #[test]
    fn the_notice_counts_what_it_dropped_and_kept() {
        // Limit 500 tokens → 2k units total, ~666 of recent budget:
        // several turns are dropped and several kept.
        let mut messages = vec![user("the task")];
        for i in 0..10 {
            messages.extend(turn(i, 50));
        }
        let out = compact(&messages, "s", 500).unwrap();
        let dropped = out.dropped_messages;
        let kept = out.messages.len() - 1;
        let text = out.messages[0].content.as_ref().unwrap().as_str().unwrap();
        assert!(text.contains(&format!("{dropped} earliest messages")));
        assert!(text.contains(&format!("{kept} most recent messages")));
    }
}
