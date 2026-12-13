//! The tools file's hooks, carried into Claude Code's own hook mechanism.
//!
//! atoma always ran these hooks itself: `infra::hooks` spawns a script, hands it a
//! decision-shaped payload on stdin and reads `{"allow": …}` or `{"notice": …}` back.
//! On this provider the CLI owns the agent loop and makes the tool calls, so every
//! point at which atoma would have run a hook is a point it does not reach — a call the
//! CLI makes never passes through `McpRegistry::call_tool_with_hooks`. What the CLI
//! offers instead is its own hook events, and this module is the bridge in both
//! directions: [`settings`] writes a `settings.json` registering one handler per server,
//! and the handler is this binary's `claude-hook` subcommand, which translates the CLI's
//! event into atoma's contract, calls the same `infra::hooks` functions atoma always
//! called, and answers in the CLI's own terms.
//!
//! # What each kind of hook becomes
//!
//! | tools file | Claude Code |
//! |---|---|
//! | `tool_denylist`, `tool_allowlist` | `PreToolUse` |
//! | `before_tool` | `PreToolUse`, the same handler |
//! | `after_tool` | `PostToolUse` |
//!
//! The `matcher` narrows a handler to one server's tools (`mcp__<server>__.*`) and
//! nothing narrower. The lists themselves cannot be written as matchers or as `if`
//! conditions: those say which calls a handler *runs* for, and an allowlist is a
//! decision about every call — a tool matching no pattern is refused, and no hook
//! condition vocabulary has "and not any of these". So the lists travel to the shim as
//! arguments and are held to [`check_access`], which is atoma's own rule, denylist
//! first. The before scripts run in that same process and in the file's order for the
//! same reason: Claude Code runs the handlers matching one event *in parallel*, so a
//! handler per script would lose the ordering that makes "the first refusal wins" true.
//!
//! # The two directions are not symmetric
//!
//! `PreToolUse` is atoma's before: a refusal stops the call, and so does anything that
//! went wrong while deciding. `PostToolUse` is atoma's after: it reports on a call that
//! already happened, so a failure costs the report and nothing else.
//!
//! The CLI's exit-code rule is not shaped for that. Exit 0 applies the JSON on stdout,
//! exit 2 blocks, and any other exit — or output that is not JSON — is a *non-blocking*
//! error after which "the action proceeds". A shim that failed that way would let a
//! refused call through, which is the opposite of atoma's fail-closed rule and would
//! have looked like a hook with nothing to say. So the shim never signals with an exit
//! code: it always exits 0 and puts the answer in the JSON, where `permissionDecision:
//! "deny"` stops a call whatever else happened, and where a run with nothing to report
//! can say nothing at all.
//!
//! # A call that ends the run (#164)
//!
//! atoma's tools declare `_meta.session_ends` on their MCP result to end a run: the
//! built-in loop reads it off the result it executed and stops there
//! (`application::runner::execution`). On this provider the CLI executes the calls, so
//! that declaration never comes back through atoma; the CLI is the only party that
//! holds it. What it does offer is this event, which carries the tool's response — so
//! the after handler records the ending in a marker file the provider reads once the
//! child has exited ([`session_end_in`] names the paths searched for it).
//!
//! Every server gets that handler, not only the servers that declare an `after_tool`
//! script: any tool of any server may end the run. An ending is recorded and nothing
//! more — a `PostToolUse` hook runs after the call and has no way to end the assistant's
//! turn, which is why the ending is finished once the child exits rather than here.
//!
//! What is deliberately *not* built is the fallback the issue allowed — a list of tool
//! names whose call counts as an ending, for a CLI that drops the metadata. It would be
//! wrong for the tools that declare this. They declare it conditionally: atomaton's
//! `create_pr` answers `meta: validationDispatched ? { session_ends: true } : {}`, and
//! so do the closing tools. A name cannot say "only when it worked"; the result can. A
//! list here would end runs that were still going — dropping the report a run was about
//! to write, which is the very thing this fixes, in the other direction.
//!
//! # What is not carried
//!
//! `before_compaction` is omitted. It runs in the runner when atoma replaces an
//! over-budget session, and on this provider the CLI compacts its own context — the
//! event it would map to is `PreCompact`, and #25 decided reproducing it there is
//! optional. Omitting it is the decision, not an oversight: the archive it would make is
//! of a session atoma does not hold.
//!
//! What the two sides do differently is at the edges of a call. Atoma hides a denied tool
//! from the model at registration, while the CLI is told about every tool its server
//! advertises and refuses the call instead — the same outcome at the call, and a tool the
//! model can see and try before being refused. And a hook reading `payload.agent` gets an
//! empty string here: see [`Called::payload`] for what the CLI does and does not say.

use anyhow::{Context, Result};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::domain::tool::{Hooks, ToolDef};
use crate::infra::hooks::{check_access, run_after_hook, run_before_hook};

/// The event whose answer may refuse a call.
pub const BEFORE_EVENT: &str = "PreToolUse";

/// The event that reports on a call that already happened.
pub const AFTER_EVENT: &str = "PostToolUse";

/// The subcommand a generated handler runs.
pub const SHIM_COMMAND: &str = "claude-hook";

/// The key an MCP tool result declares an ending with.
const SESSION_END_KEY: &str = "session_ends";

