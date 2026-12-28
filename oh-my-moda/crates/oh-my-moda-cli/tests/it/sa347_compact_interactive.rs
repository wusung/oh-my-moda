//! SA-347（REQ-310 批次 1）互動模式測試（PTY）：壓縮後畫面與下一則請求、Ctrl+C 中止、
//! `Interrupt` hook 對照、SIGINT 處置前後一致。
//!
//! 一律使用 127.0.0.1 stub 端點與隔離 HOME；不碰真實端點或金鑰。
#![cfg(unix)]

#[path = "common/pty.rs"]
mod pty;

use serde_json::{json, Value};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const SESSION: &str = "5a347a34-7a34-4a34-8a34-000000000348";
const SUMMARY_MARK: &str = "CRITICAL: Respond with TEXT ONLY";
const DEADLINE: Duration = Duration::from_secs(60);

/// 端點狀態：記錄請求；可讓摘要請求或一般請求掛住不回。
#[derive(Default)]
struct Stub {
    requests: Mutex<Vec<Value>>,
    hang_summary: AtomicBool,
    hang_main: AtomicBool,
    main_replies: AtomicUsize,
}

fn read_body(stream: &mut TcpStream) -> Option<Value> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            return serde_json::from_slice(&buf[pos + 4..]).ok();
        }
    }
    None
}

fn text_message(t: &str) -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub",
        "content": [{"type": "text", "text": t}], "stop_reason": "end_turn",
        "usage": {"input_tokens": 1, "output_tokens": 1}})
}

fn serve(stub: Arc<Stub>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let stub = Arc::clone(&stub);
            std::thread::spawn(move || {
                let Some(request) = read_body(&mut stream) else { return };
                let is_summary = request.to_string().contains(SUMMARY_MARK);
                stub.requests.lock().unwrap().push(request);
                let hang = if is_summary { stub.hang_summary.load(Ordering::SeqCst) } else { stub.hang_main.load(Ordering::SeqCst) };
                if hang {
                    // 掛住：不回應，連線保持開啟。
                    std::thread::sleep(Duration::from_secs(120));
                    return;
                }
                let reply = if is_summary {
                    "<summary>SUMMARY-I</summary>".to_string()
                } else {
                    format!("A{}", stub.main_replies.fetch_add(1, Ordering::SeqCst) + 1)
                };
                let body = text_message(&reply).to_string();
                let _ = write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
            });
        }
    });
    port
}

struct Env {
    root: TempDir,
    stub: Arc<Stub>,
    port: u16,
}

