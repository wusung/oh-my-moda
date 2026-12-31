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

/// 一般回覆用量 input 111／output 22；摘要請求用量 input 9001／output 77（可辨識，供 `/cost` 核對）。
fn text_message(t: &str, summary: bool) -> Value {
    let (input, output) = if summary { (9001, 77) } else { (111, 22) };
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub",
        "content": [{"type": "text", "text": t}], "stop_reason": "end_turn",
        "usage": {"input_tokens": input, "output_tokens": output}})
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
                    // `-` 不會出現在暫存目錄名，所以不會誤中路徑。
                    format!("REPLY-{}", stub.main_replies.fetch_add(1, Ordering::SeqCst) + 1)
                };
                let body = text_message(&reply, is_summary).to_string();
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

    /// 在 PTY 上啟動互動模式（新會話 `--session-id`）；回傳行程、輸出緩衝與主控端。
    fn spawn(&self) -> (pty::PtyChild, Arc<Mutex<Vec<u8>>>, File) {
        self.spawn_with(&["--session-id", SESSION], None, &[])
    }

    /// `path`：若有，PATH 只含該目錄（用來放假的剪貼簿工具）；`extra`：額外環境變數。
    fn spawn_with(&self, args: &[&str], path: Option<&Path>, extra: &[(&str, &str)]) -> (pty::PtyChild, Arc<Mutex<Vec<u8>>>, File) {
        let (master, slave) = pty::open(Some((160, 50)));
        let mut cmd = Command::new(BIN);
        cmd.args(args)
            .env_clear()
            .env("PATH", path.map(|p| p.to_path_buf()).map(|p| p.into_os_string()).unwrap_or_else(|| std::env::var_os("PATH").unwrap_or_default()))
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
            .envs(extra.iter().copied())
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
    let started = Instant::now();
    while !screen(out).contains(needle) {
        assert!(started.elapsed() < DEADLINE, "timed out waiting for {needle:?}; screen:\n{}", screen(out));
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// `/proc/<pid>/status` 的 SigIgn 與 SigCgt（信號處置遮罩）。
fn signal_masks(pid: u32) -> (String, String) {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
    let field = |name: &str| status.lines().find_map(|l| l.strip_prefix(name)).map(|v| v.trim().to_string()).unwrap();
    (field("SigIgn:"), field("SigCgt:"))
}

/// 等會話檔含 `needle`（寫入完成後才離開測試區塊，避免行程結束時紀錄寫到一半）。
fn wait_file_contains(env: &Env, needle: &str) {
    wait_until(needle, || env.messages_file().is_some_and(|f| std::fs::read_to_string(f).unwrap_or_default().contains(needle)));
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
    wait_screen(&out, "REPLY-1");
    let first = env.stub.requests.lock().unwrap()[0].to_string();
    assert!(first.contains("RULE-OLD"), "the project instruction file must be sent before compaction");
    std::fs::write(env.path("proj/AGENTS.md"), "RULE-NEW").unwrap();
    type_line(&mut master, "/compact");
    wait_screen(&out, "Compacted");
    type_line(&mut master, "next-question");
    wait_screen(&out, "REPLY-2");
    wait_until("post-compaction request", || env.stub.requests.lock().unwrap().len() >= 3);
    assert!(!screen(&out).contains("SUMMARY-I"), "summary text must not be shown on screen");
    let requests = env.stub.requests.lock().unwrap().clone();
    let last = requests.last().unwrap().to_string();
    assert!(last.contains("SUMMARY-I"), "summary must be sent; {} requests, last: {last}", requests.len());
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
    wait_screen(&out, "REPLY-1");
    wait_until("REPLY-1 recorded", || env.messages_file().is_some_and(|f| std::fs::read_to_string(f).unwrap_or_default().contains("REPLY-1")));
    let before = std::fs::read(env.messages_file().unwrap()).unwrap();

    env.stub.hang_summary.store(true, Ordering::SeqCst);
    type_line(&mut master, "/compact");
    wait_until("summary request", || env.stub.requests.lock().unwrap().iter().any(|r| r.to_string().contains(SUMMARY_MARK)));
    master.write_all(b"\x03").unwrap();
    wait_screen(&out, "Compaction interrupted");
    assert!(child.try_wait().unwrap().is_none(), "ommd must keep running after Ctrl+C");
    assert_eq!(std::fs::read(env.messages_file().unwrap()).unwrap(), before, "session file must not change");

    env.stub.hang_summary.store(false, Ordering::SeqCst);
    // 中斷後命令放回輸入列（FR-310-25）：先以 Ctrl+U 清除。
    type_line(&mut master, "\x15next-question");
    wait_screen(&out, "REPLY-2");
    let last = env.stub.requests.lock().unwrap().last().unwrap().to_string();
    assert!(last.contains("first-turn-question") && !last.contains("SUMMARY-I"));
    // 「沒有發生」的斷言放在下一回合結束之後。
    assert!(!marker.exists(), "Interrupt hook must not run for /compact");
    let after = std::fs::read(env.messages_file().unwrap()).unwrap();
    assert!(after.starts_with(&before) && !String::from_utf8_lossy(&after).contains("compact_"), "only the next turn may be appended");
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

/// SIGINT 位元（信號 2 → 0x2）是否在遮罩中。
#[cfg(target_os = "linux")]
fn sigint_bit(mask: &str) -> bool {
    u64::from_str_radix(mask, 16).unwrap() & 0x2 != 0
}

#[cfg(target_os = "linux")]
#[test]
fn sigint_disposition_is_unchanged_by_compaction() {
    let env = Env::new(None);
    {
        let (_child, out, mut master) = env.spawn();
        type_line(&mut master, "first-turn-question");
        wait_screen(&out, "REPLY-1");
        wait_file_contains(&env, "REPLY-1");
    }
    // 第二個行程以 --resume 啟動，等到出現輸入提示且尚無任何回合時取基準。
    let (mut child, out, mut master) = env.spawn_with(&["--resume", SESSION], None, &[]);
    // 第一個 `❯ ` 是重播的使用者訊息（SA-335）
    wait_until("input prompt", || screen(&out).matches("❯ ").count() >= 2);
    let before = signal_masks(child.id());
    type_line(&mut master, "/compact");
    wait_screen(&out, "Compacted");
    let after = signal_masks(child.id());
    assert!(child.try_wait().unwrap().is_none(), "ommd must still be running");
    assert_eq!(sigint_bit(&before.0), sigint_bit(&after.0), "SIGINT ignore disposition must not change");
    assert_eq!(sigint_bit(&before.1), sigint_bit(&after.1), "SIGINT catch disposition must not change");
}

#[test]
fn copy_after_compaction_copies_the_last_reply_from_before_it() {
    let env = Env::new(None);
    let bin = env.path("clipbin");
    std::fs::create_dir_all(&bin).unwrap();
    let xclip = bin.join("xclip");
    std::fs::write(&xclip, "#!/bin/sh\n/bin/cat > \"$CLIP_FILE\"\n").unwrap();
    std::fs::set_permissions(&xclip, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let clip = env.path("clip.txt");
    let (_child, out, mut master) = env.spawn_with(&["--session-id", SESSION], Some(&bin), &[("CLIP_FILE", clip.to_str().unwrap())]);
    type_line(&mut master, "first-turn-question");
    wait_screen(&out, "REPLY-1");
    type_line(&mut master, "/compact");
    wait_screen(&out, "Compacted");
    type_line(&mut master, "/copy");
    wait_screen(&out, "剪貼簿");
    let copied = std::fs::read_to_string(&clip).unwrap();
    assert!(copied.contains("REPLY-1"), "the last reply before compaction must be copied: {copied:?}");
    assert!(!copied.contains("SUMMARY-I"));
}

#[test]
fn cost_after_compaction_includes_the_summary_request_usage() {
    let env = Env::new(None);
    let (_child, out, mut master) = env.spawn();
    type_line(&mut master, "first-turn-question");
    wait_screen(&out, "REPLY-1");
    type_line(&mut master, "/cost");
    wait_screen(&out, "總輸入 tokens：111");
    type_line(&mut master, "/compact");
    wait_screen(&out, "Compacted");
    type_line(&mut master, "/cost");
    // 111（一般回覆）＋ 9001（摘要請求）
    wait_screen(&out, "總輸入 tokens：9112");
}

#[test]
fn resume_after_compaction_sends_summary_and_not_the_first_turn() {
    let env = Env::new(None);
    {
        let (_child, out, mut master) = env.spawn();
        type_line(&mut master, "first-turn-question");
        wait_screen(&out, "REPLY-1");
        wait_file_contains(&env, "REPLY-1");
        type_line(&mut master, "/compact");
        wait_screen(&out, "Compacted");
        wait_file_contains(&env, "compact_summary");
    }
    // `/resume <名稱>` 只依會話名稱查找：把會話紀錄（<id>.json）的 name 設為測試用名稱。
    let record = find(&env.path("home"), &format!("{SESSION}.json")).expect("session record");
    let mut value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
    value["name"] = json!("sa347-resume");
    std::fs::write(&record, value.to_string()).unwrap();
    let (_child, out, mut master) = env.spawn_with(&[], None, &[]);
    wait_screen(&out, "❯ ");
    type_line(&mut master, "/resume sa347-resume");
    wait_screen(&out, &format!("Session: {SESSION} (loaded)"));
    type_line(&mut master, "next-question");
    wait_screen(&out, "REPLY-2");
    let last = env.stub.requests.lock().unwrap().last().unwrap().to_string();
    assert!(last.contains("SUMMARY-I"), "resumed request must carry the summary");
    assert!(!last.contains("first-turn-question"), "resumed request must not carry the first turn");
}

#[test]
fn esc_during_summary_request_interrupts_and_keeps_history() {
    let env = Env::new(None);
    let (mut child, out, mut master) = env.spawn();
    type_line(&mut master, "first-turn-question");
    wait_screen(&out, "REPLY-1");
    wait_until("REPLY-1 recorded", || env.messages_file().is_some_and(|f| std::fs::read_to_string(f).unwrap_or_default().contains("REPLY-1")));
    let before = std::fs::read(env.messages_file().unwrap()).unwrap();
    env.stub.hang_summary.store(true, Ordering::SeqCst);
    type_line(&mut master, "/compact");
    wait_until("summary request", || env.stub.requests.lock().unwrap().iter().any(|r| r.to_string().contains(SUMMARY_MARK)));
    master.write_all(b"\x1b").unwrap();
    wait_screen(&out, "Compaction interrupted");
    assert!(child.try_wait().unwrap().is_none());
    assert_eq!(std::fs::read(env.messages_file().unwrap()).unwrap(), before, "session file must not change after Esc");
    env.stub.hang_summary.store(false, Ordering::SeqCst);
    // 中斷後命令放回輸入列（FR-310-25）：先以 Ctrl+U 清除。
    type_line(&mut master, "\x15next-question");
    wait_screen(&out, "REPLY-2");
    let last = env.stub.requests.lock().unwrap().last().unwrap().to_string();
    assert!(last.contains("first-turn-question") && !last.contains("SUMMARY-I"));
    let after = std::fs::read(env.messages_file().unwrap()).unwrap();
    assert!(after.starts_with(&before) && !String::from_utf8_lossy(&after).contains("compact_"));
}
