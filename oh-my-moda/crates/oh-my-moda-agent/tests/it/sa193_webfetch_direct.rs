//! SA-193：WebFetch 直接模式（FR-193-01(b)、02、03、04、05、07）。
//! 所有測試以本地 TcpListener stub 伺服器為目標，不連外網。

use crate::isolated::isolated;
use oh_my_moda_agent::tool::{Tool, WebFetchTool};
use oh_my_moda_config::settings::{PermissionMode, Settings};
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
                "/redirect-denied" => format!(
                    "HTTP/1.1 302 Found\r\nLocation: http://denied.example/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                ),
                "/md-full" => {
                    let content = "# Title\n\n這是 <div> 含標記的 markdown\n\n第二段。";
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/markdown\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        content.len(),
                        content
                    )
                }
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
    // 頁面文字（HTML 已轉換），而非原始 HTML（text 與 answer 只留一份，見 FR-193-07）。
    let text = out["text"].as_str().unwrap();
    assert!(text.contains("Hello Page"), "text should contain page text: {text}");
    assert!(!text.contains("<html>"), "text should not contain raw HTML: {text}");
    assert!(text.contains("Body text"), "text should contain body text: {text}");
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
async fn sa193_deny_domain_bypass_permissions_still_denied() {
    // deny 的 domain 在任何權限模式下都不送出請求；bypassPermissions 不繞過 deny（安全條件；
    // AC-193-02 經權限閘門並含 bypassPermissions）。
    let (port, count) = stub();
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::BypassPermissions;
    settings.permissions.deny.push("WebFetch(domain:127.0.0.1)".to_string());
    let tool = WebFetchTool::with_settings(Arc::new(settings));
    let err = tool
        .invoke(json!({"url": base_url(port, "/html")}))
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("denied"),
        "deny rejected even in bypassPermissions: {err}"
    );
    assert_eq!(count.load(Ordering::SeqCst), 0, "deny 時未發出任何請求");
}

#[tokio::test]
async fn sa193_allow_domain_allowed() {
    // allow 的 domain 發出請求（domain allow，不攔截）。
    let (port, count) = stub();
    let mut settings = Settings::default();
    settings.permissions.allow.push("WebFetch(domain:127.0.0.1)".to_string());
    let tool = WebFetchTool::with_settings(Arc::new(settings));
    let out = tool.invoke(json!({"url": base_url(port, "/html")})).await.unwrap();
    assert_eq!(out["via"], "direct");
    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn sa193_redirect_cross_to_denied_domain_is_rejected_on_retry() {
    // 跨主機 redirect 回傳 redirect URL（不連線）；以該 URL 重新呼叫時，若目標在 deny，
    // 應被拒且不連線（跨主機 redirect 到 deny 網域）。
    let (port, count) = stub();
    let mut settings = Settings::default();
    settings.permissions.deny.push("WebFetch(domain:denied.example)".to_string());
    let tool = WebFetchTool::with_settings(Arc::new(settings));
    let out = tool
        .invoke(json!({"url": base_url(port, "/redirect-denied")}))
        .await
        .unwrap();
    let redirect = out["redirect"].as_str().unwrap().to_string();
    assert_eq!(redirect, "http://denied.example/", "redirect URL: {redirect}");
    assert!(!redirect.contains("@"), "redirect URL must not leak userinfo: {redirect}");
    let before = count.load(Ordering::SeqCst);
    let err = tool.invoke(json!({"url": redirect})).await.unwrap_err();
    assert!(err.to_string().contains("denied"), "redirect target in deny rejected: {err}");
    assert_eq!(count.load(Ordering::SeqCst), before, "redirect target denied: no new connection");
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
    isolated!(); // 會改環境變數，需隔離子行程（第 8 點：改環境變數的測試第一行加 isolated!()）。
    // 僅驗證 validate_url 與 disabled 邏輯：disable 時 invoke 應拒絕（AC-193-03，呼叫即拒）。
    unsafe { std::env::set_var("CLAUDE_CODE_DISABLE_WEB_FETCH", "1") };
    let tool = WebFetchTool::new();
    let err = tool.invoke(json!({"url": "https://example.com/"})).await.unwrap_err();
    assert!(err.to_string().contains("CLAUDE_CODE_DISABLE_WEB_FETCH"), "disabled: {err}");
    unsafe { std::env::remove_var("CLAUDE_CODE_DISABLE_WEB_FETCH") };
}

#[tokio::test]
async fn sa193_markdown_full_equality() {
    // AC-193-05：text/markdown 直接使用，不跑 HTML 轉換；含換行與 HTML 標籤的內容完整保留。
    let (port, _count) = stub();
    let tool = WebFetchTool::new();
    let out = tool
        .invoke(json!({"url": base_url(port, "/md-full")}))
        .await
        .unwrap();
    assert_eq!(out["content_type"], "text/markdown");
    let text = out["text"].as_str().unwrap();
    assert_eq!(text, "# Title\n\n這是 <div> 含標記的 markdown\n\n第二段。");
    assert!(text.contains("<div>"), "HTML 標籤不應被轉換或移除: {text}");
    assert!(text.contains('\n'), "換行應保留: {text}");
}

#[tokio::test]
async fn sa193_ask_domain_not_rejected() {
    // domain 規則為 ask 時，工具本身不拒絕（ask 由外層權限閘門在 invoke 之前決定，非本工具職責）。
    let (port, count) = stub();
    let mut settings = Settings::default();
    settings.permissions.ask.push("WebFetch(domain:127.0.0.1)".to_string());
    let tool = WebFetchTool::with_settings(Arc::new(settings));
    let out = tool
        .invoke(json!({"url": base_url(port, "/html")}))
        .await
        .unwrap();
    assert_eq!(out["via"], "direct");
    assert_eq!(count.load(Ordering::SeqCst), 1, "ask domain 不被本工具攔截，發出請求");
}
