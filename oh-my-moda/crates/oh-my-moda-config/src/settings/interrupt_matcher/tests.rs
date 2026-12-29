use super::*;
use serde_json::{Value, json};

fn warn(hooks: Value) -> Vec<String> {
    unknown_source_warnings(Path::new("/x/settings.json"), &serde_json::from_value(hooks).unwrap())
}

fn interrupt(matcher: &str) -> Vec<String> {
    warn(json!({"Interrupt": [{"matcher": matcher, "hooks": [{"command": "x"}]}]}))
}

#[test]
fn names_are_split_and_trimmed_and_other_forms_are_regexes() {
    assert_eq!(names("user"), Some(vec!["user"]));
    assert_eq!(names("user, session|system"), Some(vec!["user", "session", "system"]));
    assert_eq!(names("user,"), Some(vec!["user"]));
    for regex in ["^user", "us.*", "user$", "*", "["] {
        assert_eq!(names(regex), None, "{regex}");
    }
}

/// 舊格式的 `person`：指出該值、可用的值，並提示改用 `user`。
#[test]
fn person_is_reported_with_the_replacement() {
    let expected = "/x/settings.json: hooks.Interrupt: matcher \"person\" is not an interrupt source and never matches; \
                    use user, session, system. Use \"user\" instead.";
    assert_eq!(interrupt("person"), [expected]);
    assert_eq!(interrupt("person|user"), [expected]);
}

#[test]
fn each_unknown_name_is_reported_once() {
    let got = warn(json!({"Interrupt": [
        {"matcher": "timeout|User", "hooks": [{"command": "x"}]},
        {"matcher": "timeout", "hooks": [{"command": "y"}]}
    ]}));
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(got[0].contains("\"User\"") && got[1].contains("\"timeout\""), "{got:?}");
    assert!(got.iter().all(|line| !line.contains("instead")), "{got:?}");
}

#[test]
fn valid_names_regexes_and_other_events_are_not_reported() {
    for matcher in ["user", "user|session", "user, system", "user,", "^person", "*", ""] {
        assert_eq!(interrupt(matcher), Vec::<String>::new(), "{matcher}");
    }
    assert!(warn(json!({"Interrupt": [{"hooks": [{"command": "x"}]}]})).is_empty(), "省略 matcher");
    assert!(warn(json!({"Interrupt": [{"matcher": "person", "hooks": []}]})).is_empty(), "沒有 hook");
    assert!(warn(json!({"PreToolUse": [{"matcher": "person", "hooks": [{"command": "x"}]}]})).is_empty());
}
