//! ChatGPT 登入本機回呼伺服器（REQ-324 FR-324-08）。
//!
//! 在 127.0.0.1:0 監聽，等待 OpenAI 授權回呼，驗證 state 後回傳 Grant。
//! 每個連線讀取至 \r\n\r\n（最大 16 KiB、10 秒），路徑必須是 /auth/callback
//! 且方法必須是 GET，否則回 404/405。

use crate::auth::chatgpt::authorize::{Attempt, CallbackError, Grant};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use url::Url;

/// 回呼 HTML 頁面（固定內容，不含動態資料）。
const CALLBACK_HTML: &str = "<!DOCTYPE html><html lang=\"zh-TW\"><head><meta charset=\"utf-8\"><title>ChatGPT 登入</title></head><body><h1>ChatGPT 登入完成</h1><p>您可以回到 ommd 繼續使用。</p></body></html>";

/// 本機回呼伺服器。
pub struct Listener {
    addr: std::net::SocketAddr,
    handle: Option<tokio::task::JoinHandle<()>>,
    tx: mpsc::UnboundedSender<Url>,
    rx: mpsc::UnboundedReceiver<Url>,
}

impl Listener {
    /// 綁定 127.0.0.1:0，啟動接受迴路。
    pub async fn bind() -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let (tx, rx) = mpsc::unbounded_channel();
        let handle = tokio::spawn(accept_loop(listener, tx.clone()));
        Ok(Self { addr, handle: Some(handle), tx, rx })
    }

    /// 監聽埠號。
    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    /// 等待一次回呼，驗證後回傳 Grant。
    pub async fn receive(&mut self, attempt: &Attempt) -> Result<Grant, CallbackError> {
        let callback = match self.rx.recv().await {
            Some(url) => url,
            None => return Err(CallbackError::Provider("伺服器已關閉".to_string())),
        };
        attempt.accept(&callback)
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.abort();
        }
    }
}

/// 接受連線迴路。接受失敗時睡 50ms 後繼續。
async fn accept_loop(listener: TcpListener, tx: mpsc::UnboundedSender<Url>) {
    let mut set = JoinSet::new();
    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                let tx = tx.clone();
                set.spawn(async move {
                    let _ = handle_connection(stream, tx).await;
                });
            }
            Err(_) => {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }

        // 清理已完成的任務。
        while let Some(_) = set.join_next().await {}
    }
}

/// 處理單一 HTTP 連線：讀取請求、回應固定 HTML、將回呼 URL 傳給接收方。
async fn handle_connection(mut stream: TcpStream, tx: mpsc::UnboundedSender<Url>) -> std::io::Result<()> {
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

    if method != "GET" {
        let body = b"405 Method Not Allowed";
        let response = format!(
            "HTTP/1.1 405 Method Not Allowed\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes()).await;
        let _ = stream.shutdown().await;
        return Ok(());
    }

    if path != "/auth/callback" && !path.starts_with("/auth/callback?") {
        let body = b"404 Not Found";
        let response = format!(
            "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes()).await;
        let _ = stream.shutdown().await;
        return Ok(());
    }

    // 抽出 query 組成回呼 URL 傳回接收方。
    if let Some((_path, query)) = path.split_once('?') {
        if let Ok(callback_url) = Url::parse(&format!("http://127.0.0.1:0/?{query}")) {
            let _ = tx.send(callback_url);
        }
    }

    let body = CALLBACK_HTML.as_bytes();
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.shutdown().await;
    Ok(())
}

#[cfg(test)]
mod tests;
