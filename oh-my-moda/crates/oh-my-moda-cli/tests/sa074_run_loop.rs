//! SA-074 Redo（2026-12-20）REQ-016：`--run` agentic loop。
//! - AC-016-01：`ommd --run --print "<p>"` 進互動、顯示提示符，初始 prompt 必須送給模型
//!   （mock 收到請求並回 `ECHO[<p>]`），輸入 `exit` 後 rc 0。
//! - FR-016-03：`--run` 提示列上 Ctrl+C 第一次提示、第二次正常結束，rc 0。
//! 以 POSIX pty 啟動（同 sa202_interactive_tools.rs 的做法）。
#![cfg(unix)]

use std::ffi::CString;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 回 `ECHO[<最後 user 文字>]` 的 Messages API mock；回傳 (port, 請求數)。
fn start_mock() -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut s) = stream else { break };
            let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
            let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
            while let Ok(n) = s.read(&mut tmp) {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
                let text = String::from_utf8_lossy(&buf).to_string();
                if let Some(pos) = text.find("\r\n\r\n") {
                    let len = text[..pos].to_lowercase().lines()
                        .find_map(|l| l.strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0)))
                        .unwrap_or(0usize);
                    if buf.len() >= pos + 4 + len {
                        break;
                    }
                }
            }
            if buf.starts_with(b"GET ") {
                // D-060：ommd 先打 GET /v1/models 取模型上限；回 404，不計入 mock hits
                let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                continue;
            }
            counter.fetch_add(1, Ordering::SeqCst);
            let text = String::from_utf8_lossy(&buf).to_string();
            let body: serde_json::Value = text.find("\r\n\r\n")
                .and_then(|p| serde_json::from_str(&text[p + 4..]).ok())
                .unwrap_or_default();
            let last = &body["messages"].as_array().and_then(|m| m.last().cloned()).unwrap_or_default()["content"];
            let user = match last {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Array(b) => b.iter().filter_map(|x| x["text"].as_str()).collect(),
                _ => String::new(),
            };
            let payload = serde_json::json!({
                "id": "msg_mock", "type": "message", "role": "assistant", "model": "mock",
                "content": [{"type": "text", "text": format!("ECHO[{}]", user.trim())}],
                "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}
            }).to_string();
            let _ = write!(s, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}", payload.len(), payload);
        }
    });
    (port, hits)
}

struct Pty {
    master: i32,
    pid: libc::pid_t,
    out: Vec<u8>,
    _home: tempfile::TempDir,
}

impl Pty {
    fn spawn(args: &[&str], port: u16) -> Pty {
        let home = tempfile::tempdir().unwrap();
        let mut envs = vec![
            format!("HOME={}", home.path().display()),
            format!("OMMD_BASE_URL=http://127.0.0.1:{port}"),
            "OMMD_AUTH_TOKEN=test-fake-token".to_string(),
            "OMMD_MODEL=mock".to_string(),
            "OMMD_TRUST_WORKSPACE=1".to_string(),
            "NO_COLOR=1".to_string(),
        ];
        if let Ok(p) = std::env::var("PATH") {
            envs.push(format!("PATH={p}"));
        }
        let mut argv_c = vec![CString::new(BIN).unwrap()];
        argv_c.extend(args.iter().map(|a| CString::new(*a).unwrap()));
        let env_c: Vec<CString> = envs.iter().map(|e| CString::new(e.as_str()).unwrap()).collect();
        let mut argv: Vec<*const libc::c_char> = argv_c.iter().map(|c| c.as_ptr()).collect();
        argv.push(std::ptr::null());
        let mut envp: Vec<*const libc::c_char> = env_c.iter().map(|c| c.as_ptr()).collect();
        envp.push(std::ptr::null());
        unsafe {
            let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
            assert!(master >= 0 && libc::grantpt(master) == 0 && libc::unlockpt(master) == 0);
            let slave = libc::open(libc::ptsname(master), libc::O_RDWR | libc::O_NOCTTY);
            assert!(slave >= 0);
            let pid = libc::fork();
            assert!(pid >= 0);
            if pid == 0 {
                libc::setsid();
                for fd in 0..3 {
                    libc::dup2(slave, fd);
                }
                libc::ioctl(0, libc::TIOCSCTTY, 0);
                libc::close(slave);
                libc::close(master);
                libc::execve(argv[0], argv.as_ptr(), envp.as_ptr());
                libc::_exit(127);
            }
            libc::close(slave);
            let flags = libc::fcntl(master, libc::F_GETFL);
            libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK);
            Pty { master, pid, out: Vec::new(), _home: home }
        }
    }

    fn pump(&mut self) {
        let mut buf = [0u8; 4096];
        loop {
            let n = unsafe { libc::read(self.master, buf.as_mut_ptr() as *mut _, buf.len()) };
            if n <= 0 {
                return;
            }
            self.out.extend_from_slice(&buf[..n as usize]);
        }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.out).replace('\r', "")
    }

    fn wait_for(&mut self, needle: &str) -> bool {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(20) {
            self.pump();
            if self.text().contains(needle) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    fn send(&self, s: &[u8]) {
        unsafe { libc::write(self.master, s.as_ptr() as *const _, s.len()) };
    }

    /// 等程序自行結束；回傳 exit code（被訊號殺掉＝`Some(128+sig)`，逾時＝`None`）。
    fn wait_exit(&mut self) -> Option<i32> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(20) {
            self.pump();
            let mut status = 0;
            if unsafe { libc::waitpid(self.pid, &mut status, libc::WNOHANG) } == self.pid {
                self.pid = 0;
                return Some(if libc::WIFEXITED(status) { libc::WEXITSTATUS(status) } else { 128 + libc::WTERMSIG(status) });
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        None
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        unsafe {
            if self.pid > 0 {
                libc::kill(self.pid, libc::SIGKILL);
                libc::waitpid(self.pid, std::ptr::null_mut(), 0);
            }
            libc::close(self.master);
        }
    }
}

#[test]
fn ac016_01_run_with_print_sends_initial_prompt_then_exit_rc0() {
    let (port, hits) = start_mock();
    let mut pty = Pty::spawn(&["--run", "--print", "sa074ping"], port);
    assert!(pty.wait_for("ECHO[sa074ping]"), "初始 prompt 未送模型：{}", pty.text());
    assert_eq!(hits.load(Ordering::SeqCst), 1, "mock 應收到 1 個請求");
    assert!(pty.wait_for("❯ "), "未顯示提示符：{}", pty.text());
    pty.send(b"exit\r");
    assert_eq!(pty.wait_exit(), Some(0), "exit 後應 rc 0：{}", pty.text());
}

#[test]
fn fr016_03_ctrl_c_twice_at_run_prompt_exits_rc0() {
    let (port, hits) = start_mock();
    let mut pty = Pty::spawn(&["--run"], port);
    assert!(pty.wait_for("❯ "), "未顯示提示符：{}", pty.text());
    std::thread::sleep(Duration::from_millis(300));
    pty.send(b"\x03");
    assert!(pty.wait_for("Press Ctrl-C again to exit"), "第一次 Ctrl+C 未提示：{}", pty.text());
    pty.send(b"\x03");
    assert_eq!(pty.wait_exit(), Some(0), "第二次 Ctrl+C 應正常結束 rc 0：{}", pty.text());
    assert_eq!(hits.load(Ordering::SeqCst), 0);
}
