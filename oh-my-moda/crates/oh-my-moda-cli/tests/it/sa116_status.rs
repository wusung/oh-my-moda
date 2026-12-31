//! SA-116（REQ-097）：互動 `/status` 的端到端測試。
//!
//! 使用 `d217_support` 的 `Sandbox`、`Tui`；模型端點由本檔自建的輕量 HTTP stub 提供，
//! 不複製共用 stub，也不改既有 stub 行為。

#![cfg(unix)]

use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use crate::d217_support::{Sandbox, Tui};

/// 輕量 HTTP stub：`GET /v1/models` 回 `200 {"data":[{"id":"stub"}]}`；
/// `POST` 記錄計數，用來斷言 `/status` 不會送出對話請求。
struct Stub {
    listener: TcpListener,
    posts: AtomicUsize,
}

impl Stub {
    fn start() -> (Arc<Self>, u16) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stub = Arc::new(Self { listener, posts: AtomicUsize::new(0) });
        let shared = Arc::clone(&stub);
        thread::spawn(move || {
            for stream in shared.listener.incoming().flatten() {
                let shared = Arc::clone(&shared);
                thread::spawn(move || {
                    let _ = shared.handle(stream);
                });
            }
        });
        (stub, port)
    }

    fn handle(&self, mut stream: TcpStream) -> std::io::Result<()> {
        let mut buf = [0u8; 4096];
        let mut n = 0;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        loop {
            let m = stream.read(&mut buf[n..])?;
            if m == 0 {
                break;
            }
            n += m;
            if n >= 4 && &buf[n - 4..n] == b"\r\n\r\n" {
                break;
            }
        }
        let head = String::from_utf8_lossy(&buf[..n]);
        let is_post = head.lines().next().is_some_and(|l| l.starts_with("POST"));
        let is_get_models = head.lines().next().is_some_and(|l| l.starts_with("GET /v1/models"));
        if is_post {
            self.posts.fetch_add(1, Ordering::SeqCst);
        }
        let (status, body) = if is_get_models {
            ("200 OK", r#"{"data":[{"id":"stub"}]}"#)
        } else {
            ("404 Not Found", "{}")
        };
        let _ = write!(
            stream,
            "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        Ok(())
    }

    fn posts(&self) -> usize {
        self.posts.load(Ordering::SeqCst)
    }
}

#[test]
fn status_shows_ok_when_endpoint_reachable() {
    let (_stub, port) = Stub::start();
    let sb = Sandbox::new();
    let mut tui = Tui::start(&sb, port, Some((120, 40)), &["--interactive"]);
    tui.send("/status\n");
    tui.wait("status output", || tui.raw().contains("Connection:    OK"));
    let text = tui.raw();
    assert!(text.contains("Version:       "), "版本列：\n{text}");
    assert!(text.contains("Model:         stub"), "模型列：\n{text}");
    assert!(text.contains("Session kind:  interactive"), "session kind：\n{text}");
    assert!(text.contains("Connection:    OK"), "連線列：\n{text}");
    assert_eq!(_stub.posts(), 0, "/status 不得送出對話請求：\n{text}");
    drop(tui);
}

#[test]
fn status_shows_failed_when_endpoint_unreachable() {
    let sb = Sandbox::new();
    // port 1 在測試環境中不會有人監聽，連線會被拒絕。
    let cmd = sb.command(1, &["--interactive"]);
    let mut tui = Tui::spawn(cmd, Some((120, 40)));
    tui.wait("prompt", || tui.raw().contains("❯ "));
    tui.send("/status\n");
    tui.wait("connection failed", || tui.raw().contains("Connection:    failed ("));
    drop(tui);
}

#[test]
fn print_status_is_unavailable() {
    let (_stub, port) = Stub::start();
    let sb = Sandbox::new();
    assert!(sb.print(port, &["/status"], &[]), "ommd -p /status 應以結束碼 0 結束");
    assert_eq!(_stub.posts(), 0, "-p /status 不得送出請求");
}
