use super::*;
use crate::settings::keybindings::{validate, BindingBlock, KeybindingsFile};
use std::time::{Duration, Instant};

fn resolver_with(context: &str, pairs: &[(&str, Option<&str>)]) -> KeyResolver {
    let file = KeybindingsFile {
        bindings: vec![BindingBlock {
            context: context.to_string(),
            bindings: pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.map(|s| s.to_string())))
                .collect(),
        }],
        ..Default::default()
    };
    KeyResolver::new(EffectiveBindings::from_report(&validate(&file)))
}

fn action(r: &Resolution) -> Option<String> {
    match r {
        Resolution::Action(a) => Some(a.to_string()),
        _ => None,
    }
}

#[test]
fn custom_binding_fires_without_restart_ac_078_01() {
    let mut r = resolver_with("Chat", &[("ctrl+e", Some("chat:externalEditor"))]);
    let res = r.feed("Ctrl+E", &["Chat", "Global"], false, Instant::now());
    assert_eq!(action(&res).as_deref(), Some("chat:externalEditor"));
}

#[test]
fn null_unbinds_default_ac_078_02() {
    let mut defaults = KeyResolver::new(EffectiveBindings::defaults());
    let res = defaults.feed("ctrl+s", &["Chat"], false, Instant::now());
    assert_eq!(action(&res).as_deref(), Some("chat:stash"));
    let mut r = resolver_with("Chat", &[("ctrl+s", None)]);
    assert_eq!(r.feed("ctrl+s", &["Chat"], false, Instant::now()), Resolution::Unhandled);
}

#[test]
fn chord_within_timeout_fires_ac_078_03() {
    let mut r = resolver_with("Global", &[("ctrl+k ctrl+x", Some("app:toggleTodos"))]);
    let t0 = Instant::now();
    assert_eq!(r.feed("ctrl+k", &["Global"], false, t0), Resolution::Pending);
    let res = r.feed("ctrl+x", &["Global"], false, t0 + Duration::from_millis(2900));
    assert_eq!(action(&res).as_deref(), Some("app:toggleTodos"));
    assert!(!r.is_pending());
}

#[test]
fn chord_after_timeout_cancelled_with_notice_ac_078_03() {
    let mut r = resolver_with("Global", &[("ctrl+k ctrl+x", Some("app:toggleTodos"))]);
    let t0 = Instant::now();
    assert_eq!(r.feed("ctrl+k", &["Global"], false, t0), Resolution::Pending);
    let res = r.feed("ctrl+x", &["Global"], false, t0 + CHORD_TIMEOUT + Duration::from_millis(1));
    assert_eq!(action(&res), None);
    let notice = r.take_notice().expect("cancel notice");
    assert!(notice.contains("cancelled"), "{notice}");
    assert!(r.take_notice().is_none());
}

#[test]
fn tick_cancels_idle_chord() {
    let mut r = resolver_with("Global", &[("ctrl+k ctrl+x", Some("app:toggleTodos"))]);
    let t0 = Instant::now();
    r.feed("ctrl+k", &["Global"], false, t0);
    assert!(!r.tick(t0 + Duration::from_secs(1)));
    assert!(r.tick(t0 + Duration::from_secs(4)));
    assert!(!r.is_pending());
    assert!(r.take_notice().is_some());
}

#[test]
fn reserved_key_stays_reserved_ac_078_04() {
    let mut r = resolver_with("Chat", &[("ctrl+c", Some("chat:submit"))]);
    assert_eq!(
        r.feed("ctrl+c", &["Chat", "Global"], false, Instant::now()),
        Resolution::Reserved("ctrl+c".to_string())
    );
}

#[test]
fn text_field_takes_printable_keys_ac_078_07() {
    let mut r = resolver_with(
        "Confirmation",
        &[("y", Some("confirm:yes")), ("ctrl+e", Some("confirm:next"))],
    );
    let now = Instant::now();
    assert_eq!(r.feed("y", &["Confirmation"], true, now), Resolution::TextInput);
    assert_eq!(r.feed("shift+y", &["Confirmation"], true, now), Resolution::TextInput);
    let res = r.feed("ctrl+e", &["Confirmation"], true, now);
    assert_eq!(action(&res).as_deref(), Some("confirm:next"));
    // 不在文字欄位時，`y` 觸發綁定。
    let res = r.feed("y", &["Confirmation"], false, now);
    assert_eq!(action(&res).as_deref(), Some("confirm:yes"));
}

#[test]
fn chord_second_key_fires_in_text_field() {
    let mut r = resolver_with("Global", &[("ctrl+k y", Some("app:toggleTodos"))]);
    let now = Instant::now();
    assert_eq!(r.feed("ctrl+k", &["Global"], true, now), Resolution::Pending);
    let res = r.feed("y", &["Global"], true, now);
    assert_eq!(action(&res).as_deref(), Some("app:toggleTodos"));
}

#[test]
fn context_priority_and_slash_command_binding() {
    let mut r = resolver_with("Chat", &[("alt+g", Some("command:compact"))]);
    let res = r.feed("meta+g", &["Chat", "Global"], false, Instant::now());
    assert_eq!(action(&res).as_deref(), Some("command:compact"));
    // 更具體的 context 在前：Transcript 的 ctrl+e 優先。
    let res = r.feed("ctrl+e", &["Transcript", "Chat"], false, Instant::now());
    assert_eq!(action(&res).as_deref(), Some("transcript:toggleShowAll"));
}

#[test]
fn unmatched_chord_reports_notice() {
    let mut r = KeyResolver::new(EffectiveBindings::defaults());
    let now = Instant::now();
    assert_eq!(r.feed("ctrl+x", &["Chat"], false, now), Resolution::Pending);
    assert_eq!(r.feed("ctrl+q", &["Chat"], false, now), Resolution::Unhandled);
    assert!(r.take_notice().unwrap().contains("not bound"));
}
