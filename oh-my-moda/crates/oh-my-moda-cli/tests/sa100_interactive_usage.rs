//! SA-100（REQ-081 AC-081-01、03～05）：互動 `/usage` 在真正的 pty 上的端到端測試。
//!
//! 模型與用量端點都是 127.0.0.1 的 stub；會話目錄先放一份高用量 MCP 會話歷史。
#![cfg(unix)]

use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(40);
const SESSION: &str = "5a100000-0000-4000-8000-000000000001";
const HINT: &str = "按鍵：d＝24h";

#[derive(Default)]
struct Stub {
    rate_limited: AtomicBool,
    usage_gets: AtomicUsize,
    posts: AtomicUsize,
}

fn read_request(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n @ 1..) = stream.read(&mut tmp) {
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0usize);
        if buf.len() >= pos + 4 + len {
            return head;
        }
    }
    String::new()
}

fn serve(stub: &Stub, mut stream: TcpStream) {
    let head = read_request(&mut stream);
    let (status, body) = if head.starts_with("get /usage") {
        stub.usage_gets.fetch_add(1, Ordering::SeqCst);
        if stub.rate_limited.load(Ordering::SeqCst) {
            ("429 Too Many Requests", "{}".to_string())
        } else {
            ("200 OK", r#"{"five_hour":{"utilization":42.0},"seven_day":{"utilization":17.0}}"#.to_string())
        }
    } else if head.starts_with("post ") {
        stub.posts.fetch_add(1, Ordering::SeqCst);
        let msg = serde_json::json!({
            "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
            "content": [{"type": "text", "text": "REPLY."}], "stop_reason": "end_turn",
            "usage": {"input_tokens": 1000, "output_tokens": 1000}
        });
        ("200 OK", msg.to_string())
    } else {
        ("404 Not Found", "{}".to_string())
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
}

struct Env {
    root: tempfile::TempDir,
    port: u16,
    stub: Arc<Stub>,
}

impl Env {
    fn new() -> Self {
        let root = tempfile::Builder::new().prefix("ommd-sa100-").tempdir().unwrap();
        for dir in ["home", "work", "sessions"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        let call = serde_json::json!({"type": "assistant", "text": "", "tool_calls": [
            {"id": "c1", "name": "mcp__bigdata__query", "arguments": {}}]});
        let result = serde_json::json!({"type": "tool_result", "tool_call_id": "c1", "content": "r".repeat(80_000)});
        let history = root.path().join("sessions/5a100000-0000-4000-8000-0000000000ff.messages.jsonl");
        std::fs::write(history, format!("{call}\n{result}\n")).unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stub = Arc::new(Stub::default());
        let shared = Arc::clone(&stub);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let stub = Arc::clone(&shared);
                std::thread::spawn(move || serve(&stub, stream));
            }
        });
        Self { root, port, stub }
    }

    fn ommd(&self) -> Command {
        let base = format!("http://127.0.0.1:{}", self.port);
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
        cmd.current_dir(self.root.path().join("work"))
            .env("HOME", self.root.path().join("home"))
            .env("OMMD_SESSIONS_DIR", self.root.path().join("sessions"))
            .env("OMMD_USAGE_ENDPOINT", format!("{base}/usage"))
            .env("OMMD_BASE_URL", base)
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "claude-sonnet-4")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("LC_ALL", "C.UTF-8")
            .env("NO_COLOR", "1");
        for key in ["OMMD_API_KEY", "MODA_API_KEY", "OMMD_SETTINGS_FILE", "OMMD_SESSION_ID", "OMMD_MANAGED_SETTINGS_FILE"] {
            cmd.env_remove(key);
        }
        cmd
    }
}

struct Pty {
    child: Child,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Pty {
    /// 終端大小未知：逐行輸出。
    fn spawn(cmd: Command) -> Self {
        Self::spawn_sized(cmd, 0)
    }

    /// `rows` 夠高時使用固定底部區（SA-210），否則逐行輸出。
    fn spawn_sized(mut cmd: Command, rows: u16) -> Self {
        cmd.env("TERM", "xterm-256color");
        let (mut master, mut slave) = (0, 0);
        // SAFETY: openpty 寫入兩個有效 fd，之後各由一個 File 擁有。
        let (master, slave) = unsafe {
            let null = std::ptr::null_mut::<libc::c_void>();
            assert_eq!(libc::openpty(&mut master, &mut slave, null.cast(), null.cast(), null.cast()), 0);
            libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
            (File::from_raw_fd(master), File::from_raw_fd(slave))
        };
        if rows > 0 {
            resize(&master, rows);
        }
        let io = || Stdio::from(slave.try_clone().unwrap());
        let child = cmd.stdin(io()).stdout(io()).stderr(io()).spawn().unwrap();
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        let pty = Self { child, master, out };
        pty.wait_after(0, "❯ ");
        pty
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).replace('\r', "")
    }

