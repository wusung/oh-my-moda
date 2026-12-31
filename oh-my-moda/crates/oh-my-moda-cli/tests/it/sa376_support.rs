//! SA-376 共用：以測試憑證提供 `https` 的本機模型端點。

use crate::network_support::{read_head, REPLY};
use rcgen::{BasicConstraints, Certificate, CertificateParams, IsCa, Issuer, KeyPair, KeyUsagePurpose};
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use rustls::server::WebPkiClientVerifier;
use rustls::{RootCertStore, ServerConfig, ServerConnection, StreamOwned};
use serde_json::json;
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, RwLock};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub struct TlsEndpoint {
    pub url: String,
    /// 用戶端要信任的憑證（PEM）。
    pub ca: String,
}

/// 端點憑證由測試 CA 簽發。
pub fn signed_by_ca() -> TlsEndpoint {
    let ca_key = KeyPair::generate().unwrap();
    let mut ca = CertificateParams::new(Vec::<String>::new()).unwrap();
    ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    let ca_cert = ca.self_signed(&ca_key).unwrap();
    let key = KeyPair::generate().unwrap();
    let leaf = leaf_params().signed_by(&key, &Issuer::from_params(&ca, &ca_key)).unwrap();
    start(ca_cert.pem(), &leaf, &key, false)
}

/// 端點用沒有 CA 標示的自簽憑證；`ca` 就是這張憑證。
pub fn self_signed_without_ca() -> TlsEndpoint {
    let key = KeyPair::generate().unwrap();
    let cert = leaf_params().self_signed(&key).unwrap();
    start(cert.pem(), &cert, &key, false)
}

/// 端點要求用戶端憑證（mTLS）：伺服器信任 `client_ca`，可在執行中換掉信任的用戶端 CA。
/// `client_certs` 記錄每個連線出現的對端憑證 DER（第一張）。
pub fn require_client_cert(client_ca: &Certificate, client_certs: Arc<RwLock<Vec<Vec<u8>>>>) -> TlsEndpoint {
    let key = KeyPair::generate().unwrap();
    let cert = leaf_params().self_signed(&key).unwrap();
    start_with_verifier(cert.pem(), &cert, &key, client_ca, client_certs)
}

fn leaf_params() -> CertificateParams {
    CertificateParams::new(vec!["127.0.0.1".to_string()]).unwrap()
}

#[allow(deprecated)] // ring provider（與 tls 模組相同）
fn start(ca: String, cert: &Certificate, key: &KeyPair, require_client: bool) -> TlsEndpoint {
    if require_client {
        unreachable!("use start_with_verifier for mTLS")
    }
    start_plain(ca, cert, key)
}

fn start_plain(ca: String, cert: &Certificate, key: &KeyPair) -> TlsEndpoint {
    let config = ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.der().clone()], PrivatePkcs8KeyDer::from(key.serialize_der()).into())
        .unwrap();
    let config = Arc::new(config);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("https://127.0.0.1:{}", listener.local_addr().unwrap().port());
    std::thread::spawn(move || {
        for tcp in listener.incoming().flatten() {
            let config = Arc::clone(&config);
            std::thread::spawn(move || serve_plain(tcp, config));
        }
    });
    TlsEndpoint { url, ca }
}

fn start_with_verifier(
    ca: String,
    cert: &Certificate,
    key: &KeyPair,
    client_ca: &Certificate,
    client_certs: Arc<RwLock<Vec<Vec<u8>>>>,
) -> TlsEndpoint {
    let mut roots = RootCertStore::empty();
    roots.add(client_ca.der().clone()).unwrap();
    let verifier = WebPkiClientVerifier::builder_with_provider(
        Arc::new(roots),
        Arc::new(rustls::crypto::ring::default_provider()),
    )
    .build()
    .unwrap();
    let client_certs_shared = Arc::clone(&client_certs);
    let config = ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_client_cert_verifier(verifier)
        .with_single_cert(vec![cert.der().clone()], PrivatePkcs8KeyDer::from(key.serialize_der()).into())
        .unwrap();
    let config = Arc::new(config);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("https://127.0.0.1:{}", listener.local_addr().unwrap().port());
    std::thread::spawn(move || {
        for tcp in listener.incoming().flatten() {
            let config = Arc::clone(&config);
            let client_certs = Arc::clone(&client_certs_shared);
            std::thread::spawn(move || serve_mtls(tcp, config, client_certs));
        }
    });
    TlsEndpoint { url, ca }
}

