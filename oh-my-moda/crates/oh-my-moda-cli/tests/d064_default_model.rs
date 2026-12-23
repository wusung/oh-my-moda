//! D-064：未設模型（無 `--model`、settings `model.name`、`OMMD_MODEL`）時不得寫死 `moda`。
//!
//! - `-p`：呼叫 `GET /v1/models`，非零結束，stderr 列出可用模型 id 與設定提示，不送 messages。
//! - `/v1/models` 失敗：非零結束，訊息說明無法取得清單。
//! - 互動模式（PTY）：歡迎畫面 `Model: (not set)`；送出一句不送請求、session 不結束；
//!   `/model <id>` 後可正常對話。
//!
//! 所有流量導向 127.0.0.1 stub；HOME 為暫存目錄、`env_clear` 移除所有 OMMD_*／ANTHROPIC_*，
//! 憑證為每次隨機產生的假值。
#![cfg(unix)]

use std::ffi::CString;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const ID_A: &str = "d064-model-alpha";
const ID_B: &str = "d064-model-beta";

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn random_key() -> String {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    format!("test-d064-{:x}-{:x}", std::process::id(), nanos)
}

/// stub 紀錄：所有請求行與 messages 請求的 body。
#[derive(Default)]
struct Seen {
    request_lines: Vec<String>,
    message_bodies: Vec<serde_json::Value>,
}

/// Stub：`GET /v1/models` 回 `models_status`（200 時回 [ID_A, ID_B]）；
/// `POST /v1/messages` 記錄 body 並回 end_turn `pong`；其他 404。
fn start_stub(models_status: &'static str) -> (u16, Arc<Mutex<Seen>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().expect("local addr").port();
    let seen = Arc::new(Mutex::new(Seen::default()));
    let sink = Arc::clone(&seen);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let sink = Arc::clone(&sink);
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let mut buf = Vec::with_capacity(4096);
                let mut tmp = [0u8; 8192];
                loop {
                    match stream.read(&mut tmp) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            buf.extend_from_slice(&tmp[..n]);
                            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                                let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                                let cl: usize = head
                                    .lines()
                                    .find_map(|l| l.strip_prefix("content-length:"))
                                    .and_then(|v| v.trim().parse().ok())
                                    .unwrap_or(0);
                                if buf.len() >= pos + 4 + cl {
                                    break;
                                }
                            }
                        }
                    }
                }
                let pos = find_subslice(&buf, b"\r\n\r\n").unwrap_or(buf.len());
                let line = String::from_utf8_lossy(&buf[..pos]).lines().next().unwrap_or("").to_string();
                sink.lock().unwrap().request_lines.push(line.clone());
                let models_body = format!(r#"{{"data":[{{"id":"{ID_A}"}},{{"id":"{ID_B}"}}]}}"#);
                let (status, body) = if line.starts_with("POST") && line.contains("/v1/messages") {
                    let body = serde_json::from_slice::<serde_json::Value>(&buf[(pos + 4).min(buf.len())..])
                        .unwrap_or(serde_json::Value::Null);
                    sink.lock().unwrap().message_bodies.push(body);
                    (
                        "200 OK",
                        r#"{"id":"msg_stub","type":"message","role":"assistant","model":"stub","content":[{"type":"text","text":"pong"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#.to_string(),
                    )
                } else if line.starts_with("GET") && line.contains("/v1/models") {
                    if models_status.starts_with("200") {
                        (models_status, models_body)
                    } else {
                        (models_status, r#"{"error":"stub failure"}"#.to_string())
                    }
                } else {
                    ("404 Not Found", r#"{"error":"not found"}"#.to_string())
                };
                let resp = format!(
                    "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            });
        }
    });
    (port, seen)
}

/// 隔離環境：HOME 暫存、只帶 PATH／stub 端點／隨機假憑證；其餘環境變數全清。
fn base_env(home: &TempDir, port: u16) -> Vec<(String, String)> {
    let mut envs = vec![
        ("HOME".to_string(), home.path().to_string_lossy().into_owned()),
        ("OMMD_SESSIONS_DIR".to_string(), home.path().join("sessions").to_string_lossy().into_owned()),
        ("OMMD_MEMORY_DIR".to_string(), home.path().join("memory").to_string_lossy().into_owned()),
        ("OMMD_BASE_URL".to_string(), format!("http://127.0.0.1:{port}")),
        ("OMMD_AUTH_TOKEN".to_string(), random_key()),
        ("NO_COLOR".to_string(), "1".to_string()),
        ("OMMD_TRUST_WORKSPACE".to_string(), "1".to_string()),
    ];
    if let Ok(path) = std::env::var("PATH") {
        envs.push(("PATH".to_string(), path));
    }
    envs
}

fn write_settings(home: &TempDir, json: &str) {
    let dir = home.path().join(".ommd");
    std::fs::create_dir_all(&dir).expect("mkdir .ommd");
    std::fs::write(dir.join("settings.json"), json).expect("write settings");
}

