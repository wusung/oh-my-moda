//! D-446：`--dangerously-skip-permissions` 等同 `--permission-mode bypassPermissions`。
//!
//! 127.0.0.1 stub Anthropic Messages API；HOME 與 cwd 皆為 tempdir，不碰真實憑證。
//! 模式與 d057_print_permission_mode 相同：第一個非分類器回合傳回 `write` 工具呼叫，
//! 斷言檔案是否被寫入，以觀察旗標是否真的放行工具。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const CLASSIFIER_MARK: &str = "You are a permission classifier";

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn read_request(stream: &mut std::net::TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        match stream.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
        let Some(pos) = find(&buf, b"\r\n\r\n") else { continue };
        let headers = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let cl = headers
            .lines()
            .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok()))
            .unwrap_or(0);
        if buf.len() >= pos + 4 + cl {
            return String::from_utf8_lossy(&buf[pos + 4..pos + 4 + cl]).to_string();
        }
    }
    String::new()
}

fn sse(events: Vec<serde_json::Value>) -> String {
    events
        .into_iter()
        .map(|ev| format!("event: {}\ndata: {}\n\n", ev["type"].as_str().unwrap_or("message"), ev))
        .collect()
}

fn turn(content: serde_json::Value, stop: &str) -> (String, String) {
    let mut events = vec![serde_json::json!({"type":"message_start","message":{"id":"msg_mock","type":"message","role":"assistant","model":"mock-model","content":[],"stop_reason":null,"usage":{"input_tokens":5,"output_tokens":1}}})];
    for (i, block) in content.as_array().unwrap().iter().enumerate() {
        if block["type"] == "text" {
            events.push(serde_json::json!({"type":"content_block_start","index":i,"content_block":{"type":"text","text":""}}));
            events.push(serde_json::json!({"type":"content_block_delta","index":i,"delta":{"type":"text_delta","text":block["text"]}}));
        } else {
            events.push(serde_json::json!({"type":"content_block_start","index":i,"content_block":{"type":"tool_use","id":block["id"],"name":block["name"],"input":{}}}));
            events.push(serde_json::json!({"type":"content_block_delta","index":i,"delta":{"type":"input_json_delta","partial_json":block["input"].to_string()}}));
        }
        events.push(serde_json::json!({"type":"content_block_stop","index":i}));
    }
    events.push(serde_json::json!({"type":"message_delta","delta":{"stop_reason":stop,"stop_sequence":null},"usage":{"output_tokens":3}}));
    events.push(serde_json::json!({"type":"message_stop"}));
    let json = serde_json::json!({"id":"msg_mock","type":"message","role":"assistant","model":"mock-model","content":content,"stop_reason":stop,"stop_sequence":null,"usage":{"input_tokens":5,"output_tokens":3}});
    (sse(events), json.to_string())
}

fn start_stub(target: &Path) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    let write_call = serde_json::json!([{"type":"tool_use","id":"toolu_d446","name":"write","input":{"path":target.to_string_lossy(),"content":"d446"}}]);
    std::thread::spawn(move || {
        let mut main_turns = 0usize;
        for stream in listener.incoming().take(32) {
            let Ok(mut stream) = stream else { break };
            let mut head = [0u8; 4];
            if matches!(stream.peek(&mut head), Ok(4)) && &head == b"GET " {
                let _ = read_request(&mut stream);
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                continue;
            }
            let body = read_request(&mut stream);
            let (sse_body, json_body) = if body.contains(CLASSIFIER_MARK) {
                turn(serde_json::json!([{"type":"text","text":"allow"}]), "end_turn")
            } else {
                main_turns += 1;
                if main_turns == 1 {
                    turn(write_call.clone(), "tool_use")
                } else {
                    turn(serde_json::json!([{"type":"text","text":"done"}]), "end_turn")
                }
            };
            let streaming = body.contains("\"stream\":true") || body.contains("\"stream\": true");
            reqs.lock().unwrap().push(body);
            let (ctype, out) = if streaming { ("text/event-stream", sse_body) } else { ("application/json", json_body) };
            let resp = format!("HTTP/1.1 200 OK\r\ncontent-type: {ctype}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}", out.len());
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (port, requests)
}

/// `-p "write the file"`，攜帶 `extra` 旗標；`settings` 給值時寫入 `$HOME/.ommd/settings.json`。
/// 回傳 (exit code, stderr, 檔案是否被寫入, 目標檔案路徑)。
fn run_print_with_settings(settings: Option<&str>, extra: &[&str]) -> (i32, String, bool, PathBuf) {
    let home = tempfile::Builder::new().prefix("ommd-d446-home-").tempdir().unwrap();
    let memory = tempfile::Builder::new().prefix("ommd-d446-mem-").tempdir().unwrap();
    let proj = tempfile::Builder::new().prefix("ommd-d446-proj-").tempdir().unwrap();
    let proj_path: PathBuf = proj.path().canonicalize().unwrap();
    let target = proj_path.join("out.txt");
    if let Some(s) = settings {
        std::fs::create_dir_all(home.path().join(".ommd")).unwrap();
        std::fs::write(home.path().join(".ommd/settings.json"), s).unwrap();
    }
    let (port, _reqs) = start_stub(&target);
    let out = Command::new(BIN)
        .current_dir(&proj_path)
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", memory.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_NONINTERACTIVE")
        .env_remove("CLAUDE_CODE_AUTO_MODE_MODEL")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .arg("-p")
        .arg("write the file")
        .args(extra)
        .output()
        .expect("spawn ommd");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stderr).to_string(),
        target.exists(),
        target,
    )
}

