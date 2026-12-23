use super::*;
use serde_json::json;

fn warn(hooks: Value) -> Vec<String> {
    warnings(Path::new("/x/settings.json"), json!({"hooks": hooks}).as_object().unwrap())
}

fn line(event: &str, n: usize) -> String {
    format!(
        "/x/settings.json: hooks.{event}: ommd does not support \"args\"; the arguments are not passed to the command. \
         Put them in \"command\" instead ({n} hook(s))."
    )
}

#[test]
fn one_line_per_supported_event_with_count() {
    let with = json!({"type": "command", "command": "x", "args": ["SECRET"]});
    let implicit = json!({"command": "x", "args": ["SECRET"]});
    let got = warn(json!({
        "Stop": [{"hooks": [with]}],
        "PreToolUse": [{"hooks": [with, {"command": "y"}]}, {"hooks": [implicit]}],
        "Interrupt": [{"hooks": [with]}],
        "PostToolUse": [{"hooks": [with]}]
    }));
    assert_eq!(got, [line("Interrupt", 1), line("PreToolUse", 2), line("Stop", 1)]);
}

#[test]
fn hooks_without_lost_arguments_do_not_warn() {
    for hook in [
        json!({"command": "x"}),
        json!({"command": "x", "args": []}),
        json!({"command": "x", "args": null}),
        json!({"type": "http", "url": "http://h/", "args": ["a"]}),
        json!({"type": "prompt", "args": ["a"]}),
        json!({"command": "x", "args": ["a"], "onFailure": "bad"}),
    ] {
        assert!(warn(json!({"Stop": [{"hooks": [hook]}]})).is_empty(), "{hook}");
    }
}