/// 執行 `ommd -p ping <extra>`；回傳輸出與 stub 紀錄。
fn run_print(models_status: &'static str, extra: &[&str], env: &[(&str, &str)], settings: Option<&str>) -> (Output, Arc<Mutex<Seen>>) {
    let home = TempDir::with_prefix("ommd-d064-home-").expect("home");
    if let Some(json) = settings {
        write_settings(&home, json);
    }
    let (port, seen) = start_stub(models_status);
    let mut cmd = Command::new(BIN);
    cmd.env_clear().envs(base_env(&home, port)).args(["-p", "ping"]).args(extra);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("run ommd");
    assert_no_moda(&seen);
    (out, seen)
}

/// (e) 全程不得出現 `model=moda` 或 body.model == "moda"。
fn assert_no_moda(seen: &Arc<Mutex<Seen>>) {
    let s = seen.lock().unwrap();
    assert!(!s.request_lines.iter().any(|l| l.contains("model=moda")), "請求行不得帶 model=moda：{:?}", s.request_lines);
    assert!(
        !s.message_bodies.iter().any(|b| b["model"] == "moda"),
        "messages body 不得帶 model=moda：{:?}",
        s.message_bodies
    );
}

fn message_models(seen: &Arc<Mutex<Seen>>) -> Vec<String> {
    seen.lock().unwrap().message_bodies.iter().map(|b| b["model"].as_str().unwrap_or("").to_string()).collect()
}

