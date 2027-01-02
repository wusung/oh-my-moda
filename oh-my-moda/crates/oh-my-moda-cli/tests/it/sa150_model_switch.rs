//! SA-150：PreModelSwitch／PostModelSwitch hook 事件已從 UNSUPPORTED 移到 SUPPORTED，
//! 且可在 CLI 設定中註冊與執行（事件本身；/model 與 set_model 觸發點由本 PR 補齊）。
//!
//! 整合測試以實際 `/model` 驗證：阻擋 → 下一個請求仍是舊模型；放行 → 新模型。
use oh_my_moda_config::settings::hook_events::{is_supported, SUPPORTED};
use oh_my_moda_hooks::Hooks;
use oh_my_moda_config::settings::{HookCommand, HookMatcher, Settings};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::net::TcpStream;
use std::path::Path;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const MODELS_BODY: &str = r#"{"data":[{"id":"probe-env-model"},{"id":"x"}]}"#;
const DEADLINE: Duration = Duration::from_secs(20);

/// Stub：POST /v1/messages 記錄 body 的 `model` 並回 end_turn；
/// GET /v1/models 回 [`MODELS_BODY`]；其他請求回 404。
fn start_stub() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().expect("local addr").port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen_clone = Arc::clone(&seen);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(32) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 8192];
            let mut headers_end = None;
            let mut content_length = 0usize;
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if headers_end.is_none() {
                            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                                let head = String::from_utf8_lossy(&buf[..pos]);
                                content_length = head
                                    .lines()
                                    .find_map(|l| {
                                        let lower = l.to_ascii_lowercase();
                                        lower
                                            .strip_prefix("content-length:")
                                            .map(|s| s.trim().to_string())
                                    })
                                    .and_then(|v| v.parse::<usize>().ok())
                                    .unwrap_or(0);
                                headers_end = Some(pos);
                                if buf.len() >= pos + 4 + content_length {
                                    break;
                                }
                            }
                        } else if buf.len() >= headers_end.unwrap() + 4 + content_length {
                            break;
                        }
                    }
                }
            }
            let headers_end = headers_end.unwrap_or(buf.len());
            let head = String::from_utf8_lossy(&buf[..headers_end]);
            let request_line = head.lines().next().unwrap_or("").to_string();
            let body_start = headers_end + 4;
            let body_end = (body_start + content_length).min(buf.len());
            let body_bytes = &buf[body_start..body_end];
            let (status, body) = if request_line.starts_with("POST") && request_line.contains("/v1/messages") {
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(body_bytes) {
                    if let Some(m) = v["model"].as_str() {
                        seen_clone.lock().unwrap().push(m.to_string());
                    }
                }
                (
                    "200 OK",
                    r#"{"id":"msg_stub","type":"message","role":"assistant","model":"stub","content":[{"type":"text","text":"pong"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#,
                )
            } else if request_line.starts_with("GET") && request_line.contains("/v1/models") {
                ("200 OK", MODELS_BODY)
            } else {
                ("404 Not Found", r#"{"error":"not found"}"#)
            };
            let resp = format!(
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    (port, seen)
}

/// 以互動模式送 `stdin_body`（例如 `/model x\nping\n`）；回傳 stdout/stderr 與 stub 收到的 model。
/// `hook_output` 是 hook 腳本印到 stdout 的 JSON 決策字串；`capture` 給 Some 時，兩個事件的
/// hook 都會把收到的 stdin JSON 追記到該檔。
fn run_interactive_raw(stdin_body: &str, hook_output: &str, capture: Option<&Path>) -> (String, String, Vec<String>) {
    let home = TempDir::with_prefix("ommd-sa150-home-").expect("home");
    let sessions = TempDir::with_prefix("ommd-sa150-sessions-").expect("sessions");
    let dir = home.path().join(".ommd");
    std::fs::create_dir_all(&dir).expect("mkdir .ommd");

    // 把 hook 腳本寫入 bin 並設執行權限。
    let bin = home.path().join("bin");
    std::fs::create_dir_all(&bin).expect("mkdir bin");
    let hook_path = bin.join("hook.sh");
    let hook_script = match capture {
        Some(c) => format!(
            "#!/bin/sh\ncat >> '{}'\necho >> '{}'\nprintf '%s' '{hook_output}'\nexit 0\n",
            c.display(),
            c.display()
        ),
        None => format!("#!/bin/sh\nprintf '%s' '{hook_output}'\nexit 0\n"),
    };
    std::fs::write(&hook_path, &hook_script).expect("write hook");
    std::fs::set_permissions(&hook_path, std::fs::Permissions::from_mode(0o755)).expect("chmod hook");

    let settings_json = format!(
        r#"{{
            "model": "probe-env-model",
            "hooks": {{
                "PreModelSwitch": [
                    {{
                        "matcher": "*",
                        "hooks": [
                            {{
                                "type": "command",
                                "command": "{}"
                            }}
                        ]
                    }}
                ],
                "PostModelSwitch": [
                    {{
                        "matcher": "*",
                        "hooks": [
                            {{
                                "type": "command",
                                "command": "{}"
                            }}
                        ]
                    }}
                ]
            }}
        }}"#,
        hook_path.display(),
        hook_path.display()
    );
    std::fs::write(dir.join("settings.json"), &settings_json).expect("write settings");

    let (port, seen) = start_stub();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.args(["--interactive", "--prompt-suggestions", "false"])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_MEMORY_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMD_SETTINGS_FILE")
        .env_remove("ANTHROPIC_MODEL")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_API_KEY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn ommd");
    {
        let mut stdin = child.stdin.take().expect("stdin");
        stdin.write_all(stdin_body.as_bytes()).expect("write stdin");
    }
    let start = Instant::now();
    let exit_code = loop {
        if let Some(status) = child.try_wait().expect("try_wait") {
            break status.code();
        }
        if start.elapsed() > DEADLINE {
            let _ = child.kill();
            let _ = child.wait();
            panic!("ommd 未在 {DEADLINE:?} 內結束");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut stdout = String::new();
    let mut stderr = String::new();
    child.stdout.take().unwrap().read_to_string(&mut stdout).unwrap();
    child.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
    let models = seen.lock().unwrap().clone();
    eprintln!("=== exit_code={exit_code:?} ===");
    eprintln!("=== stdout ===\n{stdout}");
    eprintln!("=== stderr ===\n{stderr}");
    eprintln!("=== models ===\n{models:?}");
    (stdout, stderr, models)
}

fn run_interactive(hook_output: &str, target: &str) -> (String, String, Vec<String>) {
    run_interactive_raw(&format!("/model {target}\nping\n"), hook_output, None)
}

#[test]
fn sa150_model_switch_events_are_supported() {
    assert!(is_supported("PreModelSwitch"), "PreModelSwitch 應為支援事件");
    assert!(is_supported("PostModelSwitch"), "PostModelSwitch 應為支援事件");

    let names: Vec<&str> = SUPPORTED.iter().map(|(n, _)| *n).collect();
    assert!(names.contains(&"PreModelSwitch"), "SUPPORTED 應含 PreModelSwitch：{names:?}");
    assert!(names.contains(&"PostModelSwitch"), "SUPPORTED 應含 PostModelSwitch：{names:?}");
}

#[test]
fn sa150_model_switch_hooks_can_be_registered() {
    let mut settings = Settings::default();
    let hook: HookCommand = serde_json::from_value(json!({"type": "command", "command": "echo x"})).unwrap();
    settings.hooks.hooks.insert(
        "PreModelSwitch".to_string(),
        vec![HookMatcher { matcher: "*".into(), hooks: vec![hook.clone()], ..Default::default() }],
    );
    settings.hooks.hooks.insert(
        "PostModelSwitch".to_string(),
        vec![HookMatcher { matcher: "*".into(), hooks: vec![hook], ..Default::default() }],
    );
    let hooks = Hooks::new(settings);
    assert!(hooks.has_pre_model_switch("claude-sonnet-5-6"), "PreModelSwitch 應匹配 to_model");
    assert!(hooks.has_post_model_switch("claude-sonnet-5-6"), "PostModelSwitch 應匹配 to_model");
    assert!(hooks.has_pre_model_switch("any-model"), "matcher * 應匹配任意 to_model");
    assert!(hooks.has_post_model_switch("any-model"), "matcher * 應匹配任意 to_model");
}

/// 極簡驗證：僅送 ping\n，確認 ommd 互動模式能啟動並產生輸出。
#[test]
fn sa150_smoke_ping() {
    let home = TempDir::with_prefix("ommd-sa150-smoke-").expect("home");
    let sessions = TempDir::with_prefix("ommd-sa150-smoke-sessions-").expect("sessions");
    let (port, _seen) = start_stub();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.args(["--interactive", "--prompt-suggestions", "false"])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_MEMORY_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_MODEL")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMD_SETTINGS_FILE")
        .env_remove("ANTHROPIC_MODEL")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_API_KEY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn ommd");
    {
        let mut stdin = child.stdin.take().expect("stdin");
        stdin.write_all(b"ping\n").expect("write stdin");
    }
    let start = Instant::now();
    let exit_code = loop {
        if let Some(status) = child.try_wait().expect("try_wait") {
            break status.code();
        }
        if start.elapsed() > DEADLINE {
            let _ = child.kill();
            let _ = child.wait();
            panic!("ommd 未在 {DEADLINE:?} 內結束");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut stdout = String::new();
    let mut stderr = String::new();
    child.stdout.take().unwrap().read_to_string(&mut stdout).unwrap();
    child.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
    eprintln!("=== smoke exit_code={exit_code:?} ===");
    eprintln!("=== smoke stdout ===\n{stdout}");
    eprintln!("=== smoke stderr ===\n{stderr}");
    assert!(exit_code == Some(0), "ommd 應正常結束，實際 {exit_code:?}");
    assert!(!stdout.is_empty(), "stdout 應有輸出，實際空");
}

#[test]
fn sa150_model_block_keeps_old_model() {
    // PreModelSwitch 回 block → 不切換，下一個請求仍是舊模型 probe-env-model。
    let (stdout, stderr, models) = run_interactive("{\"decision\":\"block\",\"reason\":\"blocked by test\"}", "x");

    eprintln!("=== block test stdout ===\n{stdout}\n=== stderr ===\n{stderr}\n=== models ===\n{models:?}");

    assert!(
        !models.is_empty() && models.iter().all(|m| m == "probe-env-model"),
        "PreModelSwitch block 時下一個請求仍應用舊模型，實際 {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        models
    );
}

#[test]
fn sa150_model_allow_switches_model() {
    // PreModelSwitch 回 approve → 切換，下一個請求用新模型 x。
    let (stdout, stderr, models) = run_interactive("{\"decision\":\"approve\"}", "x");

    eprintln!("=== allow test stdout ===\n{stdout}\n=== stderr ===\n{stderr}\n=== models ===\n{models:?}");

    assert!(
        !models.is_empty() && models.iter().all(|m| m == "x"),
        "PreModelSwitch approve 時下一個請求應用新模型 x，實際 {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        models
    );
}

#[test]
fn sa150_model_ask_no_keeps_old_model() {
    // PreModelSwitch 回 ask，使用者答 n → 不切換；n 不被當成下一個提示（ping 仍用舊模型）。
    let (stdout, stderr, models) = run_interactive_raw(
        "/model x\nn\nping\n",
        "{\"hookSpecificOutput\":{\"permissionDecision\":\"ask\",\"permissionDecisionReason\":\"confirm?\"}}",
        None,
    );

    eprintln!("=== ask-no stdout ===\n{stdout}\n=== stderr ===\n{stderr}\n=== models ===\n{models:?}");

    assert_eq!(
        models,
        vec!["probe-env-model"],
        "ask 答 n 時下一個請求仍是舊模型，實際 {models:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
    );
}

#[test]
fn sa150_model_ask_yes_switches_model() {
    // PreModelSwitch 回 ask，使用者答 y → 切換；y 不被當成下一個提示。
    let (stdout, stderr, models) = run_interactive_raw(
        "/model x\ny\nping\n",
        "{\"hookSpecificOutput\":{\"permissionDecision\":\"ask\",\"permissionDecisionReason\":\"confirm?\"}}",
        None,
    );

    eprintln!("=== ask-yes stdout ===\n{stdout}\n=== stderr ===\n{stderr}\n=== models ===\n{models:?}");

    assert_eq!(
        models,
        vec!["x"],
        "ask 答 y 時應切換到 x，實際 {models:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
    );
}

#[test]
fn sa150_pre_post_order_and_payload() {
    // AC-141-08：PreModelSwitch → 切換生效 → PostModelSwitch；兩次 payload session_id/cwd 非空。
    let dir = TempDir::new().unwrap();
    let capture = dir.path().join("hook-inputs.jsonl");
    let (stdout, stderr, models) = run_interactive_raw(
        "/model x\nping\n",
        "{\"decision\":\"approve\"}",
        Some(&capture),
    );

    let text = std::fs::read_to_string(&capture).unwrap_or_else(|e| panic!("讀取 hook 輸入捕獲檔失敗：{e}"));
    let events: Vec<serde_json::Value> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("hook 輸入須為 JSON"))
        .collect();
    let pre_idx = events
        .iter()
        .position(|e| e.get("hook_event_name").and_then(serde_json::Value::as_str) == Some("PreModelSwitch"))
        .expect("應收到 PreModelSwitch 輸入");
    let post_idx = events
        .iter()
        .position(|e| e.get("hook_event_name").and_then(serde_json::Value::as_str) == Some("PostModelSwitch"))
        .expect("應收到 PostModelSwitch 輸入");
    assert!(
        pre_idx < post_idx,
        "PreModelSwitch 應在切換生效前、PostModelSwitch 之前（AC-141-08），實際 {events:?}"
    );
    for e in &events {
        assert!(
            e.get("session_id").and_then(serde_json::Value::as_str).map(|s| !s.is_empty()).unwrap_or(false),
            "session_id 應非空：{e}"
        );
        assert!(
            e.get("cwd").and_then(serde_json::Value::as_str).map(|s| !s.is_empty()).unwrap_or(false),
            "cwd 應非空：{e}"
        );
    }

    eprintln!("=== pre-post stdout ===\n{stdout}\n=== stderr ===\n{stderr}\n=== models ===\n{models:?}");

    assert_eq!(
        models,
        vec!["x"],
        "Pre approve 後應切換到 x，實際 {models:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
    );
}

/// 與 `start_stub` 相同，並把每個 POST /v1/messages 的 body 文字記錄下來。
fn start_stub_with_bodies() -> (u16, Arc<Mutex<Vec<String>>>, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().expect("local addr").port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let seen_clone = Arc::clone(&seen);
    let bodies_clone = Arc::clone(&bodies);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(32) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 8192];
            let mut headers_end = None;
            let mut content_length = 0usize;
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if headers_end.is_none() {
                            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                                let head = String::from_utf8_lossy(&buf[..pos]);
                                content_length = head
                                    .lines()
                                    .find_map(|l| {
                                        let lower = l.to_ascii_lowercase();
                                        lower
                                            .strip_prefix("content-length:")
                                            .map(|s| s.trim().to_string())
                                    })
                                    .and_then(|v| v.parse::<usize>().ok())
                                    .unwrap_or(0);
                                headers_end = Some(pos);
                                if buf.len() >= pos + 4 + content_length {
                                    break;
                                }
                            }
                        } else if buf.len() >= headers_end.unwrap() + 4 + content_length {
                            break;
                        }
                    }
                }
            }
            let headers_end = headers_end.unwrap_or(buf.len());
            let head = String::from_utf8_lossy(&buf[..headers_end]);
            let request_line = head.lines().next().unwrap_or("").to_string();
            let body_start = headers_end + 4;
            let body_end = (body_start + content_length).min(buf.len());
            let body_bytes = &buf[body_start..body_end];
            let body_text = String::from_utf8_lossy(body_bytes).to_string();
            let (status, body) = if request_line.starts_with("POST") && request_line.contains("/v1/messages") {
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(body_bytes) {
                    if let Some(m) = v["model"].as_str() {
                        seen_clone.lock().unwrap().push(m.to_string());
                    }
                }
                bodies_clone.lock().unwrap().push(body_text);
                (
                    "200 OK",
                    r#"{"id":"msg_stub","type":"message","role":"assistant","model":"stub","content":[{"type":"text","text":"pong"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#,
                )
            } else if request_line.starts_with("GET") && request_line.contains("/v1/models") {
                ("200 OK", MODELS_BODY)
            } else {
                ("404 Not Found", r#"{"error":"not found"}"#)
            };
            let resp = format!(
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    (port, seen, bodies)
}

/// 與 `run_interactive_raw` 相同，並回傳 stub 收到的全部請求 body。
fn run_interactive_raw_bodies(stdin_body: &str, hook_output: &str) -> (String, String, Vec<String>, Vec<String>) {
    let home = TempDir::with_prefix("ommd-sa150-home-").expect("home");
    let sessions = TempDir::with_prefix("ommd-sa150-sessions-").expect("sessions");
    let dir = home.path().join(".ommd");
    std::fs::create_dir_all(&dir).expect("mkdir .ommd");

    let bin = home.path().join("bin");
    std::fs::create_dir_all(&bin).expect("mkdir bin");
    let hook_path = bin.join("hook.sh");
    let hook_script = format!("#!/bin/sh\nprintf '%s' '{hook_output}'\nexit 0\n");
    std::fs::write(&hook_path, &hook_script).expect("write hook");
    std::fs::set_permissions(
        &hook_path,
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("chmod hook");

    let settings_json = format!(
        r#"{{
            "model": "probe-env-model",
            "hooks": {{
                "PreModelSwitch": [
                    {{
                        "matcher": "*",
                        "hooks": [
                            {{
                                "type": "command",
                                "command": "{}"
                            }}
                        ]
                    }}
                ],
                "PostModelSwitch": [
                    {{
                        "matcher": "*",
                        "hooks": [
                            {{
                                "type": "command",
                                "command": "{}"
                            }}
                        ]
                    }}
                ]
            }}
        }}"#,
        hook_path.display(),
        hook_path.display()
    );
    std::fs::write(dir.join("settings.json"), &settings_json).expect("write settings");

    let (port, seen, bodies) = start_stub_with_bodies();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.args(["--interactive", "--prompt-suggestions", "false"])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_MEMORY_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_MODEL")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMD_SETTINGS_FILE")
        .env_remove("ANTHROPIC_MODEL")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_API_KEY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn ommd");
    {
        let mut stdin = child.stdin.take().expect("stdin");
        stdin.write_all(stdin_body.as_bytes()).expect("write stdin");
    }
    let start = Instant::now();
    let exit_code = loop {
        if let Some(status) = child.try_wait().expect("try_wait") {
            break status.code();
        }
        if start.elapsed() > DEADLINE {
            let _ = child.kill();
            let _ = child.wait();
            panic!("ommd 未在 {DEADLINE:?} 內結束");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut stdout = String::new();
    let mut stderr = String::new();
    child.stdout.take().unwrap().read_to_string(&mut stdout).unwrap();
    child.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
    let models = seen.lock().unwrap().clone();
    let bodies = bodies.lock().unwrap().clone();
    eprintln!("=== exit_code={exit_code:?} ===");
    eprintln!("=== stdout ===\n{stdout}");
    eprintln!("=== stderr ===\n{stderr}");
    eprintln!("=== models ===\n{models:?}");
    eprintln!("=== bodies ===\n{bodies:?}");
    (stdout, stderr, models, bodies)
}

#[test]
fn sa150_model_same_model_does_not_trigger_hook() {
    // 切到目前同一模型：不觸發 Pre/PostModelSwitch（REQ-141 實測節）。
    let dir = TempDir::new().unwrap();
    let capture = dir.path().join("hook-inputs.jsonl");
    let (stdout, stderr, models) = run_interactive_raw(
        "/model probe-env-model\nping\n",
        "{\"decision\":\"approve\"}",
        Some(&capture),
    );

    assert!(
        !capture.exists()
            || std::fs::read_to_string(&capture)
                .unwrap_or_default()
                .lines()
                .all(|l| !l.contains("hook_event_name")),
        "同一模型不應觸發任何 hook，實際捕獲：{:?}",
        std::fs::read_to_string(&capture).unwrap_or_default()
    );
    assert_eq!(
        models,
        vec!["probe-env-model"],
        "同一模型不切換，下一個請求仍用舊模型，實際 {models:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
    );
}

#[test]
fn sa150_model_post_additional_context_reaches_next_request() {
    // PostModelSwitch 的 additionalContext 進入下一個請求；systemMessage 印出。
    let (stdout, stderr, models, bodies) = run_interactive_raw_bodies(
        "/model x\nping\n",
        "{\"hookSpecificOutput\":{\"additionalContext\":\"POST-CTX\"},\"systemMessage\":\"POST-SYS\"}",
    );

    assert!(
        models == vec!["x"],
        "Post 後切換應生效，實際 {models:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
    );
    assert!(
        stdout.contains("PostModelSwitch:x says: POST-SYS"),
        "Post systemMessage 應印出，實際 stdout:\n{stdout}",
    );
    assert!(
        bodies.iter().any(|b| b.contains("POST-CTX")),
        "Post additionalContext 應出現在下一個請求，實際 bodies {bodies:?}",
    );
}

#[test]
fn sa150_model_agent_hook_blocks_switch() {
    // 代理定義的 PreModelSwitch deny 與設定檔 hook 共用同一執行端（SA-392）：deny 勝出，
    // 經 /model 的切換不生效，原因可見，並把 to_model 傳給代理 hook。
    let home = TempDir::with_prefix("ommd-sa150-agent-home-").expect("home");
    let sessions = TempDir::with_prefix("ommd-sa150-agent-sessions-").expect("sessions");
    let dir = home.path().join(".ommd");
    std::fs::create_dir_all(&dir).expect("mkdir .ommd");

    let bin = home.path().join("bin");
    std::fs::create_dir_all(&bin).expect("mkdir bin");
    let capture = home.path().join("agent-hook-inputs.jsonl");
    let agent_hook = bin.join("agent-hook.sh");
    let agent_script = format!(
        "#!/bin/sh\ncat >> '{}'\nprintf '\\n' >> '{}'\nprintf '%s' '{{\"hookSpecificOutput\":{{\"permissionDecision\":\"deny\",\"permissionDecisionReason\":\"agent deny\"}}}}'\nexit 0\n",
        capture.display(),
        capture.display()
    );
    std::fs::write(&agent_hook, &agent_script).expect("write agent hook");
    std::fs::set_permissions(
        &agent_hook,
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("chmod agent hook");

    let agents_dir = home.path().join(".claude/agents");
    std::fs::create_dir_all(&agents_dir).expect("mkdir agents");
    let agent_def = format!(
        "---\nname: zt\ndescription: test agent\nhooks:\n  PreModelSwitch:\n    - matcher: \"*\"\n      hooks:\n        - type: command\n          command: \"{}\"\n---\n\nagent zt\n",
        agent_hook.display()
    );
    std::fs::write(agents_dir.join("zt.md"), &agent_def).expect("write agent file");

    let settings_json = r#"{
        "model": "probe-env-model"
    }"#;
    std::fs::write(dir.join("settings.json"), settings_json).expect("write settings");

    let (port, seen) = start_stub();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.args(["--interactive", "--prompt-suggestions", "false", "--agent", "zt"])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_MEMORY_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_MODEL")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMD_SETTINGS_FILE")
        .env_remove("ANTHROPIC_MODEL")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_API_KEY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn ommd");
    {
        let mut stdin = child.stdin.take().expect("stdin");
        stdin.write_all(b"/model x\nping\n").expect("write stdin");
    }
    let start = Instant::now();
    let exit_code = loop {
        if let Some(status) = child.try_wait().expect("try_wait") {
            break status.code();
        }
        if start.elapsed() > DEADLINE {
            let _ = child.kill();
            let _ = child.wait();
            panic!("ommd 未在 {DEADLINE:?} 內結束");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut stdout = String::new();
    let mut stderr = String::new();
    child.stdout.take().unwrap().read_to_string(&mut stdout).unwrap();
    child.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
    let models = seen.lock().unwrap().clone();

    eprintln!("=== agent-hook stdout ===\n{stdout}\n=== stderr ===\n{stderr}\n=== models ===\n{models:?}");

    assert_eq!(
        models,
        vec!["probe-env-model"],
        "代理 deny 應阻擋 /model 切換，實際 {models:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
    );
    assert!(
        stderr.contains("agent deny"),
        "阻擋原因應可見，實際 stderr:\n{stderr}",
    );
    let inputs: Vec<Value> = std::fs::read_to_string(&capture)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("代理 hook 輸入須為 JSON"))
        .collect();
    assert!(
        inputs.iter().any(|v| {
            v.get("hook_event_name").and_then(Value::as_str) == Some("PreModelSwitch")
                && v.get("to_model").and_then(Value::as_str) == Some("x")
        }),
        "代理 PreModelSwitch 應經 /model 呼叫並收到 to_model=x，實際 {inputs:?}",
    );
}
