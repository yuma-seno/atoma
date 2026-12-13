use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// The name of the built-in tool that loads a skill.
///
/// Here rather than in `application`, because the system prompt names it too and
/// `infra::template` cannot reach an application constant without inverting the
/// dependency. It was a literal in that template, so renaming this would have told every
/// model, in every prompt, to call a tool that no longer exists -- and it would have
/// called it, received "Unknown tool", and loaded no skill, with nothing failing at
/// build time. A rename is therefore a pairing, not a release: the template teaching
/// this name and the core dispatching it ship together.
///
/// A tool the core owns is named the way models say it. There is no namespace in front
/// of it: the `server__` prefix that MCP tools carry exists to keep one server's tools
/// from colliding with another's, and a built-in has no server to collide with.
pub const LOAD_SKILL_TOOL: &str = "load_skill";

/// The name of that tool's one argument.
///
/// Here rather than in `application` for the same reason as the tool name above, and
/// shared for a sharper one: it is spelled in two places that cannot see each other --
/// the schema `application::tools` declares, and the corrected call
/// [`skill_called_as_tool_message`] writes out for a model to copy. They drifted. The
/// message went on teaching `{"name": ...}` after the schema became `skill_name` and
/// every other spelling stopped being accepted, so following the message exactly was a
/// refusal.
///
/// Nothing caught it: the argument key is a JSON string built on one side and a JSON
/// string built on the other, and the tests below assert the message names the tool and
/// the skill, never the key. One constant is what makes the two agree.
pub const LOAD_SKILL_ARGUMENT: &str = "skill_name";

/// The name of the tool server that carries `load_skill` to a CLI provider.
///
/// A provider reached over HTTP is given the tool definitions and hands the calls back, so
/// atoma answers `load_skill` in-process. The CLI providers run their own agent loop and
/// can only be told where an MCP server is, so for them the built-in is *served*: atoma
/// starts itself as `atoma skill-server` (see `infra::skill_server`) and the CLI calls it.
///
/// An underscore rather than a hyphen, because this name ends up inside the tool name the
/// CLI advertises — `mcp__atoma_skills__load_skill` for one, `mcp_atoma_skills_load_skill`
/// for another — and a hyphen is the character a CLI is most likely to rewrite when it
/// sanitises that name. The system prompt names the CLI's spelling (see
/// [`carried_load_skill_tool`]), so a CLI that rewrote it would leave the prompt teaching a
/// tool that does not exist.
pub const SKILL_SERVER: &str = "atoma_skills";

/// How atoma labels `load_skill` on a run whose provider runs the tool calls itself.
///
/// The `<server>__<tool>` shape every MCP tool atoma offers already carries, so the name
/// table that turns `files__read` into a CLI's spelling turns this one into that CLI's
/// spelling too — and a provider's own "does a server of this run account for this name"
/// check answers yes, which is what keeps the built-in out of the warning about tools the
/// CLI cannot be given.
pub fn carried_load_skill_tool() -> String {
    format!("{SKILL_SERVER}__{LOAD_SKILL_TOOL}")
}

/// What the model is told about skills, at the moment it is choosing a tool.
///
/// The catalog in the system prompt is read once, at the start of a run. This is read
/// every time a tool is chosen, which is why the wording that has to survive a long run
/// lives here rather than there.
///
/// It opens by saying what a skill is and who wrote it, because the previous wording --
/// "Load the full instructions for an available skill before applying it" -- said neither,
/// and "instructions" without an author reads as reference material. Measured: a run that
/// needed `web-search` found the file and read it with `sed -n '1,60p'` instead of
/// loading it, then spent 240 shell searches inside a repository that did not hold the
/// answer. It treated the skill as a document to consult rather than a decision to adopt,
/// which is what the description had described.
///
/// The last sentence is the other half of that failure. Every wording here, and every one
/// in the shipped templates, said "before the work" and none said "again". Skills were
/// loaded twice in that run, both times in its first minute, and nothing invited a second
/// look when the work turned into something else.
///
/// Here rather than in `application` because the tool is carried by two adapters: atoma's
/// own tool loop, and the stdio server a CLI calls. One wording, so a model that has read
/// it on one provider has not been taught something different from a model on another.
pub const SKILL_TOOL_DESCRIPTION: &str = concat!(
    "A skill is a set of instructions this project has written for a particular kind of ",
    "work -- how a change is delivered here, how a failure is diagnosed, how to reach ",
    "something that is not in this repository. When the work in front of you is of a kind ",
    "a listed skill covers, call this first and follow what it says in place of your own ",
    "approach: it is what this project has decided, not advice to weigh. The Available ",
    "Skills catalog in your instructions carries names and one-line descriptions only. A ",
    "description is not the instructions and nothing in it can be applied without loading ",
    "it, so load it with this tool rather than reading the file yourself. Loading counts ",
    "toward no limit. Check the catalog again whenever the work changes shape: a skill ",
    "that was irrelevant when the run started becomes relevant the moment the work ",
    "reaches it.",
);

