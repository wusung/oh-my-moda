//! D-106（REQ-168 B 節）CLI 驗收：重試提示、等待中斷、用盡後的結束碼、`CLAUDE_CODE_MAX_RETRIES`。
//!
//! 假端點依序回覆腳本；HOME 為 tempdir，只用假 token。需要長等待的案例用 `Retry-After: 30`。
#![cfg(unix)]

use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::FromRawFd;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(20);

#[derive(Clone, Copy)]
enum Act {
    Ok,
    /// 429；`Some(秒)` 帶 `Retry-After`。
    Limited(Option<u32>),
}

struct Stub {
    port: u16,
    /// 每個 POST 的 `model`。
    models: Arc<Mutex<Vec<String>>>,
}

impl Stub {
    /// 依序回覆，超出時重複最後一筆；`GET`（模型清單）回 404 且不計入。
    fn start(script: &'static [Act]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let models = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&models);
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let Some(body) = read_post(&mut stream) else {
                    let _ = stream.write_all(b"HTTP/1.1 404 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
                    continue;
                };
                let i = {
                    let mut log = log.lock().unwrap();
                    log.push(body["model"].as_str().unwrap_or_default().to_string());
                    log.len() - 1
                };
                respond(&mut stream, script[i.min(script.len() - 1)]);
            }
        });
        Self { port, models }
    }

    fn requests(&self) -> usize {
        self.models.lock().unwrap().len()
    }
}

