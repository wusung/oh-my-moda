//! SA-348 測試共用：依序回覆模型請求的 stub。`GET /v1/models`（D-060）回 404 且不佔用回覆；
//! 每個 POST 依序取下一則回覆，並保留請求內容（JSON）。由 d214 stub 改寫：d214 會把 GET 也算進回覆順序。
#![allow(dead_code)]

use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// 收到的 POST 請求內容（依序）。
pub type Requests = Arc<Mutex<Vec<Value>>>;

/// 讀完一個 HTTP 請求；回傳（方法, 內文）。
fn read_request(stream: &mut std::net::TcpStream) -> Option<(String, String)> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        let n = stream.read(&mut tmp).ok().filter(|&n| n > 0)?;
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).into_owned();
        let len = head
            .lines()
            .find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().to_string()))
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        if buf.len() >= end + 4 + len {
            let method = head.split_whitespace().next().unwrap_or_default().to_string();
            let body = String::from_utf8_lossy(&buf[end + 4..end + 4 + len]).into_owned();
            return Some((method, body));
        }
    }
}

/// 啟動 stub，回傳收到的請求與埠號。`replies` 用完後回文字 `END`。
pub fn start(replies: Vec<Value>) -> (Requests, u16) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests: Requests = Arc::new(Mutex::new(Vec::new()));
    let shared = requests.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let Some((method, body)) = read_request(&mut stream) else { continue };
            if method == "GET" {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                continue;
            }
            let n = {
                let mut list = shared.lock().unwrap();
                list.push(serde_json::from_str(&body).unwrap_or(Value::Null));
                list.len() - 1
            };
            let reply = replies.get(n).cloned().unwrap_or_else(|| {
                json!({"id": "msg", "type": "message", "role": "assistant", "model": "mock",
                    "content": [{"type": "text", "text": "END"}], "stop_reason": "end_turn",
                    "usage": {"input_tokens": 1, "output_tokens": 1}})
            });
            let text = reply.to_string();
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{text}",
                text.len()
            );
        }
    });
    (requests, port)
}