    /// 等 `needle` 與其後的提示列出現在 `from` 之後，回傳這段新輸出。
    fn wait_after(&self, from: usize, needle: &str) -> String {
        let start = Instant::now();
        loop {
            let fresh = self.text().get(from..).unwrap_or_default().to_string();
            if fresh.split_once(needle).is_some_and(|(_, rest)| needle == "❯ " || rest.contains("❯ ")) {
                return fresh;
            }
            assert!(start.elapsed() < DEADLINE, "等不到 {needle}；畫面：\n{}", self.text());
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// 送出位元組，等 `needle` 與下一個提示列；回傳新輸出。
    fn send(&mut self, bytes: &str, needle: &str) -> String {
        let from = self.text().len();
        self.master.write_all(bytes.as_bytes()).unwrap();
        self.wait_after(from, needle)
    }
}

fn resize(master: &File, rows: u16) {
    let ws = libc::winsize { ws_row: rows, ws_col: 160, ws_xpixel: 0, ws_ypixel: 0 };
    // SAFETY: master 是有效的 pty fd，ioctl 只讀取 ws。
    assert_eq!(unsafe { libc::ioctl(master.as_raw_fd(), libc::TIOCSWINSZ, &ws) }, 0);
}

impl Drop for Pty {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 只留用量內容（標題到按鍵提示），去掉指令回顯與提示列。
fn body(out: &str) -> &str {
    let start = out.find("ommd usage\n").unwrap_or_else(|| panic!("沒有用量內容：{out}"));
    let end = out.find(HINT).unwrap_or_else(|| panic!("沒有按鍵提示：{out}"));
    &out[start..end]
}

#[test]
fn interactive_usage_shows_plan_breakdown_and_aliases() {
    let env = Env::new();
    let mut cmd = env.ommd();
    cmd.args(["--session-id", SESSION]);
    let mut pty = Pty::spawn(cmd);
    pty.send("hello\n", "REPLY.");
    let posts = env.stub.posts.load(Ordering::SeqCst);

    let usage = pty.send("/usage\n", HINT);
    assert!(usage.contains("claude-sonnet-4:") && usage.contains("output: 1000 tokens"), "{usage}");
    assert!(!usage.contains("$0.0000"), "{usage}");
    assert!(usage.contains("[####......] 42%"), "{usage}");
    assert!(usage.contains("近 24 小時") && usage.contains("MCP server bigdata"), "{usage}");
    for alias in ["/cost\n", "/stats\n"] {
        assert_eq!(body(&pty.send(alias, HINT)), body(&usage), "{alias}");
    }
    assert!(pty.send("/usage-credits\n", "Usage credits").contains("管理超額用量額度"));
    assert_eq!(env.stub.posts.load(Ordering::SeqCst), posts, "用量指令不得送模型請求");
}

#[test]
fn keys_switch_window_and_retry_without_enter() {
    keys_work(0);
}

#[test]
fn keys_switch_window_and_retry_in_the_fixed_bottom_bar() {
    keys_work(40);
}

/// 等待按鍵期間縮放終端：逐行輸出與固定底部區互換後按鍵仍有效。
#[test]
fn keys_survive_switching_between_plain_output_and_bottom_bar() {
    const SET_REGION: &str = "\x1b[1;34r"; // 40 列扣掉 6 列底部區
    let env = Env::new();
    let mut cmd = env.ommd();
    cmd.args(["--session-id", SESSION]);
    let mut pty = Pty::spawn_sized(cmd, 6);
    pty.send("/usage\n", HINT);
    assert!(!pty.text().contains(SET_REGION));

    let from = pty.text().len();
    resize(&pty.master, 40);
    pty.wait_after(from, SET_REGION);
    assert!(pty.send("w", HINT).contains("近 7 天"));

    let from = pty.text().len();
    resize(&pty.master, 6);
    pty.wait_after(from, "❯ ");
    assert!(pty.send("d", HINT).contains("近 24 小時"));
}

fn keys_work(rows: u16) {
    let env = Env::new();
    let mut cmd = env.ommd();
    cmd.args(["--session-id", SESSION]);
    let mut pty = Pty::spawn_sized(cmd, rows);

    // 沒有快照時 429 → 明確錯誤；恢復後按 r 重試成功。
    env.stub.rate_limited.store(true, Ordering::SeqCst);
    let failed = pty.send("/usage\n", HINT);
    assert!(failed.contains("Plan usage：錯誤") && failed.contains("429"), "{failed}");
    env.stub.rate_limited.store(false, Ordering::SeqCst);
    assert!(pty.send("r", HINT).contains("42%"));

    assert!(pty.send("w", HINT).contains("近 7 天"));
    // 有快照時 429 → last-known；r 保留 7 天視窗。
    env.stub.rate_limited.store(true, Ordering::SeqCst);
    let last_known = pty.send("r", HINT);
    assert!(last_known.contains("Showing last-known usage") && last_known.contains("快照年齡"), "{last_known}");
    assert!(last_known.contains("42%") && last_known.contains("近 7 天"), "{last_known}");
    assert!(pty.send("d", HINT).contains("近 24 小時"));
    assert_eq!(env.stub.usage_gets.load(Ordering::SeqCst), 5);

    // 以快捷鍵字母開頭的一般輸入不被吃掉。
    let typed = pty.send("do it\n", "REPLY.");
    assert!(typed.contains("do it") && !typed.contains(HINT), "{typed}");
    assert_eq!(pty.text().contains("\x1b[1;34r"), rows == 40, "底部區是否啟用與終端大小不符");
    let history = env.root.path().join(format!("sessions/{SESSION}.messages.jsonl"));
    assert!(std::fs::read_to_string(history).unwrap().contains("\"do it\""));
}

#[test]
fn print_mode_handles_aliases_without_model_requests() {
    let env = Env::new();
    for prompt in ["/usage", "/cost", "/stats", "/usage w", "/usage-credits"] {
        let out = env.ommd().args(["-p", prompt]).stdin(Stdio::null()).output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        let want = match prompt {
            "/usage-credits" => "Usage credits",
            "/usage w" => "近 7 天",
            _ => "近 24 小時",
        };
        assert!(text.contains(want), "{prompt}: {text}");
    }
    assert_eq!(env.stub.posts.load(Ordering::SeqCst), 0);
}
