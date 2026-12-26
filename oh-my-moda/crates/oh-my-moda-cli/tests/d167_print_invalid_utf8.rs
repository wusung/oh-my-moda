//! D-167: `ommd -p` 非 UTF-8 參數與 stdin 錯誤處理。
//!
//! 驗收：非 UTF-8 命令列參數印編碼錯誤並 exit 1、不 panic（exit 101）、不送請求；
//! 非 UTF-8 stdin 印編碼錯誤並 exit 1、不誤報「沒有提供 prompt」；
//! 合法 UTF-8 與空輸入行為不變。

use std::ffi::OsStr;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 非 UTF-8 命令列參數：印「command-line argument is not valid UTF-8」，exit 1，
/// 不 panic（exit 101），不送請求。
#[test]
fn non_utf8_arg_exits_with_encoding_error() {
    let out = Command::new(BIN)
        .args(["-p"])
        .arg(OsStr::from_bytes(b"\xff\xfe"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn ommd");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(1),
        "expect exit 1, got {:?}; stderr: {stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains("not valid UTF-8"),
        "stderr should contain encoding error: {stderr}"
    );
    assert!(
        !stderr.contains("ommd: --print requires a prompt"),
        "stderr should not report missing prompt: {stderr}"
    );
}

/// 非 UTF-8 stdin：印「failed to read stdin as UTF-8」，exit 1，
/// 不誤報「沒有提供 prompt」。
#[test]
fn non_utf8_stdin_exits_with_encoding_error() {
    let mut child = Command::new(BIN)
        .args(["-p"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn ommd");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"\xff\xfe\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(1),
        "expect exit 1, got {:?}; stderr: {stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains("failed to read stdin as UTF-8"),
        "stderr should contain encoding error: {stderr}"
    );
    assert!(
        !stderr.contains("ommd: --print requires a prompt"),
        "stderr should not report missing prompt: {stderr}"
    );
}

/// 合法 UTF-8 參數：不印編碼錯誤，不以編碼原因 exit 1 崩潰。
#[test]
fn valid_utf8_arg_no_encoding_error() {
    let out = Command::new(BIN)
        .args(["-p", "hello"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn ommd");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !stderr.contains("not valid UTF-8"),
        "valid UTF-8 should not produce encoding error: {stderr}"
    );
    assert!(
        !stderr.contains("failed to read stdin as UTF-8"),
        "valid UTF-8 should not produce stdin encoding error: {stderr}"
    );
}

/// 空輸入（無 prompt，stdin 非終端）：印「--print requires a prompt」，exit 2。
#[test]
fn empty_input_requires_prompt_exit_2() {
    let out = Command::new(BIN)
        .args(["-p"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn ommd");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(2),
        "expect exit 2, got {:?}; stderr: {stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains("ommd: --print requires a prompt"),
        "stderr should report missing prompt: {stderr}"
    );
}
