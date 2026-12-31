//! 假 HTTP 伺服器（Commit 2 測試共用）。
//!
//! 在 127.0.0.1:0 以 tokio::net::TcpListener 執行。建立時給每個路徑一串
//! 回覆 (狀態, JSON 內容)，依序使用，用完後重複最後一個；記錄每個請求
//! 的方法、路徑與解析後的表單欄位。可指定回覆前等待的時間。每個回覆
//! 帶 Content-Length 與 Connection: close。

use serde_json::Value;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use url::form_urlencoded;

/// 已記錄的請求。
#[derive(Clone, Debug)]
pub struct RecordedRequest {
    pub method: String,
    pub path: String,
    pub form: Vec<(String, String)>,
}

struct Inner {
    /// 待送的回覆，依序使用；用完後重複最後一個。
    responses: Vec<(u16, Value)>,
    /// 下一個要送的索引（>= 長度時重複最後一個）。
    next: usize,
    delay: Option<Duration>,
    requests: Vec<RecordedRequest>,
}

pub struct TestServer {
    addr: SocketAddr,
    inner: Arc<Mutex<Inner>>,
    handle: Option<tokio::task::JoinHandle<()>>,
}

impl TestServer {
    /// 綁定 127.0.0.1:0，啟動接受迴路。
    pub async fn new(responses: Vec<(u16, Value)>) -> std::io::Result<Self> {
        Self::new_with_delay(responses, None::<Duration>).await
    }

    /// 同 `new`，但每則回覆前先等待 `delay`。
    pub async fn new_with_delay(responses: Vec<(u16, Value)>, delay: Option<Duration>) -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let inner = Arc::new(Mutex::new(Inner {
            responses,
            next: 0,
            delay,
            requests: Vec::new(),
        }));
        let handle = tokio::spawn(accept_loop(listener, Arc::clone(&inner)));
        Ok(Self { addr, inner, handle: Some(handle) })
    }

    /// 監聽位址（供用戶端連線）。
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// 已記錄的請求（複本）。
    pub async fn requests(&self) -> Vec<RecordedRequest> {
        self.inner.lock().await.requests.clone()
    }

    /// 最後一個請求的表單欄位。
    pub async fn last_form(&self) -> Option<Vec<(String, String)>> {
        self.inner
            .lock()
            .await
                        .requests
            .last()
            .map(|r| r.form.clone())
    }

    /// 回覆數量。
    pub async fn response_count(&self) -> usize {
        self.inner.lock().await.responses.len()
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.abort();
        }
    }
}

async fn accept_loop(listener: TcpListener, inner: Arc<Mutex<Inner>>) {
    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                let inner = Arc::clone(&inner);
                tokio::spawn(async move {
                    if let Err(_e) = handle_connection(stream, inner).await {
                        // 連線錯誤時靜默關閉，繼續等下一個。
                    }
                });
            }
            Err(_e) => return,
        }
    }
}

/// 讀取一個 HTTP 連線，送回一則回覆，然後關閉。
async fn handle_connection(mut stream: TcpStream, inner: Arc<Mutex<Inner>>) -> std::io::Result<()> {
    let mut buf = Vec::new();
    let mut read_deadline = std::time::Instant::now();
    loop {
        if buf.len() > 16 * 1024 {
            return Ok(());
        }
        if read_deadline.elapsed() > Duration::from_secs(10) {
            return Ok(());
        }
        let mut chunk = [0u8; 1024];
        match tokio::time::timeout(Duration::from_millis(100), stream.read(&mut chunk)).await {
            Ok(Ok(0)) => break,
            Ok(Ok(n)) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            Ok(Err(_)) => return Ok(()),
            Err(_) => return Ok(()),
        }
    }

    let text = String::from_utf8_lossy(&buf);
    let mut lines = text.lines();
    let first = lines.next().unwrap_or("");
    let parts: Vec<&str> = first.split_whitespace().collect();
    let method = parts.first().copied().unwrap_or("").to_string();
    let path = parts.get(1).copied().unwrap_or("").to_string();

    // 解析表單：POST body 在 \r\n\r\n 之後；GET query 在路徑之後。
    let mut form = Vec::new();
    if let Some((_path, query)) = path.split_once('?') {
        form.extend(form_urlencoded::parse(query.as_bytes()).into_owned());
    }
    if let Some(rest) = text.split_once("\r\n\r\n") {
        form.extend(form_urlencoded::parse(rest.1.as_bytes()).into_owned());
    }

    let (status, body) = {
        let mut inner = inner.lock().await;
        inner.requests.push(RecordedRequest { method, path: path.clone(), form });
        let idx = inner.next.min(inner.responses.len().saturating_sub(1));
        let reply = inner.responses[idx].clone();
        if inner.next < inner.responses.len() {
            inner.next += 1;
        }
        if let Some(delay) = inner.delay {
            // 在鎖持有期間睡眠，串行化連線，避免兩連線取到同一則回覆。
            tokio::time::sleep(delay).await;
        }
        (reply.0, reply.1)
    }; // 鎖在此處釋放

    let body_text = serde_json::to_string(&body).unwrap_or_default();
    let response = format!(
        "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body_text.len(),
        body_text
    );
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.shutdown().await;
    Ok(())
}
