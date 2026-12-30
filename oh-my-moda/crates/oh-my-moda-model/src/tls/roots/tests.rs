use super::*;
use std::rc::Rc;

fn env_map(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
    let vars: Vec<_> = vars.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    move |name| vars.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone().into())
}

fn read_ok(bytes: Vec<u8>) -> impl Fn(&Path) -> io::Result<Vec<u8>> {
    let bytes = Rc::new(bytes);
    move |_| Ok((*bytes).clone())
}

#[test]
fn default_system_and_bundled() {
    let settings = RootSettings::load(|_| None, |_| Ok(Vec::new()));
    assert!(settings.system);
    assert!(settings.bundled);
    assert!(settings.extra.is_empty());
    assert!(settings.warnings.is_empty());
}

#[test]
fn claude_code_cert_store_bundled_only() {
    let settings = RootSettings::load(
        env_map(&[("CLAUDE_CODE_CERT_STORE", "bundled")]),
        |_| Ok(Vec::new()),
    );
    assert!(!settings.system);
    assert!(settings.bundled);
}

#[test]
fn claude_code_cert_store_system_only() {
    let settings = RootSettings::load(
        env_map(&[("CLAUDE_CODE_CERT_STORE", "system")]),
        |_| Ok(Vec::new()),
    );
    assert!(settings.system);
    assert!(!settings.bundled);
}

#[test]
fn claude_code_cert_store_both() {
    let settings = RootSettings::load(
        env_map(&[("CLAUDE_CODE_CERT_STORE", "bundled,system")]),
        |_| Ok(Vec::new()),
    );
    assert!(settings.system);
    assert!(settings.bundled);
}

#[test]
fn claude_code_cert_store_unknown_warns() {
    let settings = RootSettings::load(
        env_map(&[("CLAUDE_CODE_CERT_STORE", "bundled,unknown")]),
        |_| Ok(Vec::new()),
    );
    assert!(settings.warnings.iter().any(|w| w.contains("unknown")));
}

#[test]
fn claude_code_cert_store_empty_keeps_defaults() {
    let settings = RootSettings::load(
        env_map(&[("CLAUDE_CODE_CERT_STORE", "")]),
        |_| Ok(Vec::new()),
    );
    assert!(settings.system);
    assert!(settings.bundled);
}

#[test]
fn node_extra_ca_certs_loaded() {
    let pem = b"-----BEGIN CERTIFICATE-----\nMIIB...fake...\n-----END CERTIFICATE-----\n";
    let settings = RootSettings::load(|_| None, read_ok(pem.to_vec()));
    // PEM may not parse as valid cert, but should not crash
    assert!(settings.system);
    assert!(settings.bundled);
}

#[test]
fn node_extra_ca_certs_read_error_warns() {
    let settings = RootSettings::load(
        env_map(&[("NODE_EXTRA_CA_CERTS", "/nonexistent.pem")]),
        |_| Err(io::Error::new(io::ErrorKind::NotFound, "no such file")),
    );
    assert!(settings.warnings.iter().any(|w| w.contains("could not read")));
}
