//! SA-376（REQ-327 FR-327-05、06、12）：用戶端憑證（mTLS）與憑證輪替。
//! 交握單「測試」一節第 1～7、11 列（第 8～10 輪替需跨請求保持行程，另以 sa376_mtls_reload.rs 處理）。
#![cfg(target_os = "linux")]

use crate::network_support::{Output, Sandbox};
use crate::sa376_support::{require_client_cert, ClientCertEndpoint};
use pkcs5::pbes2::Parameters;

const CERT: &str = "CLAUDE_CODE_CLIENT_CERT";
const KEY: &str = "CLAUDE_CODE_CLIENT_KEY";
const PASS: &str = "CLAUDE_CODE_CLIENT_KEY_PASSPHRASE";
const DISABLE: &str = "CLAUDE_CODE_DISABLE_MTLS_RELOAD_ON_STALE_CONNECTION";

fn assert_ok(what: &str, out: &Output) {
    assert_eq!(out.code, Some(0), "{what}：{}", out.stderr);
    assert!(out.stdout.contains("stub-reply-text"), "{what}：{}", out.stdout);
}

fn assert_refused(what: &str, out: &Output) {
    let all = format!("{}{}", out.stdout, out.stderr);
    assert_eq!(out.code, Some(1), "{what}：{all}");
    assert!(!all.contains("stub-reply-text"), "{what}：{all}");
    assert!(!all.contains("CLAUDE_CODE_CLIENT_KEY_PASSPHRASE"), "{what}：{all}");
}

fn no_passphrase_leak(out: &Output) {
    let all = format!("{}{}", out.stdout, out.stderr);
    assert!(!all.contains("TEST-MTLS-PASSPHRASE"), "密碼外洩：{all}");
}

#[test]
fn t1_no_client_cert_exit_1() {
    let endpoint = ClientCertEndpoint::new();
    let out = Sandbox::new(&endpoint.url).with(CERT, "/nonexistent.pem").with(KEY, "/nonexistent.pem").run(&["-p", "go"]);
    assert_refused("沒有設定用戶端憑證", &out);
    assert!(endpoint.client_certs.read().unwrap().is_empty(), "端點應收到 0 個請求");
}

#[test]
fn t2_cert_and_key_exit_0() {
    let endpoint = ClientCertEndpoint::new();
    let (cert, key) = test_keypair();
    let cert_p = write_pem(&endpoint, "client-cert.pem", cert.pem().as_bytes());
    let key_p = write_pem(&endpoint, "client-key.pem", key.serialize_pem().as_bytes());
    let out = Sandbox::new(&endpoint.url).with(CERT, &cert_p).with(KEY, &key_p).run(&["-p", "go"]);
    assert_ok("設定憑證與私鑰", &out);
    let recorded = endpoint.client_certs.read().unwrap();
    assert!(!recorded.is_empty(), "端點應收到用戶端憑證");
    let recorded = String::from_utf8_lossy(&recorded[0]);
    assert!(recorded.contains("BEGIN CERTIFICATE"), "端點記錄的應是憑證：{recorded}");
    no_passphrase_leak(&out);
}

#[test]
fn t3_encrypted_key_with_correct_password() {
    let endpoint = ClientCertEndpoint::new();
    let (cert, key) = test_keypair();
    let cert_p = write_pem(&endpoint, "client-cert.pem", cert.pem().as_bytes());
    let der = key.serialize_der();
    let encrypted = encrypt_pkcs8_pem(&der, "correct-password");
    let key_p = write_pem(&endpoint, "client-key.pem", &encrypted);
    let out = Sandbox::new(&endpoint.url)
        .with(CERT, &cert_p)
        .with(KEY, &key_p)
        .with(PASS, "correct-password")
        .run(&["-p", "go"]);
    assert_ok("加密私鑰＋正確密碼", &out);
    assert!(!endpoint.client_certs.read().unwrap().is_empty());
    no_passphrase_leak(&out);
}

