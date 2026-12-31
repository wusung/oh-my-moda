//! D-088（REQ-276 AC-276-13）：互動模式 `/code-review` 背景執行的端到端測試。
//!
//! 在真正的 pty 上執行 `ommd`，模型為 127.0.0.1 的 stub：審查請求卡住直到測試放行，
//! 其他請求立即回應。驗證審查未完成時主對話可得回覆；完成後不需任何輸入就顯示
//! 完成提示、把 task notification 送入主對話並得到主模型回應。
#![cfg(unix)]

use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::AsRawFd;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use crate::d214_support::{is_mode_row, screen::Screen, Term};
#[path = "common/pty.rs"]
mod pty;

const DEADLINE: Duration = Duration::from_secs(60);
const REVIEW_MARK: &str = "You are a code review subagent";

/// 主對話請求 body 與審查放行閘。
#[derive(Default)]
struct Stub {
    main_requests: Mutex<Vec<String>>,
    review_seen: Mutex<bool>,
    released: (Mutex<bool>, Condvar),
}

impl Stub {
    fn release(&self) {
        *self.released.0.lock().unwrap() = true;
        self.released.1.notify_all();
    }
}

fn read_request(stream: &mut TcpStream) -> String {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let text = String::from_utf8_lossy(&buf);
        let Some(pos) = text.find("\r\n\r\n") else { continue };
        let len = text[..pos]
            .lines()
            .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0usize);
        if buf.len() >= pos + 4 + len {
            break;
        }
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn serve(stub: &Stub, mut stream: TcpStream) {
    let req = read_request(&mut stream);
    let (status, body) = if req.starts_with("GET ") {
        ("404 Not Found", "{}".to_string())
    } else {
        let text = if req.contains(REVIEW_MARK) {
            *stub.review_seen.lock().unwrap() = true;
            let gate = stub.released.0.lock().unwrap();
            drop(stub.released.1.wait_while(gate, |open| !*open).unwrap());
            r#"[{"file":"a.rs","line":1,"summary":"D088-FINDING","suggestion":"fix","tags":[]}]"#
        } else if req.contains("You are verifying code review findings") {
            "[1]" // ultra 的驗證輪
        } else {
            stub.main_requests.lock().unwrap().push(req.clone());
            if req.contains("<task-notification>") { "REPLY-TO-NOTIFICATION" } else { "REPLY-TO-HELLO" }
        };
        let msg = serde_json::json!({
            "id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
            "content": [{"type": "text", "text": text}],
            "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
        });
        ("200 OK", msg.to_string())
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
}

fn start_stub() -> (u16, Arc<Stub>) {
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
    (port, stub)
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git").current_dir(dir).args(args).status().unwrap().success();
    assert!(ok, "git {args:?}");
}

/// main 一個 commit，review 分支再一個待審 commit。
fn repo(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")] {
        git(dir, &["config", k, v]);
    }
    for (branch, text) in [("main", "fn a() {}\n"), ("review", "fn a() { panic!() }\n")] {
        if branch != "main" {
            git(dir, &["checkout", "-q", "-b", branch]);
        }
        std::fs::write(dir.join("a.rs"), text).unwrap();
        git(dir, &["add", "a.rs"]);
        git(dir, &["commit", "-q", "-m", branch]);
    }
}

