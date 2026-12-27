//! SA-202：Agent loop 對齊（REQ-202）端對端驗收（以 echo mock 執行，不碰真實網路）。
//!
//! AC-202-01：`OMD_DEBUG=1 ommd -p "hi"` 的 stderr 印出註冊工具名稱清單，
//! 且該清單不得出現未註冊的幻覺名稱（舊事實：multi_tool_parallel 從未註冊）。
//! AC-202-05／06 的超限中止語義於 crates/oh-my-moda-agent/src/loop_/tests.rs
//! 單元層詳驗（含進度摘要），此處僅做印路徑冒煙。

use assert_cmd::Command;
use predicates::prelude::*;
use crate::common;
#[test]
fn ac202_01_debug_prints_registered_tools_to_stderr_in_print_mode() {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd.env("OMMD_DEBUG", "1")
        .args(["-p", "hi"])
        .assert()
        .success()
        .stderr(predicate::str::contains("ommd: tools: ["))
        .stderr(predicate::str::contains("multi_tool_parallel").not());
}

/// Redo（2026-12-20）：舊版 agent.rs 與 loop_.rs 各印一次（格式不同、HashMap 隨機序）。
/// 現在每回合只印一行、名稱依字母序，可機器比對。
#[test]
fn ac202_01_tools_line_printed_once_per_turn_and_sorted() {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda"); // D-064: no implicit default model
    let out = cmd.env("OMMD_DEBUG", "1").args(["-p", "hi"]).output().unwrap();
    assert!(out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<&str> = stderr.lines().filter(|l| l.starts_with("ommd: tools: [")).collect();
    assert_eq!(lines.len(), 1, "stderr:\n{stderr}");
    let inner = lines[0].trim_start_matches("ommd: tools: [").trim_end_matches(']');
    let names: Vec<&str> = inner.split(", ").collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted);
    assert!(names.contains(&"bash"), "{names:?}");
}

/// 單次擷取 mock：收下一個 request，把 body 經 channel 交回，回一則 end_turn 文字。
fn start_capture_mock() -> (u16, std::sync::mpsc::Receiver<serde_json::Value>) {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || loop {
        let Ok((mut s, _)) = listener.accept() else { return };
        let mut buf = Vec::new();
        let mut tmp = [0u8; 8192];
        while let Ok(n) = s.read(&mut tmp) {
            if n == 0 { break; }
            buf.extend_from_slice(&tmp[..n]);
            let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
            let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
            let len: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
            if buf.len() >= pos + 4 + len {
                if buf.starts_with(b"GET ") { break; }
                let _ = tx.send(serde_json::from_slice(&buf[pos + 4..pos + 4 + len]).unwrap_or_default());
                break;
            }
        }
        if buf.starts_with(b"GET ") {
            // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
            let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
            continue;
        }
        let body = r#"{"id":"m","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":"ok"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
        let _ = write!(s, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
        return;
    });
    (port, rx)
}

/// Redo（2026-12-20）AC-202-03／04 端對端：舊版 `-p` 路徑未接 `--append-system-prompt`，
/// 送出的 system 不含 append（Agent 層單元測試未覆蓋 CLI 接線）。
/// 斷言順序 base prompt < AGENTS.md（REQ-008 階層）< append。
#[test]
fn ac202_03_04_print_mode_system_has_base_then_agents_md_then_append() {
    let proj = tempfile::tempdir().unwrap();
    std::fs::create_dir(proj.path().join(".git")).unwrap();
    std::fs::write(proj.path().join("AGENTS.md"), "AGENTSMD_MARKER_SA202\n").unwrap();
    let (port, rx) = start_capture_mock();
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_MODEL", "moda") // D-064: no implicit default model
        .current_dir(proj.path())
        .args(["-p", "hi", "--append-system-prompt", "APPEND_MARKER_XYZ"])
        .assert()
        .success();
    let req = rx.recv_timeout(std::time::Duration::from_secs(10)).expect("mock 未收到 request");
    let sys = match &req["system"] {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Array(b) => b.iter().filter_map(|x| x["text"].as_str()).collect::<Vec<_>>().join("\n"),
        other => panic!("system 欄位缺失：{other}"),
    };
    let base = sys.find("You are ommd").expect("缺 base prompt");
    let md = sys.find("AGENTSMD_MARKER_SA202").expect("缺 AGENTS.md 內容");
    let append = sys.find("APPEND_MARKER_XYZ").expect("缺 --append-system-prompt 內容");
    assert!(base < md && md < append, "順序錯誤 base={base} md={md} append={append}");
}
