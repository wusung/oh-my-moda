//! 互動模式（真實 PTY）：AC-184-10、24、25。

use crate::moda_key::{blocked_message, with_moda_key, SOURCES};
use crate::pty::{self, PtyChild};
use crate::support::{count, Output, Sandbox, A, IGNORED, M};
use std::fs::File;
use std::io::{Read, Write};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(60);

struct Session {
    child: PtyChild,
    master: File,
    out: Vec<u8>,
}

impl Session {
    fn start(sb: &Sandbox) -> Self {
        let (master, slave) = pty::open(None);
        pty::set_nonblocking(&master);
        let mut cmd = sb.command(&["--prompt-suggestions", "false"]);
        cmd.env("TERM", "xterm-256color").env("NO_COLOR", "1");
        Self { child: pty::spawn(cmd, &slave), master, out: Vec::new() }
    }

    fn text(&mut self) -> String {
        let mut buf = [0u8; 4096];
        while let Ok(n @ 1..) = self.master.read(&mut buf) {
            self.out.extend_from_slice(&buf[..n]);
        }
        String::from_utf8_lossy(&self.out).replace('\r', "")
    }

    #[track_caller]
    fn wait(&mut self, what: &str, mut done: impl FnMut(&str) -> bool) {
        let deadline = Instant::now() + LIMIT;
        loop {
            let text = self.text();
            if done(&text) {
                return;
            }
            assert!(Instant::now() < deadline, "等不到 {what}；畫面：\n{text}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// 送出一行；等 `needle` 在送出之後才出現，回傳這段新輸出（D-234：不比對先前殘留的文字）。
    #[track_caller]
    fn send(&mut self, line: &str, needle: &str) -> String {
        let from = self.text().len();
        self.master.write_all(format!("{line}\n").as_bytes()).unwrap();
        self.wait(needle, |t| t.get(from..).is_some_and(|new| new.contains(needle)));
        self.text()[from..].to_string()
    }

    #[track_caller]
    fn exit_code(&mut self) -> Option<i32> {
        let deadline = Instant::now() + LIMIT;
        loop {
            let text = self.text();
            if let Some(status) = self.child.try_wait().unwrap() {
                return status.code();
            }
            assert!(Instant::now() < deadline, "沒有結束；畫面：\n{text}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn output(&mut self) -> Output {
        Output { code: None, stdout: self.text(), stderr: String::new() }
    }
}

/// AC-184-10（互動）：送出 `<M>`，提示一次。
#[test]
fn ac10_interactive_uses_the_moda_key() {
    let sb = Sandbox::ommd_endpoint().with("ANTHROPIC_API_KEY", A).with("MODA_API_KEY", M);
    let mut s = Session::start(&sb);
    s.wait("提示列", |t| t.contains("❯ "));
    s.send("first", "pong");
    s.send("second", "pong");
    s.send("/exit", "Goodbye!");
    let o = s.output();
    sb.assert_only_key(M, &o);
    assert_eq!(count(&o.stdout, IGNORED), 1, "{}", o.stdout);
    sb.assert_absent(A, &o);
    sb.assert_not_printed(M, &o);
}

/// AC-184-24（互動）：啟動時報錯並結束。
#[test]
fn ac24_interactive_start_is_blocked() {
    for source in SOURCES {
        let sb = with_moda_key(Sandbox::anthropic_endpoint(), source);
        let mut s = Session::start(&sb);
        let code = s.exit_code();
        let o = s.output();
        assert_eq!((code, sb.stub.hits()), (Some(1), 0), "{source}：{}", o.stdout);
        assert!(o.stdout.contains(&blocked_message(source)), "{source}：{}", o.stdout);
        assert!(!o.stdout.contains("❯ "), "{source}：{}", o.stdout);
        sb.assert_absent(M, &o);
    }
}

/// AC-184-25：會話中途 `/login` 存入 moda 金鑰，下一次送出報錯，會話繼續。
#[test]
fn ac25_login_during_a_session_blocks_the_next_request() {
    let sb = Sandbox::anthropic_endpoint().with("ANTHROPIC_API_KEY", A);
    let mut s = Session::start(&sb);
    s.wait("提示列", |t| t.contains("❯ "));
    s.send("first", "pong");
    sb.assert_only_key(A, &s.output());
    let sent = sb.stub.hits();

    s.send("/login moda", "的 API 金鑰");
    s.send(M, "已登入提供者");
    let new = s.send("second", "To use this endpoint with ommd");
    assert!(new.contains(blocked_message("ommd auth login").trim_start_matches("Error: ").trim_end()), "{new}");
    assert_eq!(sb.stub.hits(), sent, "報錯後不得送出請求");

    assert!(s.child.try_wait().unwrap().is_none(), "會話應仍在執行");
    s.send("/exit", "Goodbye!");
    let shown = s.text();
    assert!(!shown.contains(M) && !shown.contains(A), "{shown}");
    assert!(sb.stub.requests().iter().all(|r| !r.contains(M)), "stub 不得收到 moda 金鑰");
}

/// 會話中途改 `~/.claude/settings.json`：用戶端的端點不變，新設定的金鑰不得送往舊端點。
#[test]
fn changing_the_endpoint_setting_does_not_redirect_keys() {
    let sb = Sandbox::new().with("ANTHROPIC_API_KEY", A);
    sb.claude_env(serde_json::json!({"ANTHROPIC_BASE_URL": sb.stub.url()}));
    let sb = sb.with("MODA_API_KEY", M);
    let mut s = Session::start(&sb);
    s.wait("提示列", |t| t.contains("❯ "));
    s.send("first", "pong");
    // 之後才解析端點時會得到 OMMD_BASE_URL，ANTHROPIC_API_KEY 因此被忽略、改用 moda 金鑰。
    sb.claude_env(serde_json::json!({"OMMD_BASE_URL": "http://127.0.0.1:9"}));
    s.send("second", "pong");
    s.send("/exit", "Goodbye!");
    let o = s.output();
    sb.assert_only_key(A, &o);
    sb.assert_absent(M, &o);
}
