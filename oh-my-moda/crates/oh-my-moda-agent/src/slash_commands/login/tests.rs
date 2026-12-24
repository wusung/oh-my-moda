//! `/login` 單元測試：憑證寫入以閉包注入，不碰真實憑證檔。
use super::*;
use std::io::Cursor;

fn run_with(arg: Option<&str>, input: &str) -> (String, Option<Credential>, String) {
    let mut saved = None;
    let mut out = Vec::new();
    let msg = run(arg, &mut PipedLines(&mut Cursor::new(input.as_bytes().to_vec())), &mut out, |c| {
        saved = Some(c);
        Ok(())
    });
    (msg, saved, String::from_utf8(out).unwrap())
}

#[test]
fn login_default_provider_saves_api_key() {
    let (msg, saved, out) = run_with(None, "\nsa221-test-key\n");
    let c = saved.expect("應寫入憑證");
    assert_eq!((c.provider.as_str(), c.method, c.value.as_str()), ("moda", CredentialMethod::ApiKey, "sa221-test-key"));
    assert!(msg.contains("已登入提供者 'moda'"));
    assert!(out.contains("1. moda（預設）"));
    assert!(!msg.contains("sa221-test-key") && !out.contains("sa221-test-key"), "金鑰不得出現在輸出");
}

#[test]
fn login_with_provider_arg_skips_selection() {
    let (_, saved, out) = run_with(Some("moda"), "k1\n");
    assert_eq!(saved.unwrap().value, "k1");
    assert!(!out.contains("可用的登入提供者"));
}

#[test]
fn login_empty_key_or_bad_provider_saves_nothing() {
    assert!(run_with(None, "\n\n").1.is_none());
    assert!(run_with(None, "").1.is_none());
    assert!(run_with(None, "9\nk\n").1.is_none());
    assert!(run_with(Some("nope"), "k\n").1.is_none());
}

#[test]
fn parse_selection_variants() {
    assert_eq!(parse_selection(""), Some("moda"));
    assert_eq!(parse_selection("1"), Some("moda"));
    assert_eq!(parse_selection("moda"), Some("moda"));
    assert_eq!(parse_selection("0"), None);
    assert_eq!(parse_selection("x"), None);
}

#[cfg(unix)]
mod terminal;
