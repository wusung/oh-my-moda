//! Parsing the positional arguments of an `/mcp__<server>__<prompt>` command.
//! (REQ-314 FR-314-09)

use anyhow::Result;
use serde_json::{json, Value};

/// One prompt argument definition from `prompts/list`.
#[derive(Clone, Debug)]
pub(super) struct PromptArg {
    pub(super) name: String,
    pub(super) required: bool,
}

impl PromptArg {
    pub(super) fn from_definition(definition: &Value) -> Vec<Self> {
        let Some(props) = definition.get("inputSchema").and_then(|s| s.get("properties")).and_then(Value::as_object) else {
            return Vec::new();
        };
        let required: Vec<String> = definition
            .get("inputSchema")
            .and_then(|s| s.get("required"))
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        props
            .iter()
            .map(|(name, _)| Self {
                name: name.clone(),
                required: required.iter().any(|r| r == name),
            })
            .collect()
    }
}

/// Split `rest` (everything after the command name) into positional argument
/// strings. Whitespace separates arguments; single and double quotes may group
/// text; an unclosed quote makes the whole remainder the first argument.
/// Extra arguments beyond what is needed are kept (caller may ignore them).
pub(super) fn parse_positional(rest: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;
    let chars: Vec<char> = rest.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                } else {
                    current.push(c);
                }
            }
            None => {
                if c == '\'' || c == '"' {
                    quote = Some(c);
                    started = true;
                } else if c.is_whitespace() {
                    if started || !current.is_empty() {
                        args.push(current.clone());
                        current.clear();
                        started = false;
                    }
                } else {
                    current.push(c);
                    started = true;
                }
            }
        }
        i += 1;
    }
    if quote.is_some() {
        // Unclosed quote: the whole remainder (including the opening quote) is
        // the first argument (CC behaviour).
        return vec![rest.to_string()];
    }
    if started || !current.is_empty() {
        args.push(current);
    }
    args
}

/// Build the `arguments` object for `prompts/get` from the positional values and
/// the prompt's argument definitions, in definition order.
/// Returns `Ok(None)` when a required argument is missing (the caller must not
/// send `prompts/get` and must report the missing name).
/// Missing optional arguments are not included; an explicit `""` is sent as the
/// empty string. When there are no definitions (or nothing given), `{}` is sent.
pub(super) fn build_arguments(positional: &[String], args: &[PromptArg]) -> Result<Option<Value>> {
    let mut missing: Vec<&str> = Vec::new();
    let mut object = serde_json::Map::new();
    for (index, arg) in args.iter().enumerate() {
        if let Some(value) = positional.get(index) {
            object.insert(arg.name.clone(), Value::String(value.clone()));
        } else if arg.required {
            missing.push(&arg.name);
        }
    }
    if !missing.is_empty() {
        return Ok(None);
    }
    Ok(Some(Value::Object(object)))
}

