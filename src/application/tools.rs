use anyhow::{Context, Result};
use async_trait::async_trait;
use serde_json::Value;

use crate::domain::ports::{ToolCallResult, ToolPort};
use crate::domain::skill::{
    load_skill, load_skill_parameters, skill_called_as_tool_message, SkillCatalog,
    SKILL_TOOL_DESCRIPTION,
};

pub use crate::domain::skill::LOAD_SKILL_TOOL;
const BUILTIN_PREFIX: &str = "atoma_builtin__";

/// Combines Atoma's unconfigurable built-in tools with configured MCP tools.
pub struct RuntimeTools {
    skills: SkillCatalog,
    external: Option<Box<dyn ToolPort>>,
    /// The name the built-in is offered under.
    ///
    /// `load_skill` unless the provider runs the tool calls itself, in which case the CLI
    /// has no way to call a tool that no server behind it offers — see
    /// `LlmPort::carried_tool_name` and `infra::skill_server`.
    load_skill_as: String,
}

impl RuntimeTools {
    pub fn new(
        skills: SkillCatalog,
        external: Option<Box<dyn ToolPort>>,
        load_skill_as: &str,
    ) -> Result<Self> {
        if let Some(ref tools) = external {
            for name in tools.tool_definitions().iter().filter_map(tool_name) {
                // Two guards reading one list. The reserved namespace keeps an
                // external server from wearing the prefix every built-in carries;
                // the bare check keeps one from wearing a name the built-in carries.
                // Both of the built-in's names, because both are atoma's: the one the
                // prompt teaches on a provider atoma drives, and the one this run
                // offers -- a definition either of them answers would be a name the
                // model sees once and the machinery answers twice about.
                if name.starts_with(BUILTIN_PREFIX) {
                    anyhow::bail!("External tool uses reserved Atoma namespace: '{}'", name);
                }
                if name == LOAD_SKILL_TOOL || name == load_skill_as {
                    anyhow::bail!(
                        "External tool collides with Atoma's built-in '{}'; rename the external tool",
                        name
                    );
                }
            }
        }
        Ok(Self {
            skills,
            external,
            load_skill_as: load_skill_as.to_string(),
        })
    }

    fn load_skill_definition(&self) -> Value {
        serde_json::json!({
            "type": "function",
            "function": {
                "name": self.load_skill_as,
                "description": SKILL_TOOL_DESCRIPTION,
                "parameters": load_skill_parameters(&self.skills.names()),
            }
        })
    }
}

fn tool_name(definition: &Value) -> Option<&str> {
    definition.pointer("/function/name").and_then(Value::as_str)
}

#[async_trait]
impl ToolPort for RuntimeTools {
    fn tool_definitions(&self) -> Vec<Value> {
        let mut definitions = vec![self.load_skill_definition()];
        if let Some(ref external) = self.external {
            definitions.extend(external.tool_definitions());
        }
        definitions
    }

    /// Delegated, so a caller counting calls sees the servers rather than the wrapper.
    ///
    /// The built-in answers `None`: atoma answers it rather than a server, and a caller
    /// must not read that as a server whose name is empty. That holds under the name a CLI
    /// is given too -- the `atoma_skills` server is one atoma itself starts, and a run whose
    /// provider runs the tool calls itself records no call here at all.
    fn server_for(&self, name: &str) -> Option<String> {
        if name == self.load_skill_as || name == LOAD_SKILL_TOOL {
            return None;
        }
        self.external
            .as_ref()
            .and_then(|external| external.server_for(name))
    }

