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

fn user(model: Option<&str>) -> Defined<'_> {
    Defined { model, from_repo: false }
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
    assert_eq!(choose(Some("model-a"), user(Some("model-b")), SESSION, &any, None, false), named("model-a"));
    assert_eq!(choose(None, user(Some("model-b")), SESSION, &any, None, false), named("model-b"));
    for unset in [None, Some("inherit"), Some("")] {
        assert_eq!(choose(None, user(unset), SESSION, &any, None, false), Choice::Session, "{unset:?}");
    }
}

#[test]
fn only_the_chosen_model_is_checked() {
    let only_a = settings(Some(&["model-a"]), &[]);
    assert_eq!(choose(Some("model-a"), user(Some("model-b")), SESSION, &only_a, None, false), named("model-a"));
    assert_eq!(choose(Some("model-b"), user(Some("model-a")), SESSION, &only_a, None, false), refused("model-b"));
    assert_eq!(choose(None, user(Some("model-b")), SESSION, &only_a, None, false), refused("model-b"));
    let deny_b = settings(None, &["model-b"]);
    assert_eq!(choose(None, user(Some("model-b")), SESSION, &deny_b, None, false), refused("model-b"));
    assert_eq!(choose(None, user(Some("model-a")), SESSION, &deny_b, None, false), named("model-a"));
}

/// 與會話模型相同時不檢查；會話模型沒有名稱時照常檢查。
#[test]
fn the_session_model_is_not_checked() {
    let deny = settings(None, &["model-s"]);
    assert_eq!(choose(Some("model-s"), user(None), SESSION, &deny, None, false), Choice::Session);
    assert_eq!(choose(Some("model-s"), user(None), None, &deny, None, false), refused("model-s"));
}

#[test]
fn warning_is_one_line_and_names_both_models() {
    let text = warning("bad\n\u{1b}[2Jname", "is x", SESSION);
    assert!(!text.contains(['\n', '\u{1b}']), "{text:?}");
    assert!(text.contains("bad") && text.contains("'model-s'"), "{text}");
    assert!(warning("model-b", "is x", None).contains("using the session model instead"));
}

/// FR-323-09：repo 的代理檔與 `model` 參數不能換供應商；使用者自己的定義可以。
#[test]
fn only_the_user_can_change_the_provider() {
    let mut acme = settings(None, &[]);
    acme.providers_disabled.insert("acme".into(), "已定義即可，不必可用".into());
    let other = |name: &str| Choice::OtherProvider(name.to_string());
    let repo = |model| Defined { model: Some(model), from_repo: true };
    assert_eq!(choose(None, repo("acme/m1"), SESSION, &acme, None, false), other("acme/m1"));
    assert_eq!(choose(None, repo("model-a"), Some("acme/m1"), &acme, None, false), other("model-a"));
    assert_eq!(choose(Some("model-a"), Defined::default(), Some("acme/m1"), &acme, None, false), other("model-a"));
    assert_eq!(choose(None, user(Some("acme/m1")), SESSION, &acme, None, false), named("acme/m1"));
    assert_eq!(choose(None, repo("acme/m2"), Some("acme/m1"), &acme, None, false), named("acme/m2"));
    assert_eq!(choose(None, repo("model-a"), SESSION, &acme, None, false), named("model-a"));
    assert_eq!(choose(None, repo("acme/m1"), SESSION, &settings(None, &[]), None, false), named("acme/m1"), "沒有定義供應商時不適用");
}
