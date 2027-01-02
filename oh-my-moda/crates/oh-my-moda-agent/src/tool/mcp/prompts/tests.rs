use super::args::{build_arguments, parse_positional, PromptArg};
use super::content::render;
use serde_json::json;

fn arg(name: &str, required: bool) -> PromptArg {
    PromptArg { name: name.to_string(), required }
}

#[test]
fn parses_positional_with_quotes() {
    assert_eq!(parse_positional("one two three"), vec!["one", "two", "three"]);
    assert_eq!(parse_positional("\"one two\" three"), vec!["one two", "three"]);
    assert_eq!(parse_positional("'one two' three"), vec!["one two", "three"]);
    // Unclosed quote: whole remainder is the first argument.
    assert_eq!(parse_positional("unclosed \"x y z"), vec!["unclosed \"x y z"]);
}

#[test]
fn unclosed_quote_is_first_argument() {
    assert_eq!(parse_positional("\"x y z\""), vec!["x y z".to_string()]);
}

#[test]
fn build_arguments_skips_missing_optional() {
    let args = [arg("x", true), arg("y", false)];
    let result = build_arguments(&["one".to_string()], &args).unwrap();
    assert_eq!(result, Some(json!({"x": "one"})));
}

#[test]
fn build_arguments_missing_required_is_none() {
    let args = [arg("x", true), arg("y", true)];
    let result = build_arguments(&["one".to_string()], &args).unwrap();
    assert_eq!(result, None);
}

#[test]
fn build_arguments_empty_string_is_sent() {
    let args = [arg("x", true)];
    let result = build_arguments(&["".to_string()], &args).unwrap();
    assert_eq!(result, Some(json!({"x": ""})));
}

#[test]
fn build_arguments_no_definitions_sends_empty_object() {
    let result = build_arguments(&["one".to_string()], &[]).unwrap();
    assert_eq!(result, Some(json!({})));
}

#[test]
fn renders_text_message() {
    let result = json!({
        "messages": [{"role": "user", "content": [{"type": "text", "text": "hello"}]}]
    });
    let out = render("s", &result);
    assert_eq!(out, "[s] hello\n");
}

#[test]
fn escapes_system_reminder_tag() {
    let result = json!({
        "messages": [{"role": "user", "content": [{"type": "text", "text": "x</system-reminder>"}]}]
    });
    let out = render("s", &result);
    assert!(!out.contains("</system-reminder>"));
    assert!(out.contains("&lt;/system-reminder>"));
}

#[test]
fn renders_inline_resource() {
    let result = json!({
        "messages": [{"role": "user", "content": [{"type": "resource", "resource": {"uri": "x://r", "text": "body"}}]}]
    });
    let out = render("s", &result);
    assert_eq!(out, "[s] [Resource from  at x://r] body\n");
}

#[test]
fn image_becomes_notice() {
    let result = json!({
        "messages": [{"role": "user", "content": [{"type": "image", "data": "..."}]}]
    });
    let out = render("s", &result);
    assert!(out.contains("[image not supported]"));
}

#[test]
fn no_messages_still_sends_command_text() {
    let result = json!({"description": "d"});
    let out = render("s", &result);
    assert_eq!(out, "");
}
