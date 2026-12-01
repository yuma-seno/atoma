//! Handing one tool call's result to the next without the model copying it.
//!
//! # What the model writes
//!
//! Anywhere in a call's arguments, an object whose only key is `$ref`:
//!
//! ```json
//! {"content": {"$ref": "call_abc"}}
//! ```
//!
//! The runner replaces that object with the text of `call_abc`'s result before the
//! request reaches a server. What that saves is the reason the feature exists (#1): a
//! result the model copies into a later argument is paid for as completion tokens
//! (10-40x a prompt token) and then comes back in the session as prompt tokens on
//! every turn after that, so it is paid for twice, at the worse rate first.
//!
//! # What a reference may name
//!
//! A call whose result is already in the session -- that is, an earlier turn. A call
//! in the same turn cannot be named: the calls of one turn run beside each other
//! (`application::runner::execution`), so one of them is not answered when another's
//! arguments are being resolved. That is a rule about when a name comes true rather
//! than a limit of the implementation, and the error below says so, because a model
//! that wrote a same-turn reference needs to be told what to write instead.
//!
//! Only text is carried. A result may hold pictures beside its text, and an argument
//! is JSON: there is no place in it for an image block.
//!
//! # What a reference resolves to, and the cap
//!
//! **The stored string, which is what [`crate::domain::tool_output::cap`] left of it
//! -- not the original.** This is the specification, and it is the only shape that
//! can be consistent: the session holds the capped text and nothing keeps the
//! uncapped text, so a reference is bounded exactly as the result the model can
//! already read is (8,000 characters by default, head and tail). Nothing here reaches
//! past the cap. A caller that needs the whole of a large thing has a tool write it
//! somewhere and passes the path -- which is what the workspace and `files` are for.
//!
//! # A reference that cannot be resolved
//!
//! The call is not executed, and its result is an error naming the id. A literal
//! `{"$ref": ...}` reaching a server comes back as a schema error nobody can act on
//! (#1 named that as the failure mode to avoid), so an id this session does not hold,
//! and a `$ref` that is not the shape above, both stop the call here instead. The
//! model is told what was wrong with the reference in the same message a tool failure
//! arrives in, so it can write the call again.
//!
//! Resolving is deliberately shallow: what is looked up is a result, and a result is
//! a string. A stored result whose own text happens to contain `$ref` is not scanned
//! again -- it is inserted as text, which is what it is.

use serde_json::Value;

/// The key that makes an argument object a reference.
///
/// `$`-prefixed because that is what JSON Schema already uses it for, and because no
/// tool argument in this tree is named this way. An object carrying it is a reference
/// attempt and never something else: a model that meant a field called `$ref` meant
/// something a tool would not have asked for.
pub const REF_KEY: &str = "$ref";

/// A reference the arguments carry that cannot be turned into a result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefError {
    /// `$ref` beside other keys, or a value that is not a tool call id string.
    Malformed,
    /// Nothing in the session answers to this id.
    Unresolved(String),
}

impl std::fmt::Display for RefError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Malformed => write!(
                f,
                "a `$ref` must be an object whose only key is \"{REF_KEY}\" and whose value is \
                 the id of a tool call that already returned, like {{\"{REF_KEY}\": \"call_abc\"}}. \
                 This call was not executed and nothing was sent to the server."
            ),
            Self::Unresolved(id) => write!(
                f,
                "there is no result for tool call \"{id}\" to put here. A `{REF_KEY}` may name \
                 only a call that has already returned -- one from an earlier turn. Calls in \
                 the same turn run together, so one cannot name another's result. This call \
                 was not executed and nothing was sent to the server."
            ),
        }
    }
}

impl std::error::Error for RefError {}

/// Replace every reference in `arguments` with what `lookup` answers for its id.
///
/// `lookup` is given a tool call id and returns that call's stored result text, or
/// `None` if this session holds no such result. The first reference that cannot be
/// resolved stops the whole call: half a call's arguments resolved is not a call
/// anybody meant to make.
pub fn resolve<F>(arguments: &Value, lookup: F) -> Result<Value, RefError>
where
    F: Fn(&str) -> Option<String>,
{
    resolve_in(arguments, &lookup)
}