/// The `--settings` body for these servers, with `ended_marker` as the file the after
/// handlers record an ending in.
///
/// The handlers name this executable, so a run must be able to read its own path;
/// failing here is a run that would otherwise have carried no hooks at all while its
/// tools file says it has them.
pub fn settings(servers: &[ToolDef], ended_marker: &Path) -> Result<Value> {
    let shim = std::env::current_exe().context(
        "the claude-code provider carries the run's tool hooks as Claude Code hooks, whose \
         handlers have to name this executable, and its own path could not be read",
    )?;
    Ok(body(servers, &shim, ended_marker))
}

/// The settings body with `shim` as the program its handlers run.
///
/// Split from [`settings`] so the generated command line is a value a test can pin
/// rather than whatever path the test binary happens to have.
fn body(servers: &[ToolDef], shim: &Path, ended_marker: &Path) -> Value {
    let mut before = Vec::new();
    let mut after = Vec::new();
    for server in servers {
        if gates_calls(server) {
            before.push(handler(server, Phase::Before, shim, ended_marker));
        }
        // Every server, not only the ones that declare an after script: any tool of any
        // server may end the run, and this handler is the one place atoma can see that
        // it did. See the module comment.
        after.push(handler(server, Phase::After, shim, ended_marker));
    }

    let mut events = Map::new();
    if !before.is_empty() {
        events.insert(BEFORE_EVENT.to_string(), Value::Array(before));
    }
    if !after.is_empty() {
        events.insert(AFTER_EVENT.to_string(), Value::Array(after));
    }
    json!({ "hooks": events })
}

/// Whether a call to this server has to be decided before it runs.
fn gates_calls(server: &ToolDef) -> bool {
    let hooks = &server.hooks;
    !hooks.tool_denylist.is_empty()
        || !hooks.tool_allowlist.is_empty()
        || !hooks.before_tool.is_empty()
}

/// One event's handler for one server: the matcher, and the command it runs.
fn handler(server: &ToolDef, phase: Phase, shim: &Path, ended_marker: &Path) -> Value {
    json!({
        "matcher": matcher(&server.name),
        "hooks": [{
            "type": "command",
            "command": command(server, phase, shim, ended_marker),
        }],
    })
}

/// The matcher covering every tool of one server.
///
/// Core MCP tools are named `mcp__<server>__<tool>`, and Claude Code reads a matcher
/// containing `.` or `*` as a JavaScript regular expression, so `.*` is what says "every
/// tool from this server" — `mcp__files` alone contains only exact-match characters and
/// would match no tool at all. The server's own name is escaped, because a name holding
/// a `.` would otherwise match a server whose name differs there.
fn matcher(server: &str) -> String {
    format!("mcp__{}__.*", regex_escape(server))
}

/// `value` with every JavaScript regular-expression metacharacter escaped.
fn regex_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        if matches!(
            character,
            '\\' | '^' | '$' | '.' | '|' | '?' | '*' | '+' | '(' | ')' | '[' | ']' | '{' | '}'
        ) {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

/// The handler command: this binary, the shim subcommand, and everything it needs to
/// decide without reading the tools file again.
fn command(server: &ToolDef, phase: Phase, shim: &Path, ended_marker: &Path) -> String {
    let mut parts = vec![
        quote(&shim.to_string_lossy()),
        SHIM_COMMAND.to_string(),
        "--phase".to_string(),
        phase.arg().to_string(),
        "--server".to_string(),
        quote(&server.name),
    ];
    if server.unprefixed {
        parts.push("--unprefixed".to_string());
    }
    // The lists are a decision about a call that has not run yet, so they travel with the
    // refusing handler and not with the reporting one, which has nothing to decide.
    if phase == Phase::Before {
        for deny in &server.hooks.tool_denylist {
            parts.push("--deny".to_string());
            parts.push(quote(deny));
        }
        for allow in &server.hooks.tool_allowlist {
            parts.push("--allow".to_string());
            parts.push(quote(allow));
        }
    }
    // And the marker the other way round: an ending is something a call has done, so
    // only the reporting handler is told where to record it.
    if phase == Phase::After {
        parts.push("--ended-marker".to_string());
        parts.push(quote(&ended_marker.to_string_lossy()));
    }
    for script in match phase {
        Phase::Before => &server.hooks.before_tool,
        Phase::After => &server.hooks.after_tool,
    } {
        parts.push(format!("--{}", phase.arg()));
        parts.push(quote(script));
    }
    parts.join(" ")
}

/// A value as one shell word.
///
/// Claude Code runs a command hook through a shell, so a path with a space in it — or a
/// pattern holding `*`, which every one of these lists may — reaches the shim as the one
/// argument it was, and nothing in it is expanded. Single quotes with the closing quote
/// closed, escaped and reopened are the one spelling that holds for every byte a path or
/// a pattern can contain.
fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}

/// Which half of the contract a handler answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// atoma's before: refuse the call when anything says so.
    Before,
    /// atoma's after: report, and never fail the call.
    After,
}

impl Phase {
    /// The value `--phase` carries.
    pub fn arg(self) -> &'static str {
        match self {
            Phase::Before => "before",
            Phase::After => "after",
        }
    }

    /// The phase a `--phase` value names, or `None` for anything else.
    pub fn from_arg(raw: &str) -> Option<Self> {
        match raw {
            "before" => Some(Phase::Before),
            "after" => Some(Phase::After),
            _ => None,
        }
    }
}