#[test]
fn t4_only_cert_only_key_wrong_password() {
    // 只設憑證
    let endpoint = ClientCertEndpoint::new();
    let (cert, _) = test_keypair();
    let cert_p = write_pem(&endpoint, "client-cert.pem", cert.pem().as_bytes());
    let out = Sandbox::new(&endpoint.url).with(CERT, &cert_p).run(&["-p", "go"]);
    assert_refused("只設憑證", &out);
    assert!(out.stdout.contains(CERT) || out.stderr.contains(CERT), "訊息應含變數名");
    assert!(!endpoint.client_certs.read().unwrap().is_empty(), "只設憑證時端點不應收到請求");

    // 只設私鑰
    let endpoint = ClientCertEndpoint::new();
    let (_, key) = test_keypair();
    let key_p = write_pem(&endpoint, "client-key.pem", key.serialize_pem().as_bytes());
    let out = Sandbox::new(&endpoint.url).with(KEY, &key_p).run(&["-p", "go"]);
    assert_refused("只設私鑰", &out);
    assert!(out.stdout.contains(KEY) || out.stderr.contains(KEY), "訊息應含變數名");

    // 密碼錯誤
    let endpoint = ClientCertEndpoint::new();
    let (cert, key) = test_keypair();
    let cert_p = write_pem(&endpoint, "client-cert.pem", cert.pem().as_bytes());
    let der = key.serialize_der();
    let encrypted = encrypt_pkcs8_pem(&der, "correct-password");
    let key_p = write_pem(&endpoint, "client-key.pem", &encrypted);
    let out = Sandbox::new(&endpoint.url)
        .with(CERT, &cert_p)
        .with(KEY, &key_p)
        .with(PASS, "wrong-password")
        .run(&["-p", "go"]);
    assert_refused("密碼錯誤", &out);
    let all = format!("{}{}", out.stdout, out.stderr);
    assert!(all.contains(KEY), "訊息應含變數名：{all}");
    assert!(!all.contains("correct-password"), "不含正確密碼：{all}");
    assert!(!all.contains("wrong-password"), "不含錯誤密碼：{all}");
    assert!(endpoint.client_certs.read().unwrap().is_empty(), "密碼錯誤時端點應收到 0 個請求");
}

#[test]
fn t5_wrong_password_but_endpoint_does_not_require_cert() {
    // 端點不要求用戶端憑證：使用 plain https 端點（signed_by_ca 的 CA 自簽受信）。
    // 這裡以 ClientCertEndpoint 但不設 CERT/KEY，且不設 REQUIRE，模擬不要求憑證。
    // ClientCertEndpoint 一律要求用戶端憑證，改用 sa376_support::signed_by_ca 端點（with_no_client_auth）。
    use crate::sa376_support::signed_by_ca;
    let endpoint = signed_by_ca();
    let (_, key) = test_keypair();
    let der = key.serialize_der();
    let encrypted = encrypt_pkcs8_pem(&der, "correct-password");
    let key_p = Sandbox::new(&endpoint.url)
        .write("client-key.pem", String::from_utf8_lossy(&encrypted).into_owned());
    let sandbox = Sandbox::new(&endpoint.url)
        .with(KEY, key_p.to_str().unwrap())
        .with(PASS, "wrong-password");
    let out = sandbox.run(&["-p", "go"]);
    assert_ok("端點不要求用戶端憑證，密碼錯誤仍成功", &out);
    let all = format!("{}{}", out.stdout, out.stderr);
    assert!(!all.to_lowercase().contains("warning"), "stderr 不應有警告：{all}");
    // debug log 有問題文字，沒有密碼
    let log = std::fs::read_to_string(sandbox.path("debug.log")).unwrap();
    assert!(log.contains("is encrypted") || log.contains(PASS), "debug log 應有問題文字：{log}");
    assert!(!log.contains("correct-password"), "debug log 不含密碼：{log}");
    no_passphrase_leak(&out);
}

#[test]
fn t6_endpoint_does_not_require_cert_with_cert_set() {
    use crate::sa376_support::signed_by_ca;
    let endpoint = signed_by_ca();
    let (cert, key) = test_keypair();
    let cert_p = Sandbox::new(&endpoint.url)
        .write("client-cert.pem", String::from_utf8_lossy(cert.pem().as_bytes()).into_owned());
    let key_p = Sandbox::new(&endpoint.url)
        .write("client-key.pem", String::from_utf8_lossy(key.serialize_pem().as_bytes()).into_owned());
    let out = Sandbox::new(&endpoint.url)
        .with(CERT, cert_p.to_str().unwrap())
        .with(KEY, key_p.to_str().unwrap())
        .run(&["-p", "go"]);
    assert_ok("端點不要求用戶端憑證，設定正確仍成功", &out);
    no_passphrase_leak(&out);
}

