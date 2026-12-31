//! SA-376（REQ-327 FR-327-06）：憑證輪替整合測試（第 8～10 輪）。
//! 同一行程以 `--input-format stream-json --output-format stream-json` 送多輪請求，
//! 中間更換伺服器信任的用戶端 CA 與用戶端憑證檔案，驗證 ommd 重試時重新讀取憑證。
#![cfg(target_os = "linux")]

use crate::network_support::{Output, Sandbox};
use crate::sa376_support::ClientCertEndpoint;
use pkcs5::pbes2::Parameters;
use rcgen::{BasicConstraints, Certificate, CertificateParams, IsCa, Issuer, KeyPair, KeyUsagePurpose};
use serde_json::json;
use std::io::{BufRead, Read, Write};
use std::process::{Child, ChildStdin, Stdio};
use std::time::Duration;

const CERT: &str = "CLAUDE_CODE_CLIENT_CERT";
const KEY: &str = "CLAUDE_CODE_CLIENT_KEY";
const PASS: &str = "CLAUDE_CODE_CLIENT_KEY_PASSPHRASE";
const DISABLE: &str = "CLAUDE_CODE_DISABLE_MTLS_RELOAD_ON_STALE_CONNECTION";

/// 長行程的 stream-json 工作階段：stdin/stdout 皆為管線，可多輪收發。
struct StreamJsonSession {
    child: Child,
    stdin: ChildStdin,
    stdout: std::io::BufReader<std::process::ChildStdout>,
    stdout_accum: String,
}