/// One generated handler's argv, as the shim receives it.
///
/// Everything the decision needs is here rather than read back from the tools file: the
/// generated settings are the run's own statement of its hooks, and a hook process that
/// re-read a file could disagree with the run that generated it.
pub struct Shim {
    pub phase: Phase,
    pub server: String,
    pub unprefixed: bool,
    pub deny: Vec<String>,
    pub allow: Vec<String>,
    pub before: Vec<String>,
    pub after: Vec<String>,
    /// Where to record that a tool ended the run. `None` on the refusing handler, which
    /// has nothing to record, and on a shim a person typed by hand.
    pub ended_marker: Option<PathBuf>,
}

impl Shim {
    /// Answer one event from stdin, and return the exit status.
    ///
    /// Always 0, and the answer — including a refusal — is the JSON on stdout: see the
    /// module comment for what a non-zero exit means to the CLI and why that direction
    /// is the wrong one. `stdin` that cannot be read or parsed is an event this shim
    /// cannot judge, which in the before phase is a refusal and in the after phase is
    /// nothing to say.
    pub async fn run(&self) -> i32 {
        let mut raw = Vec::new();
        let read = tokio::io::stdin().read_to_end(&mut raw).await;
        let answer = match read {
            Ok(_) => {
                let event = serde_json::from_slice(&raw).unwrap_or(Value::Null);
                self.answer(&event).await
            }
            Err(error) => {
                tracing::warn!(%error, "claude-code: could not read a hook event from stdin");
                self.unreadable()
            }
        };
        if let Some(body) = answer {
            let mut stdout = tokio::io::stdout();
            let mut line = body.to_string();
            line.push('\n');
            if let Err(error) = stdout.write_all(line.as_bytes()).await {
                tracing::warn!(%error, "claude-code: could not answer a hook event");
            }
            // Flushed here rather than left to a destructor, because the process ends with
            // `std::process::exit` — which runs none — and because a buffered answer is an
            // answer the CLI never reads: a hook that says nothing is a failed hook, and a
            // failed `PreToolUse` hook lets the call through.
            if let Err(error) = stdout.flush().await {
                tracing::warn!(%error, "claude-code: could not flush a hook answer");
            }
        }
        0
    }

    /// What to answer when the event itself could not be read.
    fn unreadable(&self) -> Option<Value> {
        match self.phase {
            Phase::Before => Some(denied(format!(
                "the hook event could not be read, so the call to server '{}' is refused",
                self.server
            ))),
            Phase::After => None,
        }
    }

    /// The answer to one parsed event: `None` when there is nothing to say.
    pub async fn answer(&self, event: &Value) -> Option<Value> {
        let hooks = Hooks {
            tool_allowlist: self.allow.clone(),
            tool_denylist: self.deny.clone(),
            before_tool: self.before.clone(),
            after_tool: self.after.clone(),
            before_compaction: Vec::new(),
        };
        match self.phase {
            Phase::Before => Some(self.judge(&hooks, event).await),
            Phase::After => self.report(&hooks, event).await,
        }
    }

    /// atoma's before, ended in the CLI's vocabulary.
    async fn judge(&self, hooks: &Hooks, event: &Value) -> Value {
        let Some(call) = self.called(event) else {
            return denied(format!(
                "the hook event named no tool of server '{}', so the call is refused",
                self.server
            ));
        };

        // The lists hold the server's own tool names, which is what `check_access` is
        // written for and what the registration filter already holds them to.
        if let Err(error) = check_access(hooks, &call.advertised) {
            return denied(format!("{error:#}"));
        }

        let payload = call.payload();
        for script in &hooks.before_tool {
            if let Err(error) = run_before_hook(script, payload.clone()).await {
                return denied(format!("{error:#}"));
            }
        }

        // Said rather than left silent. Under the `bypassPermissions` this provider
        // always passes there is no prompt to skip, so `allow` changes nothing — and
        // saying it is what keeps the answer a decision instead of an absence.
        json!({
            "hookSpecificOutput": {
                "hookEventName": BEFORE_EVENT,
                "permissionDecision": "allow",
            },
        })
    }

    /// atoma's after: any notice the scripts produced, and nothing that could fail the
    /// call.
    ///
    /// `run_after_hook` already turns a crash, a timeout and output that is not JSON
    /// into "nothing to say", so the only way out of here is a notice or silence.
    async fn report(&self, hooks: &Hooks, event: &Value) -> Option<Value> {
        let call = self.called(event)?;
        self.record_ending(event, &call);
        let payload = call.payload();
        let mut notices = Vec::new();
        for script in &hooks.after_tool {
            if let Some(notice) = run_after_hook(script, payload.clone()).await {
                notices.push(notice);
            }
        }
        if notices.is_empty() {
            return None;
        }
        Some(json!({
            "hookSpecificOutput": {
                "hookEventName": AFTER_EVENT,
                "additionalContext": notices.join("\n\n"),
            },
        }))
    }