#[test]
fn t7_env_variables_sent_to_subprocess_but_not_passphrase() {
    use crate::network_support::Sandbox as _;
    let endpoint = ClientCertEndpoint::new();
    let (cert, key) = test_keypair();
    let cert_p = write_pem(&endpoint, "client-cert.pem", cert.pem().as_bytes());
    let key_p = write_pem(&endpoint, "client-key.pem", key.serialize_pem().as_bytes());
    let sandbox = Sandbox::new(&endpoint.url)
        .with(CERT, &cert_p)
        .with(KEY, &key_p)
        .with(PASS, "TEST-MTLS-PASSPHRASE");
    // 用 bash 執行 env，送回模型的結果應有兩個路徑變數，沒有密碼變數
    let out = sandbox.run(&["-p", "--permission-mode", "bypassPermissions", "bash", "env"]);
    assert_ok("模型呼叫 bash env", &out);
    let all = format!("{}{}", out.stdout, out.stderr);
    assert!(all.contains(CERT), "應有 {CERT}：{all}");
    assert!(all.contains(KEY), "應有 {KEY}：{all}");
    assert!(!all.contains(PASS), "不應有 {PASS}：{all}");
    no_passphrase_leak(&out);
}

#[test]
fn t11_user_settings_env_both() {
    let endpoint = ClientCertEndpoint::new();
    let (cert, key) = test_keypair();
    let cert_p = write_pem(&endpoint, "client-cert.pem", cert.pem().as_bytes());
    let key_p = write_pem(&endpoint, "client-key.pem", key.serialize_pem().as_bytes());
    let sandbox = Sandbox::new(&endpoint.url);
    sandbox.write(
        "home/.ommd/settings.json",
        serde_json::json!({"env": {CERT: cert_p, KEY: key_p}}),
    );
    let out = sandbox.with(CERT, &cert_p).with(KEY, &key_p).run(&["-p", "go"]);
    assert_ok("使用者設定檔的 env 設兩個路徑變數", &out);
    assert!(!endpoint.client_certs.read().unwrap().is_empty());
    no_passphrase_leak(&out);
}

/// 測試用憑證與私鑰（執行時產生，不放進 repo）。
fn test_keypair() -> (rcgen::Certificate, rcgen::KeyPair) {
    let mut params = rcgen::CertificateParams::new(vec!["localhost".to_string()]).unwrap();
    params.is_ca = rcgen::IsCa::NoCa;
    params.key_usages = vec![
        rcgen::KeyUsagePurpose::DigitalSignature,
        rcgen::KeyUsagePurpose::KeyEncipherment,
    ];
    let key = rcgen::KeyPair::generate().unwrap();
    let cert = params.self_signed(&key).unwrap();
    (cert, key)
}

fn write_pem(endpoint: &ClientCertEndpoint, name: &str, pem: &[u8]) -> String {
    let sandbox = Sandbox::new(&endpoint.url);
    let path = sandbox.write(name, String::from_utf8_lossy(pem).into_owned());
    path.display().to_string()
}

/// 以 PKCS#8 PBKDF2-SHA256 + AES-256-CBC 加密私鑰 DER，回傳 PEM bytes。
fn encrypt_pkcs8_pem(key_der: &[u8], password: &str) -> Vec<u8> {
    let pki = pkcs8::PrivateKeyInfo::try_from(key_der).expect("PKCS#8 DER should parse");
    let params = Parameters::pbkdf2_sha256_aes256cbc(10000, b"saltysalt", &[0u8; 16])
        .expect("pbkdf2 params should build");
    let encrypted = pki
        .encrypt_with_params(params, password.as_bytes())
        .expect("encryption should work");
    let pem = encrypted
        .to_pem("ENCRYPTED PRIVATE KEY", Default::default())
        .expect("pem encoding should work");
    pem.as_bytes().to_vec()
}