/// The JSON Schema of `load_skill`'s arguments, naming every skill that exists.
///
/// The `enum` is what turns a guessed name into a schema the model can see is closed. What
/// a schema cannot do is fix a wrong key: see [`named_skill`] for the measurement.
pub fn load_skill_parameters(names: &[&str]) -> Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            LOAD_SKILL_ARGUMENT: {
                "type": "string",
                "description": "Exact skill name from the Available Skills catalog.",
                "enum": names,
            }
        },
        "required": [LOAD_SKILL_ARGUMENT],
        "additionalProperties": false,
    })
}

/// What a `load_skill` call answers: the skill's instructions, or what to tell the model
/// instead of them.
///
/// One implementation for both carriers -- atoma's own tool loop and the stdio server a CLI
/// calls -- so a refusal is the same refusal whichever provider the run is on. The `Err`
/// side is a message rather than an error type because both callers hand it straight to the
/// model: a tool error saying only that something went wrong costs the turn it was made in.
pub fn load_skill(catalog: &SkillCatalog, arguments: &Value) -> Result<String, String> {
    let skill_name = named_skill(arguments).ok_or_else(|| skill_argument_message(arguments))?;
    let skill = catalog
        .get(skill_name)
        .ok_or_else(|| unknown_skill_message(skill_name, &catalog.names()))?;
    Ok(format!(
        "# Skill: {}\n\n{}",
        skill.metadata.name, skill.instructions
    ))
}

/// The skill a call names.
///
/// One key, the one the schema declares. Anything else is refused, and
/// [`skill_argument_message`] writes out the call that would have worked.
///
/// ## Why the argument is `skill_name`
///
/// It was `name`, and 75 of 169 calls in one repository failed here -- every one of
/// them a run that had chosen the right skill, named it correctly, and got nothing. A
/// second repository found the same share again, 77 of 187. The schema was marked
/// required and carried an `enum` of every skill; none of that stopped it.
///
/// What the models wrote instead was measured, not guessed: `skill_name` 56 times,
/// `skill` 15, `skill_id` the rest. `name` alone asks "name of what" in an object that
/// answers nothing, and they disambiguated it the same way nearly every time. So the
/// argument is called `skill_name`, because that is the name it turned out to have.
///
/// ## Why nothing else is accepted
///
/// It used to accept `skill`, `skill_name` and `skill_id` as well, and any lone string
/// under any key. That removed the failures and left the cause: with the wrong calls
/// working, nothing measured whether the name was right, and the tolerance was what
/// made a badly named argument survivable.
///
/// Accepting them was cheap -- the refusal below already reads the value out to write
/// the corrected call, so handing it back cost a round trip and bought nothing. That
/// argument still holds in isolation, and it is not the one that decides: a tool with
/// four spellings has no name, and one round trip on a call that should now be rare is
/// what it costs to have one.
fn named_skill(arguments: &Value) -> Option<&str> {
    arguments.as_object()?.get(LOAD_SKILL_ARGUMENT)?.as_str()
}

/// What to say when a skill call does not carry `skill_name`.
///
/// This is where every wrong spelling lands now, so it is the whole of what makes one
/// survivable: it has to leave the run able to continue, in one turn, without the
/// model having to work out what was wrong.
///
/// So the message hands back the call that would have worked rather than restating the
/// schema. Measured elsewhere in this project, a refusal naming the next action is
/// taken and one that only states a rule is not -- twice, on two different guards.
fn skill_argument_message(arguments: &Value) -> String {
    let mut keys: Vec<&str> = arguments
        .as_object()
        .map(|o| o.keys().map(String::as_str).collect())
        .unwrap_or_default();
    keys.sort_unstable();

    // A value under the wrong key is almost certainly the skill that was wanted, so the
    // corrected call can be written out in full rather than described.
    let guess = arguments
        .as_object()
        .and_then(|o| o.values().find_map(Value::as_str));

    let received = if keys.is_empty() {
        "no arguments".to_string()
    } else {
        format!("{{{}}}", keys.join(", "))
    };

    match guess {
        Some(value) => format!(
            "This tool takes its argument as 'skill_name'. You passed {}. Call it again with {{\"skill_name\": \"{}\"}}.",
            received, value
        ),
        None => format!(
            "This tool takes its argument as 'skill_name', a string naming one skill from the Available Skills catalog. You passed {}.",
            received
        ),
    }
}

