use super::*;
use rcgen::{BasicConstraints, CertificateParams, IsCa, KeyPair};

const FILE: &str = "/etc/corp/ca.pem";

fn env(vars: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<OsString> {
    move |name| vars.iter().find(|(k, _)| *k == name).map(|(_, v)| OsString::from(v))
}

fn no_file(path: &Path) -> io::Result<Vec<u8>> {
    panic!("不該讀檔：{}", path.display())
}

/// 自簽憑證；`ca` 為 false 時沒有 `basicConstraints CA:TRUE`。
fn cert(ca: bool) -> rcgen::Certificate {
    let mut params = CertificateParams::new(Vec::<String>::new()).unwrap();
    if ca {
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    }
    params.self_signed(&KeyPair::generate().unwrap()).unwrap()
}

fn store(value: &'static str) -> RootSettings {
    RootSettings::load(move |name| (name == CERT_STORE).then(|| value.into()), no_file)
}

/// `NODE_EXTRA_CA_CERTS` 指向 [`FILE`]，內容是 `pem`。
fn extra(pem: String) -> RootSettings {
    RootSettings::load(env(&[(EXTRA_CA_CERTS, FILE)]), move |path| {
        assert_eq!(path, Path::new(FILE));
        Ok(pem.clone().into_bytes())
    })
}

#[test]
fn cert_store_values() {
    let unset = RootSettings::load(|_| None, no_file);
    assert_eq!((unset.system, unset.bundled, unset.warnings.len()), (true, true, 0));
    // (值, system, bundled, 警告數)
    for (value, system, bundled, warnings) in [
        ("", true, true, 0),
        ("  ", true, true, 0),
        (",", true, true, 0),
        ("bundled", false, true, 0),
        ("system", true, false, 0),
        ("bundled,system", true, true, 0),
        (" system , bundled ", true, true, 0),
        ("bundled,", false, true, 0),
        ("bundled,foo", false, true, 1),
        ("foo", true, true, 1),
        ("foo,bar", true, true, 1),
    ] {
        let s = store(value);
        assert_eq!((s.system, s.bundled, s.warnings.len()), (system, bundled, warnings), "{value:?}：{:?}", s.warnings);
    }
    assert_eq!(
        store("foo").warnings,
        [r#"CLAUDE_CODE_CERT_STORE has unknown values that are ignored; use "bundled", "system" or "bundled,system""#]
    );
}

#[test]
fn at_least_100_bundled_certificates_pass_the_policy() {
    let ok = TLS_SERVER_ROOT_CERTS.iter().filter(|der| policy::check(der.as_ref(), CertRole::Root).is_ok()).count();
    assert!(ok >= 100, "{ok}");
}

#[test]
fn bundled_only_does_not_read_the_system_store() {
    let roots = store("bundled").roots(|| panic!("不該讀系統憑證"));
    assert_eq!(roots.len(), TLS_SERVER_ROOT_CERTS.len());
}

#[test]
fn system_only_falls_back_to_bundled_without_a_usable_root() {
    let (good, bad) = (cert(true).der().clone(), cert(false).der().clone());
    let system = store("system");
    assert_eq!(system.roots(|| vec![good.clone()]), [good.clone()], "對照：系統有合格的憑證就不用附帶憑證");
    assert_eq!(system.roots(Vec::new).len(), TLS_SERVER_ROOT_CERTS.len());
    // 不合格的系統憑證仍留在清單，`verifier` 才能說明原因。
    let roots = system.roots(|| vec![bad.clone()]);
    assert_eq!(roots.len(), TLS_SERVER_ROOT_CERTS.len() + 1);
    assert_eq!(roots[0], bad);
    assert_eq!(system.roots(|| vec![bad.clone(), good.clone()]), [bad, good]);
}

#[test]
fn duplicates_are_removed_across_all_sources() {
    let own = cert(true);
    let settings = extra(own.pem() + &own.pem());
    assert_eq!(settings.extra.len(), 2);
    let system = vec![own.der().clone(), TLS_SERVER_ROOT_CERTS[0].clone(), own.der().clone()];
    let roots = settings.roots(|| system);
    assert_eq!(roots.len(), TLS_SERVER_ROOT_CERTS.len() + 1);
}

#[test]
fn extra_certificates_are_added_to_every_store() {
    let own = cert(true);
    for value in ["bundled", "system", "bundled,system"] {
        let pem = own.pem();
        let settings = RootSettings::load(
            move |name| Some(if name == CERT_STORE { value.into() } else { FILE.into() }),
            move |_| Ok(pem.clone().into_bytes()),
        );
        assert!(settings.warnings.is_empty(), "{:?}", settings.warnings);
        assert!(settings.roots(Vec::new).contains(own.der()), "{value}");
    }
}

#[test]
fn extra_file_with_valid_certificates() {
    // 沒有 CA 標示的憑證也要留著，由 `verifier` 說明原因。
    let (a, b) = (cert(true), cert(false));
    let settings = extra(a.pem() + &b.pem());
    assert_eq!(settings.extra, [a.der().clone(), b.der().clone()]);
    assert!(settings.warnings.is_empty(), "{:?}", settings.warnings);
    assert!(settings.summary.contains(&format!("NODE_EXTRA_CA_CERTS: using 2 certificate(s) from {FILE}")));
}

#[test]
fn unreadable_certificates_are_skipped() {
    let (a, b) = (cert(true), cert(true));
    // 一張 base64 損壞，一張解得開但不是憑證。
    let broken = "-----BEGIN CERTIFICATE-----\n!!!!\n-----END CERTIFICATE-----\n";
    let not_a_cert = "-----BEGIN CERTIFICATE-----\naGVsbG8=\n-----END CERTIFICATE-----\n";
    let settings = extra(a.pem() + broken + not_a_cert + &b.pem());
    assert_eq!(settings.extra, [a.der().clone(), b.der().clone()]);
    assert_eq!(
        settings.warnings,
        [format!("NODE_EXTRA_CA_CERTS: ignored 2 unreadable certificate(s) in {FILE}; the others are used")]
    );
    for content in ["", "not a PEM file", broken, not_a_cert] {
        let settings = extra(content.to_string());
        assert!(settings.extra.is_empty());
        assert_eq!(
            settings.warnings,
            [format!(
                "NODE_EXTRA_CA_CERTS: no usable certificate in {FILE}; the file must contain PEM certificates (-----BEGIN CERTIFICATE-----)"
            )],
            "{content:?}"
        );
    }
}

#[test]
fn unreadable_file_is_reported() {
    let settings = RootSettings::load(env(&[(EXTRA_CA_CERTS, FILE)]), |_| Err(io::ErrorKind::NotFound.into()));
    assert_eq!(settings.warnings.len(), 1);
    let expected = format!("NODE_EXTRA_CA_CERTS: could not read {FILE}: ");
    assert!(settings.warnings[0].starts_with(&expected), "{:?}", settings.warnings);
    assert!(settings.warnings[0].ends_with("; the file must contain PEM certificates"), "{:?}", settings.warnings);
}

#[test]
fn blank_extra_path_is_unset() {
    let settings = RootSettings::load(env(&[(EXTRA_CA_CERTS, "  ")]), no_file);
    assert!(settings.extra.is_empty() && settings.warnings.is_empty());
}
