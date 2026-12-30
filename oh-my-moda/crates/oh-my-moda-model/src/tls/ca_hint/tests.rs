use super::*;

#[test]
fn unknown_issuer_hint() {
    let e = rustls::Error::InvalidCertificate(rustls::CertificateError::UnknownIssuer);
    assert_eq!(
        ca_hint(&e),
        Some("if this network uses a private CA, set NODE_EXTRA_CA_CERTS to its PEM file or add it to the system certificate store")
    );
}

#[test]
fn other_rustls_error_no_hint() {
    let e = rustls::Error::General("test error".to_string());
    assert_eq!(ca_hint(&e), None);
}

#[test]
fn io_error_wrapped_unknown_issuer() {
    // io::Error::get_ref() 會跳過外層 io::Error，往內找 rustls::Error
    let inner = rustls::Error::InvalidCertificate(rustls::CertificateError::UnknownIssuer);
    let io_err = std::io::Error::new(std::io::ErrorKind::Other, inner);
    assert!(ca_hint(&io_err).is_some());
}

#[test]
fn io_error_plain_no_hint() {
    let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
    assert_eq!(ca_hint(&io_err), None);
}
