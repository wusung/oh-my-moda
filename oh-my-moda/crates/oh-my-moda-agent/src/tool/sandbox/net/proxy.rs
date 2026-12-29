//! 沙箱命令的 proxy（SA-336 裁決 4、Q5）。
//!
//! 每個命令一個 listener（啟動程式建立，經 [`super::launcher`] 傳回），由全行程共用的背景 runtime 處理。
//! 每條連線只處理一個請求：`CONNECT` 建立隧道後固定目標；一般 HTTP 請求轉發一次後關閉，不能在同一連線換主機。
//!
//! 上游 proxy（Q5）：目標是 localhost 類名稱、回送位址、或符合 `NO_PROXY` 時直接連線並檢查解析結果；
//! 其餘目標經上游連出，此時只做名稱規則，`resolved` 為空，不做解析後的回送檢查（無法得知上游解析的位址）。

use std::io;
use std::net::{IpAddr, SocketAddr, TcpListener};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::runtime::Handle;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::timeout;

use super::rules::{self, Reason, Verdict};
use super::Policy;
use crate::prompt_text::prompt_text;
use parse::{parse_request, split_authority, Request};

mod parse;

#[cfg(test)]
mod tests;

/// 每個命令同時進行的連線上限。超過時等待，不拒絕（裁決 1）。
pub const MAX_CONNECTIONS: usize = 256;
/// 請求標頭的上限（位元組）。
const HEAD_LIMIT: usize = 16 * 1024;
const HEAD_TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// 記錄的被擋連線上限；工具結果只會列出前幾筆。
const BLOCKED_LIMIT: usize = 100;

/// 上游 proxy 的位址。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upstream {
    pub host: String,
    pub port: u16,
}

impl Upstream {
    /// `host:port`、`http://host:port`、`https://host:port`（連線方式一律是明文 HTTP proxy）。
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim().trim_end_matches('/');
        let without_scheme = trimmed
            .strip_prefix("http://")
            .or_else(|| trimmed.strip_prefix("https://"))
            .or_else(|| trimmed.strip_prefix("HTTP://"))
            .unwrap_or(trimmed);
        let (host, port) = split_authority(without_scheme, Some(80))?;
        Some(Self { host, port })
    }
}

/// 被擋下的一個連線（工具結果說明用）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocked {
    pub host: String,
    pub port: u16,
    pub reason: Reason,
}

/// 一個命令的 proxy。drop 時停止 listener，並中止所有進行中的連線。
pub struct Proxy {
    task: tokio::task::JoinHandle<()>,
    blocked: Arc<Mutex<Vec<Blocked>>>,
}

impl Proxy {
    /// 目前為止被擋下的連線（去重前）。
    pub fn blocked(&self) -> Vec<Blocked> {
        self.blocked.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// 啟動一個 proxy 處理 `listener`。
pub fn start(listener: TcpListener, policy: Arc<Policy>) -> io::Result<Proxy> {
    let handle = runtime()?;
    listener.set_nonblocking(true)?;
    let _enter = handle.enter();
    let listener = tokio::net::TcpListener::from_std(listener)?;
    let blocked = Arc::new(Mutex::new(Vec::new()));
    let task = handle.spawn(accept_loop(listener, policy, Arc::clone(&blocked)));
    Ok(Proxy { task, blocked })
}

/// 全行程共用的 runtime：第一次使用時在背景執行緒啟動。
fn runtime() -> io::Result<&'static Handle> {
    static RUNTIME: OnceLock<Result<Handle, String>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::Builder::new()
                .name("sandbox-net".to_string())
                .spawn(move || match tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build() {
                    Ok(rt) => {
                        let _ = tx.send(Ok(rt.handle().clone()));
                        rt.block_on(std::future::pending::<()>());
                    }
                    Err(e) => {
                        let _ = tx.send(Err(e.to_string()));
                    }
                })
                .map_err(|e| e.to_string())?;
            rx.recv().map_err(|e| e.to_string())?
        })
        .as_ref()
        .map_err(|e| io::Error::other(e.clone()))
}

async fn accept_loop(listener: tokio::net::TcpListener, policy: Arc<Policy>, blocked: Arc<Mutex<Vec<Blocked>>>) {
    let slots = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    let mut connections = JoinSet::new();
    loop {
        // 先取得名額再 accept：名額用完時連線留在 backlog 中等待，不回絕。
        let Ok(permit) = Arc::clone(&slots).acquire_owned().await else { return };
        let (stream, _) = match listener.accept().await {
            Ok(accepted) => accepted,
            Err(_) => {
                drop(permit);
                tokio::time::sleep(Duration::from_millis(10)).await;
                continue;
            }
        };
        let (policy, blocked) = (Arc::clone(&policy), Arc::clone(&blocked));
        connections.spawn(async move {
            let _permit = permit;
            let _ = handle_connection(stream, &policy, &blocked).await;
        });
        while connections.try_join_next().is_some() {}
    }
}