fn respond(stream: &mut TcpStream, act: Act) {
    let (status, extra, body) = match act {
        Act::Ok => (
            200,
            String::new(),
            serde_json::json!({"content": [{"type": "text", "text": "pong"}], "stop_reason": "end_turn",
                "usage": {"input_tokens": 1, "output_tokens": 1}}),
        ),
        Act::Limited(after) => (
            429,
            after.map(|s| format!("retry-after: {s}\r\n")).unwrap_or_default(),
            serde_json::json!({"error": {"type": "rate_limit_error", "message": "slow down"}}),
        ),
    };
    let body = body.to_string();
    let _ = write!(
        stream,
        "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\n{extra}content-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
}

/// 讀完一個請求；非 POST 回 `None`。
fn read_post(stream: &mut TcpStream) -> Option<serde_json::Value> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    loop {
        let n = stream.read(&mut tmp).ok().filter(|&n| n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head.lines().find_map(|l| l.strip_prefix("content-length:")).map_or(0, |v| v.trim().parse().unwrap());
        if buf.len() >= end + 4 + len {
            return head.starts_with("post").then(|| serde_json::from_slice(&buf[end + 4..]).unwrap_or_default());
        }
    }
}

fn ommd(home: &std::path::Path, stub: &Stub) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(home)
        .env("HOME", home)
        .env("OMMD_SESSIONS_DIR", home.join("sessions"))
        .env("OMMD_MEMORY_DIR", home.join("memory"))
        .env("OMMD_INTERRUPT_DIR", home.join("interrupts"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{}", stub.port))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "main-model")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("LC_ALL", "C.UTF-8")
        .env("NO_COLOR", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("CLAUDE_CODE_MAX_RETRIES")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

fn print(stub: &Stub, args: &[&str], max_retries: Option<&str>) -> Output {
    let home = tempfile::tempdir().unwrap();
    let mut cmd = ommd(home.path(), stub);
    if let Some(n) = max_retries {
        cmd.env("CLAUDE_CODE_MAX_RETRIES", n);
    }
    cmd.args(["-p", "hi"]).args(args).output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn wait_until(what: &str, mut ok: impl FnMut() -> bool) {
    let start = Instant::now();
    while !ok() {
        assert!(start.elapsed() < DEADLINE, "等不到 {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// AC-168-28（`-p`）：提示在 stderr；三種輸出格式的 stdout 都不受影響。
#[test]
fn ac28_print_notice_goes_to_stderr_only() {
    const NOTICE: &str = "HTTP 429 · retrying in 1s · attempt 1/10";
    for format in ["text", "json", "stream-json"] {
        let stub = Stub::start(&[Act::Limited(None), Act::Ok]);
        let out = print(&stub, &["--output-format", format], None);
        let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
        assert!(out.status.success(), "{format}: {stderr}");
        assert!(stderr.contains(NOTICE), "{format}: {stderr}");
        assert!(!stdout.contains("retrying"), "{format}: {stdout}");
        match format {
            "text" => assert_eq!(stdout.trim(), "pong"),
            "json" => {
                let v: serde_json::Value = serde_json::from_str(stdout.trim()).expect("單一 JSON");
                assert_eq!(v["result"], "pong");
            }
            _ => {
                let types: Vec<String> = stdout
                    .lines()
                    .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
                    .map(|v| format!("{}/{}", v["type"].as_str().unwrap(), v["subtype"].as_str().unwrap_or("")))
                    .collect();
                assert_eq!(types, ["system/init", "assistant/", "result/success"], "{stdout}");
            }
        }
        assert_eq!(stub.requests(), 2);
    }
}

/// AC-168-29（`-p`）：等待中收到 SIGINT／SIGTERM，1 秒內以非零碼結束，不再送請求。
#[test]
fn ac29_print_wait_is_interruptible() {
    for signal in [libc::SIGINT, libc::SIGTERM] {
        let stub = Stub::start(&[Act::Limited(Some(30))]);
        let home = tempfile::tempdir().unwrap();
        let mut child = ommd(home.path(), &stub).args(["-p", "hi"]).spawn().unwrap();
        let mut stderr = child.stderr.take().unwrap();
        let mut seen = Vec::new();
        while !text(&seen).contains("retrying in") {
            let mut buf = [0u8; 1024];
            let n = stderr.read(&mut buf).unwrap();
            assert!(n > 0, "沒有重試提示：{}", text(&seen));
            seen.extend_from_slice(&buf[..n]);
        }
        // SAFETY: 對自己產生的子程序送訊號。
        unsafe { libc::kill(child.id() as libc::pid_t, signal) };
        let start = Instant::now();
        wait_until("程序結束", || child.try_wait().unwrap().is_some());
        assert!(start.elapsed() < Duration::from_secs(1), "{:?}", start.elapsed());
        assert!(!child.wait().unwrap().success());
        assert_eq!(stub.requests(), 1);
    }
}

/// AC-168-30：429 用盡 → 非零碼、原錯誤與次數；fallback 模型收到 0 個請求。
#[test]
fn ac30_exhausted_429_exits_nonzero_without_fallback() {
    let stub = Stub::start(&[Act::Limited(None)]);
    let out = print(&stub, &["--fallback-model", "other-model"], Some("1"));
    let stderr = text(&out.stderr);
    assert!(!out.status.success());
    assert!(stderr.contains("HTTP 429") && stderr.contains("slow down"), "{stderr}");
    assert!(stderr.contains("gave up after 1 retry"), "{stderr}");
    assert_eq!(*stub.models.lock().unwrap(), ["main-model", "main-model"]);
}

/// NFR-168-03：無效的 `CLAUDE_CODE_MAX_RETRIES` 啟動即報錯，不送請求。
#[test]
fn invalid_max_retries_fails_at_startup() {
    let stub = Stub::start(&[Act::Ok]);
    for value in ["0", "-1", "abc"] {
        let out = print(&stub, &[], Some(value));
        let stderr = text(&out.stderr);
        assert!(!out.status.success(), "{value}");
        assert!(stderr.contains("CLAUDE_CODE_MAX_RETRIES") && stderr.contains(value), "{stderr}");
        assert!(stderr.contains("positive integer") && !stderr.contains("panicked"), "{stderr}");
    }
    assert_eq!(stub.requests(), 0);
}

/// 以 pty 為控制終端執行的互動 ommd；`\x03` 由終端轉成 SIGINT。
struct Pty {
    child: Child,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Pty {
    fn spawn(mut cmd: Command) -> Self {
        let (mut master, mut slave) = (0, 0);
        // SAFETY: openpty 寫入兩個有效 fd，之後各由一個 File 擁有。
        let (master, slave) = unsafe {
            let null = std::ptr::null_mut::<libc::c_void>();
            assert_eq!(libc::openpty(&mut master, &mut slave, null.cast(), null.cast(), null.cast()), 0);
            libc::fcntl(master, libc::F_SETFD, libc::FD_CLOEXEC);
            (File::from_raw_fd(master), File::from_raw_fd(slave))
        };
        let io = || Stdio::from(slave.try_clone().unwrap());
        cmd.stdin(io()).stdout(io()).stderr(io());
        // SAFETY: setsid／ioctl 皆為 async-signal-safe；fd 0 已是 pty slave。
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = cmd.spawn().unwrap();
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        Self { child, master, out }
    }

    fn screen(&self) -> String {
        text(&self.out.lock().unwrap())
    }

    fn send(&mut self, keys: &str) {
        self.master.write_all(keys.as_bytes()).unwrap();
    }

    /// 等到 `from` 之後的輸出含 `needle`。
    fn wait_for(&self, from: usize, needle: &str) {
        let start = Instant::now();
        while !text(&self.out.lock().unwrap()[from..]).contains(needle) {
            assert!(start.elapsed() < DEADLINE, "等不到 {needle:?}；畫面：\n{}", self.screen());
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn mark(&self) -> usize {
        self.out.lock().unwrap().len()
    }

    /// 等待重試中按下 `key`：1 秒內回到提示列、程序仍在，且能送出下一則訊息。
    fn interrupt_and_continue(&mut self, key: &str, stub: &Stub) {
        let requests = stub.requests();
        let mark = self.mark();
        self.send(key);
        let start = Instant::now();
        self.wait_for(mark, "Interrupted");
        self.wait_for(mark, "❯ ");
        assert!(start.elapsed() < Duration::from_secs(1), "{:?}", start.elapsed());
        assert!(self.child.try_wait().unwrap().is_none(), "程序不得結束");
        assert_eq!(stub.requests(), requests, "中斷後不得再送請求");
        let mark = self.mark();
        self.send("again\n");
        self.wait_for(mark, "pong");
        assert_eq!(stub.requests(), requests + 1);
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// AC-168-28、29（互動模式）：提示在進度列並倒數；Ctrl+C 或 Esc 回到提示列，程序不結束。
#[test]
fn ac28_ac29_interactive_notice_and_interrupt() {
    for key in ["\x03", "\x1b"] {
        let stub = Stub::start(&[Act::Limited(Some(30)), Act::Ok]);
        let home = tempfile::tempdir().unwrap();
        let mut pty = Pty::spawn(ommd(home.path(), &stub));
        pty.wait_for(0, "❯ ");
        let mark = pty.mark();
        pty.send("hello\n");
        pty.wait_for(mark, "HTTP 429 · retrying in ");
        pty.wait_for(mark, "s · attempt 1/10");
        let line = pty.screen();
        assert!(line.contains("Thinking ("), "提示應接在進度列：{line}");
        pty.interrupt_and_continue(key, &stub);
    }
}

/// `/goal` 評估請求等待重試時同樣可用 Ctrl+C 中斷。
#[test]
fn goal_evaluation_wait_is_interruptible() {
    let stub = Stub::start(&[Act::Ok, Act::Limited(Some(30)), Act::Ok]);
    let home = tempfile::tempdir().unwrap();
    let mut pty = Pty::spawn(ommd(home.path(), &stub));
    pty.wait_for(0, "❯ ");
    let mark = pty.mark();
    pty.send("/goal say pong\n");
    pty.wait_for(mark, "HTTP 429 · retrying in ");
    assert_eq!(stub.requests(), 2);
    let requests = stub.requests();
    let mark = pty.mark();
    pty.send("\x03");
    pty.wait_for(mark, "Interrupted");
    pty.wait_for(mark, "❯ ");
    assert!(pty.child.try_wait().unwrap().is_none(), "程序不得結束");
    assert_eq!(stub.requests(), requests);
}
