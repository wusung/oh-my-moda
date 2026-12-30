use super::*;
use crate::tls::{CertPolicyError, CertRole, Violation};
use rustls::OtherError;
use std::sync::Arc;

fn invalid(error: CertificateError) -> Error {
    Error::InvalidCertificate(error)
}

/// 兩層 `io::Error`：`source()` 會直接跳過被包住的錯誤。
fn wrapped(error: Error) -> io::Error {
    io::Error::other(io::Error::new(io::ErrorKind::InvalidData, error))
}

#[test]
fn unknown_issuer_has_a_hint() {
    let hint = "if this network uses a private CA, set NODE_EXTRA_CA_CERTS to its PEM file or add it to the system certificate store";
    assert_eq!(ca_hint(&invalid(CertificateError::UnknownIssuer)), Some(hint));
    assert_eq!(ca_hint(&wrapped(invalid(CertificateError::UnknownIssuer))), Some(hint));
}

#[test]
fn other_errors_have_no_hint() {
    // REQ-255 的政策錯誤已有自己的說明。
    let policy = CertPolicyError { role: CertRole::Root, subject: "CN=x".into(), violation: Violation::NotCa };
    for error in [
        invalid(CertificateError::Expired),
        invalid(CertificateError::Other(OtherError(Arc::new(policy)))),
        Error::General("test error".into()),
    ] {
        assert_eq!(ca_hint(&error), None, "{error}");
        assert_eq!(ca_hint(&wrapped(error)), None);
    }
    assert_eq!(ca_hint(&io::Error::new(io::ErrorKind::NotFound, "file not found")), None);
}