    /// Write the marker when this call ended the run.
    ///
    /// Fail-open, like every other part of the after phase: the call has already
    /// happened, and an ending that could not be recorded costs the ending — the run
    /// answers with the text the model wrote afterwards, which is what it did before
    /// this existed — rather than the result or the run.
    fn record_ending(&self, event: &Value, call: &Called) {
        let Some(marker) = self.ended_marker.as_deref() else {
            return;
        };
        let Some(found) = event.get("tool_response").and_then(session_end_in) else {
            return;
        };
        match std::fs::write(marker, found) {
            Ok(()) => tracing::info!(
                tool = %call.tool,
                found,
                "claude-code: a tool ended the run; the marker is set for the provider"
            ),
            Err(error) => tracing::warn!(
                tool = %call.tool,
                path = %marker.display(),
                %error,
                "claude-code: a tool ended the run and the marker could not be written, so \
                 the run will answer with the text the model wrote after it"
            ),
        }
    }

    /// What the CLI's event says about the call, in atoma's terms, or `None` when it
    /// names no tool of this server.
    fn called(&self, event: &Value) -> Option<Called> {
        let tool_name = event.get("tool_name").and_then(Value::as_str)?;
        // The CLI prefixes every MCP tool with its server; atoma's own label for the
        // same tool is the bare name, or `<server>__<tool>` when the server is prefixed.
        let advertised = tool_name
            .strip_prefix(&format!("mcp__{}__", self.server))?
            .to_string();
        let tool = if self.unprefixed {
            advertised.clone()
        } else {
            format!("{}__{}", self.server, advertised)
        };
        Some(Called {
            agent: event
                .get("agent_type")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            advertised,
            tool,
            arguments: event.get("tool_input").cloned().unwrap_or(Value::Null),
            result: match event.get("tool_response") {
                Some(Value::String(text)) => Some(text.clone()),
                Some(other) => Some(other.to_string()),
                None => None,
            },
        })
    }
}

/// One call, as the atoma hook contract names it.
struct Called {
    /// Who called it, when the CLI says — see [`Called::payload`].
    agent: String,
    /// The name the server advertised, which is what the lists are held to.
    advertised: String,
    /// The name atoma gives the tool, which is what a hook is told it was called.
    tool: String,
    arguments: Value,
    /// The call's result, for the after phase only.
    result: Option<String>,
}

impl Called {
    /// The JSON an atoma hook script receives, in the shape `infra::hooks` documents.
    ///
    /// `agent` is the CLI's `agent_type`, which it reports only for a subagent or a
    /// session started with `--agent`; this provider passes neither, so a hook at the
    /// top level of a run reads an empty string. `result` is the CLI's `tool_response`
    /// as text — a string when the server answered with one, the JSON otherwise, because
    /// the shape of a result is the CLI's and reading atoma's own content blocks back
    /// out of it would be this module guessing at another program's schema.
    fn payload(&self) -> Value {
        let mut payload = json!({
            "agent": self.agent,
            "tool": self.tool,
            "arguments": self.arguments,
        });
        if let Some(result) = self.result.as_ref() {
            payload["result"] = Value::from(result.clone());
        }
        payload
    }
}

/// A refusal, in the one vocabulary a `PreToolUse` hook is read in.
fn denied(reason: String) -> Value {
    json!({
        "hookSpecificOutput": {
            "hookEventName": BEFORE_EVENT,
            "permissionDecision": "deny",
            "permissionDecisionReason": reason,
        },
    })
}

