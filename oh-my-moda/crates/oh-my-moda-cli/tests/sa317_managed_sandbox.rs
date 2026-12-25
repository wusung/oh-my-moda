//! SA-317 / FR-073-09（managed 的 `sandbox` 逐鍵合併）：端到端（`--print`，Bash 工具）。
//!
//! 缺陷情境（修正前）：managed 寫了 `sandbox` 的任一鍵，使用者層整段 `sandbox`（含 `denyRead`）消失，
//! 密檔讀得到。驗證方式：模型要求 `cat` 被禁讀的檔案，第二個請求的 tool_result 含密文即代表讀成功。
//! 沒有 bwrap 的環境明確略過並印出原因（L6），不假裝通過。一律隔離 HOME 與 127.0.0.1 mock。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const SECRET: &str = "TOPSECRET-SA317";

fn bwrap_available() -> bool {
    Command::new("bwrap").arg("--version").output().is_ok_and(|o| o.status.success())
}

/// 依序回覆 `responses`，記錄每個 POST body；GET（模型上限查詢）回 404。
fn start_mock(responses: Vec<String>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let reqs = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&reqs);
    std::thread::spawn(move || {
        let mut idx = 0usize;
        for stream in listener.incoming().take(12) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            while let Ok(n) = stream.read(&mut tmp) {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
                    let cl = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok()))
                        .unwrap_or(0);
                    if buf.len() >= pos + 4 + cl {
                        break;
                    }
                }
            }
            if buf.starts_with(b"GET ") {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                continue;
            }
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                sink.lock().unwrap().push(String::from_utf8_lossy(&buf[pos + 4..]).to_string());
            }
            let body = responses.get(idx).cloned().unwrap_or_else(|| msg(serde_json::json!([{"type":"text","text":"(exhausted)"}]), "end_turn"));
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

/// 使用者層固定為 `enabled: true` 與 `denyRead: [密檔]`；`managed` 為 managed 層內容。
/// 執行一次 `cat <密檔>`（經 Bash 工具），回傳模型是否拿到密文。
fn secret_readable_with_deny(managed: serde_json::Value) -> bool {
    secret_readable(true, managed)
}

/// `deny` 為 false 時使用者層不設任何限制（對照組）；為 true 時等同 [`secret_readable_with_deny`]。
fn secret_readable(deny: bool, managed: serde_json::Value) -> bool {
    let home = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let secret_path = home.path().join("secret.txt");
    std::fs::write(&secret_path, SECRET).unwrap();
    let deny_read = if deny { vec![secret_path.display().to_string()] } else { Vec::new() };
    let user = serde_json::json!({"sandbox": {"enabled": deny, "filesystem": {"denyRead": deny_read}}});
    std::fs::create_dir_all(home.path().join(".ommd")).unwrap();
    std::fs::write(home.path().join(".ommd").join("settings.json"), user.to_string()).unwrap();
    let managed_path = home.path().join("managed.json");
    std::fs::write(&managed_path, managed.to_string()).unwrap();
    let cmd = format!("cat {}", secret_path.display());
    let script = vec![
        msg(serde_json::json!([{"type":"tool_use","id":"toolu_1","name":"bash","input":{"command":cmd}}]), "tool_use"),
        msg(serde_json::json!([{"type":"text","text":"FINAL"}]), "end_turn"),
    ];
    let (port, reqs) = start_mock(script);
    let out = Command::new(BIN)
        .args(["--print", "go", "--allowed-tools", "Bash"])
        .env("HOME", home.path())
        // D-287：登記根目錄固定在本 tempdir，不觸碰真實家目錄（僅測試建置生效）。
        .env("OMMD_TEST_REGISTRY_ROOT", home.path().join("registry"))
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_TMPDIR", home.path().join("tmp"))
        .env("OMMD_MANAGED_SETTINGS_FILE", &managed_path)
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");
    let bodies = reqs.lock().unwrap().clone();
    let second = bodies.get(1).cloned().unwrap_or_default();
    let readable = second.contains(SECRET);
    if !readable && bodies.len() < 2 {
        panic!("模型請求不足 2 次；stderr: {}", String::from_utf8_lossy(&out.stderr));
    }
    readable
}

/// 對照組：沒有任何限制時，模型必須拿到密文；否則上面的「讀不到」結論不可信（harness 未執行 cat）。
#[test]
fn control_without_restrictions_reads_secret() {
    if !bwrap_available() {
        eprintln!("SKIP sa317_managed_sandbox: 找不到 bwrap（L6），沙箱相關測試未執行");
        return;
    }
    assert!(secret_readable(false, serde_json::json!({})));
}

/// L1 缺陷情境 1：managed 寫 `enabled: true`，使用者的 `denyRead` 仍須生效。
#[test]
fn managed_enabled_keeps_user_deny_read() {
    if !bwrap_available() {
        eprintln!("SKIP sa317_managed_sandbox: 找不到 bwrap（L6），沙箱相關測試未執行");
        return;
    }
    assert!(!secret_readable_with_deny(serde_json::json!({"sandbox": {"enabled": true}})));
}

/// L1 缺陷情境 2：managed 只寫 `allowUnsandboxedCommands: false`，沙箱與使用者的 `denyRead` 不得消失。
#[test]
fn managed_allow_unsandboxed_false_keeps_sandbox_and_deny_read() {
    if !bwrap_available() {
        eprintln!("SKIP sa317_managed_sandbox: 找不到 bwrap（L6），沙箱相關測試未執行");
        return;
    }
    assert!(!secret_readable_with_deny(serde_json::json!({"sandbox": {"allowUnsandboxedCommands": false}})));
}

/// L1 缺陷情境 3：managed 只寫 `filesystem.denyRead: []`，空陣列不得清除使用者的 `denyRead`。
#[test]
fn managed_empty_deny_read_keeps_user_deny_read() {
    if !bwrap_available() {
        eprintln!("SKIP sa317_managed_sandbox: 找不到 bwrap（L6），沙箱相關測試未執行");
        return;
    }
    assert!(!secret_readable_with_deny(serde_json::json!({"sandbox": {"filesystem": {"denyRead": []}}})));
}
