//! SA-355 c-2a：WebFetch 只跟隨同一主機的重新導向（127.0.0.1 stub，連線數計數）。

use super::{remove_tag_block, Retryable, WebFetchTool};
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
    assert_eq!(out["text"], "ok");
    assert_eq!(count.load(Ordering::SeqCst), 2);
}

#[test]
fn sanitize_url_for_error_removes_userinfo_and_query() {
    assert_eq!(
        WebFetchTool::sanitize_url_for_error("http://user:pass@example.com:8080/path?q=1#frag"),
        "http://example.com:8080/path"
    );
    assert_eq!(WebFetchTool::sanitize_url_for_error("https://example.com/"), "https://example.com");
    assert_eq!(WebFetchTool::sanitize_url_for_error("not a url"), "<invalid url>");
}

#[test]
fn remove_tag_block_removes_script_with_crlf() {
    let html = "<script\r\n>alert(1)</script>rest";
    assert_eq!(remove_tag_block(html, "script"), "rest");
}

#[test]
fn remove_tag_block_does_not_stop_at_style_x() {
    // `<style-x>` 後緊 `-` 非境界字元，舊程式會在此提早 break，導致後續真正的
    // `<style>...</style>` 區塊內容混入純文字。
    let html = "<style-x>leak</style-x><style>real</style>ok";
    let s = remove_tag_block(html, "style");
    assert!(!s.contains("real"), "real style content should be removed: {s}");
    assert!(s.contains("leak"), "non-style content should remain: {s}");
    assert!(s.contains("ok"), "trailing text should remain: {s}");
}

#[test]
fn utf8_boundary_stops_at_char_boundary() {
    // "é" = 0xC3 0xA9。上限 1 切在多位元組字元中間，應退到邊界 0。
    let s = "éabc";
    assert_eq!(WebFetchTool::utf8_boundary(s.as_bytes(), 1), 0);
    assert_eq!(WebFetchTool::utf8_boundary(s.as_bytes(), 2), 2);
    assert_eq!(WebFetchTool::utf8_boundary(s.as_bytes(), 3), 3);
    assert_eq!(WebFetchTool::utf8_boundary(s.as_bytes(), 4), 4);
}

#[tokio::test]
async fn fetch_truncates_body_at_limit_and_stops_reading() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let count = Arc::new(AtomicUsize::new(0));
    let seen = count.clone();
    std::thread::spawn(move || {
        for mut conn in listener.incoming().flatten() {
            let _ = seen.fetch_add(1, Ordering::SeqCst);
            let mut buf = [0u8; 4096];
            let _ = conn.read(&mut buf);
            let body = "X".repeat(100);
            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = conn.write_all(reply.as_bytes());
        }
    });
    let url = format!("http://127.0.0.1:{port}/");
    let out = WebFetchTool::new()
        .with_body_limit(10)
        .invoke(json!({"url": url}))
        .await
        .unwrap();
    assert_eq!(out["bytes"].as_u64().unwrap(), 10, "只讀到上限即停止");
    assert!(
        out["text"].as_str().unwrap().contains("[body truncated at 10 bytes]"),
        "應標註截斷: {}",
        out["text"]
    );
    assert_eq!(count.load(Ordering::SeqCst), 1, "邊讀邊停，只建立一次連線");
}

#[tokio::test]
async fn fetch_error_does_not_leak_userinfo_or_query() {
    let tool = WebFetchTool::new();
    let err = tool
        .invoke(json!({"url": "http://user:secret@example.com/path?token=abc"}))
        .await
        .unwrap_err();
    let msg = err.to_string();
    assert!(!msg.contains("secret"), "不得洩漏密碼: {msg}");
    assert!(!msg.contains("token=abc"), "不得洩漏查詢字串: {msg}");
    assert!(msg.contains("userinfo"), "應仍拒絕 userinfo: {msg}");
}

#[test]
fn remove_tag_block_keeps_text_before_non_boundary_tag() {
    // `<style-x>` 後緊 `-` 非境界字元，不得丟掉該標籤前的正文（FR-193-03）。
    let html = "<p>Hello</p><style-x></style-x>tail";
    assert_eq!(remove_tag_block(html, "style"), "<p>Hello</p><style-x></style-x>tail");
}

#[test]
fn sanitize_redirect_url_removes_userinfo_keeps_query() {
    assert_eq!(
        WebFetchTool::sanitize_redirect_url("http://user:pass@example.com:8080/path?q=1#frag"),
        "http://example.com:8080/path?q=1"
    );
    assert_eq!(WebFetchTool::sanitize_redirect_url("https://example.com/"), "https://example.com/");
}

#[tokio::test]
async fn connect_error_is_retryable() {
    // 先綁定再釋放本機埠，連去會立即 connection refused（不連外網、不會等逾時）。
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let err = WebFetchTool::new()
        .invoke(json!({"url": format!("http://127.0.0.1:{port}/")}))
        .await
        .unwrap_err();
    assert!(
        err.downcast_ref::<Retryable>().is_some(),
        "connection refused should be retryable: {err}"
    );
}
