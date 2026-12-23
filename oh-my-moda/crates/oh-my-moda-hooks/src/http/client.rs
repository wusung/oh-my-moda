//! 連線與請求：名稱解析 → 位址檢查 → TCP（→ CONNECT）（→ TLS）→ 一個 HTTP/1.1 POST。
use super::proxy::{Route, basic_auth};
use super::{Net, address, headers, text};
use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper::header::{CONNECTION, HOST, HeaderMap, HeaderValue};
use hyper::{Method, Request};
use hyper_util::rt::TokioIo;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::task::JoinSet;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::pki_types::ServerName;
use url::{Host, Position, Url};

/// 回應內容上限（FR-305-11）。
pub(super) const MAX_BODY: usize = 1024 * 1024;
/// CONNECT 回應標頭上限。
const MAX_CONNECT_HEAD: usize = 16 * 1024;
/// 還有其他位址可試時，單一位址的連線上限；避免無回應的 IPv6 用掉整個逾時。
const TRY_NEXT_AFTER: Duration = Duration::from_secs(5);

/// 名稱解析；測試以此注入結果並計算呼叫次數。
pub(super) trait Resolver: Sync {
    fn resolve(&self, host: &str, port: u16) -> impl Future<Output = io::Result<Vec<SocketAddr>>> + Send;
}

pub(super) struct SystemResolver;

impl Resolver for SystemResolver {
    async fn resolve(&self, host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
        Ok(tokio::net::lookup_host((host, port)).await?.collect())
    }
}

pub(super) trait Stream: AsyncRead + AsyncWrite + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Unpin> Stream for T {}
pub(super) type BoxStream = Box<dyn Stream>;

/// 建立到目的端的連線；經 proxy 時主機名稱原樣交給 proxy，本機不解析。
pub(super) async fn open<R: Resolver>(net: &Net<R>, url: &Url, route: &Route) -> Result<BoxStream, String> {
    let stream: BoxStream = match route {
        Route::Direct => {
            let addresses = addresses(net, url).await?;
            if let Some(Host::Domain(name)) = url.host() {
                address::check_resolved(name, &addresses)?;
            }
            Box::new(dial(&addresses).await.map_err(|(address, e)| format!("connect {} {address}", reason(&e)))?)
        }
        Route::Proxy(proxy) => tunnel(net, proxy, url).await?,
    };
    if url.scheme() == "https" { secure(net, url, stream).await } else { Ok(stream) }
}

async fn addresses<R: Resolver>(net: &Net<R>, url: &Url) -> Result<Vec<SocketAddr>, String> {
    let port = port(url);
    let name = match url.host() {
        Some(Host::Ipv4(ip)) => return Ok(vec![(ip, port).into()]),
        Some(Host::Ipv6(ip)) => return Ok(vec![(ip, port).into()]),
        Some(Host::Domain(name)) => name,
        None => return Err("Invalid URL".to_string()),
    };
    match net.resolver.resolve(name, port).await {
        Ok(found) if !found.is_empty() => Ok(found),
        _ => Err(format!("could not resolve host {name}")),
    }
}

/// 依序嘗試；全部失敗時回傳最後一個位址與原因。
async fn dial(addresses: &[SocketAddr]) -> Result<TcpStream, (SocketAddr, io::Error)> {
    let (last, others) = addresses.split_last().expect("呼叫端已確認有位址");
    for address in others {
        if let Ok(Ok(stream)) = tokio::time::timeout(TRY_NEXT_AFTER, TcpStream::connect(address)).await {
            return Ok(stream);
        }
    }
    TcpStream::connect(last).await.map_err(|e| (*last, e))
}

/// 以 CONNECT 建立通道；訊息不含 proxy 的網址與帳密。
async fn tunnel<R: Resolver>(net: &Net<R>, proxy: &Url, url: &Url) -> Result<BoxStream, String> {
    let addresses = addresses(net, proxy).await.map_err(|_| "could not resolve the proxy host".to_string())?;
    let tcp = dial(&addresses).await.map_err(|(_, e)| match e.kind() {
        io::ErrorKind::ConnectionRefused => "proxy refused the connection".to_string(),
        _ => format!("could not connect to the proxy: {}", reason(&e)),
    })?;
    let mut stream: BoxStream = Box::new(tcp);
    if proxy.scheme() == "https" {
        stream = secure(net, proxy, stream).await.map_err(|e| format!("could not connect to the proxy: {e}"))?;
    }
    let target = format!("{}:{}", url.host_str().unwrap_or_default(), port(url));
    let mut head = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n").into_bytes();
    head.extend_from_slice(b"User-Agent: ");
    head.extend_from_slice(headers::user_agent().as_bytes());
    if let Some(auth) = basic_auth(proxy) {
        head.extend_from_slice(b"\r\nProxy-Authorization: ");
        head.extend_from_slice(auth.as_bytes());
    }
    head.extend_from_slice(b"\r\n\r\n");
    let status = connect_status(&mut stream, &head).await.map_err(|e| format!("proxy connection failed: {}", reason(&e)))?;
    match status {
        Some(200..=299) => Ok(stream),
        Some(code) => Err(format!("proxy refused the connection (HTTP {code})")),
        None => Err("proxy sent an invalid response".to_string()),
    }
}

