//! REQ-035 第 2 段：`--agent`／設定 `agent` 套用到主會話（互動模式路徑）。
//! B1～B5。
//!
//! 使用 pty 模擬真實 TTY；模型流量送往本地 mock Anthropic Messages 端點。
//! 每個測試送入一個訊息再 `/exit`，以 stub 收到的請求內容判定代理是否套用。

#![cfg(unix)]

use serde_json::{json, Value};
use std::io::Write;
use std::net::TcpListener;
use std::os::fd::AsRawFd;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;
#[path = "common/pty.rs"]
mod pty;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DEADLINE: Duration = Duration::from_secs(20);
const ANSWER: &str = "MOCK_ANSWER_SA035";

/// 共用定義 A（model = "moda"）。
const A: &str = r#"{"reviewer":{"description":"Reviews code","prompt":"You are a code reviewer SENTINEL-R","tools":["Read","Grep"],"model":"moda"}}"#;

/// Mock Anthropic Messages API；每個 POST 依 content-length 讀完 body 後記錄並回 ANSWER。
/// GET（如 `/v1/models`）回 404 且不記錄。
fn start_mock() -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let bodies_clone = bodies.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(8) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let bodies = bodies_clone.clone();
            std::thread::spawn(move || {
                use std::io::Read;
                let mut buf: Vec<u8> = Vec::with_capacity(4096);
                let mut tmp = [0u8; 4096];
                // 先讀到標頭結束。
                let head_end = loop {
                    match stream.read(&mut tmp) {
                        Ok(0) | Err(_) => return,
                        Ok(n) => {
                            buf.extend_from_slice(&tmp[..n]);
                            if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                                break p;
                            }
                        }
                    }
                };
                let head = String::from_utf8_lossy(&buf[..head_end]).to_ascii_lowercase();
                let len: usize = head
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                // 再讀到 body 完整長度。
                while buf.len() < head_end + 4 + len {
                    match stream.read(&mut tmp) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => buf.extend_from_slice(&tmp[..n]),
                    }
                }
                let (status, body) = if buf.starts_with(b"POST ") {
                    let v: Value = serde_json::from_slice(&buf[head_end + 4..]).expect("POST body must be JSON");
                    bodies.lock().expect("lock").push(v);
                    (
                        "200 OK",
                        format!(
                            r#"{{"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{{"type":"text","text":"{ANSWER}"}}],"stop_reason":"end_turn","usage":{{"input_tokens":1,"output_tokens":1}}}}"#
                        ),
                    )
                } else {
                    // GET /v1/models：端點可用的模型清單（測試用到的模型都在其中）。
                    ("200 OK", r#"{"data":[{"id":"moda"},{"id":"claude-sonnet-5"},{"id":"claude-opus-5"}]}"#.to_string())
                };
                let resp = format!(
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            });
        }
    });
    (port, bodies)
}

struct PtyRun {
    exit_code: i32,
    /// Raw output with CR stripped.
    text: String,
}

