//! SA-355 c-2a：WebFetch 只跟隨同一主機的重新導向（127.0.0.1 stub，連線數計數）。

use super::WebFetchTool;
use crate::tool::Tool;
use serde_json::json;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// 回傳 (埠, 已接受的連線數)。`/cross` 重新導向到 `localhost`（另一個主機），`/same` 導向同主機的 `/final`。
fn stub() -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let count = Arc::new(AtomicUsize::new(0));
    let seen = count.clone();
    std::thread::spawn(move || {
        for mut conn in listener.incoming().flatten() {
            seen.fetch_add(1, Ordering::SeqCst);
            let mut buf = [0u8; 4096];
            let n = conn.read(&mut buf).unwrap_or(0);
            let head = String::from_utf8_lossy(&buf[..n]).to_string();
            let path = head.split_whitespace().nth(1).unwrap_or("/").to_string();
            let reply = match path.as_str() {
                "/cross" => format!("HTTP/1.1 302 Found\r\nLocation: http://localhost:{port}/x\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"),
                "/same" => "HTTP/1.1 302 Found\r\nLocation: /final\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                _ => "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_string(),
            };
            let _ = conn.write_all(reply.as_bytes());
        }
    });
    (port, count)
}

#[tokio::test]
async fn redirect_to_another_host_is_returned_without_connecting() {
    let (port, count) = stub();
    let out = WebFetchTool::new().invoke(json!({"url": format!("http://127.0.0.1:{port}/cross")})).await.unwrap();
    assert_eq!(out["redirect"], format!("http://localhost:{port}/x"));
    assert_eq!(count.load(Ordering::SeqCst), 1, "只有第一個請求連線；換主機後不得連線");
}

#[tokio::test]
async fn redirect_within_the_same_host_is_followed() {
    let (port, count) = stub();
    let out = WebFetchTool::new().invoke(json!({"url": format!("http://127.0.0.1:{port}/same")})).await.unwrap();
    assert_eq!(out["content"], "ok");
    assert_eq!(count.load(Ordering::SeqCst), 2);
}