/// 一個目標的路由決定。
enum Route {
    Direct(SocketAddr),
    Upstream(Upstream),
}

/// 回應給沙箱內 client 的錯誤。
struct Refusal {
    status: u16,
    reason: &'static str,
    header: Option<&'static str>,
    body: String,
}

async fn handle_connection(mut client: TcpStream, policy: &Policy, blocked: &Mutex<Vec<Blocked>>) -> io::Result<()> {
    let (head, rest) = match timeout(HEAD_TIMEOUT, read_head(&mut client)).await {
        Ok(Ok(parts)) => parts,
        Ok(Err(e)) if e.kind() == io::ErrorKind::InvalidData => return respond(&mut client, &refuse(431, "請求標頭過大")).await,
        _ => return Ok(()),
    };
    let request = match parse_request(&head) {
        Ok(request) => request,
        Err(msg) => return respond(&mut client, &refuse(400, msg)).await,
    };
    match request {
        Request::Connect { host, port } => {
            let route = match decide(policy, blocked, &host, port).await {
                Ok(route) => route,
                Err(refusal) => return respond(&mut client, &refusal).await,
            };
            let authority = authority_of(&host, port);
            let mut target = match dial_route(&route, Some(&authority)).await {
                Ok(stream) => stream,
                Err(refusal) => return respond(&mut client, &refusal).await,
            };
            client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n").await?;
            if !rest.is_empty() {
                target.write_all(&rest).await?;
            }
            // CONNECT 建立後不設閒置逾時（裁決 1）。
            let _ = tokio::io::copy_bidirectional(&mut client, &mut target).await;
            Ok(())
        }
        Request::Absolute { method, host, port, authority, path, version, headers, body_len } => {
            let route = match decide(policy, blocked, &host, port).await {
                Ok(route) => route,
                Err(refusal) => return respond(&mut client, &refusal).await,
            };
            let mut target = match dial_route(&route, None).await {
                Ok(stream) => stream,
                Err(refusal) => return respond(&mut client, &refusal).await,
            };
            // 直接連線用 origin-form；上游 proxy 需要 absolute-form。
            let request_line = match route {
                Route::Direct(_) => format!("{method} {path} {version}"),
                Route::Upstream(_) => format!("{method} http://{authority}{path} {version}"),
            };
            let mut out = format!("{request_line}\r\nHost: {authority}\r\nConnection: close\r\n");
            for line in headers.iter().filter(|l| !is_hop_header(l)) {
                out.push_str(line);
                out.push_str("\r\n");
            }
            out.push_str("\r\n");
            target.write_all(out.as_bytes()).await?;
            // 轉發恰好 Content-Length 的本體；之後的位元組不讀取、不轉發（一連線一請求）。
            let mut remaining = body_len;
            let take = usize::try_from(remaining).unwrap_or(usize::MAX).min(rest.len());
            target.write_all(&rest[..take]).await?;
            remaining -= take as u64;
            let mut buf = [0u8; 8192];
            while remaining > 0 {
                let want = usize::try_from(remaining).unwrap_or(usize::MAX).min(buf.len());
                let n = client.read(&mut buf[..want]).await?;
                if n == 0 {
                    break;
                }
                target.write_all(&buf[..n]).await?;
                remaining -= n as u64;
            }
            let _ = tokio::io::copy(&mut target, &mut client).await;
            Ok(())
        }
    }
}

/// 判斷目標並決定路由。拒絕時記錄並回傳 403。
async fn decide(policy: &Policy, blocked: &Mutex<Vec<Blocked>>, host: &str, port: u16) -> Result<Route, Refusal> {
    let Some(normalized) = rules::normalize_host(host) else {
        return Err(refuse(400, "主機名稱為空"));
    };
    let direct = policy.is_direct(&normalized);
    // 直接連線時先解析，供回送檢查使用；上游 proxy 的目標不在本機解析（resolved 為空）。
    let addrs: Vec<SocketAddr> = match normalized.ip {
        Some(ip) => vec![SocketAddr::new(ip, port)],
        None if direct => resolve(&normalized.name, port).await,
        None => Vec::new(),
    };
    let ips: Vec<IpAddr> = addrs.iter().map(SocketAddr::ip).collect();
    if let Verdict::Deny(reason) = rules::decide(&policy.rules, policy.mode, &normalized, port, &ips) {
        record(blocked, host, port, reason);
        return Err(denied(host, port, reason));
    }
    if direct {
        return match addrs.first() {
            Some(addr) => Ok(Route::Direct(*addr)),
            None => Err(refuse(502, "無法解析目標位址")),
        };
    }
    match policy.upstream.clone() {
        Some(upstream) => Ok(Route::Upstream(upstream)),
        // is_direct 在沒有上游時必為 true；保留這個分支只為型別完整。
        None => Err(refuse(502, "沒有可用的上游 proxy")),
    }
}

