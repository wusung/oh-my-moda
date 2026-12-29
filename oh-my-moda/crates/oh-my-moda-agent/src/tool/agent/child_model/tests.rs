//! 名稱都不是別名，結果不受 `OMMD_DEFAULT_*_MODEL` 影響。

use super::*;

const SESSION: Option<&str> = Some("model-s");

fn settings(available: Option<&[&str]>, denied: &[&str]) -> Settings {
    let list = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<Vec<_>>();
    let mut settings = Settings::default();
    settings.model_policy.available = available.map(list);
    settings.model_policy.denied = list(denied);
    settings
}

fn named(name: &str) -> Choice {
    Choice::Named(name.to_string())
}

fn refused(name: &str) -> Choice {
    Choice::Refused(name.to_string())
}

#[test]
fn parameter_wins_over_definition_and_definition_over_session() {
    let any = settings(None, &[]);
    assert_eq!(choose(Some("model-a"), Some("model-b"), SESSION, &any), named("model-a"));
    assert_eq!(choose(None, Some("model-b"), SESSION, &any), named("model-b"));
    for unset in [None, Some("inherit"), Some("")] {
        assert_eq!(choose(None, unset, SESSION, &any), Choice::Session, "{unset:?}");
    }
}

#[test]
fn only_the_chosen_model_is_checked() {
    let only_a = settings(Some(&["model-a"]), &[]);
    assert_eq!(choose(Some("model-a"), Some("model-b"), SESSION, &only_a), named("model-a"));
    assert_eq!(choose(Some("model-b"), Some("model-a"), SESSION, &only_a), refused("model-b"));
    assert_eq!(choose(None, Some("model-b"), SESSION, &only_a), refused("model-b"));
    let deny_b = settings(None, &["model-b"]);
    assert_eq!(choose(None, Some("model-b"), SESSION, &deny_b), refused("model-b"));
    assert_eq!(choose(None, Some("model-a"), SESSION, &deny_b), named("model-a"));
}

/// 與會話模型相同時不檢查；會話模型沒有名稱時照常檢查。
#[test]
fn the_session_model_is_not_checked() {
    let deny = settings(None, &["model-s"]);
    assert_eq!(choose(Some("model-s"), None, SESSION, &deny), Choice::Session);
    assert_eq!(choose(Some("model-s"), None, None, &deny), refused("model-s"));
}

#[test]
fn warning_is_one_line_and_names_both_models() {
    let text = warning("bad\n\u{1b}[2Jname", SESSION);
    assert!(!text.contains(['\n', '\u{1b}']), "{text:?}");
    assert!(text.contains("bad") && text.contains("'model-s'"), "{text}");
    assert!(warning("model-b", None).contains("using the session model instead"));
}
