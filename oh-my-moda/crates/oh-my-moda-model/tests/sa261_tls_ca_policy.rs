//! SA-261（REQ-255）：TLS 拒絕未標示為 CA、或限定為其他用途的 root 與中繼憑證。
//!
//! 以 rcgen 產生 root → 中繼 → leaf 憑證鏈，本機起 tokio-rustls TLS server，
//! 以 `tls::client_builder_with_roots` 注入 root 後連線：
//! - 對照組：CA root＋CA 中繼 → 成功；
//! - AC-255-01：root 無 CA 旗標 → 拒絕；
//! - AC-255-02：中繼無 CA 旗標 → 拒絕；
//! - AC-255-03：root／中繼的 keyUsage 不含 keyCertSign，或 EKU 只限 clientAuth → 拒絕。

use std::net::SocketAddr;
use std::sync::Arc;

use oh_my_moda_model::tls;
use rcgen::{
    BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair,
    KeyUsagePurpose,
};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// 憑證的缺陷（只用於 root／中繼）。
#[derive(Clone, Copy)]
enum Flaw {
    /// 正常 CA：basicConstraints CA:TRUE、keyUsage keyCertSign＋cRLSign。
    None,
    /// 未標示為 CA：沒有 basicConstraints。
    NoCa,
    /// keyUsage 只有 digitalSignature（不含 keyCertSign）。
    NoCertSign,
    /// extendedKeyUsage 只有 clientAuth（限定其他用途）。
    ClientAuthOnly,
}

fn ca_params(cn: &str, flaw: Flaw) -> CertificateParams {
    let mut p = CertificateParams::new(Vec::<String>::new()).unwrap();
    p.distinguished_name.push(DnType::CommonName, cn);
    p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    p.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    match flaw {
        Flaw::None => {}
        Flaw::NoCa => p.is_ca = IsCa::NoCa,
        Flaw::NoCertSign => p.key_usages = vec![KeyUsagePurpose::DigitalSignature],
        Flaw::ClientAuthOnly => p.extended_key_usages = vec![ExtendedKeyUsagePurpose::ClientAuth],
    }
    p
}

struct Chain {
    root: CertificateDer<'static>,
    intermediate: CertificateDer<'static>,
    leaf: CertificateDer<'static>,
    leaf_key: PrivateKeyDer<'static>,
}

fn chain(root_flaw: Flaw, intermediate_flaw: Flaw) -> Chain {
    let root_key = KeyPair::generate().unwrap();
    let root_params = ca_params("SA-261 Test Root", root_flaw);
    let root = root_params.self_signed(&root_key).unwrap();

    let inter_key = KeyPair::generate().unwrap();
    let inter_params = ca_params("SA-261 Test Intermediate", intermediate_flaw);
    let inter = inter_params
        .signed_by(&inter_key, &Issuer::from_params(&root_params, &root_key))
        .unwrap();

    let leaf_key = KeyPair::generate().unwrap();
    let mut leaf_params = CertificateParams::new(vec!["localhost".to_string()]).unwrap();
    leaf_params
        .distinguished_name
        .push(DnType::CommonName, "localhost");
    leaf_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    let leaf = leaf_params
        .signed_by(&leaf_key, &Issuer::from_params(&inter_params, &inter_key))
        .unwrap();

    Chain {
        root: root.der().clone(),
        intermediate: inter.der().clone(),
        leaf: leaf.der().clone(),
        leaf_key: PrivatePkcs8KeyDer::from(leaf_key.serialize_der()).into(),
    }
}

/// 起一個回 `200 ok` 的本機 TLS server，送出 leaf＋中繼。
#[allow(deprecated)] // ring provider（與 tls 模組相同）
async fn serve(chain: &Chain) -> SocketAddr {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![chain.leaf.clone(), chain.intermediate.clone()],
            chain.leaf_key.clone_key(),
        )
        .unwrap();
    let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            let acceptor = acceptor.clone();
            tokio::spawn(async move {
                let Ok(mut tls) = acceptor.accept(tcp).await else {
                    return;
                };
                let mut buf = [0u8; 4096];
                let _ = tls.read(&mut buf).await;
                let _ = tls
                    .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok")
                    .await;
                let _ = tls.shutdown().await;
            });
        }
    });
    addr
}

/// 注入 root 後連線；成功回 body，失敗回完整錯誤鏈文字。
async fn fetch(chain: &Chain) -> Result<String, String> {
    let addr = serve(chain).await;
    let client = tls::client_builder_with_roots(vec![chain.root.clone()])
        .no_proxy()
        .resolve("localhost", addr)
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .unwrap();
    let url = format!("https://localhost:{}/", addr.port());
    match client.get(url).send().await {
        Ok(resp) => Ok(resp.text().await.unwrap()),
        Err(e) => {
            let mut text = e.to_string();
            let mut source = std::error::Error::source(&e);
            while let Some(s) = source {
                text.push_str(" | ");
                text.push_str(&s.to_string());
                source = s.source();
            }
            Err(text)
        }
    }
}

fn assert_refused(result: Result<String, String>, needle: &str, who: &str) {
    match result {
        Ok(body) => panic!("{who}：應被 TLS 拒絕，實際連線成功（body={body:?}）"),
        Err(err) => assert!(
            err.contains(needle) && err.contains(who),
            "{who}：錯誤應含 {needle:?} 與 {who:?}，實際：{err}"
        ),
    }
}

#[tokio::test]
async fn sa261_ca_root_and_ca_intermediate_connect() {
    let result = fetch(&chain(Flaw::None, Flaw::None)).await;
    assert_eq!(result.as_deref(), Ok("ok"), "對照組應連線成功：{result:?}");
}

#[tokio::test]
async fn sa261_ac01_root_without_ca_flag_refused() {
    let result = fetch(&chain(Flaw::NoCa, Flaw::None)).await;
    assert_refused(result, "certificate is not a CA", "SA-261 Test Root");
}

#[tokio::test]
async fn sa261_ac02_intermediate_without_ca_flag_refused() {
    let result = fetch(&chain(Flaw::None, Flaw::NoCa)).await;
    assert_refused(result, "certificate is not a CA", "SA-261 Test Intermediate");
}

#[tokio::test]
async fn sa261_ac03_root_key_usage_without_cert_sign_refused() {
    let result = fetch(&chain(Flaw::NoCertSign, Flaw::None)).await;
    assert_refused(result, "certificate not valid for this usage", "SA-261 Test Root");
}

#[tokio::test]
async fn sa261_ac03_intermediate_key_usage_without_cert_sign_refused() {
    let result = fetch(&chain(Flaw::None, Flaw::NoCertSign)).await;
    assert_refused(
        result,
        "certificate not valid for this usage",
        "SA-261 Test Intermediate",
    );
}

#[tokio::test]
async fn sa261_ac03_root_limited_to_client_auth_refused() {
    let result = fetch(&chain(Flaw::ClientAuthOnly, Flaw::None)).await;
    assert_refused(result, "certificate not valid for this usage", "SA-261 Test Root");
}

#[tokio::test]
async fn sa261_ac03_intermediate_limited_to_client_auth_refused() {
    let result = fetch(&chain(Flaw::None, Flaw::ClientAuthOnly)).await;
    assert_refused(
        result,
        "certificate not valid for this usage",
        "SA-261 Test Intermediate",
    );
}

#[test]
fn sa261_system_roots_client_builds() {
    tls::client_builder()
        .build()
        .expect("系統憑證庫的 client 應能建立");
    let _ = tls::client();
}
