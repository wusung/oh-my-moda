//! SA-193：WebFetch 直接模式（FR-193-01(b)、02、03、04、05、07）。
//! 所有測試以本地 TcpListener stub 伺服器為目標，不連外網。

use oh_my_moda_agent::tool::{Tool, WebFetchTool};
use oh_my_moda_config::settings::Settings;
use serde_json::json;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// 啟動一個本地 HTTP stub 伺服器，回傳 (埠, 已接受連線數)。
/// 路徑 `/html` 回傳 HTML；`/md` 回傳 text/markdown；`/final` 回傳純文字；
/// `/redirect-same` 302 到同主機 `/final`；`/redirect-cross` 302 到不同主機。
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
            let head = String::from_utf8_lossy(&buf[..n]);
            let path = head.split_whitespace().nth(1).unwrap_or("/").to_string();
            let host_port = format!("127.0.0.1:{port}");
            let reply = match path.as_str() {
                "/html" => format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n<html><body><h1>Hello Page</h1><p>Body text</p></body></html>",
                    "<html><body><h1>Hello Page</h1><p>Body text</p></body></html>".len()
                ),
                "/md" => format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/markdown\r\nContent-Length: {}\r\nConnection: close\r\n\r\n# Markdown Page\n\nThis is **markdown**.",
                    "# Markdown Page\n\nThis is **markdown**.".len()
                ),
                "/final" => format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"
                ),
                "/redirect-same" => format!(
                    "HTTP/1.1 302 Found\r\nLocation: /final\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                ),
                "/redirect-cross" => format!(
                    "HTTP/1.1 302 Found\r\nLocation: http://localhost:{host_port}/x\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                ),
                _ => format!(
                    "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                ),
            };
            let _ = conn.write_all(reply.as_bytes());
        }
    });
    (port, count)
}

fn base_url(port: u16, path: &str) -> String {
    format!("http://127.0.0.1:{port}{path}")
}

#[tokio::test]
async fn sa193_direct_fetch_returns_fields() {
    let (port, _count) = stub();
    let tool = WebFetchTool::new();
    let out = tool.invoke(json!({"url": base_url(port, "/html"), "prompt": "標題?"})).await.unwrap();
    assert_eq!(out["via"], "direct");
    assert_eq!(out["status"], 200);
    assert_eq!(out["content_type"], "text/html");
    assert!(out["bytes"].as_u64().unwrap() > 0);
    assert!(out["final_url"].as_str().unwrap().contains("/html"));
    assert!(out["url"].as_str().unwrap().contains("/html"));
    // 答案應含頁面文字（HTML 已轉換），而非原始 HTML
    let answer = out["answer"].as_str().unwrap();
    assert!(answer.contains("Hello Page"), "answer should contain page text: {answer}");
    assert!(!answer.contains("<html>"), "answer should not contain raw HTML: {answer}");
    assert!(answer.contains("Body text"), "answer should contain body text: {answer}");
}

#[tokio::test]
async fn sa193_markdown_passed_through() {
    let (port, _count) = stub();
    let tool = WebFetchTool::new();
    let out = tool.invoke(json!({"url": base_url(port, "/md")})).await.unwrap();
    assert_eq!(out["content_type"], "text/markdown");
    let text = out["text"].as_str().unwrap();
    assert!(text.contains("# Markdown Page"), "markdown should pass through: {text}");
    assert!(!text.contains("<"), "no HTML tags in markdown output: {text}");
}

#[tokio::test]
async fn sa193_html_converted_to_text() {
    let (port, _count) = stub();
    let tool = WebFetchTool::new();
    let out = tool.invoke(json!({"url": base_url(port, "/html")})).await.unwrap();
    let text = out["text"].as_str().unwrap();
    assert!(text.contains("Hello Page"), "html converted text: {text}");
    assert!(text.contains("Body text"), "html converted text: {text}");
    assert!(!text.contains("<html>"), "no raw HTML: {text}");
    assert!(!text.contains("<body>"), "no raw HTML: {text}");
}

#[tokio::test]
async fn sa193_redirect_followed_same_host() {
    let (port, count) = stub();
    let tool = WebFetchTool::new();
    let out = tool.invoke(json!({"url": base_url(port, "/redirect-same")})).await.unwrap();
    assert_eq!(out["status"], 200);
    assert_eq!(out["text"], "ok");
    assert_eq!(count.load(Ordering::SeqCst), 2, "兩次連線：初始請求 + redirect");
}

#[tokio::test]
async fn sa193_file_url_rejected() {
    let tool = WebFetchTool::new();
    let err = tool.invoke(json!({"url": "file:///etc/passwd"})).await.unwrap_err();
    assert!(err.to_string().contains("only http and https"), "file scheme rejected: {err}");
}

#[tokio::test]
async fn sa193_userinfo_url_rejected() {
    let tool = WebFetchTool::new();
    let err = tool.invoke(json!({"url": "http://user:pass@example.com/"})).await.unwrap_err();
    assert!(err.to_string().contains("userinfo"), "userinfo rejected: {err}");
}

#[tokio::test]
async fn sa193_invalid_url_rejected() {
    let tool = WebFetchTool::new();
    let err = tool.invoke(json!({"url": "not a url"})).await.unwrap_err();
    assert!(err.to_string().contains("invalid URL"), "invalid url rejected: {err}");
}

#[tokio::test]
async fn sa193_missing_url_rejected() {
    let tool = WebFetchTool::new();
    let err = tool.invoke(json!({"prompt": "x"})).await.unwrap_err();
    assert!(err.to_string().contains("missing or invalid 'url'"), "missing url rejected: {err}");
}

#[tokio::test]
async fn sa193_deny_domain_no_connection() {
    let (port, count) = stub();
    let mut settings = Settings::default();
    settings.permissions.deny.push("WebFetch(domain:127.0.0.1)".to_string());
    let tool = WebFetchTool::with_settings(Arc::new(settings));
    let err = tool.invoke(json!({"url": base_url(port, "/html")})).await.unwrap_err();
    assert!(err.to_string().contains("denied"), "deny domain rejected: {err}");
    assert_eq!(count.load(Ordering::SeqCst), 0, "deny 時未發出任何請求");
}

#[tokio::test]
async fn sa193_disabled_env_var() {
    // 僅驗證 validate_url 與 disabled 邏輯：disable 時 invoke 應拒絕。
    unsafe { std::env::set_var("CLAUDE_CODE_DISABLE_WEB_FETCH", "1") };
    let tool = WebFetchTool::new();
    let err = tool.invoke(json!({"url": "https://example.com/"})).await.unwrap_err();
    assert!(err.to_string().contains("CLAUDE_CODE_DISABLE_WEB_FETCH"), "disabled: {err}");
    unsafe { std::env::remove_var("CLAUDE_CODE_DISABLE_WEB_FETCH") };
}
