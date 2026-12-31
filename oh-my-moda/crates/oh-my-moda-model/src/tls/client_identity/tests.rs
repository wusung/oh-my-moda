//! SA-376 用戶端憑證的單元測試。憑證與私鑰都在執行時產生，不放進 repo。

use super::*;
use pkcs5::pbes2::Parameters;
use rcgen::{CertificateParams, KeyPair};
use rustls::client::ResolvesClientCert;
use std::collections::HashMap;

const CERT: &str = "/id/cert.pem";
const KEY: &str = "/id/key.pem";
const PASSPHRASE: &str = "sa376-unit-passphrase-5b1c";
const BOTH: &[(&str, &str)] = &[(CERT_ENV, CERT), (KEY_ENV, KEY)];
const WITH_PASSPHRASE: &[(&str, &str)] = &[(CERT_ENV, CERT), (KEY_ENV, KEY), (PASSPHRASE_ENV, PASSPHRASE)];

/// 一對相符的憑證與私鑰（PEM）。
struct Pair {
    cert: String,
    key: String,
    encrypted: String,
}

fn pair() -> Pair {
    let key = KeyPair::generate().unwrap();
    let cert = CertificateParams::new(vec!["client".to_string()]).unwrap().self_signed(&key).unwrap();
    Pair { cert: cert.pem(), key: key.serialize_pem(), encrypted: encrypt(&key.serialize_der()) }
}

/// 與 `openssl pkcs8 -topk8` 的預設相同：PBKDF2-SHA256 加 AES-256-CBC。
fn encrypt(der: &[u8]) -> String {
    let params = Parameters::pbkdf2_sha256_aes256cbc(2048, b"saltysalt", &[7u8; 16]).unwrap();
    let info = pkcs8::PrivateKeyInfo::try_from(der).unwrap();
    let document = info.encrypt_with_params(params, PASSPHRASE).unwrap();
    document.to_pem("ENCRYPTED PRIVATE KEY", pkcs8::LineEnding::LF).unwrap().to_string()
}

fn files(cert: &str, key: &str) -> HashMap<PathBuf, String> {
    HashMap::from([(CERT.into(), cert.to_string()), (KEY.into(), key.to_string())])
}

fn reader(files: HashMap<PathBuf, String>) -> impl Fn(&Path) -> io::Result<Vec<u8>> {
    move |path| {
        files.get(path).map(|text| text.clone().into_bytes()).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "gone"))
    }
}

fn load(env: &[(&str, &str)], files: HashMap<PathBuf, String>) -> Option<ClientIdentity> {
    let env: HashMap<String, OsString> = env.iter().map(|(k, v)| (k.to_string(), OsString::from(v))).collect();
    ClientIdentity::load(|name| env.get(name).cloned(), reader(files))
}

#[track_caller]
fn usable(env: &[(&str, &str)], files: HashMap<PathBuf, String>) -> ClientIdentity {
    let identity = load(env, files).unwrap();
    assert_eq!(identity.problem(), None);
    assert!(identity.has_certs());
    assert!(identity.resolve(&[], &[]).is_some());
    identity
}

/// 不能使用，問題文字逐字相同。
#[track_caller]
fn unusable(env: &[(&str, &str)], files: HashMap<PathBuf, String>, problem: &str) {
    let identity = load(env, files).unwrap();
    assert_eq!(identity.problem().as_deref(), Some(problem));
    assert!(!identity.has_certs());
    assert!(identity.resolve(&[], &[]).is_none());
}

fn current(identity: &ClientIdentity) -> Arc<CertifiedKey> {
    identity.resolve(&[], &[]).unwrap()
}

#[test]
fn unset_or_blank_paths_mean_no_identity() {
    assert!(load(&[], files("", "")).is_none());
    assert!(load(&[(CERT_ENV, "  "), (KEY_ENV, ""), (PASSPHRASE_ENV, "x")], files("", "")).is_none());
}

#[test]
fn plain_key_is_usable_with_or_without_a_passphrase() {
    let p = pair();
    usable(BOTH, files(&p.cert, &p.key));
    usable(WITH_PASSPHRASE, files(&p.cert, &p.key));
    usable(&[(CERT_ENV, " /id/cert.pem "), (KEY_ENV, KEY)], files(&p.cert, &p.key));
}

#[test]
fn both_can_be_in_one_file() {
    let p = pair();
    let one = format!("{}{}", p.key, p.cert);
    usable(&[(CERT_ENV, CERT), (KEY_ENV, CERT)], files(&one, ""));
}

#[test]
fn intermediate_certificates_keep_their_order() {
    let (p, other) = (pair(), pair());
    let chain = format!("{}{}", p.cert, other.cert);
    let certs = current(&usable(BOTH, files(&chain, &p.key))).cert.clone();
    let expected: Vec<_> = CertificateDer::pem_slice_iter(chain.as_bytes()).map(Result::unwrap).collect();
    assert_eq!(certs, expected);
    assert_eq!(certs.len(), 2);
}

#[test]
fn encrypted_key_is_decrypted() {
    let p = pair();
    usable(WITH_PASSPHRASE, files(&p.cert, &p.encrypted));
    let bag = format!("Bag Attributes\n    localKeyID: 01\n{}trailing text\n", p.encrypted);
    usable(WITH_PASSPHRASE, files(&p.cert, &bag));
}

