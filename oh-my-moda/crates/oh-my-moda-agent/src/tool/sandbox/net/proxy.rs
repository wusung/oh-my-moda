//! 沙箱命令的 proxy（SA-336 裁決 4、Q5）。
//!
//! 每個命令一個 listener（啟動程式建立，經 [`super::launcher`] 傳回），由全行程共用的背景 runtime 處理。
//! 每條連線只處理一個請求：`CONNECT` 建立隧道後固定目標；一般 HTTP 請求轉發一次後關閉，不能在同一連線換主機。
//!
//! 上游 proxy（Q5）：目標是 localhost 類名稱、回送位址、或符合 `NO_PROXY` 時直接連線並檢查解析結果；
//! 其餘目標經上游連出，此時只做名稱規則，`resolved` 為空，不做解析後的回送檢查（無法得知上游解析的位址）。
//! 送往上游的主機用正規化後的名稱，與判斷的名稱相同（SA-336 審查 1）。

use std::fmt;
use std::io;
use std::net::{IpAddr, SocketAddr, TcpListener};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::runtime::Handle;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::timeout;

use super::rules::{self, Reason, Verdict};
use super::Policy;
use crate::prompt_text::prompt_text;
use crate::tool::sandbox::judge::Answer;
use parse::{base64, parse_request, percent_decode, split_authority, url_authority, Request};

mod parse;

#[cfg(test)]
mod tests;

/// 每個命令同時進行的連線上限。超過時等待，不拒絕（裁決 1）。
pub const MAX_CONNECTIONS: usize = 256;
/// 請求標頭的上限（位元組）。
const HEAD_LIMIT: usize = 16 * 1024;
const HEAD_TIMEOUT: Duration = Duration::from_secs(10);
/// 一個目標的連線總時限（所有位址共用）。
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// 記錄的被擋連線上限；工具結果只會列出前幾筆。
const BLOCKED_LIMIT: usize = 100;

/// 上游 proxy。`auth` 為 `Proxy-Authorization` 的值，不得出現在日誌或錯誤訊息中，`Debug` 也隱藏它。
#[derive(Clone, PartialEq, Eq)]
pub struct Upstream {
    pub host: String,
    pub port: u16,
    auth: Option<String>,
}

impl fmt::Debug for Upstream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Upstream")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("auth", &self.auth.as_ref().map(|_| "<hidden>"))
            .finish()
    }
}

impl Upstream {
    /// 是否有帳密（只給顯示用；不回傳帳密本身）。
    pub fn has_auth(&self) -> bool {
        self.auth.is_some()
    }

