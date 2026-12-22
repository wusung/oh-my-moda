//! SA-073（AC-015-02／FR-015-03）：`--max-tokens` 無效值（含空白分隔負數）
//! 一律回報 `Error: invalid max-tokens value`、退出碼非 0，且不發出任何請求。
//! 未設 OMMD_BASE_URL 指向任何可連線端點；驗證失敗必在網路呼叫前結束。

use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn run(args: &[&str]) -> (Option<i32>, String) {
    let home = tempfile::tempdir().unwrap();
    let sessions = tempfile::tempdir().unwrap();
    let out = Command::new(BIN)
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", "http://127.0.0.1:9")
        .env("OMMD_AUTH_TOKEN", "test-sa073")
        .env_remove("OMMD_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_MAX_TOKENS")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code(), text)
}

fn assert_invalid(args: &[&str]) {
    let (code, text) = run(args);
    assert_ne!(code, Some(0), "args {args:?} 應非零退出；輸出：{text}");
    assert!(
        text.contains("Error: invalid max-tokens value"),
        "args {args:?} 應回報 invalid max-tokens value；輸出：{text}"
    );
}

#[test]
fn space_separated_negative_value_reaches_validation() {
    assert_invalid(&["--max-tokens", "-5", "--print", "test"]);
}

#[test]
fn equals_negative_zero_and_non_integer_are_rejected() {
    assert_invalid(&["--max-tokens=-5", "--print", "test"]);
    assert_invalid(&["--max-tokens", "0", "--print", "test"]);
    assert_invalid(&["--max-tokens", "abc", "--print", "test"]);
    assert_invalid(&["--max-tokens", "1.5", "--print", "test"]);
    assert_invalid(&["--max-tokens", "-1.5", "--print", "test"]);
}