impl StreamJsonSession {
    fn start(sandbox: &Sandbox) -> Self {
        let mut child = sandbox
            .command(&[
                "-p",
                "go",
                "--input-format",
                "stream-json",
                "--output-format",
                "stream-json",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let stdout = std::io::BufReader::new(child.stdout.take().unwrap());
        Self {
            child,
            stdin,
            stdout,
            stdout_accum: String::new(),
        }
    }

    /// 送一則使用者訊息，等到 stdout 出現 stub-reply-text 或 result 事件。
    fn send_and_wait(&mut self, prompt: &str) -> bool {
        let line = json!({"type": "user", "message": {"role": "user", "content": [{"type": "text", "text": prompt}]}});
        self.stdin
            .write_all(line.to_string().as_bytes())
            .unwrap();
        self.stdin.write_all(b"\n").unwrap();
        self.stdin.flush().unwrap();

        let mut buf = String::new();
        loop {
            buf.clear();
            match self.stdout.read_line(&mut buf) {
                Ok(0) => return false, // EOF：沒收到回覆
                Ok(_) => {
                    self.stdout_accum.push_str(&buf);
                    if buf.contains("stub-reply-text") || buf.contains("\"result\"") {
                        return true;
                    }
                }
                Err(_) => return false,
            }
        }
    }

    /// 關閉 stdin、等待行程結束，回傳輸出。
    fn finish(mut self) -> Output {
        drop(self.stdin);
        let status = loop {
            if let Some(s) = self.child.try_wait().unwrap() {
                break s;
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        let mut stderr = String::new();
        if let Some(mut h) = self.child.stderr.take() {
            let _ = h.read_to_string(&mut stderr);
        }
        Output {
            code: status.code(),
            stdout: self.stdout_accum.clone(),
            stderr,
        }
    }
}

fn assert_ok(what: &str, out: &Output) {
    assert_eq!(out.code, Some(0), "{what}：{}", out.stderr);
    assert!(out.stdout.contains("stub-reply-text"), "{what}：{}", out.stdout);
}

fn assert_refused(what: &str, out: &Output) {
    let all = format!("{}{}", out.stdout, out.stderr);
    assert_eq!(out.code, Some(1), "{what}：{all}");
    assert!(!all.contains("stub-reply-text"), "{what}：{all}");
}

fn no_passphrase_leak(out: &Output) {
    let all = format!("{}{}", out.stdout, out.stderr);
    assert!(!all.contains("TEST-MTLS-PASSPHRASE"), "密碼外洩：{all}");
}

/// 產生測試用 CA（金鑰、憑證、參數）。
fn make_ca() -> (KeyPair, Certificate, CertificateParams) {
    let ca_key = KeyPair::generate().unwrap();
    let mut ca_params = CertificateParams::new(Vec::<String>::new()).unwrap();
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    let ca_cert = ca_params.self_signed(&ca_key).unwrap();
    (ca_key, ca_cert, ca_params)
}

/// 以指定 CA 簽發用戶端憑證。
fn make_client_cert(ca_key: &KeyPair, ca_params: &CertificateParams, key: &KeyPair) -> Certificate {
    let mut params = CertificateParams::new(vec!["localhost".to_string()]).unwrap();
    params.is_ca = IsCa::NoCa;
    params.key_usages = vec![
        KeyUsagePurpose::DigitalSignature,
        KeyUsagePurpose::KeyEncipherment,
    ];
    params
        .signed_by(key, &Issuer::from_params(ca_params, ca_key))
        .expect("client cert should be signable by CA")
}

/// 將私鑰 DER 加密後寫入 sandbox 檔案（PKCS#8 PBKDF2-SHA256 + AES-256-CBC）。
fn write_encrypted_key(sandbox: &Sandbox, name: &str, key_der: &[u8], password: &str) {
    let pki = pkcs8::PrivateKeyInfo::try_from(key_der).expect("PKCS#8 DER should parse");
    let params = Parameters::pbkdf2_sha256_aes256cbc(10000, b"saltysalt", &[0u8; 16])
        .expect("pbkdf2 params should build");
    let encrypted = pki
        .encrypt_with_params(params, password.as_bytes())
        .expect("encryption should work");
    let pem = encrypted
        .to_pem("ENCRYPTED PRIVATE KEY", Default::default())
        .expect("pem encoding should work");
    sandbox.write(name, pem.to_string());
}

/// 第 8 輪：同一行程，更換伺服器 CA 與用戶端憑證/私鑰，第 2 輪應成功並記錄新憑證。
#[test]
fn t8_same_process_rotation_ok() {
    let mut endpoint = ClientCertEndpoint::new();
    let sandbox = Sandbox::new(&endpoint.url);

    // 第 1 輪：端點 CA 簽發的舊憑證＋私鑰
    let key1 = KeyPair::generate().unwrap();
    let cert1 = endpoint.issue_client_cert(&key1);
    let cert1_p = sandbox.write("client-cert.pem", cert1.pem()).display().to_string();
    let key1_p = sandbox.write("client-key.pem", key1.serialize_pem()).display().to_string();

    let mut run = sandbox.with(CERT, &cert1_p).with(KEY, &key1_p);
    let mut session = StreamJsonSession::start(&run);
    assert!(session.send_and_wait("go"), "t8 第 1 輪應成功");

    // 換伺服器信任的 CA
    let (_ca2_key, ca2_cert, _ca2_params) = make_ca();
    endpoint.set_client_ca(&ca2_cert);

    // 產生新 CA 簽發的憑證＋新私鑰，寫到同一路徑
    let key2 = KeyPair::generate().unwrap();
    let cert2 = make_client_cert(&_ca2_key, &_ca2_params, &key2);
    run.write("client-cert.pem", cert2.pem());
    run.write("client-key.pem", key2.serialize_pem());

    // 第 2 輪：ommd 重試時重新讀取憑證，應成功
    assert!(session.send_and_wait("go"), "t8 第 2 輪應成功");

    // 端點應記錄到新憑證
    let recorded = endpoint.client_certs.read().unwrap();
    assert!(
        recorded.iter().any(|c| c.as_slice() == cert2.der().as_ref()),
        "t8 端點應記錄新憑證：{recorded:?}"
    );

    let out = session.finish();
    assert_ok("t8 結束", &out);
    no_passphrase_leak(&out);
    endpoint.stop();
}

/// 第 9 輪：同第 8 輪但設 DISABLE=1，第 2 輪應失敗（不重新讀取憑證）。
#[test]
fn t9_same_process_rotation_disabled() {
    let mut endpoint = ClientCertEndpoint::new();
    let sandbox = Sandbox::new(&endpoint.url);

    let key1 = KeyPair::generate().unwrap();
    let cert1 = endpoint.issue_client_cert(&key1);
    let cert1_p = sandbox.write("client-cert.pem", cert1.pem()).display().to_string();
    let key1_p = sandbox.write("client-key.pem", key1.serialize_pem()).display().to_string();

    let mut run = sandbox
        .with(CERT, &cert1_p)
        .with(KEY, &key1_p)
        .with(DISABLE, "1");
    let mut session = StreamJsonSession::start(&run);
    assert!(session.send_and_wait("go"), "t9 第 1 輪應成功");

    // 換伺服器信任的 CA
    let (_ca2_key, ca2_cert, _ca2_params) = make_ca();
    endpoint.set_client_ca(&ca2_cert);

    // 寫新憑證＋新私鑰（但 DISABLE=1 不會重新讀取）
    let key2 = KeyPair::generate().unwrap();
    let cert2 = make_client_cert(&_ca2_key, &_ca2_params, &key2);
    run.write("client-cert.pem", cert2.pem());
    run.write("client-key.pem", key2.serialize_pem());

    // 第 2 輪：不重新讀取，舊憑證被新 CA 拒絕
    assert!(!session.send_and_wait("go"), "t9 第 2 輪應失敗");

    let out = session.finish();
    assert_refused("t9 結束", &out);
    no_passphrase_leak(&out);
    endpoint.stop();
}

/// 第 10 輪：只換憑證不換私鑰（憑證與私鑰不相符），第 2 輪應失敗且行程不當掉；
/// 接著換回舊 CA、換回舊憑證，第 3 輪應成功。
#[test]
fn t10_same_process_rotation_cert_only_mismatch() {
    let mut endpoint = ClientCertEndpoint::new();
    let sandbox = Sandbox::new(&endpoint.url);

    // 第 1 輪：舊憑證＋舊私鑰
    let key1 = KeyPair::generate().unwrap();
    let cert1 = endpoint.issue_client_cert(&key1);
    let cert1_p = sandbox.write("client-cert.pem", cert1.pem()).display().to_string();
    let key1_p = sandbox.write("client-key.pem", key1.serialize_pem()).display().to_string();

    let mut run = sandbox.with(CERT, &cert1_p).with(KEY, &key1_p);
    let mut session = StreamJsonSession::start(&run);
    assert!(session.send_and_wait("go"), "t10 第 1 輪應成功");

    // 換伺服器信任的 CA
    let (_ca2_key, ca2_cert, _ca2_params) = make_ca();
    endpoint.set_client_ca(&ca2_cert);

    // 只換憑證檔案（新憑證由 CA2 與新私鑰 key2 簽發），私鑰檔案不動（key1）
    // → 憑證與私鑰不相符，重新讀取會失敗，保留舊憑證
    let key2 = KeyPair::generate().unwrap();
    let cert2 = make_client_cert(&_ca2_key, &_ca2_params, &key2);
    run.write("client-cert.pem", cert2.pem());
    // key1_p 檔案不動

    // 第 2 輪：重新讀取失敗（不相符），保留舊憑證；新 CA 拒絕舊憑證
    assert!(!session.send_and_wait("go"), "t10 第 2 輪應失敗");

    // 行程沒有當掉
    assert!(
        session.child.try_wait().unwrap().is_none(),
        "t10 行程不應當掉"
    );

    // 換回舊 CA、換回舊憑證
    let ca1 = endpoint.original_ca().clone();
    endpoint.set_client_ca(&ca1);
    run.write("client-cert.pem", cert1.pem());

    // 第 3 輪：舊憑證＋舊私鑰，舊 CA 信任，應成功
    assert!(session.send_and_wait("go"), "t10 第 3 輪應成功");

    let recorded = endpoint.client_certs.read().unwrap();
    assert!(
        recorded.iter().any(|c| c.as_slice() == cert1.der().as_ref()),
        "t10 端點應記錄舊憑證：{recorded:?}"
    );

    let out = session.finish();
    assert_ok("t10 結束", &out);
    no_passphrase_leak(&out);
    endpoint.stop();
}
