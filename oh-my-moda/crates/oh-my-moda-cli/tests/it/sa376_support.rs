//! SA-376 共用：以測試憑證提供 `https` 的本機模型端點。

use crate::network_support::{read_head, REPLY};
use rcgen::{BasicConstraints, Certificate, CertificateParams, IsCa, Issuer, KeyPair, KeyUsagePurpose};
use rustls::pki_types::PrivatePkcs8KeyDer;
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use serde_json::{Value, json};
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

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
    start(ca_cert.pem(), &leaf, &key)
}

/// 端點用沒有 CA 標示的自簽憑證；`ca` 就是這張憑證。
pub fn self_signed_without_ca() -> TlsEndpoint {
    let key = KeyPair::generate().unwrap();
    let cert = leaf_params().self_signed(&key).unwrap();
    start(cert.pem(), &cert, &key)
}

fn leaf_params() -> CertificateParams {
    CertificateParams::new(vec!["127.0.0.1".to_string()]).unwrap()
}

#[allow(deprecated)] // ring provider（與 tls 模組相同）
fn start(ca: String, cert: &Certificate, key: &KeyPair) -> TlsEndpoint {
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
            std::thread::spawn(move || serve(tcp, config));
        }
    });
    TlsEndpoint { url, ca }
}

fn serve(tcp: TcpStream, config: Arc<ServerConfig>) {
    let mut tls = StreamOwned::new(ServerConnection::new(config).unwrap(), tcp);
    let Some(head) = read_head(&mut tls) else { return };
    respond(&mut tls, &head, json!([{"type": "text", "text": REPLY}]), "end_turn");
}

pub(crate) fn respond(tls: &mut StreamOwned<ServerConnection, TcpStream>, head: &str, content: Value, stop: &str) {
    let body = if head.starts_with("POST") {
        json!({"id": "m", "type": "message", "role": "assistant", "model": "stub", "content": content,
            "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}})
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