/// `-p "write the file"`，攜帶 `extra` 旗標；回傳 (exit code, stderr, 檔案是否被寫入)。
fn run_print(extra: &[&str]) -> (i32, String, bool) {
    let (code, stderr, written, _target) = run_print_with_settings(None, extra);
    (code, stderr, written)
}

#[test]
fn d446_flag_allows_write() {
    let (code, stderr, written) = run_print(&["--dangerously-skip-permissions"]);
    assert_eq!(code, 0, "flag 執行應成功；stderr: {stderr}");
    assert!(written, "旗標放行時 bash/write 工具應執行並寫入檔案；stderr: {stderr}");
}

#[test]
fn d446_no_flag_denies_write() {
    let (code, stderr, written) = run_print(&[]);
    assert_eq!(code, 0, "預設模式應成功但不寫入；stderr: {stderr}");
    assert!(!written, "不帶旗標時工具應被拒絕，不寫入檔案；stderr: {stderr}");
}

/// `disableBypassPermissionsMode: "disable"` 閘門開啟：旗標不得放行，且應有一行機讀警告。
/// 端點指向立即斷線的 127.0.0.1 埠；警告於啟動時印出，與模型連線無關（參照 sa173_gate_warning）。
fn run_with_bypass_gate(extra: &[&str]) -> String {
    let home = TempDir::new().unwrap();
    let proj = TempDir::new().unwrap();
    let root = proj.path().canonicalize().unwrap();
    let file = root.join(".claude/settings.json");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, r#"{"permissions":{"disableBypassPermissionsMode":"disable"}}"#).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .args(["--model", "m", "-p", "hi"])
        .args(extra)
        .current_dir(&root)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", home.path())
        .env("OMMD_MANAGED_SETTINGS_FILE", home.path().join("absent.json"))
        .env("ANTHROPIC_BASE_URL", "http://127.0.0.1:9")
        .env("ANTHROPIC_AUTH_TOKEN", "fake")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stderr).to_string()
}

#[test]
fn d446_flag_with_bypass_gate_denied_and_warns() {
    let stderr = run_with_bypass_gate(&["--dangerously-skip-permissions"]);
    assert!(
        stderr.contains("permission-mode-gate")
            && stderr.contains("requested=BypassPermissions")
            && stderr.contains("fallback=Manual"),
        "閘門開啟時旗標不得放行，且應印出機讀警告；stderr: {stderr}"
    );
}

#[test]
fn d446_flag_overrides_permission_mode() {
    let stderr = run_with_bypass_gate(&["--dangerously-skip-permissions", "--permission-mode", "plan"]);
    assert!(
        stderr.contains("--dangerously-skip-permissions") && stderr.contains("bypassPermissions"),
        "同時給 --permission-mode 時以旗標為準，並應於 stderr 印一行說明；stderr: {stderr}"
    );
}

/// 旗標不得繞過 deny 規則：帶旗標且設定有 deny 規則時 write 命令不得執行；
/// 只拿掉 deny 規則的對照組，同樣的旗標應放行。
#[test]
fn d446_flag_keeps_deny_rules() {
    let (code, stderr, written, _target) = run_print_with_settings(
        Some(r#"{"permissions": {"deny": ["Write"]}}"#),
        &["--dangerously-skip-permissions"],
    );
    assert_eq!(code, 0, "deny 規則生效時程序仍應正常結束；stderr: {stderr}");
    assert!(
        !written,
        "旗標不得繞過 deny 規則：write 命令不得建立檔案；stderr: {stderr}"
    );

    // 對照組：相同旗標，不設 deny 規則 → 放行並寫入檔案
    let (code, stderr, written, _target) =
        run_print_with_settings(Some(r#"{"permissions": {}}"#), &["--dangerously-skip-permissions"]);
    assert_eq!(code, 0, "沒有 deny 規則時旗標應放行並正常結束；stderr: {stderr}");
    assert!(
        written,
        "沒有 deny 規則時 bash/write 工具應執行並寫入檔案；stderr: {stderr}"
    );
}
