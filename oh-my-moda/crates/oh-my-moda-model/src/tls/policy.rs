//! 單張簽發者憑證（信任錨 root 或中繼）能否用來簽發 TLS 伺服器憑證（REQ-255）。
//!
//! 條件：
//! - 必須有 `basicConstraints CA:TRUE`（FR-255-01／02）；
//! - 帶 `keyUsage` 時須含 `keyCertSign`；帶 `extendedKeyUsage` 時須含
//!   `serverAuth` 或 `anyExtendedKeyUsage`，否則視為「限定其他用途」（FR-255-03）。

use std::fmt;

use x509_parser::prelude::{FromDer, X509Certificate};

/// 憑證在鏈中的位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CertRole {
    /// 系統（或注入）的受信根憑證。
    Root,
    /// 伺服器送來、位於 leaf 與 root 之間的中繼憑證。
    Intermediate,
}

/// 不合格的原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Violation {
    /// 沒有 `basicConstraints CA:TRUE`。
    NotCa,
    /// `keyUsage` 不含 `keyCertSign`。
    NoCertSign,
    /// `extendedKeyUsage` 不含 `serverAuth`／`anyExtendedKeyUsage`。
    NotServerAuth,
    /// 無法解析為 X.509。
    Unparsable,
}

/// 憑證不合格的錯誤；訊息含 `certificate is not a CA` 或
/// `certificate not valid for this usage`，供使用者辨識原因。
#[derive(Clone, PartialEq, Eq)]
pub struct CertPolicyError {
    pub role: CertRole,
    pub subject: String,
    pub violation: Violation,
}

impl fmt::Display for CertPolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let role = match self.role {
            CertRole::Root => "trusted root",
            CertRole::Intermediate => "intermediate",
        };
        let subject = &self.subject;
        match self.violation {
            Violation::NotCa => write!(
                f,
                "certificate is not a CA: {role} certificate '{subject}' is not marked as a \
                 certificate authority (basicConstraints CA:TRUE missing)"
            )?,
            Violation::NoCertSign => write!(
                f,
                "certificate not valid for this usage: {role} certificate '{subject}' keyUsage \
                 does not include keyCertSign"
            )?,
            Violation::NotServerAuth => write!(
                f,
                "certificate not valid for this usage: {role} certificate '{subject}' is limited \
                 to another use (extendedKeyUsage lacks serverAuth)"
            )?,
            Violation::Unparsable => write!(
                f,
                "certificate not valid for this usage: {role} certificate '{subject}' cannot be \
                 parsed as X.509"
            )?,
        }
        f.write_str("; reissue it as a CA certificate and remove old copies")
    }
}

/// rustls 以 Debug 顯示 `CertificateError::Other`，故 Debug 與 Display 相同。
impl fmt::Debug for CertPolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for CertPolicyError {}

/// 檢查 DER 憑證能否作為 `role` 位置的簽發者。
pub fn check(der: &[u8], role: CertRole) -> Result<(), CertPolicyError> {
    let reject = |subject: String, violation| {
        Err(CertPolicyError {
            role,
            subject,
            violation,
        })
    };
    let cert = match X509Certificate::from_der(der) {
        Ok((_, cert)) => cert,
        Err(_) => return reject("<unparsable>".to_string(), Violation::Unparsable),
    };
    let subject = cert.subject().to_string();
    if !matches!(cert.basic_constraints(), Ok(Some(bc)) if bc.value.ca) {
        return reject(subject, Violation::NotCa);
    }
    match cert.key_usage() {
        Ok(None) => {}
        Ok(Some(ku)) if ku.value.key_cert_sign() => {}
        _ => return reject(subject, Violation::NoCertSign),
    }
    match cert.extended_key_usage() {
        Ok(None) => {}
        Ok(Some(eku)) if eku.value.any || eku.value.server_auth => {}
        _ => return reject(subject, Violation::NotServerAuth),
    }
    Ok(())
}