async fn resolve(name: &str, port: u16) -> Vec<SocketAddr> {
    match timeout(CONNECT_TIMEOUT, tokio::net::lookup_host((name, port))).await {
        Ok(Ok(addrs)) => addrs.collect(),
        _ => Vec::new(),
    }
}

/// 建立到目標（或上游 proxy）的連線。`tunnel` 為 CONNECT 的目標 authority：經上游時在這裡送出 CONNECT 並確認 200，
/// 回傳的連線即為隧道；absolute-form 請求傳 `None`，連線到上游後由呼叫端送出請求。
async fn dial_route(route: &Route, tunnel: Option<&str>) -> Result<TcpStream, Refusal> {
    match route {
        Route::Direct(addr) => match timeout(CONNECT_TIMEOUT, TcpStream::connect(addr)).await {
            Ok(Ok(stream)) => Ok(stream),
            _ => Err(refuse(502, "無法連線到目標")),
        },
        Route::Upstream(up) => {
            let mut stream = match timeout(CONNECT_TIMEOUT, TcpStream::connect((up.host.as_str(), up.port))).await {
                Ok(Ok(stream)) => stream,
                _ => return Err(refuse(502, "無法連線到上游 proxy")),
            };
            let Some(authority) = tunnel else { return Ok(stream) };
            let line = format!("CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\n\r\n");
            if stream.write_all(line.as_bytes()).await.is_err() {
                return Err(refuse(502, "無法送出 CONNECT 到上游 proxy"));
            }
            match timeout(CONNECT_TIMEOUT, read_head(&mut stream)).await {
                Ok(Ok((head, rest))) if head.split(' ').nth(1) == Some("200") && rest.is_empty() => Ok(stream),
                _ => Err(refuse(502, "上游 proxy 拒絕 CONNECT")),
            }
        }
    }
}

/// `host:port` 的 authority；IPv6 加括號。
fn authority_of(host: &str, port: u16) -> String {
    if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") }
}

fn is_hop_header(line: &str) -> bool {
    let name = line.split(':').next().unwrap_or_default().trim();
    ["host", "connection", "proxy-connection", "keep-alive"].iter().any(|h| name.eq_ignore_ascii_case(h))
}

/// 讀到 `\r\n\r\n` 為止。回傳標頭文字（不含結尾空行）與多讀到的位元組。
async fn read_head(client: &mut TcpStream) -> io::Result<(String, Vec<u8>)> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let rest = buf.split_off(pos + 4);
            buf.truncate(pos);
            let head = String::from_utf8(buf).map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "標頭不是 UTF-8"))?;
            return Ok((head, rest));
        }
        if buf.len() > HEAD_LIMIT {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "標頭過大"));
        }
        let n = client.read(&mut chunk).await?;
        if n == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        buf.extend_from_slice(&chunk[..n]);
    }
}

async fn respond(client: &mut TcpStream, refusal: &Refusal) -> io::Result<()> {
    let mut out = format!("HTTP/1.1 {} {}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n", refusal.status, refusal.reason, refusal.body.len());
    if let Some(header) = refusal.header {
        out.push_str(header);
        out.push_str("\r\n");
    }
    out.push_str("\r\n");
    out.push_str(&refusal.body);
    client.write_all(out.as_bytes()).await?;
    let _ = client.shutdown().await;
    Ok(())
}

fn refuse(status: u16, msg: &'static str) -> Refusal {
    let reason = match status {
        400 => "Bad Request",
        431 => "Request Header Fields Too Large",
        502 => "Bad Gateway",
        _ => "Error",
    };
    Refusal { status, reason, header: None, body: format!("ommd sandbox: {msg}\n") }
}

fn denied(host: &str, port: u16, reason: Reason) -> Refusal {
    // 主機名稱來自沙箱內的命令，顯示前經 prompt_text 處理（不可含控制字元）。
    let shown = prompt_text("", &format!("{host}:{port}"));
    Refusal {
        status: 403,
        reason: "Forbidden",
        header: Some("X-Proxy-Error: blocked-by-allowlist"),
        body: format!("ommd sandbox: {} blocked ({}; {})\n", shown.trim(), reason.text(), reason.key()),
    }
}

fn record(blocked: &Mutex<Vec<Blocked>>, host: &str, port: u16, reason: Reason) {
    let mut list = blocked.lock().unwrap_or_else(|e| e.into_inner());
    if list.len() < BLOCKED_LIMIT {
        list.push(Blocked { host: host.to_string(), port, reason });
    }
}
