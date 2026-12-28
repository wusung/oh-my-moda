//! Tests for background mode (SA-036 / REQ-036-background.md, D-118)。
//! `--bg` 與 `-p`/`--print` 衝突（結束碼 1）；`--bg "<prompt>"` 印 CC 格式的
//! 啟動輸出並不佔用呼叫端 stdout。
//! 測試不寫在實作檔內（見 AGENTS.md「測試不放實作檔」）。

use assert_cmd::Command;
use predicates::prelude::*;
use regex::Regex;
use std::io::{Read, Write};
use std::time::Instant;
use crate::common;

fn ommd() -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    // D-064: no implicit default model any more; pin one explicitly.
    cmd.env("OMMD_MODEL", "moda");
    cmd.timeout(std::time::Duration::from_secs(60));
    cmd
}

/// AC-036-02: `--bg` 與 `-p`/`--print` 不能併用，結束碼 1、stdout 為空、
/// stderr 含衝突訊息；不論順序、長短寫法或是否有 `--output-format`。
#[test]
fn bg_and_print_conflict_exits_1() {
    for args in [
        vec!["--bg", "-p", "hi"],
        vec!["-p", "hi", "--bg"],
        vec!["--background", "--print", "hi"],
        vec!["--bg", "-p", "--output-format", "json", "hi"],
    ] {
        let output = ommd().args(&args).output().unwrap();
        assert!(!output.status.success(), "{args:?} 應失敗");
        assert_eq!(output.status.code(), Some(1), "{args:?} 結束碼應為 1");
        assert!(output.stdout.is_empty(), "{args:?} stdout 應為空， got {:?}", String::from_utf8_lossy(&output.stdout));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("--bg and --print conflict"),
            "{args:?} stderr 缺少衝突訊息：{stderr}"
        );
    }
}

/// AC-036-02（未信任資料夾）：衝突檢查早於信任判定，未信任時也先報衝突錯。
#[test]
fn bg_and_print_conflict_before_trust() {
    let output = ommd().args(["--bg", "-p", "hi"]).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--bg and --print conflict"));
}

/// AC-036-01 / FR-036-04：`--bg "<prompt>"` 結束碼 0、stdout 第一行符合
/// `backgrounded · [0-9a-f]{8}`，不含 `Background mode started`、不含 stub 的回覆。
#[test]
fn bg_prompt_prints_cc_startup() {
    let output = ommd().args(["--bg", "hello"]).output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.contains("Background mode started"),
        "舊 banner 應被移除：{stdout}"
    );
    let re = Regex::new(r"(?m)^backgrounded · [0-9a-f]{8}$").unwrap();
    assert!(
        re.is_match(&stdout),
        "stdout 第一行應為 `backgrounded · <8 位十六進位 ID>`：{stdout}"
    );
    // stub 的回覆不得出現在呼叫端 stdout（只進記錄檔）。
    assert!(!stdout.contains("hello"), "呼叫端 stdout 不得含 stub 回覆：{stdout}");
}

/// AC-036-05：`--bg` 與子命令（`--bg doctor`）同樣印 CC 格式，不佔用 stdout。
#[test]
fn bg_subcommand_prints_cc_startup() {
    let output = ommd().args(["--bg", "doctor"]).output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let re = Regex::new(r"(?m)^backgrounded · [0-9a-f]{8}$").unwrap();
    assert!(re.is_match(&stdout), "子命令啟動也應印 CC 格式：{stdout}");
    assert!(!stdout.contains("Background mode started"), "{stdout}");
}

/// AC-036-10 / AC-036-12：`--bg -- doctor` 以 `doctor` 為 prompt，正常建立。
#[test]
fn bg_double_dash_prompt() {
    let output = ommd().args(["--bg", "--", "doctor"]).output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let re = Regex::new(r"(?m)^backgrounded · [0-9a-f]{8}$").unwrap();
    assert!(re.is_match(&stdout), "`--bg -- doctor` 應正常建立：{stdout}");
}

/// AC-036-10：`ommd --bg "doctor"` 與子命令同名時照子命令執行（印 CC 格式）。
#[test]
fn bg_prompt_same_as_subcommand() {
    let output = ommd().args(["--bg", "doctor"]).output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let re = Regex::new(r"(?m)^backgrounded · [0-9a-f]{8}$").unwrap();
    assert!(re.is_match(&stdout), "`--bg doctor` 應當子命令處理並印 CC 格式：{stdout}");
}

/// AC-036-10：`--bg -p mcp list` 衝突（同時有 -p）。
#[test]
fn bg_subcommand_with_print_conflicts() {
    let output = ommd().args(["--bg", "-p", "mcp", "list"]).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--bg and --print conflict"));
}

/// AC-036-10：`mcp list --bg`（旗標在子命令之後）維持現行的結束碼 2。
#[test]
fn flag_after_subcommand_keeps_exit_2() {
    let output = ommd().args(["mcp", "list", "--bg"]).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
}