fn serve_plain(tcp: TcpStream, config: Arc<ServerConfig>) {
    let mut tls = StreamOwned::new(ServerConnection::new(config).unwrap(), tcp);
    let Some(head) = read_head(&mut tls) else { return };
    let body = if head.starts_with("POST") {
        json!({"id": "m", "type": "message", "role": "assistant", "model": "stub",
            "content": [{"type": "text", "text": REPLY}], "stop_reason": "end_turn",
            "usage": {"input_tokens": 1, "output_tokens": 1}})
    } else {
        json!({"data": [{"id": "stub"}]})
    }
    .to_string();
    let _ = write!(
        tls,
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    tls.conn.send_close_notify();
    let _ = tls.flush();
}

fn serve_mtls(tcp: TcpStream, config: Arc<ServerConfig>, client_certs: Arc<RwLock<Vec<Vec<u8>>>>) {
    let mut tls = StreamOwned::new(ServerConnection::new(config).unwrap(), tcp);
    let Some(head) = read_head(&mut tls) else { return };
    if let Some(peer) = tls.conn.peer_certificates().and_then(|certs| certs.first()) {
        client_certs.write().unwrap().push(peer.to_vec());
    }
    let body = if head.starts_with("POST") {
        json!({"id": "m", "type": "message", "role": "assistant", "model": "stub",
            "content": [{"type": "text", "text": REPLY}], "stop_reason": "end_turn",
            "usage": {"input_tokens": 1, "output_tokens": 1}})
    } else {
        json!({"data": [{"id": "stub"}]})
    }
    .to_string();
    let _ = write!(
        tls,
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    tls.conn.send_close_notify();
    let _ = tls.flush();
}

/// 可在執行中換掉信任的用戶端 CA。
pub struct ClientCertEndpoint {
    pub url: String,
    pub client_ca: String,
    pub client_certs: Arc<RwLock<Vec<Vec<u8>>>>,
    ca_key: KeyPair,
    ca_params: CertificateParams,
    ca_cert: Certificate,
    server_cert: Certificate,
    server_key: KeyPair,
    config_lock: Arc<RwLock<Arc<ServerConfig>>>,
    stop_flag: Arc<AtomicBool>,
}

impl ClientCertEndpoint {
    pub fn new() -> Self {
        let ca_key = KeyPair::generate().unwrap();
        let mut ca_params = CertificateParams::new(Vec::<String>::new()).unwrap();
        ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        ca_params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
        let ca_cert = ca_params.self_signed(&ca_key).unwrap();
        let server_key = KeyPair::generate().unwrap();
        let server_cert = leaf_params().signed_by(&server_key, &Issuer::from_params(&ca_params, &ca_key)).unwrap();
        let client_certs: Arc<RwLock<Vec<Vec<u8>>>> = Default::default();
        let config_lock = Self::build_config_lock(&ca_cert, &server_cert, &server_key);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let url = format!("https://127.0.0.1:{port}");
        listener.set_nonblocking(true).unwrap();
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_flag_clone = Arc::clone(&stop_flag);
        let config_lock_clone = Arc::clone(&config_lock);
        let client_certs_shared = Arc::clone(&client_certs);
        let listener_clone = listener;
        std::thread::spawn(move || {
            loop {
                match listener_clone.accept() {
                    Ok((tcp, _)) => {
                        let config = config_lock_clone.read().unwrap().clone();
                        let client_certs = Arc::clone(&client_certs_shared);
                        std::thread::spawn(move || serve_mtls(tcp, config, client_certs));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        if stop_flag_clone.load(Ordering::Relaxed) {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Err(_) => {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                }
            }
        });
        Self {
            url,
            client_ca: ca_cert.pem(),
            client_certs,
            ca_key,
            ca_params,
            ca_cert,
            server_cert,
            server_key,
            config_lock,
            stop_flag,
        }
    }

    /// 原始 CA 憑證（測試用，可切換回來）。
    pub fn original_ca(&self) -> &Certificate {
        &self.ca_cert
    }

    /// 停止接受新連線。
    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }

    /// 執行中換掉信任的用戶端 CA（伺服器憑證不變）。
    pub fn set_client_ca(&mut self, new_ca: &Certificate) {
        let mut roots = RootCertStore::empty();
        roots.add(new_ca.der().clone()).unwrap();
        let verifier = WebPkiClientVerifier::builder_with_provider(
            Arc::new(roots),
            Arc::new(rustls::crypto::ring::default_provider()),
        )
        .build()
        .unwrap();
        let config = ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_client_cert_verifier(verifier)
            .with_single_cert(vec![self.server_cert.der().clone()], PrivatePkcs8KeyDer::from(self.server_key.serialize_der()).into())
            .unwrap();
        *self.config_lock.write().unwrap() = Arc::new(config);
        self.client_ca = new_ca.pem();
    }

    /// 由這個端點的 CA 簽發一張用戶端憑證（測試用，不放進 repo）。
    pub fn issue_client_cert(&self, key: &KeyPair) -> Certificate {
        let mut params = CertificateParams::new(vec!["localhost".to_string()]).unwrap();
        params.is_ca = IsCa::NoCa;
        params.key_usages = vec![
            KeyUsagePurpose::DigitalSignature,
            KeyUsagePurpose::KeyEncipherment,
        ];
        params
            .signed_by(key, &Issuer::from_params(&self.ca_params, &self.ca_key))
            .expect("client cert should be signable by endpoint CA")
    }

    fn build_config_lock(client_ca: &Certificate, server_cert: &Certificate, server_key: &KeyPair) -> Arc<RwLock<Arc<ServerConfig>>> {
        let mut roots = RootCertStore::empty();
        roots.add(client_ca.der().clone()).unwrap();
        let verifier = WebPkiClientVerifier::builder_with_provider(
            Arc::new(roots),
            Arc::new(rustls::crypto::ring::default_provider()),
        )
        .build()
        .unwrap();
        let config = ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_client_cert_verifier(verifier)
            .with_single_cert(vec![server_cert.der().clone()], PrivatePkcs8KeyDer::from(server_key.serialize_der()).into())
            .unwrap();
        Arc::new(RwLock::new(Arc::new(config)))
    }
}

fn serve(tcp: TcpStream, config: Arc<ServerConfig>) {
    let mut tls = StreamOwned::new(ServerConnection::new(config).unwrap(), tcp);
    let Some(head) = read_head(&mut tls) else { return };
    let body = if head.starts_with("POST") {
        json!({"id": "m", "type": "message", "role": "assistant", "model": "stub",
            "content": [{"type": "text", "text": REPLY}], "stop_reason": "end_turn",
            "usage": {"input_tokens": 1, "output_tokens": 1}})
    } else {
        json!({"data": [{"id": "stub"}]})
    }
    .to_string();
    let _ = write!(
        tls,
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    tls.conn.send_close_notify();
    let _ = tls.flush();
}
