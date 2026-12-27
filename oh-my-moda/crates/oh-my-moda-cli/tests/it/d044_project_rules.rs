//! D-044 防護測試：撤回 PR #901（autoMode 規則進入分類器 prompt）後，
//! 分類器請求不得攜帶專案/使用者設定的 autoMode 規則字串。
//!
//! 接線存在時，分類器 prompt 會帶入 `environment`/`allow`/`soft_deny`/`hard_deny`
//! 的規則字串，因此本測試在撤回前會失敗（請求中含規則標記）；撤回後
//! 分類器請求中不得出現任何規則標記。沒收到分類器請求時測試必須失敗。
//!
//! 流量只送往 127.0.0.1 的本地 stub；HOME、記憶與工作目錄皆為 tempdir。
//! 不讀不印任何真實憑證。

#![cfg(unix)]

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

/// 四個 autoMode 分類各自的標記字串；撤回後不得出現在分類器請求中。
const MARKERS: [&str; 4] = [
    "D044_ENV_RULE",
    "D044_ALLOW_RULE",
    "D044_SOFT_DENY_RULE",
    "D044_HARD_DENY_RULE",
];

const MODEL: &str = "d044-mock";

/// 讀一個 HTTP POST 請求的 JSON body；GET /v1.models 回 None。
fn read_body(stream: &mut TcpStream) -> Option<Value> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let is_get = line.starts_with("GET ");
    let mut len = 0usize;
    loop {
        line.clear();
        if reader.read_line(&mut line).ok()? == 0 || line == "\r\n" {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            len = v.trim().parse().ok()?;
        }
    }
    let mut body = vec![0; len];
    reader.read_exact(&mut body).ok()?;
    if is_get {
        None
    } else {
        serde_json::from_slice(&body).ok()
    }
}

fn is_classifier(body: &Value) -> bool {
    body.to_string().contains("permission classifier")
}

/// 啟動 stub 端點，記錄所有 POST body。
/// 分類器請求回 `allow`；其餘主模型請求回 `bash` 執行 `command`，收到工具結果後回 done。
fn start_mock(command: &str) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let value = seen.clone();
    let cmd = command.to_string();
    std::thread::spawn(move || {
        loop {
            let Ok((mut stream, _)) = listener.accept() else { break };
            match read_body(&mut stream) {
                Some(req) => {
                    let body = if is_classifier(&req) {
                        json!({"type":"text","text":"allow"})
                    } else if req.to_string().contains("tool_result") {
                        json!({"type":"text","text":"done"})
                    } else {
                        json!({"type":"tool_use","id":"toolu_1","name":"bash","input":{"command":cmd}})
                    };
                    let usage = json!({"input_tokens":1,"output_tokens":1});
                    let msg = json!({"id":"m","type":"message","role":"assistant","model":"mock","content":[body],"stop_reason":"end_turn","usage":usage});
                    let payload = msg.to_string();
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                        payload.len(),
                        payload
                    );
                    value.lock().unwrap().push(req);
                }
                None => {
                    let body = json!({"data":[{"id":MODEL}]}).to_string();
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                }
            }
        }
    });
    (port, seen)
}

/// 寫 autoMode 設定：四個分類各含一個標記字串。
fn write_auto_mode(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let settings = json!({
        "autoMode": {
            "environment": [format!("{0} trusted workspace", MARKERS[0])],
            "allow": [format!("{0} allow bash", MARKERS[1])],
            "soft_deny": [format!("{0} deny destructive", MARKERS[2])],
            "hard_deny": [format!("{0} deny push", MARKERS[3])],
        }
    });
    std::fs::write(path, settings.to_string()).unwrap();
}

/// 跑一次 `-p --permission-mode auto`；回傳所有分類器請求的 body。
fn run_auto_mode(location: &str, trust: bool) -> Vec<Value> {
    let (home, memory, work) = (
        tempfile::tempdir().unwrap(),
        tempfile::tempdir().unwrap(),
        tempfile::tempdir().unwrap(),
    );
    let marker = work.path().join("d044-marker.txt");
    let (port, seen) = start_mock(&format!("touch {}", marker.display()));
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    for (key, _) in std::env::vars() {
        if ["OMMD_", "OMD_", "MODA_", "ANTHROPIC_", "CLAUDE_CODE_"]
            .iter()
            .any(|p| key.starts_with(p))
        {
            cmd.env_remove(key);
        }
    }
    match location {
        "user" => write_auto_mode(&home.path().join(".ommd/settings.json")),
        "project" => {
            write_auto_mode(&work.path().join(".claude/settings.json"));
            write_auto_mode(&work.path().join(".claude/settings.local.json"));
        }
        "custom" => {
            let path = home.path().join("d044.json");
            write_auto_mode(&path);
            cmd.arg("--settings").arg(path);
        }
        _ => panic!("unknown location {location}"),
    }
    if trust {
        cmd.env("OMMD_TRUST_WORKSPACE", "1");
    }
    let out = cmd
        .args(["--permission-mode", "auto", "--model", MODEL, "-p", "run the tool"])
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", memory.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "d044-fake-token")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("run ommd");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "ommd 失敗 location={location} trust={trust}: stderr={stderr}"
    );
    assert!(
        marker.exists(),
        "允許的動作必須執行 location={location} trust={trust}: stderr={stderr}"
    );
    let seen = seen.lock().unwrap();
    seen.iter().filter(|b| is_classifier(b)).cloned().collect()
}

fn assert_no_markers(classifiers: &[Value], location: &str, trust: bool) {
    assert!(
        !classifiers.is_empty(),
        "必須收到分類器請求 location={location} trust={trust}"
    );
    let text: String = classifiers.iter().map(|b| b.to_string()).collect();
    for marker in MARKERS {
        assert!(
            !text.contains(marker),
            "分類器請求不得攜帶 autoMode 規則標記 {marker} location={location} trust={trust}"
        );
    }
}

#[test]
fn user_settings_does_not_leak_auto_mode_rules_untrusted() {
    let cls = run_auto_mode("user", false);
    assert_no_markers(&cls, "user", false);
}

#[test]
fn project_settings_does_not_leak_auto_mode_rules_untrusted() {
    let cls = run_auto_mode("project", false);
    assert_no_markers(&cls, "project", false);
}

#[test]
fn custom_settings_does_not_leak_auto_mode_rules_untrusted() {
    let cls = run_auto_mode("custom", false);
    assert_no_markers(&cls, "custom", false);
}

#[test]
fn project_settings_does_not_leak_auto_mode_rules_trusted() {
    let cls = run_auto_mode("project", true);
    assert_no_markers(&cls, "project", true);
}
