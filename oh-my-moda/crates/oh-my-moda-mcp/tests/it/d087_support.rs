//! D-087 的 WebSocket MCP 伺服器 stub；`oh-my-moda-cli` 的測試也引用本檔。

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::tungstenite::{accept_hdr, Message, WebSocket};

/// 對連線的反應。
#[derive(Clone, Copy)]
pub enum Mode {
    /// 正常伺服器；行為由工具名稱決定（見 [`call`]）。
    Normal,
    /// 完成升級，但不回應 `initialize`。
    SilentInitialize,
    /// 收到升級請求後原樣回這段文字並關閉連線。
    Raw(&'static str),
    /// 收下連線，永遠不回應。
    SilentUpgrade,
}

/// 伺服器看到的事情，依發生順序。
#[derive(Clone, Debug, PartialEq)]
pub enum Seen {
    /// 升級請求的標頭（名稱小寫）。
    Upgrade(Vec<(String, String)>),
    /// 收到的 JSON-RPC 訊息。
    Rpc(Value),
    /// 收到 Pong 的內容。
    Pong(String),
    /// 用戶端送出 Close。
    Close,
    /// 連線已結束。
    Gone,
}

pub struct Stub {
    port: u16,
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl Stub {
    pub fn start(mode: Mode) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = log.clone();
                std::thread::spawn(move || {
                    serve(stream, mode, &log);
                    log.lock().unwrap().push(Seen::Gone);
                });
            }
        });
        Self { port, seen }
    }

    pub fn url(&self) -> String {
        format!("ws://127.0.0.1:{}/mcp", self.port)
    }

    pub fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }

    /// 等到有符合的紀錄；10 秒內沒有就失敗。
    pub fn wait(&self, what: &str, matches: impl Fn(&Seen) -> bool) {
        let start = Instant::now();
        while !self.seen().iter().any(&matches) {
            assert!(start.elapsed() < Duration::from_secs(10), "伺服器沒有看到 {what}：{:?}", self.seen());
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// 收到的 JSON-RPC 方法，依順序。
    pub fn methods(&self) -> Vec<String> {
        let seen = self.seen();
        let rpc = seen.iter().filter_map(|s| if let Seen::Rpc(v) = s { v["method"].as_str() } else { None });
        rpc.map(str::to_string).collect()
    }

    /// 第一個升級請求中某標頭的所有值。
    pub fn header(&self, name: &str) -> Vec<String> {
        let seen = self.seen();
        let headers = seen.iter().find_map(|s| if let Seen::Upgrade(h) = s { Some(h.clone()) } else { None });
        headers.unwrap_or_default().into_iter().filter(|(k, _)| k == name).map(|(_, v)| v).collect()
    }
}

fn serve(mut stream: TcpStream, mode: Mode, log: &Mutex<Vec<Seen>>) {
    match mode {
        Mode::Raw(answer) => {
            read_head(&mut stream);
            let _ = stream.write_all(answer.as_bytes());
        }
        Mode::SilentUpgrade => {
            // 讀到用戶端關閉連線為止。
            let _ = std::io::copy(&mut stream, &mut std::io::sink());
        }
        Mode::Normal | Mode::SilentInitialize => {
            #[allow(clippy::result_large_err)] // 型別由 tungstenite 規定
            let upgrade = |request: &Request, mut response: Response| {
                let headers = request.headers().iter();
                let headers = headers.map(|(k, v)| (k.to_string(), String::from_utf8_lossy(v.as_bytes()).into_owned()));
                log.lock().unwrap().push(Seen::Upgrade(headers.collect()));
                response.headers_mut().insert("sec-websocket-protocol", "mcp".parse().unwrap());
                Ok(response)
            };
            if let Ok(ws) = accept_hdr(stream, upgrade) {
                talk(ws, matches!(mode, Mode::SilentInitialize), log);
            }
        }
    }
}

fn read_head(stream: &mut TcpStream) {
    let (mut head, mut byte) = (Vec::new(), [0u8]);
    while !head.ends_with(b"\r\n\r\n") && stream.read(&mut byte).is_ok_and(|n| n > 0) {
        head.push(byte[0]);
    }
}

fn talk(mut ws: WebSocket<TcpStream>, silent: bool, log: &Mutex<Vec<Seen>>) {
    while let Ok(message) = ws.read() {
        let seen = match &message {
            Message::Text(text) => Seen::Rpc(serde_json::from_str(text).unwrap()),
            Message::Pong(data) => Seen::Pong(String::from_utf8_lossy(data).into_owned()),
            Message::Close(_) => Seen::Close,
            _ => continue,
        };
        log.lock().unwrap().push(seen.clone());
        let Seen::Rpc(rpc) = seen else { continue };
        if rpc["id"].is_null() || rpc["method"].is_null() || silent {
            continue;
        }
        let Some(messages) = answer(&rpc, log) else { return };
        for message in messages {
            // 進度通知逐一間隔送出。
            if matches!(&message, Message::Text(t) if t.contains("notifications/progress")) {
                std::thread::sleep(std::time::Duration::from_millis(400));
            }
            let _ = ws.send(message);
        }
    }
}

/// 要送回的訊息；`None` 表示直接斷線。
fn answer(rpc: &Value, log: &Mutex<Vec<Seen>>) -> Option<Vec<Message>> {
    let result = match rpc["method"].as_str().unwrap() {
        "initialize" => json!({"protocolVersion": "2025-06-18", "capabilities": {"tools": {}}, "instructions": "D087-INSTRUCTIONS"}),
        "tools/list" => json!({"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]}),
        "tools/call" => return call(rpc, log),
        _ => return Some(vec![error(rpc, "Method not found")]),
    };
    Some(vec![reply(rpc, result)])
}

/// `echo` 回傳參數 `text`；`changed` 先送工具清單改變通知、Ping 與伺服器請求；`leak` 的錯誤訊息含升級請求的
/// Authorization；`stall` 不回應；`drop` 直接斷線。
fn call(rpc: &Value, log: &Mutex<Vec<Seen>>) -> Option<Vec<Message>> {
    let text = |text: &str| reply(rpc, json!({"content": [{"type": "text", "text": text}]}));
    let messages = match rpc["params"]["name"].as_str().unwrap() {
        "echo" => vec![text(rpc["params"]["arguments"]["text"].as_str().unwrap_or("D087-ECHO"))],
        "changed" => vec![
            Message::text(json!({"jsonrpc": "2.0", "method": "notifications/tools/list_changed"}).to_string()),
            Message::Ping("d087".into()),
            Message::text(json!({"jsonrpc": "2.0", "id": "srv-1", "method": "ping"}).to_string()),
            text("changed"),
        ],
        "leak" => {
            let seen = log.lock().unwrap().clone();
            let headers = seen.into_iter().find_map(|s| if let Seen::Upgrade(h) = s { Some(h) } else { None }).unwrap();
            let auth = headers.into_iter().find(|(k, _)| k == "authorization").unwrap().1;
            vec![error(rpc, &format!("bad credentials: {auth}"))]
        }
        "stall" => Vec::new(),
        "progress" => {
            let step = json!({"jsonrpc": "2.0", "method": "notifications/progress", "params": {"progressToken": 1, "progress": 1}});
            let mut messages = vec![Message::text(step.to_string()); 5];
            messages.push(text("progressed"));
            messages
        }
        "drop" => return None,
        other => vec![error(rpc, &format!("unknown tool {other}"))],
    };
    Some(messages)
}

fn reply(rpc: &Value, result: Value) -> Message {
    Message::text(json!({"jsonrpc": "2.0", "id": rpc["id"], "result": result}).to_string())
}

fn error(rpc: &Value, message: &str) -> Message {
    Message::text(json!({"jsonrpc": "2.0", "id": rpc["id"], "error": {"code": -32000, "message": message}}).to_string())
}
