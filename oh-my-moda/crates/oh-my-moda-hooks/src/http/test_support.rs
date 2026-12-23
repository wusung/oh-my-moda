//! HTTP hook 測試共用：假的名稱解析、記錄請求的 127.0.0.1 stub、測試用 CA。
use super::client::Resolver;
use super::proxy::ProxyEnv;
use super::{Call, Net, run_with};
use crate::hook::HookOutcome;
use oh_my_moda_config::settings::{HookCommand, HttpHookLimits};
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair, KeyUsagePurpose};
use serde_json::{Value, json};
use std::io;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::rustls::crypto::ring;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};

/// 每個名稱都解析成同一組 IP（port 用要求的值），並計算呼叫次數。
#[derive(Default)]
pub struct FakeResolver {
    pub ips: Vec<&'static str>,
    pub calls: AtomicUsize,
}

impl Resolver for FakeResolver {
    async fn resolve(&self, _host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.ips.iter().map(|ip| SocketAddr::new(ip.parse().unwrap(), port)).collect())
    }
}

/// 名稱解析成 `ips`；`proxies` 為環境變數名稱與值。
pub fn net(ips: &[&'static str], proxies: &[(&str, &str)]) -> Net<FakeResolver> {
    let find = |name: &str| proxies.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string());
    Net {
        resolver: FakeResolver { ips: ips.to_vec(), ..Default::default() },
        proxies: ProxyEnv::from_vars(find),
        vars: |_| None,
        tls: None,
    }
}

pub fn calls(net: &Net<FakeResolver>) -> usize {
    net.resolver.calls.load(Ordering::SeqCst)
}

pub fn handler(url: &str) -> HookCommand {
    serde_json::from_value(json!({"type": "http", "url": url, "timeout": 5})).unwrap()
}

/// 以 PreToolUse 執行；成功回內容，失敗回細節，逾時回 `"timed out"`。
pub async fn call(net: &Net<FakeResolver>, hook: &HookCommand, limits: &HttpHookLimits) -> Result<String, String> {
    let context: Value = json!({"hook_event_name": "PreToolUse"});
    match run_with(net, Call { event: "PreToolUse", hook, limits, context: &context, heartbeat: false }).await {
        HookOutcome::Success { stdout } => Ok(stdout),
        HookOutcome::Failed { stderr, .. } => Err(stderr),
        HookOutcome::TimedOut(_) => Err("timed out".to_string()),
        other => panic!("{other:?}"),
    }
}

pub async fn post(net: &Net<FakeResolver>, url: &str) -> Result<String, String> {
    call(net, &handler(url), &HttpHookLimits::default()).await
}

/// stub 對一個請求的回應。
pub enum Reply {
    /// 寫出後關閉。
    Close(Vec<u8>),
    /// 寫出後保持連線不動。
    Hold(Vec<u8>),
    /// 寫出後不斷重複送出第二段。
    Forever(Vec<u8>, Vec<u8>),
    /// CONNECT 成功；同一條連線繼續收請求。
    Tunnel,
}

pub fn ok(body: &str) -> Reply {
    Reply::Close(format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n{body}", body.len()).into_bytes())
}

/// 記錄請求標頭的 stub。
pub struct Server {
    pub port: u16,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Server {
    pub async fn start(reply: impl Fn(&str) -> Reply + Send + Sync + 'static) -> Self {
        Self::listen(reply, None).await
    }

    pub async fn start_tls(tls: ServerConfig, reply: impl Fn(&str) -> Reply + Send + Sync + 'static) -> Self {
        Self::listen(reply, Some(TlsAcceptor::from(Arc::new(tls)))).await
    }

    async fn listen(reply: impl Fn(&str) -> Reply + Send + Sync + 'static, tls: Option<TlsAcceptor>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (log, reply) = (Arc::clone(&seen), Arc::new(reply));
        tokio::spawn(async move {
            while let Ok((tcp, _)) = listener.accept().await {
                let (log, reply, tls) = (Arc::clone(&log), Arc::clone(&reply), tls.clone());
                tokio::spawn(async move {
                    match tls {
                        None => answer(tcp, &log, &*reply).await,
                        Some(tls) => {
                            if let Ok(stream) = tls.accept(tcp).await {
                                answer(stream, &log, &*reply).await;
                            }
                        }
                    }
                });
            }
        });
        Self { port, seen }
    }

    pub fn heads(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }

    pub fn lines(&self) -> Vec<String> {
        self.heads().iter().map(|h| h.lines().next().unwrap_or_default().to_string()).collect()
    }
}

async fn answer(mut stream: impl AsyncRead + AsyncWrite + Unpin, log: &Mutex<Vec<String>>, reply: &(impl Fn(&str) -> Reply + ?Sized)) {
    while let Some(head) = read_request(&mut stream).await {
        log.lock().unwrap().push(head.clone());
        match reply(&head) {
            Reply::Close(bytes) => {
                let _ = stream.write_all(&bytes).await;
                let _ = stream.shutdown().await;
                return;
            }
            Reply::Hold(bytes) => {
                let _ = stream.write_all(&bytes).await;
                let _ = stream.flush().await;
                tokio::time::sleep(Duration::from_secs(20)).await;
                return;
            }
            Reply::Forever(start, more) => {
                let _ = stream.write_all(&start).await;
                while stream.write_all(&more).await.is_ok() {}
                return;
            }
            Reply::Tunnel => {
                let _ = stream.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await;
            }
        }
    }
}

/// 讀完標頭與內容，回傳標頭。
async fn read_request(stream: &mut (impl AsyncRead + Unpin)) -> Option<String> {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        head.push(stream.read_u8().await.ok()?);
    }
    let head = String::from_utf8_lossy(&head).into_owned();
    let length = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap()));
    let mut body = vec![0; length.unwrap_or(0)];
    stream.read_exact(&mut body).await.ok()?;
    Some(head)
}

/// 自簽 CA 與它簽發給 `name` 的伺服器設定。
#[allow(deprecated)] // ring provider（與 `oh_my_moda_model::tls` 相同）
pub fn tls_server(name: &str) -> (CertificateDer<'static>, ServerConfig) {
    let mut ca = CertificateParams::new(Vec::<String>::new()).unwrap();
    ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    let ca_key = KeyPair::generate().unwrap();
    let root = ca.self_signed(&ca_key).unwrap().der().clone();
    let key = KeyPair::generate().unwrap();
    let leaf = CertificateParams::new(vec![name.to_string()]).unwrap();
    let leaf = leaf.signed_by(&key, &Issuer::from_params(&ca, &ca_key)).unwrap().der().clone();
    let config = ServerConfig::builder_with_provider(Arc::new(ring::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![leaf], PrivatePkcs8KeyDer::from(key.serialize_der()).into())
        .unwrap();
    (root, config)
}
