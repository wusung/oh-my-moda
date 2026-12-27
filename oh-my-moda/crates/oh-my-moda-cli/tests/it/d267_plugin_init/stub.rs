//! 本機模型 stub：記下每個 POST 的內容，一律回覆 `done`。

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

pub type Requests = Arc<Mutex<Vec<Value>>>;

/// 回傳（端點網址, 收到的請求）。
pub fn start() -> (String, Requests) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let requests = Requests::default();
    let sink = Arc::clone(&requests);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = answer(stream, &sink);
        }
    });
    (url, requests)
}

fn answer(mut stream: TcpStream, sink: &Requests) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let (mut line, mut length, mut post) = (String::new(), 0, false);
    while reader.read_line(&mut line)? > 2 {
        post |= line.starts_with("POST ");
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap_or(0);
        }
        line.clear();
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    let reply = if post {
        let request: Value = serde_json::from_slice(&body)?;
        // OpenAI 相容端點的第一則訊息是 system；Anthropic 的 system 在頂層。
        let openai = request["messages"][0]["role"] == "system";
        sink.lock().unwrap().push(request);
        if openai {
            json!({"choices": [{"message": {"role": "assistant", "content": "done"}, "finish_reason": "stop"}]})
        } else {
            json!({"id": "m", "type": "message", "role": "assistant", "model": "stub", "stop_reason": "end_turn",
                "content": [{"type": "text", "text": "done"}], "usage": {"input_tokens": 1, "output_tokens": 1}})
        }
    } else {
        json!({"data": [{"id": "stub", "context_window": 200000}]})
    };
    let reply = reply.to_string();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
        reply.len()
    )
}
