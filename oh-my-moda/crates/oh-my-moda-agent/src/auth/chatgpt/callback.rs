//! 接收瀏覽器導回的授權結果（REQ-324 FR-324-08）。只監聽 127.0.0.1。

use super::authorize::{Attempt, CallbackError, Grant};
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use url::Url;

pub(super) const PATH: &str = "/auth/callback";
const MAX_HEAD: usize = 16 * 1024;
const READ_TIMEOUT: Duration = Duration::from_secs(10);
const REPLY_TIMEOUT: Duration = Duration::from_secs(5);
const ACCEPT_RETRY: Duration = Duration::from_millis(50);

pub struct Listener {
    listener: TcpListener,
    port: u16,
}

impl Listener {
    pub async fn bind() -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let port = listener.local_addr()?.port();
        Ok(Self { listener, port })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// 等到第一個 `/auth/callback` 請求，回傳檢查結果。時限由呼叫端決定。
    /// 瀏覽器會先開不送資料的連線，所以每個連線各自讀取，不可互相等待。
    pub async fn receive(self, attempt: &Attempt) -> Result<Grant, CallbackError> {
        let (found, mut callbacks) = mpsc::channel(1);
        let mut connections = JoinSet::new();
        let (url, stream) = loop {
            tokio::select! {
                Some(callback) = callbacks.recv() => break callback,
                Some(_) = connections.join_next() => {}
                accepted = self.listener.accept() => match accepted {
                    Ok((stream, _)) => {
                        connections.spawn(serve(stream, self.port, found.clone()));
                    }
                    Err(_) => tokio::time::sleep(ACCEPT_RETRY).await,
                },
            }
        };
        let result = attempt.accept(&url);
        let (status, text) = match result {
            Ok(_) => ("200 OK", "已收到授權，請回到終端機查看結果。"),
            Err(_) => ("400 Bad Request", "授權沒有完成，請回到終端機查看原因。"),
        };
        reply(stream, status, text).await;
        result
    }
}

/// 讀取一個連線；是回呼就連同連線交出去，由收到的一方回覆。
async fn serve(mut stream: TcpStream, port: u16, found: mpsc::Sender<(Url, TcpStream)>) {
    let Ok(Some(head)) = tokio::time::timeout(READ_TIMEOUT, read_head(&mut stream)).await else { return };
    let Some((method, url)) = request_line(&head, port) else { return };
    if url.path() != PATH {
        reply(stream, "404 Not Found", "找不到這個頁面。").await;
    } else if method != "GET" {
        reply(stream, "405 Method Not Allowed", "不支援這個方法。").await;
    } else {
        // 已經收到另一個回呼時沒有接收者，關閉連線即可。
        let _ = found.send((url, stream)).await;
    }
}

/// 讀到標頭結束；連線中斷或超過上限時回 `None`。
async fn read_head(stream: &mut TcpStream) -> Option<String> {
    let mut head = Vec::new();
    let mut chunk = [0; 1024];
    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
        let read = stream.read(&mut chunk).await.ok().filter(|n| *n > 0)?;
        head.extend_from_slice(&chunk[..read]);
        if head.len() > MAX_HEAD {
            return None;
        }
    }
    String::from_utf8(head).ok()
}

fn request_line(head: &str, port: u16) -> Option<(String, Url)> {
    let mut parts = head.lines().next()?.split(' ');
    let (method, target, version) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || !target.starts_with('/') || !version.starts_with("HTTP/1.") {
        return None;
    }
    let url = Url::parse(&format!("http://127.0.0.1:{port}{target}")).ok()?;
    Some((method.to_string(), url))
}

/// 固定文字，不放請求內容。回覆失敗不影響登入結果。
async fn reply(mut stream: TcpStream, status: &str, text: &str) {
    let page = format!("<!doctype html><html lang=\"zh-Hant-TW\"><meta charset=\"utf-8\"><title>ommd</title><p>{text}</p></html>");
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{page}",
        page.len()
    );
    let send = async {
        stream.write_all(response.as_bytes()).await?;
        stream.shutdown().await
    };
    let _ = tokio::time::timeout(REPLY_TIMEOUT, send).await;
}

#[cfg(test)]
mod tests;