    async fn call_tool(
        &self,
        agent_name: &str,
        name: &str,
        arguments: &Value,
    ) -> Result<ToolCallResult> {
        if name == self.load_skill_as {
            let content =
                load_skill(&self.skills, arguments).map_err(|message| anyhow::anyhow!(message))?;
            return Ok(ToolCallResult {
                content,
                ..Default::default()
            });
        }

        // A name no server offers may still be one a model wrote meaning a skill. The
        // catalog is the only thing that can tell, so it is asked here rather than by the
        // shape of the string -- `environment` and a tool name look alike. A server that
        // does offer the name wins: a real tool is what the caller asked for.
        let a_server_offers_it = self
            .external
            .as_ref()
            .and_then(|external| external.server_for(name))
            .is_some();
        if !a_server_offers_it && self.skills.get(name).is_some() {
            anyhow::bail!("{}", skill_called_as_tool_message(name));
        }

        self.external
            .as_ref()
            .context("Unknown tool and no external MCP servers are configured")?
            .call_tool(agent_name, name, arguments)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn catalog() -> SkillCatalog {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("tdd")).unwrap();
        fs::write(
            dir.path().join("tdd/SKILL.md"),
            "---\nname: tdd\ndescription: Test first.\n---\n\nUse red-green-refactor.\n",
        )
        .unwrap();
        crate::infra::persistence::skill::load(dir.path()).unwrap()
    }

    #[tokio::test]
    async fn built_in_skill_tool_is_always_visible_and_loads_instructions() {
        let tools = RuntimeTools::new(catalog(), None, LOAD_SKILL_TOOL).unwrap();
        let definitions = tools.tool_definitions();
        assert_eq!(tool_name(&definitions[0]), Some(LOAD_SKILL_TOOL));
        assert_eq!(
            definitions[0].pointer("/function/parameters/properties/skill_name/enum/0"),
            Some(&Value::String("tdd".to_string()))
        );

        let result = tools
            .call_tool(
                "engineer",
                LOAD_SKILL_TOOL,
                &serde_json::json!({"skill_name": "tdd"}),
            )
            .await
            .unwrap();
        assert!(result.content.contains("# Skill: tdd"));
        assert!(result.content.contains("Use red-green-refactor."));
        assert!(!result.session_ends);
    }

    /// Every spelling but the schema's is refused, and told what to call instead.
    ///
    /// These are the keys the measurement found: 56 of 75 failures were `skill_name`,
    /// 15 were `skill`. `skill_name` is now the schema, so that share of them stops
    /// being a failure at all. The rest are refused rather than forgiven -- a tool with
    /// four spellings has no name -- and the refusal carries the corrected call, so the
    /// run continues in one turn.
    #[tokio::test]
    async fn only_the_schemas_key_loads_a_skill() {
        for key in ["name", "skill", "skill_id", "unexpected"] {
            let tools = RuntimeTools::new(catalog(), None, LOAD_SKILL_TOOL).unwrap();
            let mut arguments = serde_json::Map::new();
            arguments.insert(
                key.to_string(),
                serde_json::Value::String("tdd".to_string()),
            );
            let error = tools
                .call_tool(
                    "engineer",
                    LOAD_SKILL_TOOL,
                    &serde_json::Value::Object(arguments),
                )
                .await
                .expect_err(key);
            let message = error.to_string();
            assert!(
                message.contains(r#"{"skill_name": "tdd"}"#),
                "{key}: {message}"
            );
        }
    }

    #[tokio::test]
    async fn the_schemas_key_loads_a_skill() {
        let tools = RuntimeTools::new(catalog(), None, LOAD_SKILL_TOOL).unwrap();
        let result = tools
            .call_tool(
                "engineer",
                LOAD_SKILL_TOOL,
                &serde_json::json!({"skill_name": "tdd"}),
            )
            .await
            .unwrap();
        assert!(result.content.contains("# Skill: tdd"));
    }

    #[tokio::test]
    async fn unknown_skill_is_rejected() {
        let tools = RuntimeTools::new(catalog(), None, LOAD_SKILL_TOOL).unwrap();
        let error = tools
            .call_tool(
                "engineer",
                LOAD_SKILL_TOOL,
                &serde_json::json!({"skill_name": "missing"}),
            )
            .await
            .unwrap_err();
        // The property rather than the sentence: it names what was asked for, and it
        // names what exists. The old assertion pinned "Unknown skill: 'missing'" word
        // for word, which said nothing about why that wording had to be there.
        let message = error.to_string();
        assert!(message.contains("'missing'"), "{}", message);
        assert!(message.contains("tdd"), "{}", message);
    }

    /// A skill name written where a tool name goes is answered by the catalog, not by the
    /// shape of the string.
    ///
    /// It used to be answered by the `a/b` shape of a skill name, which the folder layout
    /// removed: a skill is now `environment`, and nothing in that name tells it apart from
    /// a tool. So the decision moved to the one place that holds the names, and the
    /// measured failure it prevents -- an agent telling a pull request it had run the
    /// skill -- still gets the message that names the call which works.
    #[tokio::test]
    async fn a_skill_name_called_as_a_tool_is_told_which_tool_loads_it() {
        let tools = RuntimeTools::new(catalog(), None, LOAD_SKILL_TOOL).unwrap();
        let error = tools
            .call_tool("engineer", "tdd", &serde_json::json!({}))
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("is a skill, not a tool"), "{error}");
        assert!(error.contains("load_skill"), "{error}");
        assert!(error.contains("\"skill_name\": \"tdd\""), "{error}");

        // A name the catalog does not hold keeps the honest answer: the tool is unknown.
        let tools = RuntimeTools::new(catalog(), None, LOAD_SKILL_TOOL).unwrap();
        let error = tools
            .call_tool("engineer", "github__create_issue", &serde_json::json!({}))
            .await
            .unwrap_err()
            .to_string();
        assert!(!error.contains("is a skill"), "{error}");
    }