fn resolve_in<F>(value: &Value, lookup: &F) -> Result<Value, RefError>
where
    F: Fn(&str) -> Option<String>,
{
    match value {
        Value::Object(fields) => {
            if fields.contains_key(REF_KEY) {
                let id = match fields.get(REF_KEY) {
                    Some(Value::String(id)) if fields.len() == 1 => id,
                    _ => return Err(RefError::Malformed),
                };
                return lookup(id)
                    .map(Value::String)
                    .ok_or_else(|| RefError::Unresolved(id.clone()));
            }
            let mut resolved = serde_json::Map::with_capacity(fields.len());
            for (key, field) in fields {
                resolved.insert(key.clone(), resolve_in(field, lookup)?);
            }
            Ok(Value::Object(resolved))
        }
        Value::Array(items) => items
            .iter()
            .map(|item| resolve_in(item, lookup))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        other => Ok(other.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The lookup a test uses: three results, and nothing for any other id.
    fn stored(id: &str) -> Option<String> {
        match id {
            "call_a" => Some("the first result".to_string()),
            "call_b" => Some("{\"nested\":true}".to_string()),
            "call_empty" => Some(String::new()),
            _ => None,
        }
    }

    #[test]
    fn a_reference_in_an_argument_becomes_the_result_it_names() {
        let arguments = json!({"content": {"$ref": "call_a"}, "path": "notes.md"});
        assert_eq!(
            resolve(&arguments, stored).unwrap(),
            json!({"content": "the first result", "path": "notes.md"})
        );
    }

    /// An argument a tool declared as an object can be given a result that is itself
    /// JSON. It arrives as text, deliberately: the result is a string and a string is
    /// what a reference means.
    #[test]
    fn a_result_that_looks_like_json_is_inserted_as_text() {
        let resolved = resolve(&json!({"body": {"$ref": "call_b"}}), stored).unwrap();
        assert_eq!(resolved, json!({"body": "{\"nested\":true}"}));
    }

    /// Deeply placed references are the ordinary case -- an element of a list of
    /// files, an object inside an object -- so nowhere in the tree is exempt.
    #[test]
    fn references_nested_in_arrays_and_objects_are_resolved() {
        let arguments = json!({"items": [{"file": {"$ref": "call_a"}}, "plain"]});
        assert_eq!(
            resolve(&arguments, stored).unwrap(),
            json!({"items": [{"file": "the first result"}, "plain"]})
        );
    }

    #[test]
    fn an_empty_result_resolves_to_an_empty_string() {
        assert_eq!(
            resolve(&json!({"content": {"$ref": "call_empty"}}), stored).unwrap(),
            json!({"content": ""})
        );
    }

    /// The failure #1 named: an id that answers nothing must be reported, never sent
    /// as a literal `$ref` for a server to reject as a schema error.
    #[test]
    fn an_unknown_id_is_an_error_naming_it() {
        let error = resolve(&json!({"content": {"$ref": "call_gone"}}), stored).unwrap_err();
        assert_eq!(error, RefError::Unresolved("call_gone".to_string()));
        assert!(error.to_string().contains("call_gone"), "{error}");
        assert!(error.to_string().contains("not executed"), "{error}");
    }

    /// `$ref` beside anything else is not a reference, and is not passed on either:
    /// a server must never be asked to make sense of one.
    #[test]
    fn a_dollar_ref_beside_another_key_is_refused() {
        let error = resolve(
            &json!({"content": {"$ref": "call_a", "encoding": "base64"}}),
            stored,
        )
        .unwrap_err();
        assert_eq!(error, RefError::Malformed);
    }

    #[test]
    fn a_dollar_ref_that_is_not_a_string_is_refused() {
        assert_eq!(
            resolve(&json!({"content": {"$ref": 7}}), stored).unwrap_err(),
            RefError::Malformed
        );
        assert_eq!(
            resolve(&json!({"content": {"$ref": {"id": "call_a"}}}), stored).unwrap_err(),
            RefError::Malformed
        );
    }

    /// One bad reference refuses the call. A call carrying half its arguments
    /// resolved is not a call the model asked for.
    #[test]
    fn the_first_unresolvable_reference_refuses_the_call() {
        let arguments = json!([{"$ref": "call_a"}, {"$ref": "call_gone"}]);
        assert_eq!(
            resolve(&arguments, stored).unwrap_err(),
            RefError::Unresolved("call_gone".to_string())
        );
    }

    #[test]
    fn arguments_without_a_reference_are_unchanged() {
        let arguments = json!({"a": 1, "b": [true, null, "text"], "c": {"d": 1.5}});
        assert_eq!(resolve(&arguments, stored).unwrap(), arguments);
    }

    /// A tool argument whose value merely mentions the key in its text is text: only
    /// an object is a reference, and only its own key makes it one.
    #[test]
    fn a_string_that_looks_like_a_reference_is_left_alone() {
        let arguments = json!({"patch": "{\"$ref\": \"call_a\"}"});
        assert_eq!(resolve(&arguments, stored).unwrap(), arguments);
    }
}