/// 送出 CONNECT 並讀到標頭結束為止；逐位元組讀取，不會取走通道內的資料。
async fn connect_status(stream: &mut BoxStream, head: &[u8]) -> io::Result<Option<u16>> {
    stream.write_all(head).await?;
    stream.flush().await?;
    let mut answer = Vec::new();
    while !answer.ends_with(b"\r\n\r\n") {
        if answer.len() >= MAX_CONNECT_HEAD {
            return Ok(None);
        }
        answer.push(stream.read_u8().await?);
    }
    let answer = String::from_utf8_lossy(&answer);
    let mut parts = answer.split_ascii_whitespace();
    let http = parts.next().is_some_and(|v| v.starts_with("HTTP/1."));
    Ok(parts.next().filter(|_| http).and_then(|code| code.parse().ok()))
}

/// TLS：設定與憑證政策由 `oh_my_moda_model::tls` 提供，以網址的主機名稱驗證。
async fn secure<R>(net: &Net<R>, url: &Url, stream: BoxStream) -> Result<BoxStream, String> {
    let name = match url.host() {
        Some(Host::Domain(name)) => {
            let name = name.strip_suffix('.').unwrap_or(name).to_string();
            ServerName::try_from(name).map_err(|_| "Invalid URL".to_string())?
        }
        Some(Host::Ipv4(ip)) => ServerName::from(std::net::IpAddr::V4(ip)),
        Some(Host::Ipv6(ip)) => ServerName::from(std::net::IpAddr::V6(ip)),
        None => return Err("Invalid URL".to_string()),
    };
    let config = net.tls.clone().unwrap_or_else(oh_my_moda_model::tls::client_config);
    match TlsConnector::from(Arc::clone(&config)).connect(name, stream).await {
        Ok(stream) => Ok(Box::new(stream)),
        Err(e) => Err(format!("TLS error: {}", text::strip_controls(&e.to_string()))),
    }
}

/// 送出 POST 並讀完 2xx 的內容；其他狀態碼不讀內容，也不跟隨轉址。
pub(super) async fn post(stream: BoxStream, url: &Url, headers: HeaderMap, payload: Vec<u8>) -> Result<Vec<u8>, String> {
    let failed = |e: hyper::Error| format!("HTTP request failed: {e}");
    let host = match url.port() {
        Some(port) => format!("{}:{port}", url.host_str().unwrap_or_default()),
        None => url.host_str().unwrap_or_default().to_string(),
    };
    let mut request = Request::builder()
        .method(Method::POST)
        .uri(&url[Position::BeforePath..Position::AfterQuery])
        .body(Full::new(Bytes::from(payload)))
        .map_err(|_| "Invalid URL".to_string())?;
    *request.headers_mut() = headers;
    request.headers_mut().insert(HOST, HeaderValue::from_str(&host).map_err(|_| "Invalid URL".to_string())?);
    request.headers_mut().insert(CONNECTION, HeaderValue::from_static("close"));

    let (mut sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream)).await.map_err(failed)?;
    // 離開本函式（含 future 被丟棄）時 JoinSet 會中止連線工作。
    let mut tasks = JoinSet::new();
    tasks.spawn(connection);
    let response = sender.send_request(request).await.map_err(failed)?;
    if !response.status().is_success() {
        return Err(format!("HTTP {} from {}", response.status().as_u16(), text::display_url(url)));
    }
    let (mut body, mut out) = (response.into_body(), Vec::new());
    while let Some(frame) = body.frame().await {
        let Ok(data) = frame.map_err(failed)?.into_data() else { continue };
        if out.len() + data.len() > MAX_BODY {
            return Err("HTTP hook response body is larger than 1 MiB".to_string());
        }
        out.extend_from_slice(&data);
    }
    Ok(out)
}

fn port(url: &Url) -> u16 {
    url.port_or_known_default().unwrap_or(80)
}

/// 常見的連線錯誤顯示代碼（同 Claude Code），其他顯示系統訊息。
fn reason(e: &io::Error) -> String {
    let code = match e.kind() {
        io::ErrorKind::ConnectionRefused => "ECONNREFUSED",
        io::ErrorKind::ConnectionReset => "ECONNRESET",
        io::ErrorKind::HostUnreachable => "EHOSTUNREACH",
        io::ErrorKind::NetworkUnreachable => "ENETUNREACH",
        io::ErrorKind::TimedOut => "ETIMEDOUT",
        io::ErrorKind::UnexpectedEof => "connection closed",
        _ => return e.to_string(),
    };
    code.to_string()
}

#[cfg(test)]
mod tests;
