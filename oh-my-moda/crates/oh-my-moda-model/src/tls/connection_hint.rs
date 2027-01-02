//! SA-376（REQ-327 FR-327-05、11）：連線失敗時附上的 CA 或用戶端憑證提示。

use rustls::{AlertDescription, Error};

use super::ca_hint::{ca_hint, error_chain};
use super::client_identity;

/// 連線失敗的提示；沒有可說明的原因時回 `None`。CA 提示優先。
pub fn connection_hint(error: &reqwest::Error) -> Option<String> {
    if let Some(hint) = ca_hint(error) {
        return Some(hint.to_string());
    }
    // 這些失敗與用戶端憑證無關。
    let unrelated = error.is_timeout() || error.is_builder() || error.is_status() || error.is_decode() || error.is_redirect();
    if unrelated || super::invalid_proxy(error).is_some() {
        return None;
    }
    let tls = error_chain(error).find_map(|e| e.downcast_ref::<Error>());
    if matches!(tls, Some(Error::InvalidCertificate(_))) {
        return None;
    }
    let cert_configured = std::env::var_os("CLAUDE_CODE_CLIENT_CERT").map_or(false, |v| !v.is_empty());
    let key_configured = std::env::var_os("CLAUDE_CODE_CLIENT_KEY").map_or(false, |v| !v.is_empty());
    let identity = client_identity::identity();
    // 使用者並未設定憑證時，無論全域 `identity()` 快取如何（可能被同一測試二進位內
    // 的其他測試或 CI 行程環境先設定），都應回「需要用戶端憑證」的提示。
    if let Some(problem) = identity.and_then(|identity| identity.problem()) {
        if cert_configured || key_configured {
            return Some(format!("client certificate not used: {problem}"));
        }
    }
    match (tls, identity.is_some_and(|identity| identity.is_loaded())) {
        (Some(Error::AlertReceived(AlertDescription::CertificateRequired)), false) => Some(
            "the server requires a client certificate; set CLAUDE_CODE_CLIENT_CERT and CLAUDE_CODE_CLIENT_KEY".to_string(),
        ),
        (Some(Error::AlertReceived(_)), true) => Some(
            "the server may have rejected the client certificate; check CLAUDE_CODE_CLIENT_CERT and CLAUDE_CODE_CLIENT_KEY"
                .to_string(),
        ),
        _ => None,
    }
}