fn text(out: &Output) -> (String, String) {
    (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

/// (a) 未設模型 `-p` → 非零；stderr 列出兩個 id 與 OMMD_MODEL 提示；不送 messages。
#[test]
fn d064_a_print_without_model_lists_models_and_fails() {
    let (out, seen) = run_print("200 OK", &[], &[], None);
    let (stdout, stderr) = text(&out);
    assert!(!out.status.success(), "應非零結束\nstdout:{stdout}\nstderr:{stderr}");
    assert!(stderr.contains(ID_A) && stderr.contains(ID_B), "stderr 應列出可用模型：{stderr}");
    assert!(stderr.contains("OMMD_MODEL") && stderr.contains("--model"), "stderr 應提示設定方式：{stderr}");
    assert!(
        stderr.contains("/v1/models") && stderr.contains("availability not guaranteed"),
        "stderr 應註明清單來自端點 /v1/models 且不保證可用（Lead 補充）：{stderr}"
    );
    assert!(message_models(&seen).is_empty(), "不得送出 messages 請求：{:?}", message_models(&seen));
}

/// (b) `OMMD_MODEL=<id>` → 正常結束，body.model 為該 id。
#[test]
fn d064_b_print_with_env_model_uses_it() {
    let (out, seen) = run_print("200 OK", &[], &[("OMMD_MODEL", ID_A)], None);
    let (stdout, stderr) = text(&out);
    assert!(out.status.success(), "應成功\nstdout:{stdout}\nstderr:{stderr}");
    assert!(stdout.contains("pong"), "stdout 應含回覆：{stdout}");
    assert_eq!(message_models(&seen), vec![ID_A.to_string()]);
}

/// (c) 優先序不變：settings `model` ＞ `OMMD_MODEL`；`--model` ＞ settings。
#[test]
fn d064_c_precedence_unchanged() {
    let settings = format!(r#"{{"model":"{ID_B}"}}"#);
    let (out, seen) = run_print("200 OK", &[], &[("OMMD_MODEL", ID_A)], Some(&settings));
    assert!(out.status.success(), "settings 模型應成功：{:?}", text(&out));
    assert_eq!(message_models(&seen), vec![ID_B.to_string()], "settings model.name 應優先於 OMMD_MODEL");

    let (out, seen) = run_print("200 OK", &["--model", ID_A], &[], Some(&settings));
    assert!(out.status.success(), "--model 應成功：{:?}", text(&out));
    assert_eq!(message_models(&seen), vec![ID_A.to_string()], "--model 應優先於 settings model.name");
}

/// (d) `/v1/models` 回 500 → 非零；訊息說明無法取得清單；不送 messages。
#[test]
fn d064_d_models_endpoint_failure_reports_reason() {
    let (out, seen) = run_print("500 Internal Server Error", &[], &[], None);
    let (stdout, stderr) = text(&out);
    assert!(!out.status.success(), "應非零結束\nstdout:{stdout}\nstderr:{stderr}");
    assert!(stderr.contains("no model configured"), "應說明未設定模型：{stderr}");
    assert!(stderr.contains("could not be fetched"), "應說明無法取得清單：{stderr}");
    assert!(stderr.contains("OMMD_MODEL"), "應提示設定方式：{stderr}");
    assert!(message_models(&seen).is_empty(), "不得送出 messages 請求");
}

/// PTY 子行程（D-018 同款 harness 的精簡版）。
struct Pty {
    master: i32,
    pid: libc::pid_t,
    out: Vec<u8>,
}

impl Pty {
    fn spawn(args: &[&str], envs: &[(String, String)]) -> Self {
        unsafe {
            let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
            assert!(master >= 0, "posix_openpt failed");
            assert_eq!(libc::grantpt(master), 0);
            assert_eq!(libc::unlockpt(master), 0);
            let slave_name = libc::ptsname(master);
            assert!(!slave_name.is_null());
            let slave = libc::open(slave_name, libc::O_RDWR | libc::O_NOCTTY);
            assert!(slave >= 0, "open pty slave failed");
            let mut argv: Vec<CString> = vec![CString::new(BIN).unwrap()];
            argv.extend(args.iter().map(|a| CString::new(*a).unwrap()));
            let mut argv_ptrs: Vec<*const libc::c_char> = argv.iter().map(|c| c.as_ptr()).collect();
            argv_ptrs.push(std::ptr::null());
            let env_c: Vec<CString> = envs.iter().map(|(k, v)| CString::new(format!("{k}={v}")).unwrap()).collect();
            let mut env_ptrs: Vec<*const libc::c_char> = env_c.iter().map(|c| c.as_ptr()).collect();
            env_ptrs.push(std::ptr::null());
            let pid = libc::fork();
            assert!(pid >= 0, "fork failed");
            if pid == 0 {
                libc::setsid();
                libc::dup2(slave, 0);
                libc::dup2(slave, 1);
                libc::dup2(slave, 2);
                libc::ioctl(0, libc::TIOCSCTTY, 0);
                libc::close(slave);
                libc::close(master);
                libc::execve(argv_ptrs[0], argv_ptrs.as_ptr(), env_ptrs.as_ptr());
                libc::_exit(127);
            }
            libc::close(slave);
            let flags = libc::fcntl(master, libc::F_GETFL);
            libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK);
            Pty { master, pid, out: Vec::new() }
        }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.out).replace('\r', "")
    }

    fn wait_for(&mut self, needle: &str, timeout: Duration) -> bool {
        let start = Instant::now();
        let mut buf = [0u8; 4096];
        loop {
            loop {
                let n = unsafe { libc::read(self.master, buf.as_mut_ptr() as *mut _, buf.len()) };
                if n <= 0 {
                    break;
                }
                self.out.extend_from_slice(&buf[..n as usize]);
            }
            if self.text().contains(needle) {
                return true;
            }
            if start.elapsed() > timeout {
                return false;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn send(&mut self, s: &str) {
        let bytes = s.as_bytes();
        let n = unsafe { libc::write(self.master, bytes.as_ptr() as *const _, bytes.len()) };
        assert_eq!(n as usize, bytes.len(), "pty write");
    }

    fn alive(&self) -> bool {
        let mut status: libc::c_int = 0;
        unsafe { libc::waitpid(self.pid, &mut status, libc::WNOHANG) == 0 }
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        unsafe {
            libc::kill(self.pid, libc::SIGKILL);
            let mut status: libc::c_int = 0;
            libc::waitpid(self.pid, &mut status, 0);
            libc::close(self.master);
        }
    }
}

/// (f) 互動模式（PTY）未設模型：歡迎畫面顯示未設定；第一句不送請求、session 不結束；
/// `/model <id>` 設定後可正常對話。
#[test]
fn d064_f_interactive_without_model_blocks_turn_and_keeps_session() {
    let home = TempDir::with_prefix("ommd-d064-pty-").expect("home");
    let (port, seen) = start_stub("200 OK");
    let mut pty = Pty::spawn(&["--interactive", "--prompt-suggestions", "false"], &base_env(&home, port));
    let t = Duration::from_secs(20);
    assert!(pty.wait_for("Model: (not set)", t), "歡迎畫面應顯示 Model: (not set)：{:?}", pty.text());
    pty.send("hello\r");
    assert!(pty.wait_for("no model configured", t), "第一句應輸出未設定訊息：{:?}", pty.text());
    assert!(pty.text().contains(ID_A) && pty.text().contains(ID_B), "訊息應列出可用模型：{:?}", pty.text());
    std::thread::sleep(Duration::from_millis(300));
    assert!(pty.alive(), "session 不得結束：{:?}", pty.text());
    assert!(message_models(&seen).is_empty(), "未設模型時不得送 messages 請求");

    pty.send(&format!("/model {ID_A}\r"));
    assert!(pty.wait_for(&format!("Model switched to {ID_A}"), t), "/model 應可設定：{:?}", pty.text());
    pty.send("hello again\r");
    assert!(pty.wait_for("pong", t), "設定後應正常對話：{:?}", pty.text());
    assert_eq!(message_models(&seen), vec![ID_A.to_string()]);
    assert_no_moda(&seen);
}