    /// `host:port`、`http://host:port`、`http://user:pass@host:port`。`https://` 不支援（明文 proxy 連線）。
    /// 錯誤訊息不含輸入內容，避免帳密外洩。
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim().trim_end_matches('/');
        let rest = match trimmed.split_once("://") {
            Some((scheme, rest)) if scheme.eq_ignore_ascii_case("http") => rest,
            Some(_) => return Err("只支援 http:// 的上游 proxy（不支援 https://）".to_string()),
            None => trimmed,
        };
        let (userinfo, hostport) = match rest.rsplit_once('@') {
            Some((info, hostport)) => (Some(info), hostport),
            None => (None, rest),
        };
        if hostport.contains('/') {
            return Err("上游 proxy 的位址不可含路徑".to_string());
        }
        let (host, port) = split_authority(hostport, Some(80)).ok_or("無法解析上游 proxy 的位址（應為 host:port 或 http://host:port）")?;
        if rules::normalize_host(&host).is_none() {
            return Err("上游 proxy 的主機名稱不合法".to_string());
        }
        let auth = userinfo.map(|info| {
            let (user, pass) = info.split_once(':').unwrap_or((info, ""));
            let token = format!("{}:{}", percent_decode(user), percent_decode(pass));
            format!("Basic {}", base64(token.as_bytes()))
        });
        Ok(Self { host, port, auth })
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
    /// 直接連線，依序嘗試這些已檢查過的位址。
    Direct(Vec<SocketAddr>),
    /// 經上游 proxy。
    Upstream { up: Upstream },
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
        Ok(Err(e)) if e.kind() == io::ErrorKind::InvalidData => return respond(&mut client, &refuse(431, "請求標頭過大或格式錯誤")).await,
        _ => return Ok(()),
    };
    let request = match parse_request(&head) {
        Ok(request) => request,
        Err(msg) => return respond(&mut client, &refuse(400, msg)).await,
    };
    match request {
        Request::Connect { host, port } => {
            let (route, name) = match decide(policy, blocked, &host, port).await {
                Ok(decided) => decided,
                Err(refusal) => return respond(&mut client, &refusal).await,
            };
            let authority = authority_of(&name, port);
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
        Request::Absolute { method, host, port, path, version, headers, body_len } => {
            let (route, name) = match decide(policy, blocked, &host, port).await {
                Ok(decided) => decided,
                Err(refusal) => return respond(&mut client, &refusal).await,
            };
            let mut target = match dial_route(&route, None).await {
                Ok(stream) => stream,
                Err(refusal) => return respond(&mut client, &refusal).await,
            };
            let authority = url_authority(&name, port);
            // 直接連線用 origin-form；上游 proxy 需要 absolute-form。
            let request_line = match &route {
                Route::Direct(_) => format!("{method} {path} {version}"),
                Route::Upstream { .. } => format!("{method} http://{authority}{path} {version}"),
            };
            let mut out = format!("{request_line}\r\nHost: {authority}\r\nConnection: close\r\n");
            if let Route::Upstream { up, .. } = &route {
                if let Some(auth) = &up.auth {
                    out.push_str(&format!("Proxy-Authorization: {auth}\r\n"));
                }
            }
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

/// 判斷目標並決定路由；回傳路由與正規化後的名稱。拒絕時記錄並回傳 403。
async fn decide(policy: &Policy, blocked: &Mutex<Vec<Blocked>>, host: &str, port: u16) -> Result<(Route, String), Refusal> {
    decide_with(policy, blocked, host, port, |name, port| async move { resolve(&name, port).await }).await
}

/// `lookup` 解析名稱；測試以計數的版本替換。
async fn decide_with<F>(policy: &Policy, blocked: &Mutex<Vec<Blocked>>, host: &str, port: u16, lookup: impl Fn(String, u16) -> F) -> Result<(Route, String), Refusal>
where
    F: std::future::Future<Output = Vec<SocketAddr>>,
{
    let Some(normalized) = rules::normalize_host(host) else {
        return Err(refuse(400, "主機名稱不合法（只接受英數字、`.`、`-`、`_`）"));
    };
    let direct = policy.is_direct(&normalized);
    // 先以空的解析結果判斷規則：被拒絕就不查 DNS（SA-336 A）。
    // 等待分類器期間同樣不查 DNS、不連線（SA-336 D）。
    let refused = match rules::decide(&policy.rules, policy.mode, &normalized, port, &[]) {
        Verdict::Allow => None,
        Verdict::Deny(reason) => Some(reason),
        Verdict::Judge => judged(policy, &normalized.name, port).await,
        // 不等待回答：先拒絕這次連線，回合結束後才詢問，其他連線不受影響（SA-336 批次 2b）。
        Verdict::Ask => Some(match &policy.ticket {
            Some(ticket) if ticket.offer(&normalized.name) => Reason::AwaitingUser,
            _ => Reason::NotAllowed,
        }),
    };
    if let Some(reason) = refused {
        record(blocked, host, port, reason);
        return Err(denied(host, port, reason));
    }
    // 名稱通過後才解析，再以解析結果做回送檢查。
    let addrs: Vec<SocketAddr> = match normalized.ip {
        Some(ip) => vec![SocketAddr::new(ip, port)],
        None if direct => lookup(normalized.name.clone(), port).await,
        None => Vec::new(),
    };
    let ips: Vec<IpAddr> = addrs.iter().map(SocketAddr::ip).collect();
    if direct && rules::check_loopback_after_allow(&policy.rules, policy.mode, &normalized, &ips) {
        record(blocked, host, port, Reason::LoopbackName);
        return Err(denied(host, port, Reason::LoopbackName));
    }
    if direct {
        if addrs.is_empty() {
            return Err(refuse(502, "無法解析目標位址"));
        }
        return Ok((Route::Direct(addrs), normalized.name));
    }
    match policy.upstream.clone() {
        Some(up) => Ok((Route::Upstream { up }, normalized.name)),
        // is_direct 在沒有上游時必為 true；保留這個分支只為型別完整。
        None => Err(refuse(502, "沒有可用的上游 proxy")),
    }
}

/// 詢問分類器；回傳拒絕的原因，允許時為 `None`。
async fn judged(policy: &Policy, name: &str, port: u16) -> Option<Reason> {
    let Some(judge) = &policy.judge else { return Some(Reason::NotAllowed) };
    match judge.ask(name, port).await {
        Answer::Allow => None,
        Answer::Denied => Some(Reason::ClassifierDenied),
        Answer::Unavailable => Some(Reason::ClassifierUnavailable),
    }
}

async fn resolve(name: &str, port: u16) -> Vec<SocketAddr> {
    match timeout(CONNECT_TIMEOUT, tokio::net::lookup_host((name, port))).await {
        Ok(Ok(addrs)) => addrs.collect(),
        _ => Vec::new(),
    }
}

/// 第 `left` 個位址（含本次，`left` 為剩餘位址數）可用的時限：剩餘時間平分給尚未嘗試的位址，
/// 避免第一個位址沒有回應（例如 IPv6 封包被丟棄）時吃掉全部時限（SA-336 審查 5 的小改）。
pub(super) fn attempt_budget(remaining: Duration, left: usize) -> Duration {
    remaining / u32::try_from(left.max(1)).unwrap_or(u32::MAX)
}

/// 依序嘗試位址，共用一個總時限；每個位址最多用 [`attempt_budget`]。全部失敗回 `None`（SA-336 審查 5）。
async fn connect_first(addrs: &[SocketAddr], deadline: Instant) -> Option<TcpStream> {
    for (i, addr) in addrs.iter().enumerate() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        let budget = attempt_budget(remaining, addrs.len() - i);
        if let Ok(Ok(stream)) = timeout(budget, TcpStream::connect(addr)).await {
            return Some(stream);
        }
    }
    None
}

/// 建立到目標（或上游 proxy）的連線。`tunnel` 為 CONNECT 的目標 authority：經上游時在這裡送出 CONNECT 並確認 200，
/// 回傳的連線即為隧道；absolute-form 請求傳 `None`，連線到上游後由呼叫端送出請求。
async fn dial_route(route: &Route, tunnel: Option<&str>) -> Result<TcpStream, Refusal> {
    let deadline = Instant::now() + CONNECT_TIMEOUT;
    match route {
        Route::Direct(addrs) => connect_first(addrs, deadline).await.ok_or_else(|| refuse(502, "無法連線到目標")),
        Route::Upstream { up } => {
            let addrs = resolve(&up.host, up.port).await;
            let mut stream = connect_first(&addrs, deadline).await.ok_or_else(|| refuse(502, "無法連線到上游 proxy"))?;
            let Some(authority) = tunnel else { return Ok(stream) };
            let mut line = format!("CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\n");
            if let Some(auth) = &up.auth {
                line.push_str(&format!("Proxy-Authorization: {auth}\r\n"));
            }
            line.push_str("\r\n");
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

/// 不轉送的標頭：連線層的標頭，以及 `Proxy-Authorization`（不讓沙箱內的命令注入上游憑證）。
fn is_hop_header(line: &str) -> bool {
    let name = line.split(':').next().unwrap_or_default().trim();
    ["host", "connection", "proxy-connection", "keep-alive", "proxy-authorization"].iter().any(|h| name.eq_ignore_ascii_case(h))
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
    let mut out = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n",
        refusal.status,
        refusal.reason,
        refusal.body.len()
    );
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