/// Spawn `ommd <args>` attached to a fresh pty, write `input` immediately,
/// and collect output until the child exits or the deadline passes.
fn run_under_pty(tag: &str, args: &[&str], extra_env: &[(&str, &str)], input: &[u8]) -> PtyRun {
    let home = tempfile::Builder::new()
        .prefix(&format!("ommd-sa035-inter-{tag}-home-"))
        .tempdir()
        .expect("create isolated dir");
    let sessions = tempfile::Builder::new()
        .prefix(&format!("ommd-sa035-inter-{tag}-sessions-"))
        .tempdir()
        .expect("create isolated dir");

    let mut envs: Vec<(String, String)> = vec![
        ("HOME".into(), home.path().to_string_lossy().into_owned()),
        (
            "OMMD_SESSIONS_DIR".into(),
            sessions.path().to_string_lossy().into_owned(),
        ),
        ("OMMD_AUTH_TOKEN".into(), "test-fake-token".into()),
        ("OMMD_MODEL".into(), "moda".into()),
        ("OMMD_TRUST_WORKSPACE".into(), "1".into()),
    ];
    if let Ok(path) = std::env::var("PATH") {
        envs.push(("PATH".into(), path));
    }
    for (k, v) in extra_env {
        envs.push(((*k).to_string(), (*v).to_string()));
    }

    let (pty_master, slave) = pty::open(None);
    pty::set_nonblocking(&pty_master);
    let mut cmd = Command::new(BIN);
    cmd.args(args).env_clear().envs(envs);
    let mut child = pty::spawn(cmd, &slave);
    drop(slave);
    let master = pty_master.as_raw_fd();
    let mut written = 0usize;
    while written < input.len() {
        let n = unsafe {
            libc::write(
                master,
                input[written..].as_ptr() as *const _,
                input.len() - written,
            )
        };
        if n > 0 {
            written += n as usize;
        } else {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    let start = Instant::now();
    let mut out: Vec<u8> = Vec::new();
    let mut buf = [0u8; 4096];
    let exit_code;
    loop {
        let n = unsafe { libc::read(master, buf.as_mut_ptr() as *mut _, buf.len()) };
        if n > 0 {
            out.extend_from_slice(&buf[..n as usize]);
            continue;
        }
        if let Some(status) = child.try_wait().expect("try_wait") {
            loop {
                let n = unsafe {
                    libc::read(master, buf.as_mut_ptr() as *mut _, buf.len())
                };
                if n > 0 {
                    out.extend_from_slice(&buf[..n as usize]);
                } else {
                    break;
                }
            }
            exit_code = status.code().unwrap_or(-1);
            break;
        }
        if start.elapsed() > DEADLINE {
            // 逾時：以 assert_eq 讓輸出內容出現在失敗行（panic 的多行訊息在 CI 紀錄中不完整）。
            assert_eq!(
                format!("{:?}", String::from_utf8_lossy(&out)),
                "<still running>",
                "ommd did not exit within {DEADLINE:?}"
            );
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let raw = String::from_utf8_lossy(&out).replace('\r', "");
    PtyRun {
        exit_code,
        text: raw,
    }
}

fn mock_env(base_url: &str) -> Vec<(&'static str, String)> {
    vec![
        ("OMMD_BASE_URL", base_url.to_string()),
        ("NO_COLOR", "1".to_string()),
        ("LC_ALL", "C.UTF-8".to_string()),
    ]
}

fn env_refs<'a>(env: &'a [(&'static str, String)]) -> Vec<(&'a str, &'a str)> {
    env.iter().map(|(k, v)| (*k, v.as_str())).collect()
}

/// 回傳請求的工具名稱清單（排序後）。
fn tool_names(request: &Value) -> Vec<String> {
    let mut names: Vec<String> = request["tools"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|t| t["name"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// B1：互動模式 `--agent reviewer`（存在）→ exit 0，套用代理（model=moda、tools 只有
/// Read/Grep、系統提示含 SENTINEL-R）。
#[test]
fn b1_interactive_agent_applies() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let run = run_under_pty(
        "b1",
        &[
            "--interactive",
            "--agents",
            A,
            "--agent",
            "reviewer",
        ],
        &env_refs(&env),
        b"hello\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output:\n{}", run.text);
    assert!(
        run.text.contains("Goodbye!"),
        "session must exit cleanly:\n{}",
        run.text
    );
    let b = bodies.lock().unwrap();
    assert_eq!(b.len(), 1, "exactly one model call expected");
    let req = &b[0];
    assert_eq!(req["model"], json!("moda"), "request model: {req:#?}");
    assert_eq!(
        tool_names(req),
        vec!["grep", "read"],
        "request tools: {req:#?}"
    );
    let system = req["system"].as_str().unwrap_or("");
    assert!(system.contains("SENTINEL-R"), "system 缺 SENTINEL-R: {system}");
}

/// B2：互動模式 `--agent nosuch` → exit 1，不送任何模型請求。
#[test]
fn b2_interactive_agent_not_found_exits_one() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let work = tempfile::tempdir().expect("work dir");
    let out = Command::new(BIN)
        .args(&["--interactive", "--agent", "nosuch"])
        .env("HOME", work.path())
        .env("OMMD_BASE_URL", &url)
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd --interactive");
    assert_eq!(out.status.code(), Some(1), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        stderr.contains("--agent 'nosuch' not found. Available agents:"),
        "stderr: {stderr}"
    );
    // 互動模式在解析代理前會印版本與提示，stdout 不要求為空；只要求沒有進入會話畫面。
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(stdout.contains("Welcome to"), false, "stdout: {stdout:?}");
    let b = bodies.lock().unwrap();
    assert_eq!(b.len(), 0, "不應送出任何模型請求: {:?}", b.iter().map(|v| v.to_string()).collect::<Vec<_>>());
}

/// B3：互動模式設定 `agent`（settings 含 `{"agent":"reviewer"}`）→ 套用代理。
#[test]
fn b3_interactive_settings_agent() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let home = tempfile::tempdir().expect("home dir");
    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, json!({"agent": "reviewer"}).to_string()).unwrap();
    let settings_path = settings_file.to_string_lossy().into_owned();
    // mock 的 OMMD_BASE_URL 與設定檔路徑都要傳入，否則會連到預設端點。
    let mut extra = env_refs(&env);
    extra.push(("OMMD_SETTINGS_FILE", settings_path.as_str()));
    let run = run_under_pty(
        "b3",
        &[
            "--interactive",
            "--agents",
            A,
        ],
        &extra,
        b"hello\n/exit\n",
    );
    let _ = home;
    assert_eq!(run.exit_code, 0, "output:\n{}", run.text);
    assert!(
        run.text.contains("Goodbye!"),
        "session must exit cleanly:\n{}",
        run.text
    );
    let b = bodies.lock().unwrap();
    assert_eq!(b.len(), 1, "exactly one model call expected");
    let req = &b[0];
    assert_eq!(req["model"], json!("moda"), "request model: {req:#?}");
    assert_eq!(
        tool_names(req),
        vec!["grep", "read"],
        "request tools: {req:#?}"
    );
    let system = req["system"].as_str().unwrap_or("");
    assert!(system.contains("SENTINEL-R"), "system 缺 SENTINEL-R: {system}");
}

/// B4：互動模式 `initialPrompt` 啟動即送出（第 1 次請求），使用者輸入 `hello` 為第 2 次請求。
#[test]
fn b4_interactive_initial_prompt() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let run = run_under_pty(
        "b4",
        &[
            "--interactive",
            "--agents",
            r#"{"i":{"description":"d","prompt":"IP","initialPrompt":"INITIAL-XYZ"}}"#,
            "--agent",
            "i",
        ],
        &env_refs(&env),
        b"hello\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output:\n{}", run.text);
    let b = bodies.lock().unwrap();
    let summary: Vec<String> = b.iter().map(|v| v.to_string().chars().take(300).collect()).collect();
    assert_eq!(b.len(), 2, "啟動即送 initialPrompt，再送 hello：共 2 次請求; bodies={summary:?}");
    // 第 1 次：最後一則 user 為 initialPrompt（啟動時送出）。
    let first_last = b[0]["messages"].as_array().and_then(|m| m.last()).cloned().expect("第 1 次應有訊息");
    assert_eq!(first_last["role"], "user", "{first_last:#?}");
    assert_eq!(first_last["content"][0]["text"], json!("INITIAL-XYZ"), "第 1 次最後一則: {first_last:#?}");
    // 第 2 次：最後一則 user 為 hello。
    let second_last = b[1]["messages"].as_array().and_then(|m| m.last()).cloned().expect("第 2 次應有訊息");
    assert_eq!(second_last["role"], "user", "{second_last:#?}");
    assert_eq!(second_last["content"][0]["text"], json!("hello"), "第 2 次最後一則: {second_last:#?}");
}

/// B4 對照：命令列帶 prompt `go`、輸入只有 `/exit` → 只有 1 次請求，最後一則為 `INITIAL-XYZ\n\ngo`。
#[test]
fn b4_interactive_initial_prompt_with_argv_prompt() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let run = run_under_pty(
        "b4-argv",
        &[
            "--interactive",
            "--agents",
            r#"{"i":{"description":"d","prompt":"IP","initialPrompt":"INITIAL-XYZ"}}"#,
            "--agent",
            "i",
            "go",
        ],
        &env_refs(&env),
        b"/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output:\n{}", run.text);
    let b = bodies.lock().unwrap();
    let summary: Vec<String> = b.iter().map(|v| v.to_string().chars().take(300).collect()).collect();
    assert_eq!(b.len(), 1, "只有命令列 prompt 一次請求; bodies={summary:?}");
    let last = b[0]["messages"].as_array().and_then(|m| m.last()).cloned().expect("應有訊息");
    assert_eq!(last["content"][0]["text"], json!("INITIAL-XYZ\n\ngo"), "{last:#?}");
}

/// B5：互動模式未選代理 → 系統提示不含 `You are running as agent type`。
#[test]
fn b5_interactive_no_agent_no_agent_block() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let run = run_under_pty(
        "b5",
        &["--interactive"],
        &env_refs(&env),
        b"hello\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output:\n{}", run.text);
    let b = bodies.lock().unwrap();
    assert_eq!(b.len(), 1, "exactly one model call expected");
    let system = b[0]["system"].as_str().unwrap_or("");
    assert!(
        !system.contains("You are running as agent type"),
        "未選代理不得加代理區塊: {system}"
    );
}

/// B4（OQ-3）：互動模式 `--model` 與代理 `model` 並存，請求的 `model` 是 `--model` 的值，系統提示仍含代理提示。
#[test]
fn b4_interactive_cli_model_wins() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let run = run_under_pty(
        "b4-model",
        &[
            "--interactive",
            "--model",
            "claude-sonnet-5",
            "--agents",
            r#"{"reviewer":{"description":"Reviews code","prompt":"REVIEW-P","tools":["Read"],"model":"claude-opus-5"}}"#,
            "--agent",
            "reviewer",
        ],
        &env_refs(&env),
        b"hello\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output:\n{}", run.text);
    let b = bodies.lock().unwrap();
    assert_eq!(b.len(), 1, "exactly one model call expected");
    let req = &b[0];
    assert_eq!(
        req["model"],
        json!("claude-sonnet-5"),
        "request model should be --model value: {req:#?}"
    );
    let system = req["system"].as_str().unwrap_or("");
    assert!(
        system.contains("REVIEW-P"),
        "system 應含代理提示: {system}"
    );
}

