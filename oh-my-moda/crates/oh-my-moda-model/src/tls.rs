//! SA-261（REQ-255）：所有 HTTP client 的 TLS 設定入口。
//!
//! 對標 Claude Code 2.1.347「TLS refuses trusted root and intermediate certificates
//! that aren't marked as a certificate authority, or that are limited to another use」。
//! 一律以 rustls 連線（不再用 native-tls／OpenSSL），信任錨來自系統憑證庫
//! （`rustls-native-certs`，含 `SSL_CERT_FILE`／`SSL_CERT_DIR`）、附帶憑證與
//! `NODE_EXTRA_CA_CERTS`（[`roots`]，SA-376），並套用 [`verifier`] 的 CA 憑證政策。新增 HTTP client 時一律用 [`client_builder`]／[`client`]，
//! 不直接呼叫 `reqwest::Client::builder()`／`Client::new()`。
//! 帶模型金鑰的請求改用 [`model_client_builder`]／[`model_client`]（D-115：不跟隨跨主機重新導向）。

mod ca_hint;
mod client_identity;
mod policy;
mod proxy_guard;
mod redirect;
mod roots;
mod verifier;

pub use ca_hint::ca_hint;
pub use client_identity::{client_identity_summary, set_client_identity_logger};
pub(crate) use client_identity::reload_client_identity;
pub use policy::{CertPolicyError, CertRole, Violation};
pub use proxy_guard::{
    InvalidProxy, STARTUP_PROXY_VARS, describe_error, invalid_proxy, invalid_startup_proxy, request_error,
    skipped_all_proxy,
};
pub use redirect::{
    McpRedirectRefused, RedirectRefused, mcp_client_builder, mcp_redirect_refused, model_client, model_client_builder,
    redirect_refused,
};
pub use roots::{root_summary, root_warnings};

use std::sync::{Arc, OnceLock};

use rustls::ClientConfig;
use rustls::client::ResolvesClientCert;
use rustls::pki_types::CertificateDer;

/// 套用 CA 憑證政策、信任系統憑證庫的 `reqwest::ClientBuilder`。
/// 代理網址無法解析時，要經過它的請求會失敗，不會直接連線（D-245）。
pub fn client_builder() -> reqwest::ClientBuilder {
    proxy_guard::apply(reqwest::Client::builder().use_preconfigured_tls(client_config().as_ref().clone()))
}

/// 同一份 TLS 設定，給不經 `reqwest` 自行建立連線的 HTTP client（HTTP hook，SA-341）。
pub fn client_config() -> Arc<ClientConfig> {
    static SYSTEM: OnceLock<Arc<ClientConfig>> = OnceLock::new();
    SYSTEM.get_or_init(|| {
        Arc::new(config_with_roots(
            roots::root_settings().roots(system_roots),
            client_identity::identity().cloned(),
        ))
    })
    .clone()
}

/// 以指定 root 取代系統憑證庫的 [`client_config`]（測試與內部用）。
#[doc(hidden)]
pub fn client_config_with_roots(roots: Vec<CertificateDer<'static>>) -> Arc<ClientConfig> {
    Arc::new(config_with_roots(roots, None))
}

/// `client_builder().build()`；取代 `reqwest::Client::new()`。
pub fn client() -> reqwest::Client {
    client_builder()
        .build()
        .expect("reqwest client with rustls CA policy should build")
}

/// 以指定 root 取代系統憑證庫（測試與內部用）。
#[doc(hidden)]
pub fn client_builder_with_roots(roots: Vec<CertificateDer<'static>>) -> reqwest::ClientBuilder {
    reqwest::Client::builder().use_preconfigured_tls(config_with_roots(roots, None))
}

/// 系統憑證庫；個別讀取錯誤略過（與 reqwest `rustls-tls-native-roots` 相同）。
fn system_roots() -> Vec<CertificateDer<'static>> {
    rustls_native_certs::load_native_certs().certs
}

/// ring：與 reqwest `rustls-tls-*` 預設相同，Windows（x86_64-pc-windows-gnu）交叉建置
/// 不需 cmake／nasm（aws-lc-rs 需要）。
#[allow(deprecated)]
fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

/// ALPN 不設（只走 HTTP/1.1），與先前 native-tls 預設行為相同。
fn config_with_roots(
    roots: Vec<CertificateDer<'static>>,
    identity: Option<Arc<client_identity::ClientIdentity>>,
) -> ClientConfig {
    let provider = provider();
    let verifier = verifier::CaPolicyVerifier::new(roots, provider.clone());
    let builder = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("ring provider supports the default TLS protocol versions")
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier));
    let mut config = match identity {
        Some(ref identity) => {
            let resolver: Arc<dyn ResolvesClientCert> = identity.clone();
            builder.with_client_cert_resolver(resolver)
        }
        None => builder.with_no_client_auth(),
    };
    // TLS 會話續用不會重新送用戶端憑證，換憑證後會沿用舊身分，因此停用續用。
    if identity.is_some() {
        config.resumption = rustls::client::Resumption::disabled();
    }
    config
}

/// 連線失敗時的用戶端憑證提示；沒有提示時回傳 `None`。
///
/// 走訪錯誤鏈的方法與 [`ca_hint::ca_hint`] 相同（`io::Error` 用 `get_ref()`）。
pub fn connection_hint(error: &reqwest::Error) -> Option<String> {
    // 1. CA 提示優先。
    if let Some(hint) = ca_hint(error) {
        return Some(hint.to_string());
    }
    // 2. 逾時或其他憑證驗證失敗（非 UnknownIssuer）→ 不提供用戶端憑證提示。
    if error.is_timeout() {
        return None;
    }
    for e in ca_hint::error_chain(error) {
        if let Some(rustls_err) = e.downcast_ref::<rustls::Error>() {
            if matches!(rustls_err, rustls::Error::InvalidCertificate(_)) {
                return None;
            }
        }
    }
    // 3. 身分設定有問題。
    if let Some(ident) = client_identity::identity() {
        if let Some(problem) = ident.problem() {
            return Some(format!("client certificate not used: {problem}"));
        }
    }
    // 4 與 5. 伺服器要求用戶端憑證（AlertReceived）。
    let mut cert_required = false;
    let mut any_alert = false;
    for e in ca_hint::error_chain(error) {
        if let Some(rustls_err) = e.downcast_ref::<rustls::Error>() {
            if let rustls::Error::AlertReceived(alert) = rustls_err {
                any_alert = true;
                if alert == &rustls::AlertDescription::CertificateRequired {
                    cert_required = true;
                }
            }
        }
    }
    if any_alert {
        let has_certs = client_identity::identity().map_or(false, |i| i.has_certs());
        if cert_required && !has_certs {
            return Some(
                "the server requires a client certificate; set CLAUDE_CODE_CLIENT_CERT and CLAUDE_CODE_CLIENT_KEY"
                    .to_string(),
            );
        }
        if has_certs {
            return Some(
                "the server may have rejected the client certificate; \
                 check CLAUDE_CODE_CLIENT_CERT and CLAUDE_CODE_CLIENT_KEY"
                    .to_string(),
            );
        }
    }
    None
}