/// What to say when the skill named does not exist.
///
/// Lists what does. The catalog is in the system prompt, but a run that got here read it
/// and still missed, so repeating the names at the moment of the mistake costs a line and
/// removes the guess.
fn unknown_skill_message(asked: &str, available: &[&str]) -> String {
    format!(
        "No skill is called '{}'. The ones that exist are: {}.",
        asked,
        available.join(", ")
    )
}

/// What to say when a tool call names a skill instead of a tool.
///
/// A reviewer called a skill as a tool and was told only "Invalid tool name format
/// (expected server__tool)". It did not call the loader afterwards -- it reported to the
/// pull request that it HAD run the skill, which was read by a person.
///
/// It reached for that name because the prompt hands it one: skills are listed as
/// ``- `environment`: ...`` backticked, in the same shape a tool name takes, and a model
/// that had only the name could not tell the two apart. This is the message for when the
/// confusion happens anyway, and it names the call that works rather than the rule that
/// was broken -- measured three times in this project as the difference between a
/// refusal that is followed and one that is not.
///
/// The [`SkillCatalog`] holds the names, so the caller asks it first and only formats
/// here: what a skill is called is a fact about the catalog, not about the shape of a
/// string.
pub fn skill_called_as_tool_message(name: &str) -> String {
    format!(
        "'{name}' is a skill, not a tool. A skill is loaded, not called: use {LOAD_SKILL_TOOL} \
         with {{\"{LOAD_SKILL_ARGUMENT}\": \"{name}\"}}, then follow what it returns. \
         Nothing has run yet."
    )
}

/// Metadata exposed in the system prompt before a skill is loaded.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct SkillMetadata {
    pub name: String,
    pub description: String,
}

/// A validated skill available to the current run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub metadata: SkillMetadata,
    pub instructions: String,
}

/// Immutable, name-indexed set of skills validated at run startup.
#[derive(Debug, Clone, Default)]
pub struct SkillCatalog {
    skills: BTreeMap<String, Skill>,
}

impl SkillCatalog {
    pub fn new(skills: Vec<Skill>) -> anyhow::Result<Self> {
        let mut indexed = BTreeMap::new();
        for skill in skills {
            let name = skill.metadata.name.clone();
            if indexed.insert(name.clone(), skill).is_some() {
                anyhow::bail!("Duplicate skill name '{}'", name);
            }
        }
        Ok(Self { skills: indexed })
    }

    pub fn metadata(&self) -> Vec<SkillMetadata> {
        self.skills
            .values()
            .map(|skill| skill.metadata.clone())
            .collect()
    }

    pub fn get(&self, name: &str) -> Option<&Skill> {
        self.skills.get(name)
    }

    /// Every name it holds, in the order the prompt lists them.
    ///
    /// The order is the `BTreeMap`'s, which is the order [`SkillCatalog::metadata`] returns,
    /// so the schema's `enum` and the catalog in the prompt name the same skills in the same
    /// order.
    pub fn names(&self) -> Vec<&str> {
        self.skills
            .values()
            .map(|skill| skill.metadata.name.as_str())
            .collect()
    }
}

#[cfg(test)]
mod skill_called_as_tool_tests {
    use super::{skill_called_as_tool_message, LOAD_SKILL_ARGUMENT, LOAD_SKILL_TOOL};

    /// The property is that the message names the call that works. A reviewer that saw
    /// only "expected server__tool" went on to tell a pull request it had run the skill.
    #[test]
    fn a_skill_name_is_told_which_tool_loads_it() {
        let message = skill_called_as_tool_message("environment");
        assert!(message.contains(LOAD_SKILL_TOOL));
        assert!(message.contains("environment"));
    }

    /// The corrected call is one a model copies verbatim, so the argument's name has to
    /// be the one the tool takes.
    ///
    /// It was not. This message went on writing `{"name": ...}` after the schema became
    /// `skill_name` and every other spelling stopped being accepted, which made following
    /// it exactly a refusal. Nothing caught it: the key was a JSON string built here and
    /// a JSON string built in `application::tools`, and the assertions above name the
    /// tool and the skill but never the key.
    #[test]
    fn the_corrected_call_names_the_argument_the_tool_takes() {
        let message = skill_called_as_tool_message("tdd");
        assert!(
            message.contains(&format!(r#"{{"{LOAD_SKILL_ARGUMENT}": "tdd"}}"#)),
            "{message}"
        );
    }

    /// It has to say that nothing happened, because the failure this came from was an
    /// agent reporting the skill as having run.
    #[test]
    fn the_message_says_nothing_has_run() {
        let message = skill_called_as_tool_message("on-demand-audit");
        assert!(message.to_lowercase().contains("nothing has run"));
    }
}