fn ommd(root: &Path, port: u16) -> Command {
    let (home, work) = (root.join("home"), root.join("work"));
    std::fs::create_dir_all(&home).unwrap();
    repo(&work);
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ommd"));
    cmd.current_dir(work)
        .env("HOME", &home)
        .env("OMMD_SESSIONS_DIR", home.join("sessions"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("LC_ALL", "C.UTF-8")
        .env("NO_COLOR", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE");
    cmd
}

struct Pty {
    _child: pty::PtyChild,
    master: File,
    out: Arc<Mutex<Vec<u8>>>,
}

impl Pty {
    fn spawn(cmd: Command) -> Self {
        let (master, slave) = pty::open(None);
        let child = pty::spawn(cmd, &slave);
        let out = Arc::new(Mutex::new(Vec::new()));
        let (mut reader, sink) = (master.try_clone().unwrap(), Arc::clone(&out));
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                sink.lock().unwrap().extend_from_slice(&buf[..n]);
            }
        });
        assert!(master.as_raw_fd() >= 0);
        Self { _child: child, master, out }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.out.lock().unwrap()).replace('\r', "")
    }

    fn send(&mut self, line: &str) {
        self.master.write_all(line.as_bytes()).unwrap();
    }

    fn wait_for(&self, needle: &str) {
        self.wait_until(needle, || self.text().contains(needle));
    }

    fn wait_until(&self, what: &str, ok: impl Fn() -> bool) {
        let start = Instant::now();
        while !ok() {
            assert!(start.elapsed() < DEADLINE, "等不到 {what}；畫面：\n{}", self.text());
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// 主對話請求中 task notification 的 token 數。
fn notified_tokens(request: &str) -> u64 {
    let rest = request.split("<tokens>").nth(1).unwrap_or_else(|| panic!("沒有 <tokens>：{request}"));
    rest.split("</tokens>").next().unwrap().parse().unwrap()
}

/// 模式列顯示的審查已耗秒數。
fn shown_seconds(screen: &Screen) -> Option<u64> {
    let lines = screen.lines();
    let row = lines.iter().find(|l| is_mode_row(l))?;
    row.split(" · code-review ").nth(1)?.split('s').next()?.parse().ok()
}

/// `tokens`：stub 每次回應 input 1＋output 1，`None`＝只要求大於 0。
fn background_flow(command: &str, tokens: Option<u64>) {
    let root = tempfile::tempdir().unwrap();
    let (port, stub) = start_stub();
    let mut pty = Pty::spawn(ommd(root.path(), port));
    pty.wait_for("❯ ");
    pty.send(&format!("{command}\n"));
    pty.wait_for("Running in the background as @code-review");
    pty.wait_until("審查請求", || *stub.review_seen.lock().unwrap());

    // 審查仍卡住：主對話照常得到回覆。
    pty.send("hello\n");
    pty.wait_for("REPLY-TO-HELLO");
    assert!(!pty.text().contains("finished ·"), "{}", pty.text());

    // 放行後不再輸入任何字：完成提示、findings、主模型回應都要自動出現。
    stub.release();
    pty.wait_for("REPLY-TO-NOTIFICATION");
    let text = pty.text();
    assert!(text.contains("Agent \"/code-review\" finished · "), "{text}");
    assert!(text.contains("D088-FINDING"), "{text}");
    assert!(!text.contains(REVIEW_MARK), "審查中間內容不得出現在畫面：{text}");
    let requests = stub.main_requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 2, "{requests:#?}");
    assert!(!requests[0].contains("<task-notification>"), "{}", requests[0]);
    assert!(requests[1].contains("<status>completed</status>") && requests[1].contains("D088-FINDING"), "{}", requests[1]);

    let notified = notified_tokens(&requests[1]);
    assert!(tokens.map_or(notified > 0, |n| notified == n), "tokens={notified}");

    pty.send("/exit\n");
    pty.wait_for("Goodbye!");
}

#[test]
fn code_review_does_not_block_and_notifies_main_chat() {
    background_flow("/code-review", None);
}

#[test]
fn ultra_does_not_block_and_notifies_main_chat() {
    background_flow("/code-review ultra", Some(10)); // 4 個審查代理＋1 次驗證
}

/// D-139：審查期間沒有任何按鍵，模式列的已耗秒數仍持續增加；完成後消失。
#[test]
fn elapsed_time_grows_while_idle_and_disappears_when_done() {
    let root = tempfile::tempdir().unwrap();
    let (port, stub) = start_stub();
    let mut cmd = ommd(root.path(), port);
    cmd.env("TERM", "xterm-256color");
    let mut term = Term::spawn(cmd, (100, 30));
    assert_eq!(shown_seconds(&term.screen()), None);
    term.send("/code-review\r");
    term.wait("審查秒數", |s| shown_seconds(s).is_some());
    let first = shown_seconds(&term.screen()).unwrap();
    term.wait("秒數增加", |s| shown_seconds(s).is_some_and(|n| n >= first + 2));
    assert!(stub.main_requests.lock().unwrap().is_empty());

    stub.release();
    term.wait("審查結果與閒置的模式列", |s| {
        s.all().iter().any(|l| l.contains("REPLY-TO-NOTIFICATION"))
            && s.lines().iter().any(|l| is_mode_row(l))
            && shown_seconds(s).is_none()
    });
}

/// 管線輸入在審查完成前就 EOF：結果仍交付後才結束。
#[test]
fn piped_eof_waits_for_review() {
    let root = tempfile::tempdir().unwrap();
    let (port, stub) = start_stub();
    let mut child =
        ommd(root.path(), port).arg("--interactive").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"/code-review\n").unwrap();
    let start = Instant::now();
    while !*stub.review_seen.lock().unwrap() {
        assert!(start.elapsed() < DEADLINE, "沒有審查請求");
        std::thread::sleep(Duration::from_millis(20));
    }
    stub.release();
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("D088-FINDING") && text.contains("REPLY-TO-NOTIFICATION"), "{text}");
}
