//! D-106 測試共用：依序回覆腳本的本機假端點（anthropic 與 OpenAI 相容兩條路徑共用）。
//!
//! `GET`（模型清單）一律回 404 且不計數；`POST` 依 [`Act`] 腳本回覆，超出時重複最後一筆。
#![allow(dead_code)]

use oh_my_moda_model::retry::RetryTimer;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// 受測的模型請求路徑。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Path {
    Anthropic,
    Moda,
}

pub const PATHS: [Path; 2] = [Path::Anthropic, Path::Moda];

/// 假端點對一個 POST 的反應。
#[derive(Debug, Clone)]
pub enum Act {
    /// 狀態碼、額外標頭、本文（JSON 或純文字）。
    Http(u16, Vec<(&'static str, String)>, String),
    /// 讀完請求後以 RST 中斷。
    Reset,
    /// 讀完請求後不回應、保持連線。
    Hang,
    /// 正常的成功回應（依路徑給對應格式），文字為 `pong`。
    Ok,
    /// 送出這些 SSE 事件後中斷（回應未完整）。
    SseThenDrop(Vec<Value>),
    /// 送出這些 SSE 事件後正常結束本體。
    Sse(Vec<Value>),
}

pub fn status(code: u16) -> Act {
    Act::Http(code, vec![], json!({"error": {"type": "stub", "message": "stub says no"}}).to_string())
}

pub fn ok_body(path: Path) -> String {
    match path {
        Path::Anthropic => json!({"content": [{"type": "text", "text": "pong"}], "stop_reason": "end_turn"}),
        Path::Moda => json!({"choices": [{"message": {"role": "assistant", "content": "pong"}}]}),
    }
    .to_string()
}

pub struct Stub {
    pub addr: SocketAddr,
    count: Arc<AtomicUsize>,
}

impl Stub {
    pub fn requests(&self) -> usize {
        self.count.load(Ordering::SeqCst)
    }

    /// 該路徑的 base URL。
    pub fn url(&self) -> String {
        format!("http://{}", self.addr)
    }
}

/// 假時鐘：不真的等待，只記錄每次等待並推進虛擬時間。
pub struct FakeClock {
    waits: Mutex<Vec<Duration>>,
    jitter: Box<dyn Fn() -> f64 + Send + Sync>,
}

impl FakeClock {
    /// 固定抖動比例。
    pub fn fixed(jitter: f64) -> Arc<Self> {
        Arc::new(Self { waits: Mutex::default(), jitter: Box::new(move || jitter) })
    }

    /// 以種子決定的亂數序列（splitmix64）。
    pub fn seeded(seed: u64) -> Arc<Self> {
        let state = Mutex::new(seed);
        Arc::new(Self {
            waits: Mutex::default(),
            jitter: Box::new(move || {
                let mut s = state.lock().unwrap();
                *s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
                let mut z = *s;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
            }),
        })
    }

    pub fn waits(&self) -> Vec<Duration> {
        self.waits.lock().unwrap().clone()
    }

    pub fn elapsed(&self) -> Duration {
        self.waits.lock().unwrap().iter().sum()
    }
}

#[async_trait::async_trait]
impl RetryTimer for FakeClock {
    fn jitter(&self) -> f64 {
        (self.jitter)()
    }

    async fn sleep(&self, delay: Duration) {
        self.waits.lock().unwrap().push(delay);
    }
}

/// 腳本固定的假端點。
pub async fn stub(path: Path, script: Vec<Act>) -> Stub {
    stub_with(path, move |i| script[i.min(script.len() - 1)].clone()).await
}

/// 由 `next(第幾個 POST，0 起算)` 決定反應的假端點。
pub async fn stub_with(path: Path, next: impl Fn(usize) -> Act + Send + 'static) -> Stub {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let counter = count.clone();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            if !read_post(&mut sock).await {
                let _ = sock
                    .write_all(b"HTTP/1.1 404 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
                    .await;
                continue;
            }
            let act = next(counter.fetch_add(1, Ordering::SeqCst));
            respond(path, sock, act).await;
        }
    });
    Stub { addr, count }
}

async fn respond(path: Path, mut sock: TcpStream, act: Act) {
    let (code, headers, ctype, body, missing) = match act {
        Act::Http(code, headers, body) => (code, headers, "application/json", body, 0),
        Act::Ok => (200, vec![], "application/json", ok_body(path), 0),
        Act::Sse(events) => (200, vec![], "text/event-stream", sse(&events), 0),
        Act::SseThenDrop(events) => (200, vec![], "text/event-stream", sse(&events), 100),
        Act::Reset => {
            #[allow(deprecated)]
            sock.set_linger(Some(Duration::ZERO)).unwrap();
            return;
        }
        Act::Hang => {
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_secs(60)).await;
                drop(sock);
            });
            return;
        }
    };
    let mut head = format!("HTTP/1.1 {code} X\r\ncontent-type: {ctype}\r\nconnection: close\r\n");
    for (k, v) in headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    if !head.contains("transfer-encoding") {
        head.push_str(&format!("content-length: {}\r\n", body.len() + missing));
    }
    head.push_str("\r\n");
    let _ = sock.write_all(head.as_bytes()).await;
    let _ = sock.write_all(body.as_bytes()).await;
    let _ = sock.flush().await;
}

fn sse(events: &[Value]) -> String {
    events
        .iter()
        .map(|e| format!("event: {}\ndata: {}\n\n", e["type"].as_str().unwrap(), e))
        .collect()
}

/// 讀完一個請求；回傳是否為 POST。
async fn read_post(sock: &mut TcpStream) -> bool {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        match sock.read(&mut tmp).await {
            Ok(0) | Err(_) => return false,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:"))
            .map_or(0, |v| v.trim().parse::<usize>().unwrap());
        if buf.len() >= end + 4 + len {
            return head.starts_with("post");
        }
    }
}
