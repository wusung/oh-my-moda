use super::*;
use clap::Parser;

#[test]
fn flags_win_over_the_file() {
    let overrides = || parse(r#"{"model":"from-file","max_tokens":10}"#).unwrap();
    let mut args = Args::parse_from(["ommd"]);
    overrides().apply(&mut args);
    assert_eq!((args.model.as_deref(), args.max_tokens.as_deref()), (Some("from-file"), Some("10")));
    let mut args = Args::parse_from(["ommd", "--model", "flag", "--max-tokens", "20"]);
    overrides().apply(&mut args);
    assert_eq!((args.model.as_deref(), args.max_tokens.as_deref()), (Some("flag"), Some("20")));
}

#[test]
fn warning_escapes_control_characters_in_key_names() {
    let warning = parse(r#"{"a\u001b[2Jb":1}"#).unwrap().warning().unwrap();
    assert!(warning.contains("a\\u{1b}[2Jb") && !warning.contains('\u{1b}'), "{warning}");
}