/// C：互動模式沒設模型但代理有 model → 正常執行，不結束。
#[test]
fn c_interactive_agent_model_no_default() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let run = run_under_pty(
        "c-agent-model",
        &[
            "--interactive",
            "--agents",
            r#"{"reviewer":{"description":"Reviews code","prompt":"REVIEW-P","tools":["Read"],"model":"claude-opus-5"}}"#,
            "--agent",
            "reviewer",
        ],
        // 空值等於未設定（resolve_model 過濾空白），覆寫 run_under_pty 固定的 moda。
        &{
            let mut e = env_refs(&env);
            e.push(("OMMD_MODEL", ""));
            e
        },
        b"hello\n/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output:\n{}", run.text);
    assert!(
        run.text.contains("Goodbye!"),
        "session must exit cleanly:\n{}",
        run.text
    );
    let b = bodies.lock().unwrap();
    assert_eq!(b.len(), 1, "exactly one model call expected");
    let req = &b[0];
    assert_eq!(req["model"], json!("claude-opus-5"), "model 應為代理的 model: {req:#?}");
}

/// C：互動模式沒設模型 → 不結束（D-064：送訊息時才提示）。
#[test]
fn c_interactive_no_model_does_not_end() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let run = run_under_pty(
        "c-no-model",
        &["--interactive"],
        // 空值等於未設定，覆寫 run_under_pty 固定的 moda。
        &{
            let mut e = env_refs(&env);
            e.push(("OMMD_MODEL", ""));
            e
        },
        b"hello\n/exit\n",
    );
    // 不設 OMMD_MODEL 時，互動模式應仍能啟動，送 /exit 後正常結束。
    assert_eq!(run.exit_code, 0, "output:\n{}", run.text);
    // 送出訊息時才提示未設模型（D-064），且不送出模型請求。
    let tail: String = run.text.chars().rev().take(600).collect::<Vec<_>>().into_iter().rev().collect();
    assert_eq!(run.text.contains("no model configured"), true, "應顯示未設模型提示; tail={tail:?}");
    assert_eq!(run.text.contains("Set a model with OMMD_MODEL"), true, "應顯示設定方式提示; tail={tail:?}");
    let b = bodies.lock().unwrap();
    assert_eq!(b.len(), 0, "未設模型不應送出請求: {:?}", b.iter().map(|v| v.to_string()).collect::<Vec<_>>());
}

/// FR-035-09：互動模式啟動畫面顯示 `@<name>`。
#[test]
fn b6_interactive_welcome_shows_agent_name() {
    let (port, bodies) = start_mock();
    let url = format!("http://127.0.0.1:{port}");
    let env = mock_env(&url);
    let run = run_under_pty(
        "b6",
        &[
            "--interactive",
            "--agents",
            A,
            "--agent",
            "reviewer",
        ],
        &env_refs(&env),
        b"/exit\n",
    );
    assert_eq!(run.exit_code, 0, "output:\n{}", run.text);
    assert!(
        run.text.contains("@reviewer"),
        "啟動畫面應顯示 @reviewer:\n{}",
        run.text
    );
}