impl Env {
    /// `hook`：若有，設定 `Interrupt` hook 寫入該標記檔。
    fn new(hook: Option<&Path>) -> Self {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("home/.claude")).unwrap();
        std::fs::create_dir_all(root.path().join("proj")).unwrap();
        std::fs::create_dir_all(root.path().join("tmp")).unwrap();
        std::fs::write(root.path().join("managed.json"), "{}").unwrap();
        if let Some(marker) = hook {
            let settings = json!({"hooks": {"Interrupt": [{"matcher": "*", "hooks": [{"type": "command",
                "command": format!("touch {}", marker.display())}]}]}});
            std::fs::write(root.path().join("home/.claude/settings.json"), settings.to_string()).unwrap();
        }
        let stub = Arc::new(Stub::default());
        let port = serve(Arc::clone(&stub));
        Self { root, stub, port }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    /// 在 PTY 上啟動互動模式；回傳行程與輸出緩衝。
    fn spawn(&self) -> (pty::PtyChild, Arc<Mutex<Vec<u8>>>, File) {
        let (master, slave) = pty::open(Some((160, 50)));
        let mut cmd = Command::new(BIN);
        cmd.args(["--session-id", SESSION])
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("TERM", "xterm")
            .env("NO_PROXY", "127.0.0.1")
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("OMMD_MEMORY_DIR", self.path("home"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "moda")
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", self.port))
            .current_dir(self.path("proj"));
        let child = pty::spawn(cmd, &slave);
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        std::thread::sleep(Duration::from_millis(1500));
        (child, out, master)
    }

    fn messages_file(&self) -> Option<PathBuf> {
        find(&self.path("home"), &format!("{SESSION}.messages.jsonl"))
    }
}

fn find(root: &Path, name: &str) -> Option<PathBuf> {
    for entry in std::fs::read_dir(root).ok()? {
        let path = entry.ok()?.path();
        if path.is_dir() {
            if let Some(found) = find(&path, name) {
                return Some(found);
            }
        } else if path.file_name().is_some_and(|n| n == name) {
            return Some(path);
        }
    }
    None
}

fn screen(out: &Arc<Mutex<Vec<u8>>>) -> String {
    String::from_utf8_lossy(&out.lock().unwrap()).into_owned()
}

fn wait_until(what: &str, mut ok: impl FnMut() -> bool) {
    let started = Instant::now();
    while !ok() {
        assert!(started.elapsed() < DEADLINE, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn wait_screen(out: &Arc<Mutex<Vec<u8>>>, needle: &str) {
    wait_until(needle, || screen(out).contains(needle));
}

/// `/proc/<pid>/status` 的 SigIgn 與 SigCgt（信號處置遮罩）。
fn signal_masks(pid: u32) -> (String, String) {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
    let field = |name: &str| status.lines().find_map(|l| l.strip_prefix(name)).map(|v| v.trim().to_string()).unwrap();
    (field("SigIgn:"), field("SigCgt:"))
}

fn type_line(master: &mut File, line: &str) {
    master.write_all(format!("{line}\n").as_bytes()).unwrap();
}

#[test]
fn compact_then_next_request_has_summary_reloads_instructions_and_screen_hides_summary() {
    let env = Env::new(None);
    std::fs::write(env.path("proj/AGENTS.md"), "RULE-OLD").unwrap();
    let (_child, out, mut master) = env.spawn();
    type_line(&mut master, "first-turn-question");
    wait_screen(&out, "A1");
    let first = env.stub.requests.lock().unwrap()[0].to_string();
    assert!(first.contains("RULE-OLD"), "the project instruction file must be sent before compaction");
    std::fs::write(env.path("proj/AGENTS.md"), "RULE-NEW").unwrap();
    type_line(&mut master, "/compact");
    wait_screen(&out, "Compacted");
    type_line(&mut master, "next-question");
    wait_screen(&out, "A2");
    assert!(!screen(&out).contains("SUMMARY-I"), "summary text must not be shown on screen");
    let requests = env.stub.requests.lock().unwrap().clone();
    let last = requests.last().unwrap().to_string();
    assert!(last.contains("SUMMARY-I"), "summary must be sent");
    assert!(!last.contains("first-turn-question"), "original first turn must not be sent");
    assert!(last.contains("RULE-NEW") && !last.contains("RULE-OLD"), "instructions must be reloaded");
}

#[test]
fn ctrl_c_during_summary_request_keeps_history_and_skips_interrupt_hook() {
    let marker = std::env::temp_dir().join(format!("sa347-interrupt-{}-summary", std::process::id()));
    let _ = std::fs::remove_file(&marker);
    let env = Env::new(Some(&marker));
    let (mut child, out, mut master) = env.spawn();
    type_line(&mut master, "first-turn-question");
    wait_screen(&out, "A1");
    wait_until("A1 recorded", || env.messages_file().is_some_and(|f| std::fs::read_to_string(f).unwrap_or_default().contains("A1")));
    let before = std::fs::read(env.messages_file().unwrap()).unwrap();

    env.stub.hang_summary.store(true, Ordering::SeqCst);
    type_line(&mut master, "/compact");
    wait_until("summary request", || env.stub.requests.lock().unwrap().iter().any(|r| r.to_string().contains(SUMMARY_MARK)));
    master.write_all(b"\x03").unwrap();
    wait_screen(&out, "Compaction interrupted");
    assert!(child.try_wait().unwrap().is_none(), "ommd must keep running after Ctrl+C");
    assert_eq!(std::fs::read(env.messages_file().unwrap()).unwrap(), before, "session file must not change");

    env.stub.hang_summary.store(false, Ordering::SeqCst);
    type_line(&mut master, "next-question");
    wait_screen(&out, "A2");
    let last = env.stub.requests.lock().unwrap().last().unwrap().to_string();
    assert!(last.contains("first-turn-question") && !last.contains("SUMMARY-I"));
    // 「沒有發生」的斷言放在下一回合結束之後。
    assert!(!marker.exists(), "Interrupt hook must not run for /compact");
    assert_eq!(std::fs::read(env.messages_file().unwrap()).unwrap(), before, "session file must not change after the next turn either");
    let _ = std::fs::remove_file(&marker);
}

#[test]
fn ctrl_c_during_normal_turn_runs_interrupt_hook_control() {
    let marker = std::env::temp_dir().join(format!("sa347-interrupt-{}-control", std::process::id()));
    let _ = std::fs::remove_file(&marker);
    let env = Env::new(Some(&marker));
    env.stub.hang_main.store(true, Ordering::SeqCst);
    let (_child, out, mut master) = env.spawn();
    type_line(&mut master, "hello-control");
    wait_until("main request", || env.stub.requests.lock().unwrap().iter().any(|r| r.to_string().contains("hello-control")));
    master.write_all(b"\x03").unwrap();
    wait_until("interrupt marker", || marker.exists());
    let _ = screen(&out);
    let _ = std::fs::remove_file(&marker);
}

#[test]
fn signal_dispositions_after_compaction_match_those_before_it() {
    let env = Env::new(None);
    let (mut child, out, mut master) = env.spawn();
    type_line(&mut master, "first-turn-question");
    wait_screen(&out, "A1");
    let before = signal_masks(child.id());
    type_line(&mut master, "/compact");
    wait_screen(&out, "Compacted");
    let after = signal_masks(child.id());
    assert_eq!(before, after, "SigIgn/SigCgt after /compact must equal those before it");
    assert!(child.try_wait().unwrap().is_none(), "ommd must still be running");
}

#[test]
fn esc_during_summary_request_interrupts_and_keeps_history() {
    let env = Env::new(None);
    let (mut child, out, mut master) = env.spawn();
    type_line(&mut master, "first-turn-question");
    wait_screen(&out, "A1");
    wait_until("A1 recorded", || env.messages_file().is_some_and(|f| std::fs::read_to_string(f).unwrap_or_default().contains("A1")));
    let before = std::fs::read(env.messages_file().unwrap()).unwrap();
    env.stub.hang_summary.store(true, Ordering::SeqCst);
    type_line(&mut master, "/compact");
    wait_until("summary request", || env.stub.requests.lock().unwrap().iter().any(|r| r.to_string().contains(SUMMARY_MARK)));
    master.write_all(b"\x1b").unwrap();
    wait_screen(&out, "Compaction interrupted");
    assert!(child.try_wait().unwrap().is_none());
    env.stub.hang_summary.store(false, Ordering::SeqCst);
    type_line(&mut master, "next-question");
    wait_screen(&out, "A2");
    let last = env.stub.requests.lock().unwrap().last().unwrap().to_string();
    assert!(last.contains("first-turn-question") && !last.contains("SUMMARY-I"));
    assert_eq!(std::fs::read(env.messages_file().unwrap()).unwrap(), before);
}
