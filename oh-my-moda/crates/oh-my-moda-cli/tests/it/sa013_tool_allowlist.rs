//! SA-013 / REQ-013：`--allowed-tools`／`--disallowed-tools` 端到端（`--print`，非互動）。
//!
//! 對標 Claude Code：清單項目即權限規則；allow 命中免提示放行，deny 優先於 allow，
//! 裸名 deny 的工具自送給模型的工具清單移除；無效工具名 stderr 警告後繼續執行；
//! `--print "/permissions"` 本地列出目前清單（不送模型）。
//!
//! 一律使用 127.0.0.1 scripted mock 與隔離 HOME／settings，不碰真實端點或金鑰。

use crate::d214_support::Term;
use crate::d217_support::{stub::Stub, Sandbox};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    h.windows(n.len()).position(|w| w == n)
}

/// 依序回覆 `responses`，記錄每個 request body。
fn start_mock(responses: Vec<String>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let reqs = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&reqs);
    std::thread::spawn(move || {
        let mut idx = 0usize; // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
        for stream in listener.incoming().take(18) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            while let Ok(n) = stream.read(&mut tmp) {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                if let Some(pos) = find(&buf, b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
                    let cl = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok()))
                        .unwrap_or(0);
                    if buf.len() >= pos + 4 + cl {
                        if buf.starts_with(b"GET ") {
                            break;
                        }
                        sink.lock().unwrap().push(String::from_utf8_lossy(&buf[pos + 4..]).to_string());
                        break;
                    }
                }
            }
            if buf.starts_with(b"GET ") {
                // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            let body = responses.get(idx).cloned().unwrap_or_else(|| text("(mock exhausted)"));
            idx += 1;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, reqs)
}

