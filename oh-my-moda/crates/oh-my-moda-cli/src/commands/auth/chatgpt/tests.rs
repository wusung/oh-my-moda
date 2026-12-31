use super::*;
use oh_my_moda_agent::auth::chatgpt::Tokens;

fn account(subject: &str, email: Option<&str>, signed_in: bool) -> Account {
    let token = || "FAKE-TOKEN".to_string();
    let tokens = Tokens {
        access_token: token(),
        refresh_token: token(),
        id_token: token(),
        scopes: Vec::new(),
        expires_at: 0,
        earliest_refresh_at: None,
    };
    let (client_id, email) = (format!("client-{subject}"), email.map(str::to_string));
    Account { client_id, subject: subject.to_string(), email, tokens: signed_in.then_some(tokens) }
}

/// 最後一個是使用中的帳號。
fn saved(accounts: &[Account]) -> Saved {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path());
    for account in accounts {
        store.update(|saved| Ok(saved.sign_in(account.clone()))).unwrap();
    }
    store.load().unwrap()
}

#[test]
fn without_a_menu_the_email_must_match_one_account() {
    let same = Some("same@example.test");
    let (a, b, c) = (account("a", Some("a@example.test"), true), account("b", same, true), account("c", same, true));
    let all = saved(&[a.clone(), b, c.clone()]);
    assert_eq!(without_menu(&all, Some("a@example.test")), Choice::Switch(a));
    for email in [None, same, Some("other@example.test")] {
        assert_eq!(without_menu(&all, email), Choice::Again(c.clone()), "{email:?}");
    }
    assert_eq!(without_menu(&saved(&[]), Some("a@example.test")), Choice::New);
}

#[test]
fn the_menu_switches_signs_in_again_or_adds() {
    let (signed_out, other, active) = (account("a", None, false), account("b", None, true), account("c", None, true));
    let all = saved(&[signed_out.clone(), other.clone(), active.clone()]);
    assert_eq!(selected(&all, "1").unwrap(), Choice::Again(signed_out));
    assert_eq!(selected(&all, "2").unwrap(), Choice::Switch(other));
    assert_eq!(selected(&all, "3").unwrap(), Choice::Again(active.clone()));
    assert_eq!(selected(&all, "").unwrap(), Choice::Again(active));
    assert_eq!(selected(&all, "4").unwrap(), Choice::New);
    for input in ["0", "5", "x", "-1"] {
        assert!(selected(&all, input).is_err(), "{input}");
    }
}

#[test]
fn labels_fall_back_to_the_subject_and_drop_control_codes() {
    assert_eq!(label(&account("a", Some("a\x1b[31m@example.test"), true)), "a@example.test");
    assert_eq!(label(&account("user-帳號一二三四", None, true)), "帳號一二三四");
    assert_eq!(label(&account("abc", None, true)), "abc");
}

#[cfg(target_os = "linux")]
#[test]
fn a_browser_needs_a_local_display() {
    let with = |names: &'static [&'static str]| has_browser(move |name| names.contains(&name).then(|| "x".into()));
    assert!(with(&["DISPLAY"]) && with(&["WAYLAND_DISPLAY"]));
    assert!(!with(&[]) && !with(&["DISPLAY", "SSH_CONNECTION"]) && !with(&["DISPLAY", "SSH_TTY"]));
}