    /// A call carrying several strings still names the call that works.
    ///
    /// One wrong key is guessable and the message writes it out. Several are not, so it
    /// picks the first and says what it received -- which is still a call the model can
    /// correct in one turn, and still not a restatement of the schema the caller has
    /// already read past.
    #[tokio::test]
    async fn an_unreadable_argument_is_told_what_to_call_instead() {
        let tools = RuntimeTools::new(catalog(), None, LOAD_SKILL_TOOL).unwrap();
        let error = tools
            .call_tool(
                "engineer",
                LOAD_SKILL_TOOL,
                &serde_json::json!({"first": "tdd", "second": "tdd"}),
            )
            .await
            .unwrap_err();
        let message = error.to_string();
        assert!(message.contains("first"), "{}", message);
        // The corrected call, in full, so following it needs no interpretation.
        assert!(message.contains(r#"{"skill_name": "tdd"}"#), "{}", message);
    }

    /// With nothing to guess from, it says what the argument is and stops.
    #[tokio::test]
    async fn no_arguments_at_all_is_said_plainly() {
        let tools = RuntimeTools::new(catalog(), None, LOAD_SKILL_TOOL).unwrap();
        let error = tools
            .call_tool("engineer", LOAD_SKILL_TOOL, &serde_json::json!({}))
            .await
            .unwrap_err();
        let message = error.to_string();
        assert!(message.contains("no arguments"), "{}", message);
        assert!(message.contains("'skill_name'"), "{}", message);
    }

    /// The schema name itself, because it is the whole of the fix.
    ///
    /// The aliases below it mean a call under the old name still works, so nothing else
    /// in this file would fail if the property drifted back to `name` -- the measured
    /// failure would simply return, silently, one release later.
    #[test]
    fn the_schema_asks_for_the_name_the_models_write() {
        let tools = RuntimeTools::new(catalog(), None, LOAD_SKILL_TOOL).unwrap();
        let definition = tools.load_skill_definition();
        let parameters = &definition["function"]["parameters"];
        assert!(
            parameters["properties"]["skill_name"].is_object(),
            "{definition}"
        );
        assert_eq!(parameters["required"], serde_json::json!(["skill_name"]));
    }

    /// The bare name, pinned by its measurement rather than by taste.
    ///
    /// Six all-time calls were made under this exact name, every one untaught by the
    /// prompt: an engineer model reaches for `load_skill` because that is what the
    /// tool would be called anywhere else, and the prefixed registration answered
    /// each of them with "Unknown tool". Two of the six gave up on loading skills.
    /// The assert is the one line of the rename that has to move only deliberately:
    /// changing it means changing every adopter's prompt template with it, and the
    /// two ship only together -- a template still teaching the previous name teaches
    /// a tool that dispatches to nothing, which is loud, and meant to be.
    #[test]
    fn the_built_in_tool_is_named_the_way_models_write_it() {
        assert_eq!(LOAD_SKILL_TOOL, "load_skill");
    }

    /// A CLI run offers the built-in under the label its CLI can reach, and answers under
    /// the same one.
    ///
    /// The label is what the provider's own name table turns into the CLI's spelling. It
    /// was `load_skill` on every run, and a CLI has no way to call a tool no server behind
    /// it offers: the definition reached the request, the model called it, and nothing ran.
    #[tokio::test]
    async fn the_built_in_can_be_offered_under_a_servers_label() {
        let label = crate::domain::skill::carried_load_skill_tool();
        let tools = RuntimeTools::new(
            catalog(),
            Some(Box::new(ExternalTools {
                names: vec!["files__read"],
            })),
            &label,
        )
        .unwrap();

        let definitions = tools.tool_definitions();
        assert_eq!(tool_name(&definitions[0]), Some(label.as_str()));
        assert_eq!(
            definitions[0].pointer("/function/parameters/properties/skill_name/enum/0"),
            Some(&Value::String("tdd".to_string()))
        );
        assert_eq!(
            tools.server_for(&label),
            None,
            "the server atoma starts for itself is not a call to record"
        );

        let result = tools
            .call_tool(
                "engineer",
                &label,
                &serde_json::json!({"skill_name": "tdd"}),
            )
            .await
            .unwrap();
        assert!(result.content.contains("# Skill: tdd"));
    }

    /// An external server may not claim the label the built-in is offered under either.
    ///
    /// A run whose `tools.yaml` declares a server `atoma_skills` — or, unprefixed, a tool
    /// spelled the same way — would put two definitions of one name in the list the model
    /// is given, and whichever the wrapper answered, the other would be unreachable.
    #[test]
    fn an_external_tool_may_not_claim_the_served_label() {
        let label = "atoma_skills__load_skill";
        assert_eq!(label, crate::domain::skill::carried_load_skill_tool());
        let error = RuntimeTools::new(
            catalog(),
            Some(Box::new(ExternalTools { names: vec![label] })),
            label,
        )
        .err()
        .expect("the label the built-in is offered under is not redefinable");
        assert!(error.to_string().contains("collides"), "{error}");
    }

    /// An external port offering just the names given, for the guard tests.
    struct ExternalTools {
        names: Vec<&'static str>,
    }

    #[async_trait]
    impl ToolPort for ExternalTools {
        fn tool_definitions(&self) -> Vec<Value> {
            self.names
                .iter()
                .map(|n| serde_json::json!({"type": "function", "function": {"name": n}}))
                .collect()
        }

        fn server_for(&self, name: &str) -> Option<String> {
            self.names.contains(&name).then(|| "stub".to_string())
        }

        async fn call_tool(
            &self,
            _agent_name: &str,
            _name: &str,
            _arguments: &Value,
        ) -> Result<ToolCallResult> {
            Ok(ToolCallResult::default())
        }
    }

    /// The reservation holds: no external server may wear the prefix every built-in
    /// carries, because a definition the wrapper's own dispatch answers would be a
    /// name the model sees once and the machinery answers twice about.
    #[test]
    fn an_external_tool_in_the_reserved_namespace_is_refused() {
        let error = RuntimeTools::new(
            catalog(),
            Some(Box::new(ExternalTools {
                names: vec!["atoma_builtin__skill_search"],
            })),
            LOAD_SKILL_TOOL,
        )
        .err()
        .expect("the reservation refuses a prefixed name");
        assert!(
            error.to_string().contains("reserved Atoma namespace"),
            "{}",
            error
        );
    }

    /// The bare name the built-in owns is refused to external servers. Two
    /// definitions of one name in a tool list dispatch to whichever the wrapper
    /// answers, and the loser becomes unreachable from every prompt -- so the run
    /// starts carrying the ambiguity rather than shipping it.
    #[test]
    fn an_external_tool_named_like_the_builtin_is_refused() {
        let error = RuntimeTools::new(
            catalog(),
            Some(Box::new(ExternalTools {
                names: vec!["load_skill"],
            })),
            LOAD_SKILL_TOOL,
        )
        .err()
        .expect("the built-in's own name is not redefinable by a server");
        assert!(error.to_string().contains("collides"), "{}", error);
    }
}
