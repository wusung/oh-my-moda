use super::*;
use oh_my_moda_agent::slash_commands::login::parse_selection;
use std::io::Cursor;

/// 選擇由 `/login` 共用的 `parse_selection` 解析；回傳 `PROVIDERS` 的索引。
fn parse_provider_selection(input: &str) -> Result<usize, ()> {
    let id = parse_selection(input).ok_or(())?;
    PROVIDERS.iter().position(|p| *p == id).ok_or(())
}

#[test]
fn parse_provider_selection_empty_defaults_to_moda() {
    assert_eq!(parse_provider_selection(""), Ok(0));
}

#[test]
fn parse_provider_selection_whitespace_defaults_to_moda() {
    assert_eq!(parse_provider_selection("  \n"), Ok(0));
}

#[test]
fn parse_provider_selection_first_provider() {
    assert_eq!(parse_provider_selection("1"), Ok(0));
}

#[test]
fn parse_provider_selection_out_of_range() {
    assert_eq!(parse_provider_selection("9"), Err(()));
}

#[test]
fn parse_provider_selection_zero() {
    assert_eq!(parse_provider_selection("0"), Err(()));
}

#[test]
fn parse_provider_selection_non_numeric() {
    assert_eq!(parse_provider_selection("abc"), Err(()));
}

#[test]
fn read_api_key_non_tty_empty_input_is_cancel() {
    assert_eq!(
        read_api_key(Cursor::new(b"\n"), false),
        ReadResult::Empty
    );
}

#[test]
fn read_api_key_non_tty_eof_is_cancel() {
    assert_eq!(read_api_key(Cursor::new(b""), false), ReadResult::Empty);
}

#[test]
fn read_api_key_non_tty_key_input() {
    assert_eq!(
        read_api_key(Cursor::new(b"sk-ant-abc123\n"), false),
        ReadResult::Key("sk-ant-abc123".to_string())
    );
}

#[test]
fn read_stdin_with_timeout_eof_is_cancel() {
    assert_eq!(
        read_stdin_with_timeout(Cursor::new(b""), LOGIN_TIMEOUT_SECS),
        ReadResult::Empty
    );
}

#[test]
fn read_stdin_with_timeout_key_input() {
    assert_eq!(
        read_stdin_with_timeout(Cursor::new(b"sk-ant-abc123\n"), LOGIN_TIMEOUT_SECS),
        ReadResult::Key("sk-ant-abc123".to_string())
    );
}

#[test]
fn tty_secret_prompt_names_provider_and_no_echo() {
    // FR-221-02：TTY 登入顯示不回顯提示；提示不含任何金鑰。
    let p = secret_prompt("moda");
    assert!(p.contains("moda"));
    assert!(p.contains("不會顯示"));
}