#[test]
fn one_path_alone_is_a_problem() {
    let p = pair();
    let all = || files(&p.cert, &p.key);
    unusable(&[(CERT_ENV, CERT)], all(), "CLAUDE_CODE_CLIENT_CERT is set but CLAUDE_CODE_CLIENT_KEY is not; set both");
    unusable(&[(KEY_ENV, KEY)], all(), "CLAUDE_CODE_CLIENT_KEY is set but CLAUDE_CODE_CLIENT_CERT is not; set both");
}

#[test]
fn unreadable_files_are_reported() {
    let p = pair();
    let mut no_cert = files(&p.cert, &p.key);
    no_cert.remove(Path::new(CERT));
    unusable(BOTH, no_cert, "CLAUDE_CODE_CLIENT_CERT: could not read /id/cert.pem: gone");
    let mut no_key = files(&p.cert, &p.key);
    no_key.remove(Path::new(KEY));
    unusable(BOTH, no_key, "CLAUDE_CODE_CLIENT_KEY: could not read /id/key.pem: gone");
}

#[test]
fn unusable_content_is_reported() {
    let (p, other) = (pair(), pair());
    let broken = format!("{}-----BEGIN CERTIFICATE-----\n!!!!\n-----END CERTIFICATE-----\n", p.cert);
    unusable(BOTH, files("text", &p.key), "CLAUDE_CODE_CLIENT_CERT: no PEM certificate in /id/cert.pem");
    unusable(BOTH, files(&broken, &p.key), "CLAUDE_CODE_CLIENT_CERT: unreadable PEM certificate in /id/cert.pem");
    unusable(BOTH, files(&p.cert, "text"), "CLAUDE_CODE_CLIENT_KEY: no usable PEM private key in /id/key.pem");
    unusable(BOTH, files(&p.cert, &other.key), "CLAUDE_CODE_CLIENT_CERT and CLAUDE_CODE_CLIENT_KEY do not match");
}

#[test]
fn encryption_problems_are_reported() {
    let p = pair();
    let encrypted = || files(&p.cert, &p.encrypted);
    let missing = "CLAUDE_CODE_CLIENT_KEY: /id/key.pem is encrypted; set CLAUDE_CODE_CLIENT_KEY_PASSPHRASE";
    unusable(BOTH, encrypted(), missing);
    unusable(&[(CERT_ENV, CERT), (KEY_ENV, KEY), (PASSPHRASE_ENV, "")], encrypted(), missing);
    unusable(
        &[(CERT_ENV, CERT), (KEY_ENV, KEY), (PASSPHRASE_ENV, "wrong")],
        encrypted(),
        "CLAUDE_CODE_CLIENT_KEY: could not decrypt /id/key.pem; check CLAUDE_CODE_CLIENT_KEY_PASSPHRASE",
    );
    unusable(
        WITH_PASSPHRASE,
        files(&p.cert, "Proc-Type: 4,ENCRYPTED\nDEK-Info: AES-256-CBC,00\n"),
        "CLAUDE_CODE_CLIENT_KEY: /id/key.pem uses an unsupported encryption format; convert it with `openssl pkcs8 -topk8`",
    );
}

#[test]
fn reload_replaces_only_a_changed_usable_pair() {
    let (old, new) = (pair(), pair());
    let identity = usable(BOTH, files(&old.cert, &old.key));
    let first = current(&identity);

    assert_eq!(identity.reload(reader(files(&old.cert, &old.key))), Ok(false));
    assert!(Arc::ptr_eq(&first, &current(&identity)));

    let mismatch = identity.reload(reader(files(&new.cert, &old.key)));
    assert_eq!(mismatch, Err("CLAUDE_CODE_CLIENT_CERT and CLAUDE_CODE_CLIENT_KEY do not match".to_string()));
    assert!(identity.reload(reader(HashMap::new())).is_err());
    assert!(Arc::ptr_eq(&first, &current(&identity)), "新檔不能用時保留原憑證");
    assert_eq!(identity.problem(), None);

    assert_eq!(identity.reload(reader(files(&new.cert, &new.key))), Ok(true));
    let expected = CertificateDer::from_pem_slice(new.cert.as_bytes()).unwrap();
    assert_eq!(current(&identity).cert, [expected]);
}

#[test]
fn reload_clears_an_earlier_problem() {
    let p = pair();
    let identity = load(BOTH, files("text", &p.key)).unwrap();
    assert!(identity.problem().is_some());
    assert_eq!(identity.reload(reader(files(&p.cert, &p.key))), Ok(true));
    assert_eq!(identity.problem(), None);
    assert!(identity.has_certs());
}

#[test]
fn debug_and_summary_have_paths_but_no_secrets() {
    let p = pair();
    let good = usable(WITH_PASSPHRASE, files(&p.cert, &p.encrypted));
    assert_eq!(
        good.summary(),
        ["CLAUDE_CODE_CLIENT_CERT: /id/cert.pem (loaded: true)", "CLAUDE_CODE_CLIENT_KEY: /id/key.pem (loaded: true)"]
    );
    let bad = load(WITH_PASSPHRASE, files("text", &p.encrypted)).unwrap();
    assert_eq!(bad.summary()[2], "client certificate not used: CLAUDE_CODE_CLIENT_CERT: no PEM certificate in /id/cert.pem");
    let secret_line = p.encrypted.lines().nth(1).unwrap();
    for identity in [good, bad] {
        let text = format!("{identity:?}{}", identity.summary().join("\n"));
        assert!(text.contains(KEY), "{text}");
        assert!(!text.contains(PASSPHRASE) && !text.contains(secret_line), "{text}");
    }
}
