//! SA-359 批次 2b（REQ-319 FR-319-21～23）：可分段寫 SSE、保持連線、記錄 GET/POST 與
//! 每次請求時間的本機串流 stub。
//! 不改既有 `sa359_mcp_http` 的 `Stub` 行為。

use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::sync::Mutex;
use std::thread::JoinHandle;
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
    /// 保持連線開啟不送內容（直到用戶端關閉）。
    Hold,
    /// SSE：送出標頭與一段內容後保持連線開啟（直到用戶端關閉）。
    SseHold { segment: String },
    /// 一般回應（status, content-type, body, 額外標頭），連線隨即關閉。
    Plain { status: u16, content_type: &'static str, body: String, extra: Vec<(&'static str, &'static str)> },
    /// 不送任何內容就關閉連線。
    Close,
}

type Handler = Arc<dyn Fn(&StreamReq) -> StreamResp + Send + Sync>;

pub struct StreamStub {
    pub port: u16,
    pub seen: Arc<Mutex<Vec<StreamReq>>>,
    /// 保持開啟的連線中，已關閉的數量。
    closed: Arc<AtomicUsize>,
    handler: Handler,
    server: Mutex<Option<Server>>,
}

/// 執行中的接收迴圈；`stop()` 後為 None。
struct Server {
    stopping: Arc<AtomicBool>,
    /// 尚未結束的連線，停止時一併關閉。
    open: Arc<Mutex<Vec<TcpStream>>>,
    thread: JoinHandle<()>,
}

impl StreamStub {
    pub fn start(handler: impl Fn(&StreamReq) -> StreamResp + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let stub = Self {
            port: listener.local_addr().unwrap().port(),
            seen: Arc::default(),
            closed: Arc::default(),
            handler: Arc::new(handler),
            server: Mutex::default(),
        };
        stub.serve(listener);
        stub
    }

    fn serve(&self, listener: TcpListener) {
        let (stopping, open) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(Vec::new())));
        let (sink, handler, counter) = (self.seen.clone(), self.handler.clone(), self.closed.clone());
        let (stop, streams) = (stopping.clone(), open.clone());
        // 接收器執行緒擁有 listener；`stop()` 或行程結束時釋放。
        let thread = std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                if stop.load(Ordering::SeqCst) {
                    return;
                }
                streams.lock().unwrap().extend(stream.try_clone());
                let (sink, handler, counter) = (sink.clone(), handler.clone(), counter.clone());
                std::thread::spawn(move || {
                    if let Some(req) = read_request(&stream) {
                        sink.lock().unwrap().push(req.clone());
                        respond(&mut stream, &handler(&req), &counter);
                    }
                    // `open` 還留著一份複本，要明確關閉。
                    let _ = stream.shutdown(Shutdown::Both);
                });
            }
        });
        *self.server.lock().unwrap() = Some(Server { stopping, open, thread });
    }

    /// 停止伺服器：關閉所有連線並釋放埠，之後的連線會被拒。
    pub fn stop(&self) {
        let server = self.server.lock().unwrap().take().expect("執行中");
        server.stopping.store(true, Ordering::SeqCst);
        // 喚醒 accept，讓接收器執行緒結束。
        let _ = TcpStream::connect(("127.0.0.1", self.port));
        server.thread.join().unwrap();
        for stream in server.open.lock().unwrap().iter() {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }

    /// 在同一個埠重新啟動，沿用同一個 handler。
    pub fn restart(&self) {
        self.serve(TcpListener::bind(("127.0.0.1", self.port)).expect("重新使用同一個埠"));
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }

    pub fn seen(&self) -> Vec<StreamReq> {
        self.seen.lock().unwrap().clone()
    }

    /// 收到的 JSON-RPC `method` 次數。
    pub fn count_rpc(&self, method: &str) -> usize {
        self.seen().iter().filter(|r| r.rpc_method() == method).count()
    }

    pub fn count_get(&self) -> usize {
        self.seen().iter().filter(|r| r.method == "GET").count()
    }

    pub fn gets(&self) -> Vec<StreamReq> {
        self.seen().into_iter().filter(|r| r.method == "GET").collect()
    }

    /// 所有 GET 請求的時間點。
    pub fn get_instants(&self) -> Vec<Instant> {
        self.gets().iter().map(|r| r.instant).collect()
    }

    pub fn closed(&self) -> usize {
        self.closed.load(Ordering::SeqCst)
    }
}

fn read_request(stream: &TcpStream) -> Option<StreamReq> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let parts: Vec<&str> = line.split_whitespace().collect();
    let method = parts.first()?.to_string();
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

/// 等到用戶端關閉連線，然後計數。
fn hold(stream: &mut TcpStream, closed: &AtomicUsize) {
    let _ = stream.read(&mut [0u8; 1]);
    closed.fetch_add(1, Ordering::SeqCst);
}

fn respond(stream: &mut TcpStream, resp: &StreamResp, closed: &AtomicUsize) {
    match resp {
        StreamResp::Sse { segments, delay } => {
            // 無 content-length，依 connection: close 與 EOF 結束；讓 reqwest 以 chunked/直到關閉讀取。
            let head = "HTTP/1.1 200 STUB\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
            let _ = stream.write_all(head.as_bytes());
            for seg in segments {
                let _ = stream.write_all(seg.as_bytes());
                let _ = stream.flush();
                std::thread::sleep(*delay);
            }
        }
        StreamResp::Hold => {
            // 不回應，直到用戶端關閉連線。
            hold(stream, closed);
        }
        StreamResp::SseHold { segment } => {
            let head = "HTTP/1.1 200 STUB\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";
            let _ = stream.write_all(format!("{head}{segment}").as_bytes());
            let _ = stream.flush();
            hold(stream, closed);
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