fn msg(content: serde_json::Value, stop: &str) -> String {
    serde_json::json!({"id":"msg_mock","type":"message","role":"assistant","model":"mock",
        "content":content,"stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}})
    .to_string()
}

fn text(t: &str) -> String {
    msg(serde_json::json!([{"type":"text","text":t}]), "end_turn")
}

fn bash(cmd: &str) -> String {
    msg(serde_json::json!([{"type":"tool_use","id":"toolu_1","name":"bash","input":{"command":cmd}}]), "tool_use")
}

struct Run {
    out: Output,
    requests: Vec<String>,
    work: TempDir,
}

fn run(prompt: &str, extra: &[&str], script: Vec<String>) -> Run {
    let home = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let (port, reqs) = start_mock(script);
    std::fs::write(home.path().join("settings.json"), "{}").unwrap(); // D-273：指定的檔案必須存在
    let out = Command::new(BIN)
        .args(["--print", prompt])
        .args(extra)
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_SETTINGS_FILE", home.path().join("settings.json"))
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_MANAGED_SETTINGS_FILE")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");
    let requests = reqs.lock().unwrap().clone();
    Run { out, requests, work }
}

/// 第一個 request 送給模型的工具名稱。
fn tool_names(r: &Run) -> Vec<String> {
    let body: serde_json::Value = serde_json::from_str(r.requests.first().expect("no model request")).unwrap();
    body["tools"]
        .as_array()
        .map(|a| a.iter().filter_map(|t| t["name"].as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn stderr(r: &Run) -> String {
    String::from_utf8_lossy(&r.out.stderr).into_owned()
}

fn stdout(r: &Run) -> String {
    String::from_utf8_lossy(&r.out.stdout).into_owned()
}

/// AC-013-01：允許清單的 Bash 免提示執行（`--print` 預設拒絕未命中規則的呼叫）；Edit 開放給模型。
#[test]
fn ac_013_01_allowed_tools_runs_listed_tools() {
    let r = run("go", &["--allowed-tools", "Bash,Edit"], vec![bash("touch allowed.txt"), text("FINAL")]);
    assert!(r.out.status.success(), "stderr: {}", stderr(&r));
    assert!(r.work.path().join("allowed.txt").exists(), "Bash should run; stderr: {}", stderr(&r));
    let names = tool_names(&r);
    assert!(names.iter().any(|n| n == "bash") && names.iter().any(|n| n == "edit"), "{names:?}");
    assert!(stdout(&r).contains("FINAL"));
}

/// 對照組：未列入允許清單時，`--print` 拒絕 Bash（證明 AC-01 的放行來自 --allowed-tools）。
#[test]
fn ac_013_01_without_allowlist_bash_is_denied() {
    let r = run("go", &[], vec![bash("touch denied.txt"), text("FINAL")]);
    assert!(r.out.status.success(), "stderr: {}", stderr(&r));
    assert!(!r.work.path().join("denied.txt").exists());
}

/// AC-013-02：`--disallowed-tools Bash` 使 Bash 不出現在模型工具清單，其他工具照常。
#[test]
fn ac_013_02_disallowed_tools_removes_bash() {
    let r = run("go", &["--disallowed-tools", "Bash"], vec![text("FINAL")]);
    assert!(r.out.status.success(), "stderr: {}", stderr(&r));
    let names = tool_names(&r);
    assert!(!names.iter().any(|n| n == "bash"), "{names:?}");
    assert!(!names.is_empty(), "other tools stay available");
}

/// AC-013-03：`Bash(git *)` 只放行 git 開頭的命令；其他 Bash 命令仍被拒。
#[test]
fn ac_013_03_pattern_allows_only_matching_bash() {
    let r = run("go", &["--allowed-tools", "Bash(git *)"], vec![bash("touch other.txt"), text("FINAL")]);
    assert!(r.out.status.success(), "stderr: {}", stderr(&r));
    assert!(!r.work.path().join("other.txt").exists(), "non-git Bash must be denied");
}

/// AC-013-03（Claude Code 語意）：deny 優先於 allow，`--disallowed-tools Bash` 使 Bash 整個移除。
#[test]
fn ac_013_03_deny_wins_over_allow_pattern() {
    let r = run("go", &["--allowed-tools", "Bash(git *)", "--disallowed-tools", "Bash"], vec![text("FINAL")]);
    assert!(r.out.status.success(), "stderr: {}", stderr(&r));
    assert!(!tool_names(&r).iter().any(|n| n == "bash"));
}

/// AC-013-04：未知工具名 stderr 警告，程式繼續執行並完成。
#[test]
fn ac_013_04_invalid_tool_warns_and_continues() {
    let r = run("go", &["--allowed-tools", "InvalidTool"], vec![text("FINAL")]);
    assert!(r.out.status.success(), "stderr: {}", stderr(&r));
    assert!(stderr(&r).contains("warning: --allowed-tools: ignoring 'InvalidTool'"), "{}", stderr(&r));
    assert!(stdout(&r).contains("FINAL"));
}

/// AC-013-05：互動模式 `/permissions` 列出目前的允許／拒絕清單，不送模型（`-p` 下 `/permissions` 已改為 `Unavailable`，REQ-296 第 2 批）。
#[test]
fn ac_013_05_permissions_lists_current_rules() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![]);
    let mut term = Term::start(
        &sb,
        port,
        (120, 60),
        &["--allowed-tools", "Bash(git *) Edit", "--disallowedTools", "Write"],
    );
    term.send("/permissions\r");
    term.wait("權限清單", |s| {
        s.lines().iter().any(|l| l.contains("工具允許清單（--allowed-tools／allowedTools）：Bash(git *), Edit"))
            && s.lines().iter().any(|l| l.contains("工具拒絕清單（--disallowed-tools／disallowedTools）：Write"))
    });
    assert_eq!(stub.received(), 0, "/permissions must not call the model");
}

/// settings 的 `disallowedTools` 也在工具執行路徑生效。
#[test]
fn settings_disallowed_tools_takes_effect() {
    let home = tempfile::tempdir().unwrap();
    let settings = home.path().join("s.json");
    std::fs::write(&settings, r#"{"disallowedTools":["Bash"]}"#).unwrap();
    let (port, reqs) = start_mock(vec![text("FINAL")]);
    let out = Command::new(BIN)
        .args(["--print", "go"])
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_SETTINGS_FILE", &settings)
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_MANAGED_SETTINGS_FILE")
        .current_dir(home.path())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let r = Run { out, requests: reqs.lock().unwrap().clone(), work: home };
    assert!(!tool_names(&r).iter().any(|n| n == "bash"), "{:?}", tool_names(&r));
}

/// `--help` 列出兩個旗標。
#[test]
fn help_lists_flags() {
    let out = Command::new(BIN).arg("--help").output().unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("--allowed-tools") && s.contains("--disallowed-tools"), "{s}");
}