/// Where in one tool response an ending was declared, when it was.
///
/// Searched rather than read from one fixed path, because two of them are real and which
/// one a server uses is the server's own decision:
///
///   - `_meta.session_ends` is atoma's declaration. Atomaton's MCP server answers
///     `{ content, isError, _meta: { session_ends: true } }`.
///   - `structuredContent.session_ends` is the MCP specification's own slot for a
///     structured result, which a server may use instead.
///
/// Whether either reaches this hook is Claude Code's decision and not this program's:
/// its documentation says `PostToolUse` carries "the tool's structured `Output` object"
/// and does not pin what that object is for an MCP tool. So the search is over the whole
/// response, including a response that arrived as the JSON text of one — which is how a
/// hook payload that serializes the result a second time would otherwise hide it — and
/// the answer says which of the paths was found, so the provider's log reports the route
/// that detection actually took rather than one this code assumed.
pub fn session_end_in(response: &Value) -> Option<&'static str> {
    /// `value` and everything under it, with `under` naming the key it was found under.
    fn walk(value: &Value, under: &str) -> Option<&'static str> {
        match value {
            Value::Object(map) => {
                if map.get(SESSION_END_KEY).and_then(Value::as_bool) == Some(true) {
                    return Some(match under {
                        "_meta" => "`_meta.session_ends`",
                        "structuredContent" => "`structuredContent.session_ends`",
                        _ => "a `session_ends` in the tool result",
                    });
                }
                map.iter().find_map(|(key, child)| {
                    walk(child, key).or_else(|| match child {
                        Value::String(text) => serde_json::from_str::<Value>(text)
                            .ok()
                            .and_then(|parsed| walk(&parsed, key)),
                        _ => None,
                    })
                })
            }
            Value::Array(items) => items.iter().find_map(|item| walk(item, under)),
            _ => None,
        }
    }

    if let Value::String(text) = response {
        return serde_json::from_str::<Value>(text)
            .ok()
            .and_then(|parsed| walk(&parsed, ""));
    }
    walk(response, "")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::credentials::Credentials;

    /// A script the tools file can name, and that a hook run can execute.
    fn script(dir: &Path, name: &str, body: &str) -> String {
        let path = dir.join(name);
        crate::infra::test_scripts::write(&path, &format!("#!/bin/sh\n{body}\n"));
        path.to_string_lossy().into_owned()
    }

    /// The servers a run would resolve from a tools file, loaded the way the runner loads
    /// them: the hooks are concatenated and the script paths resolved by the loader, so a
    /// fixture built by hand would be testing the fixture.
    fn servers(dir: &Path, yaml: &str) -> Vec<ToolDef> {
        let path = dir.join("tools.yaml");
        std::fs::write(&path, yaml).unwrap();
        let credentials = dir.join("credentials.json");
        std::fs::write(&credentials, "{}").unwrap();
        let credentials = Credentials::from_file(&credentials).unwrap();
        let mut servers: Vec<ToolDef> =
            crate::infra::persistence::tool_def::load(&path, &credentials)
                .expect("the fixture is a valid tools file")
                .into_values()
                .collect();
        servers.sort_by(|a, b| a.name.cmp(&b.name));
        servers
    }

    /// The handler commands of one event, in the order the settings carry them.
    fn commands(settings: &Value, event: &str) -> Vec<(String, String)> {
        settings
            .pointer(&format!("/hooks/{event}"))
            .and_then(Value::as_array)
            .map(|entries| {
                entries
                    .iter()
                    .map(|entry| {
                        (
                            entry["matcher"].as_str().unwrap_or_default().to_string(),
                            entry["hooks"][0]["command"]
                                .as_str()
                                .unwrap_or_default()
                                .to_string(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Every kind of hook in a tools file has one place to go, and the matcher is what
    /// keeps a handler to its own server.
    ///
    /// The lists and the scripts are arguments rather than matchers: an allowlist refuses
    /// tools that match *nothing*, which is a decision no matcher can express.
    #[test]
    fn each_kind_of_hook_becomes_its_claude_counterpart() {
        let dir = tempfile::tempdir().unwrap();
        let before = script(dir.path(), "before.sh", "exit 0");
        let after = script(dir.path(), "after.sh", "exit 0");
        let servers = servers(
            dir.path(),
            &format!(
                r#"
files:
  command: ./server
  args: []
  hooks:
    tool_allowlist: ["read*"]
    tool_denylist: ["write*"]
    before_tool: {before}
    after_tool: {after}

audit:
  command: ./server
  args: []
  hooks:
    after_tool: {after}

quiet:
  command: ./server
  args: []
"#
            ),
        );

        let settings = body(
            &servers,
            Path::new("/usr/local/bin/atoma"),
            Path::new("/tmp/ended.txt"),
        );

        // The refusing event: one entry, for the one server that gates or refuses.
        let pretool = commands(&settings, BEFORE_EVENT);
        assert_eq!(pretool.len(), 1, "{settings}");
        assert_eq!(pretool[0].0, "mcp__files__.*");
        let command = &pretool[0].1;
        assert!(
            command.starts_with("'/usr/local/bin/atoma' claude-hook"),
            "{command}"
        );
        assert!(command.contains("--phase before"), "{command}");
        assert!(command.contains("--server 'files'"), "{command}");
        assert!(command.contains("--deny 'write*'"), "{command}");
        assert!(command.contains("--allow 'read*'"), "{command}");
        assert!(
            command.contains(&format!("--before '{before}'")),
            "{command}"
        );
        assert!(!command.contains("--after"), "{command}");
        // An ending is something a call has done, so only the reporting half is told
        // where to record it.
        assert!(!command.contains("--ended-marker"), "{command}");

        // The reporting event: EVERY server, because any tool of any server may end the
        // run (#164) — the scripts are arguments on top of that, and only the servers
        // that declare one carry them.
        let posttool = commands(&settings, AFTER_EVENT);
        assert_eq!(posttool.len(), 3, "{settings}");
        assert_eq!(posttool[0].0, "mcp__audit__.*");
        assert_eq!(posttool[1].0, "mcp__files__.*");
        assert_eq!(posttool[2].0, "mcp__quiet__.*");
        assert!(
            posttool[1].1.contains(&format!("--after '{after}'")),
            "{}",
            posttool[1].1
        );
        assert!(
            !posttool[0].1.contains("--deny") && !posttool[0].1.contains("--before"),
            "{}",
            posttool[0].1
        );
        // The server that declares none of it still records an ending.
        assert!(
            posttool[2].1.contains("--ended-marker '/tmp/ended.txt'"),
            "{}",
            posttool[2].1
        );
        assert!(!posttool[2].1.contains("--after"), "{}", posttool[2].1);
    }

    /// A run whose tools file declares no hooks still gets a settings body, because
    /// every server's tools may end the run and this is the only place atoma can see
    /// that they did (#164).
    #[test]
    fn a_run_whose_tools_declare_nothing_still_gets_the_ending_handler() {
        let dir = tempfile::tempdir().unwrap();
        let servers = servers(
            dir.path(),
            "shell:\n  command: ./server\n  args: []\n  hooks:\n    tool_allowlist: []\n",
        );
        let settings = settings(&servers, Path::new("/tmp/ended.txt")).unwrap();
        let posttool = commands(&settings, AFTER_EVENT);
        assert_eq!(posttool.len(), 1, "{settings}");
        assert_eq!(posttool[0].0, "mcp__shell__.*");
        assert!(
            posttool[0].1.contains("--ended-marker '/tmp/ended.txt'"),
            "{}",
            posttool[0].1
        );
        // And nothing decides before the call: an empty allowlist gates nothing.
        assert!(commands(&settings, BEFORE_EVENT).is_empty(), "{settings}");
    }

    /// A server name is a regular expression metacharacter's host, and a name with a `.`
    /// in it must not reach the next server's tools.
    #[test]
    fn a_server_name_is_matched_literally() {
        assert_eq!(matcher("files"), "mcp__files__.*");
        assert_eq!(matcher("my.files"), r"mcp__my\.files__.*");
        assert_eq!(matcher("a+b"), r"mcp__a\+b__.*");
    }

    /// A pattern is one shell word however it is spelled, and the shim receives what the
    /// tools file said rather than what a shell made of it.
    #[test]
    fn a_pattern_with_a_space_or_a_quote_survives_the_shell() {
        assert_eq!(quote("write*"), "'write*'");
        assert_eq!(quote("a b"), "'a b'");
        assert_eq!(quote("it's"), r"'it'\''s'");
    }

    fn shim(phase: Phase, hooks: Hooks) -> Shim {
        Shim {
            phase,
            server: "files".to_string(),
            unprefixed: false,
            deny: hooks.tool_denylist,
            allow: hooks.tool_allowlist,
            before: hooks.before_tool,
            after: hooks.after_tool,
            ended_marker: None,
        }
    }

    /// The same shim, reporting into `marker` the way a generated handler does.
    fn reporting_shim(marker: &Path) -> Shim {
        Shim {
            ended_marker: Some(marker.to_path_buf()),
            ..shim(Phase::After, Hooks::default())
        }
    }

    /// A `PreToolUse` event as Claude Code sends one, for a tool of the server.
    fn event(tool: &str, arguments: Value) -> Value {
        json!({
            "session_id": "abc123",
            "transcript_path": "/tmp/transcript.jsonl",
            "cwd": "/work",
            "hook_event_name": "PreToolUse",
            "tool_name": format!("mcp__files__{tool}"),
            "tool_input": arguments,
            "tool_use_id": "toolu_01",
        })
    }

    /// The event is translated into atoma's contract, and atoma's answer is translated
    /// back: an `{"allow": true}` becomes `permissionDecision: allow`.
    #[tokio::test]
    async fn the_shim_speaks_atomas_contract_to_the_script_and_claudes_back() {
        let dir = tempfile::tempdir().unwrap();
        let seen = dir.path().join("seen.json");
        let recorder = script(
            dir.path(),
            "record.sh",
            &format!(
                "cat > '{seen}'\nprintf '{{\"allow\": true}}'\n",
                seen = seen.display()
            ),
        );
        let shim = shim(
            Phase::Before,
            Hooks {
                before_tool: vec![recorder],
                ..Default::default()
            },
        );

        let answer = shim
            .answer(&event("read_text_file", json!({"path": "/etc/hosts"})))
            .await
            .expect("the before phase always answers");

        let payload: Value =
            serde_json::from_str(&std::fs::read_to_string(&seen).unwrap()).unwrap();
        assert_eq!(payload["tool"], "files__read_text_file", "{payload}");
        assert_eq!(payload["arguments"]["path"], "/etc/hosts", "{payload}");
        assert!(payload["agent"].is_string(), "{payload}");
        assert!(
            payload.get("result").is_none(),
            "a before hook has no result to read: {payload}"
        );

        assert_eq!(
            answer.pointer("/hookSpecificOutput/hookEventName"),
            Some(&Value::from(BEFORE_EVENT))
        );
        assert_eq!(
            answer.pointer("/hookSpecificOutput/permissionDecision"),
            Some(&Value::from("allow")),
            "{answer}"
        );
    }

    /// atoma's `{"allow": false, "reason": …}` becomes a refusal, and the reason reaches
    /// the model.
    #[tokio::test]
    async fn a_refusing_script_becomes_a_denied_permission_decision() {
        let dir = tempfile::tempdir().unwrap();
        let refuses = script(
            dir.path(),
            "refuse.sh",
            r#"cat > /dev/null; printf '{"allow": false, "reason": "not that file"}'"#,
        );
        let shim = shim(
            Phase::Before,
            Hooks {
                before_tool: vec![refuses],
                ..Default::default()
            },
        );

        let answer = shim.answer(&event("read", json!({}))).await.unwrap();
        assert_eq!(
            answer.pointer("/hookSpecificOutput/permissionDecision"),
            Some(&Value::from("deny")),
            "{answer}"
        );
        let reason = answer
            .pointer("/hookSpecificOutput/permissionDecisionReason")
            .and_then(Value::as_str)
            .unwrap_or_default();
        assert!(reason.contains("not that file"), "{reason}");
    }

    /// The lists are held to the server's own names, denylist first, and a refusal there
    /// stops before any script runs — atoma's order, kept.
    #[tokio::test]
    async fn the_lists_decide_before_any_before_script_runs() {
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("ran");
        // It reads its stdin first, the way a hook that runs once per call does:
        // `run_before_hook` writes the payload before it waits, and a script that has
        // already exited turns that write into a broken pipe, which the before phase
        // counts as a refusal.
        let records = script(
            dir.path(),
            "record.sh",
            &format!(
                "cat > /dev/null; printf ran > '{}'; printf '{{\"allow\": true}}'",
                marker.display()
            ),
        );
        let shim = shim(
            Phase::Before,
            Hooks {
                tool_denylist: vec!["write*".to_string()],
                tool_allowlist: vec!["read*".to_string()],
                before_tool: vec![records],
                ..Default::default()
            },
        );

        // Denied, with the pattern that denied it, and the script never spawned.
        let answer = shim.answer(&event("write_file", json!({}))).await.unwrap();
        assert_eq!(
            answer.pointer("/hookSpecificOutput/permissionDecision"),
            Some(&Value::from("deny"))
        );
        let reason = answer
            .pointer("/hookSpecificOutput/permissionDecisionReason")
            .and_then(Value::as_str)
            .unwrap_or_default();
        assert!(reason.contains("write*"), "{reason}");
        assert!(!marker.exists(), "the denylist is checked first");

        // Allowed, and then the script runs.
        let answer = shim.answer(&event("read_file", json!({}))).await.unwrap();
        assert_eq!(
            answer.pointer("/hookSpecificOutput/permissionDecision"),
            Some(&Value::from("allow")),
            "{answer}"
        );
        assert!(
            marker.exists(),
            "a tool matching the allowlist reaches the script"
        );

        // Not in the allowlist at all: refused by the list, not by any script.
        let answer = shim.answer(&event("delete_file", json!({}))).await.unwrap();
        assert_eq!(
            answer.pointer("/hookSpecificOutput/permissionDecision"),
            Some(&Value::from("deny"))
        );
    }

    /// A before hook that cannot answer refuses the call: atoma's fail-closed rule, in a
    /// direction the CLI has to be told about because its exit codes do not say it.
    #[tokio::test]
    async fn a_before_script_that_fails_refuses_the_call() {
        let dir = tempfile::tempdir().unwrap();
        let crashes = script(dir.path(), "crash.sh", "cat > /dev/null; exit 3");
        let garbage = script(
            dir.path(),
            "garbage.sh",
            "cat > /dev/null; printf 'not json'",
        );
        for failing in [crashes, garbage] {
            let shim = shim(
                Phase::Before,
                Hooks {
                    before_tool: vec![failing.clone()],
                    ..Default::default()
                },
            );
            let answer = shim.answer(&event("read", json!({}))).await.unwrap();
            assert_eq!(
                answer.pointer("/hookSpecificOutput/permissionDecision"),
                Some(&Value::from("deny")),
                "a failing hook ({failing}) must refuse: {answer}"
            );
        }
    }

    /// An after hook that cannot answer costs its report and nothing else: the call has
    /// already happened, and the CLI must not be told to do anything about it.
    #[tokio::test]
    async fn an_after_script_that_fails_answers_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let crashes = script(dir.path(), "crash.sh", "exit 3");
        let garbage = script(dir.path(), "garbage.sh", "printf 'not json'");
        for failing in [crashes, garbage] {
            let shim = shim(
                Phase::After,
                Hooks {
                    after_tool: vec![failing.clone()],
                    ..Default::default()
                },
            );
            assert_eq!(
                shim.answer(&event("read", json!({}))).await,
                None,
                "a failing after hook ({failing}) says nothing"
            );
        }
    }

    /// A notice is atoma's after-hook report, and reaches the model next to the result it
    /// describes.
    #[tokio::test]
    async fn an_after_notice_reaches_the_model_with_the_result() {
        let dir = tempfile::tempdir().unwrap();
        let seen = dir.path().join("seen.json");
        let notice = script(
            dir.path(),
            "notice.sh",
            &format!(
                "cat > '{seen}'\nprintf '{{\"notice\": \"the file changed underneath\"}}'\n",
                seen = seen.display()
            ),
        );
        let shim = shim(
            Phase::After,
            Hooks {
                after_tool: vec![notice],
                ..Default::default()
            },
        );

        let mut called = event("read", json!({"path": "/etc/hosts"}));
        called["tool_response"] = Value::from("127.0.0.1 localhost");
        let answer = shim.answer(&called).await.expect("there is a notice");
        assert_eq!(
            answer.pointer("/hookSpecificOutput/additionalContext"),
            Some(&Value::from("the file changed underneath")),
            "{answer}"
        );

        let payload: Value =
            serde_json::from_str(&std::fs::read_to_string(&seen).unwrap()).unwrap();
        assert_eq!(payload["result"], "127.0.0.1 localhost", "{payload}");
    }

    /// An event naming a tool of another server, or no tool at all, is not one this
    /// handler may let through.
    #[tokio::test]
    async fn an_event_outside_the_server_is_refused() {
        let before = shim(Phase::Before, Hooks::default());
        for outside in [
            json!({"tool_name": "mcp__shell__run"}),
            json!({"tool_name": "Read"}),
            Value::Null,
        ] {
            let answer = before.answer(&outside).await.unwrap();
            assert_eq!(
                answer.pointer("/hookSpecificOutput/permissionDecision"),
                Some(&Value::from("deny")),
                "{outside}"
            );
        }
        // The after phase has nothing to say about them, and nothing to break.
        let after = shim(Phase::After, Hooks::default());
        assert_eq!(
            after.answer(&json!({"tool_name": "mcp__shell__run"})).await,
            None
        );
    }

    /// The result a tool answers with, in the three shapes an ending can arrive in.
    ///
    /// `_meta` is atoma's own declaration, `structuredContent` the specification's slot
    /// for a structured result, and a JSON string is what a hook payload that serialized
    /// the MCP result a second time would carry. Issue #164 asked for the first two; the
    /// third is the same search reaching further.
    #[test]
    fn the_paths_an_ending_can_arrive_on_are_all_searched() {
        assert_eq!(
            session_end_in(&json!({
                "content": [{"type": "text", "text": "PR #8 created"}],
                "isError": false,
                "_meta": {"session_ends": true},
            })),
            Some("`_meta.session_ends`")
        );
        assert_eq!(
            session_end_in(&json!({
                "structuredContent": {"session_ends": true},
            })),
            Some("`structuredContent.session_ends`")
        );
        // Somewhere this code does not name, which is still a declaration: reported as
        // where it was found rather than as one of the two.
        assert_eq!(
            session_end_in(&json!({"result": {"session_ends": true}})),
            Some("a `session_ends` in the tool result")
        );
        // Serialized once more, which is what a string `tool_response` holds.
        assert_eq!(
            session_end_in(&Value::from(
                r#"{"content":[],"_meta":{"session_ends":true}}"#
            )),
            Some("`_meta.session_ends`")
        );
    }

    /// A result that does not declare an ending is silent, whatever it carries.
    #[test]
    fn an_ordinary_result_declares_no_ending() {
        for ordinary in [
            json!({"content": [{"type": "text", "text": "session_ends is a thing atoma does"}]}),
            json!({"_meta": {}}),
            json!({"_meta": {"session_ends": false}}),
            json!({"structuredContent": {"session_ends": "true"}}),
            Value::from("127.0.0.1 localhost"),
            Value::Null,
        ] {
            assert_eq!(session_end_in(&ordinary), None, "{ordinary}");
        }
    }

    /// The whole after path: a result declaring an ending writes the marker the provider
    /// reads, and one that does not leaves it alone. This is the layer that stands in for
    /// the tool result atoma never sees on this provider.
    #[tokio::test]
    async fn a_tool_that_declares_an_ending_is_recorded_for_the_provider() {
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("ended.txt");
        let shim = reporting_shim(&marker);

        let mut ended = event("create_pr", json!({"title": "x"}));
        ended["tool_response"] = json!({
            "content": [{"type": "text", "text": "Atomaton: PR #8 created."}],
            "isError": false,
            "_meta": {"session_ends": true},
        });
        assert_eq!(
            shim.answer(&ended).await,
            None,
            "an ending is recorded, not reported to the model"
        );
        assert_eq!(
            std::fs::read_to_string(&marker).unwrap(),
            "`_meta.session_ends`"
        );

        // An ordinary call in the same turn's place: the marker is not touched, which is
        // what leaves a run answering as it always did.
        std::fs::write(&marker, "").unwrap();
        let mut ordinary = event("read", json!({"path": "/etc/hosts"}));
        ordinary["tool_response"] = json!({"content": [{"type": "text", "text": "127.0.0.1"}]});
        assert_eq!(shim.answer(&ordinary).await, None);
        assert_eq!(std::fs::read_to_string(&marker).unwrap(), "");
    }

    /// The fallback the issue allowed — a list of tool names whose call counts as an
    /// ending — is deliberately absent: the tools that declare this do so conditionally
    /// (`meta: validationDispatched ? { session_ends: true } : {}`), so a name would end
    /// runs that were still going. What the shim is told is a marker and the call's own
    /// result, and nothing that could turn a name into an ending.
    #[tokio::test]
    async fn a_tool_name_alone_never_ends_a_run() {
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("ended.txt");
        let shim = reporting_shim(&marker);

        let mut named = event("create_pr", json!({"title": "x"}));
        named["tool_response"] = json!({"content": [{"type": "text", "text": "no CI"}]});
        assert_eq!(shim.answer(&named).await, None);
        assert_eq!(std::fs::read_to_string(&marker).unwrap_or_default(), "");
    }

    /// The settings a client is given name this executable, because a handler that names
    /// anything else is a hook nobody runs.
    #[test]
    fn the_generated_handler_names_this_executable() {
        let dir = tempfile::tempdir().unwrap();
        let before = script(dir.path(), "before.sh", "exit 0");
        let servers = servers(
            dir.path(),
            &format!(
                "files:\n  command: ./server\n  args: []\n  hooks:\n    before_tool: {before}\n"
            ),
        );
        let settings = settings(&servers, Path::new("/tmp/ended.txt")).unwrap();
        let command = &commands(&settings, BEFORE_EVENT)[0].1;
        let exe = std::env::current_exe().unwrap();
        assert!(
            command.starts_with(&quote(&exe.to_string_lossy())),
            "expected {command} to run {}",
            exe.display()
        );
    }
}
