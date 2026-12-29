//! SA-359 批次 2b（REQ-319 FR-319-21～23）：可分段寫 SSE、保持連線、記錄 GET/POST 與
//! 每次請求時間的本機串流 stub，並可停掉後在同一埠重新啟動。
//! 不改既有 `sa359_mcp_http` 的 `Stub` 行為。

use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// 一個收到的 HTTP 請求（GET 或 POST）。
#[derive(Clone, Debug)]
pub struct StreamReq {
    pub method: String,
    pub target: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub instant: Instant,
}

impl StreamReq {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
    pub fn rpc(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or(Value::Null)
    }
    pub fn rpc_method(&self) -> String {
        self.rpc()["method"].as_str().unwrap_or_default().to_string()
    }
}

/// 串流回應。
pub enum StreamResp {
    /// SSE：依序寫入每段（每段寫完 flush），段與段之間休息 `delay`，最後關閉連線。
    Sse { segments: Vec<String>, delay: Duration },
    /// 保持連線開啟不送內容（由外部或超時關閉）。
    Hold,
    /// 一般回應（status, content-type, body, 額外標頭），連線隨即關閉。
    Plain { status: u16, content_type: &'static str, body: String, extra: Vec<(&'static str, &'static str)> },
    /// 不送任何內容就關閉連線。
    Close,
}

pub struct StreamStub {
    pub port: u16,
    pub seen: Arc<Mutex<Vec<StreamReq>>>,
}

impl StreamStub {
    pub fn start(handler: impl Fn(&StreamReq) -> StreamResp + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        let handler = Arc::new(handler);
        // 接收器執行緒擁有 listener；測試結束時與行程一起結束。
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let (sink, handler) = (sink.clone(), handler.clone());
                std::thread::spawn(move || {
                    if let Some(req) = read_request(&stream) {
                        sink.lock().unwrap().push(req.clone());
                        respond(&mut stream, &handler(&req));
                    }
                });
            }
        });
        Self { port, seen }
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }

    pub fn seen(&self) -> Vec<StreamReq> {
        self.seen.lock().unwrap().clone()
    }

    pub fn count_get(&self) -> usize {
        self.seen().iter().filter(|r| r.method == "GET").count()
    }

    pub fn count_post(&self) -> usize {
        self.seen().iter().filter(|r| r.method == "POST").count()
    }

    /// 所有 GET 請求的時間點。
    pub fn get_instants(&self) -> Vec<Instant> {
        self.seen().iter().filter(|r| r.method == "GET").map(|r| r.instant).collect()
    }

    /// 所有 POST 請求的時間點。
    pub fn post_instants(&self) -> Vec<Instant> {
        self.seen().iter().filter(|r| r.method == "POST").map(|r| r.instant).collect()
    }

}

fn read_request(stream: &TcpStream) -> Option<StreamReq> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let parts: Vec<&str> = line.split_whitespace().collect();
    let method = parts.get(0)?.to_string();
    let target = parts.get(1)?.to_string();
    let mut headers = Vec::new();
    let mut len = 0;
    loop {
        let mut raw = String::new();
        reader.read_line(&mut raw).ok()?;
        let raw = raw.trim_end();
        if raw.is_empty() {
            break;
        }
        if let Some((k, v)) = raw.split_once(':') {
            let (k, v) = (k.trim().to_string(), v.trim().to_string());
            if k.eq_ignore_ascii_case("content-length") {
                len = v.parse().unwrap_or(0);
            }
            headers.push((k, v));
        }
    }
    let mut body = vec![0u8; len];
    reader.read_exact(&mut body).ok()?;
    Some(StreamReq {
        method,
        target,
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
        instant: Instant::now(),
    })
}

fn respond(stream: &mut TcpStream, resp: &StreamResp) {
    match resp {
        StreamResp::Sse { segments, delay } => {
            // 無 content-length，依 connection: close 與 EOF 結束；讓 reqwest 以 chunked/直到關閉讀取。
            let mut head = "HTTP/1.1 200 STUB\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n".to_string();
            let _ = stream.write_all(head.as_bytes());
            for seg in segments {
                let _ = stream.write_all(seg.as_bytes());
                let _ = stream.flush();
                std::thread::sleep(*delay);
            }
        }
        StreamResp::Hold => {
            // 保持連線開啟，阻塞直到超時或連線被外部關閉。
            std::thread::sleep(Duration::from_secs(30));
        }
        StreamResp::Plain { status, content_type, body, extra } => {
            let mut head = format!(
                "HTTP/1.1 {} STUB\r\ncontent-type: {}\r\ncontent-length: {}\r\n",
                status,
                content_type,
                body.len()
            );
            for (name, value) in extra {
                head.push_str(&format!("{name}: {value}\r\n"));
            }
            head.push_str("connection: close\r\n\r\n");
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(body.as_bytes());
        }
        StreamResp::Close => {
            // 不送任何內容就關閉。
        }
    }
}