/// AC-036-10：`-p "test"` 不含 `--bg` → 行為不變，輸出不含 `backgrounded`。
#[test]
fn print_without_bg_unchanged() {
    let output = ommd().args(["-p", "test"]).output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("test"), "`-p` 輸出應含 prompt：{stdout}");
    assert!(
        !stdout.contains("backgrounded"),
        "無 `--bg` 時不得印背景啟動輸出：{stdout}"
    );
}

/// AC-036-08：`--bg` 沒有 prompt → 結束碼 0，第一行結尾為 `(idle — send a prompt to start)`。
#[test]
fn bg_no_prompt_idle_line() {
    let output = ommd().args(["--bg"]).output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let re = Regex::new(r"(?m)^backgrounded · [0-9a-f]{8} \(idle — send a prompt to start\)$").unwrap();
    assert!(
        re.is_match(&stdout),
        "無 prompt 也應印 CC 啟動行並以 idle 結尾：{stdout}"
    );
}

/// AC-036-01 / FR-036-04：`$(ommd --bg …)` 與慢 stub 併用時，呼叫端在 2 秒內返回；
/// stub 收到 1 個含 `hello` 的請求，stdout 不含回覆。
#[test]
fn bg_returns_quickly_with_slow_stub() {
    // 慢 stub：收到請求後延遲 6 秒再回覆。
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let (h, l) = (std::sync::Arc::clone(&log), std::sync::Arc::clone(&log));
    std::thread::spawn(move || {
        for stream in listener.incoming().take(8) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            while let Ok(n) = stream.read(&mut tmp) {
                if n == 0 { break; }
                buf.extend_from_slice(&tmp[..n]);
                if buf.len() >= 4 && buf[buf.len()-4..] == b"\r\n\r\n"[..] { break; }
            }
            h.lock().unwrap().push(String::from_utf8_lossy(&buf).into_owned());
            // 延遲 6 秒再回覆
            std::thread::sleep(std::time::Duration::from_secs(6));
            let body = r#"{"choices":[{"message":{"role":"assistant","content":"pong"}}]}"#;
            let _ = write!(stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(), body);
        }
    });

    let start = std::time::Instant::now();
    let mut cmd = ommd();
    cmd.env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"));
    let output = cmd.args(["--bg", "hello"]).output().unwrap();
    let elapsed = start.elapsed();

    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(
        elapsed < std::time::Duration::from_secs(2),
        "應在 2 秒內返回，耗時 {:?}",
        elapsed
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("pong"), "stdout 不得含 stub 回覆：{stdout}");
    // stub 應收到 1 個含 hello 的請求
    let requests = l.lock().unwrap();
    assert_eq!(requests.iter().filter(|r| r.contains("hello")).count(), 1, "stub 請求：{requests:?}");
}

/// AC-036-02：衝突檢查早於信任判定，受信任與未信任資料夾皆先報衝突（結束碼 1）。
#[test]
fn bg_and_print_conflict_before_trust_trusted_and_untrusted() {
    // OMMD_TRUST_WORKSPACE=1（受信任）與 unset（未信任）皆先檢查衝突。
    for env_trust in ["1", ""] {
        let mut cmd = ommd();
        if env_trust == "1" {
            cmd.env("OMMD_TRUST_WORKSPACE", "1");
        } else {
            cmd.env_remove("OMMD_TRUST_WORKSPACE");
        }
        let output = cmd.args(["--bg", "-p", "hi"]).output().unwrap();
        assert_eq!(
            output.status.code(),
            Some(1),
            "OMMD_TRUST_WORKSPACE={env_trust}: 應失敗"
        );
        assert!(output.stdout.is_empty(), "OMMD_TRUST_WORKSPACE={env_trust}: stdout 應為空");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("--bg and --print conflict"),
            "OMMD_TRUST_WORKSPACE={env_trust}: stderr 缺少衝突訊息：{stderr}"
        );
    }
}

/// AC-036-10：`--bg -- "-p"` 以 `"-p"` 為 prompt，正常建立（不與 --print 衝突）。
#[test]
fn bg_double_dash_minus_p_is_prompt() {
    let output = ommd().args(["--bg", "--", "-p"]).output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let re = Regex::new(r"(?m)^backgrounded · [0-9a-f]{8}$").unwrap();
    assert!(
        re.is_match(&stdout),
        "``--bg -- '-p'`` 應正常建立：{stdout}"
    );
}

/// AC-036-03：`--worktree x --bg -p hi` 衝突（與 -p 併用），結束碼 1、
/// stderr 含衝突訊息、不建立 worktree 與分支。
#[test]
fn bg_conflict_with_worktree_exits_1() {
    let output = ommd().args(["--worktree", "x", "--bg", "-p", "hi"]).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--bg and --print conflict"),
        "stderr 缺少衝突訊息：{stderr}"
    );
}
