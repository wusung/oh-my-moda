//! SA-376 用戶端憑證測試共用：要求用戶端憑證的 `https` 端點、測試 CA 與長會話。
//!
//! 憑證與私鑰都在執行時產生，不放進 repo。

use crate::network_support::{Output, Sandbox, read_head};
use crate::sa376_support::respond;
use pkcs5::pbes2::Parameters;
use rcgen::{BasicConstraints, Certificate, CertificateParams, IsCa, Issuer, KeyPair, KeyUsagePurpose};
use rustls::pki_types::PrivatePkcs8KeyDer;
use rustls::server::WebPkiClientVerifier;
use rustls::{RootCertStore, ServerConfig, ServerConnection, StreamOwned};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

pub const CERT: &str = "CLAUDE_CODE_CLIENT_CERT";
pub const KEY: &str = "CLAUDE_CODE_CLIENT_KEY";
pub const PASSPHRASE: &str = "CLAUDE_CODE_CLIENT_KEY_PASSPHRASE";
pub const SECRET: &str = "sa376-mtls-passphrase-9f3a71";
const LIMIT: Duration = Duration::from_secs(60);

pub struct Ca {
    params: CertificateParams,
    key: KeyPair,
    cert: Certificate,
}

/// 由測試 CA 簽發的憑證與私鑰。
pub struct Identity {
    cert: Certificate,
    key: KeyPair,
}

impl Ca {
    pub fn new() -> Self {
        let key = KeyPair::generate().unwrap();
        let mut params = CertificateParams::new(Vec::<String>::new()).unwrap();
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
        let cert = params.self_signed(&key).unwrap();
        Self { params, key, cert }
    }

    pub fn issue(&self, name: &str) -> Identity {
        let key = KeyPair::generate().unwrap();
        let params = CertificateParams::new(vec![name.to_string()]).unwrap();
        let cert = params.signed_by(&key, &Issuer::from_params(&self.params, &self.key)).unwrap();
        Identity { cert, key }
    }
}

impl Identity {
    pub fn der(&self) -> Vec<u8> {
        self.cert.der().to_vec()
    }

    pub fn cert_pem(&self) -> String {
        self.cert.pem()
    }

    pub fn key_pem(&self) -> String {
        self.key.serialize_pem()
    }

    /// 以 [`SECRET`] 加密的 PKCS#8（與 `openssl pkcs8 -topk8` 的預設演算法相同）。
    pub fn encrypted_key_pem(&self) -> String {
        let der = self.key.serialize_der();
        let params = Parameters::pbkdf2_sha256_aes256cbc(2048, b"saltysalt", &[7u8; 16]).unwrap();
        let info = pkcs8::PrivateKeyInfo::try_from(der.as_slice()).unwrap();
        let document = info.encrypt_with_params(params, SECRET).unwrap();
        document.to_pem("ENCRYPTED PRIVATE KEY", pkcs8::LineEnding::LF).unwrap().to_string()
    }
}

/// 要求用戶端憑證的端點；信任的用戶端 CA 可在執行中更換。
pub struct MtlsEndpoint {
    url: String,
    server_ca: Ca,
    server: Identity,
    config: Arc<RwLock<Arc<ServerConfig>>>,
    seen: Arc<Mutex<Vec<Vec<u8>>>>,
    calls: Arc<Mutex<VecDeque<String>>>,
}

impl MtlsEndpoint {
    pub fn start(client_ca: &Ca) -> Self {
        let server_ca = Ca::new();
        let server = server_ca.issue("127.0.0.1");
        let config = Arc::new(RwLock::new(server_config(&server, client_ca)));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("https://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let endpoint = Self { url, server_ca, server, config, seen: Arc::default(), calls: Arc::default() };
        let (config, seen, calls) = (Arc::clone(&endpoint.config), Arc::clone(&endpoint.seen), Arc::clone(&endpoint.calls));
        std::thread::spawn(move || {
            for tcp in listener.incoming().flatten() {
                let config = Arc::clone(&config.read().unwrap());
                let (seen, calls) = (Arc::clone(&seen), Arc::clone(&calls));
                std::thread::spawn(move || serve(tcp, config, &seen, &calls));
            }
        });
        endpoint
    }

    /// 之後的連線只接受 `client_ca` 簽發的用戶端憑證。
    pub fn trust(&self, client_ca: &Ca) {
        *self.config.write().unwrap() = server_config(&self.server, client_ca);
    }

    /// 下一個模型請求改回覆：以 `bash` 執行 `command`。
    pub fn call_bash(&self, command: &str) {
        self.calls.lock().unwrap().push_back(command.to_string());
    }

    /// 每個 HTTP 請求一筆：對方的用戶端憑證（DER）。
    pub fn seen(&self) -> Vec<Vec<u8>> {
        self.seen.lock().unwrap().clone()
    }

    /// 信任伺服器 CA 的沙盒，還沒有設定用戶端憑證。
    pub fn sandbox(&self) -> Sandbox {
        let sandbox = Sandbox::new(&self.url);
        let ca = sandbox.write("server-ca.pem", self.server_ca.cert.pem()).display().to_string();
        sandbox.with("NODE_EXTRA_CA_CERTS", &ca)
    }
}

fn server_config(server: &Identity, client_ca: &Ca) -> Arc<ServerConfig> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut roots = RootCertStore::empty();
    roots.add(client_ca.cert.der().clone()).unwrap();
    let verifier = WebPkiClientVerifier::builder_with_provider(Arc::new(roots), Arc::clone(&provider)).build().unwrap();
    let key = PrivatePkcs8KeyDer::from(server.key.serialize_der()).into();
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_client_cert_verifier(verifier)
        .with_single_cert(vec![server.cert.der().clone()], key)
        .unwrap();
    Arc::new(config)
}

fn serve(tcp: TcpStream, config: Arc<ServerConfig>, seen: &Mutex<Vec<Vec<u8>>>, calls: &Mutex<VecDeque<String>>) {
    let _ = tcp.set_read_timeout(Some(Duration::from_secs(10)));
    let mut tls = StreamOwned::new(ServerConnection::new(config).unwrap(), tcp);
    let Some(head) = read_head(&mut tls) else {
        // 交握失敗：讀完對方已送出的資料再關閉，否則 RST 可能蓋掉 TLS alert。
        let _ = tls.sock.shutdown(Shutdown::Write);
        let _ = std::io::copy(&mut tls.sock, &mut std::io::sink());
        return;
    };
    let peer = tls.conn.peer_certificates().and_then(|certs| certs.first()).map(|cert| cert.to_vec());
    seen.lock().unwrap().push(peer.unwrap_or_default());
    let call = if head.starts_with("POST") { calls.lock().unwrap().pop_front() } else { None };
    match call {
        Some(command) => {
            let call = json!([{"type": "tool_use", "id": "toolu_1", "name": "bash", "input": {"command": command}}]);
            respond(&mut tls, &head, call, "tool_use");
        }
        None => respond(&mut tls, &head, json!([{"type": "text", "text": crate::network_support::REPLY}]), "end_turn"),
    }
}

/// 把憑證與私鑰寫到固定的檔名；重複呼叫就是在同一路徑更換。
pub fn install(sandbox: &Sandbox, cert_pem: &str, key_pem: &str) {
    sandbox.write("client.pem", cert_pem);
    sandbox.write("client.key", key_pem);
}

/// 兩個路徑變數指向 [`install`] 的檔案。
pub fn configured(sandbox: Sandbox) -> Sandbox {
    let (cert, key) = (sandbox.path("client.pem").display().to_string(), sandbox.path("client.key").display().to_string());
    sandbox.with(CERT, &cert).with(KEY, &key)
}

pub fn debug_log(sandbox: &Sandbox) -> String {
    std::fs::read_to_string(sandbox.path("debug.log")).unwrap()
}

/// stdout、stderr、debug log 都沒有密碼與私鑰內容。
#[track_caller]
pub fn assert_no_secret(sandbox: &Sandbox, out: &Output) {
    let log = debug_log(sandbox);
    assert!(!log.is_empty());
    for text in [&out.stdout, &out.stderr, &log] {
        assert!(!text.contains(SECRET) && !text.contains("PRIVATE KEY-----"), "{text}");
    }
}

/// `stream-json` 長會話：同一個行程送多輪。
pub struct Session {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
}

impl Session {
    pub fn start(sandbox: &Sandbox) -> Self {
        let args = ["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"];
        let stderr = std::fs::File::create(sandbox.path("stderr.txt")).unwrap();
        let mut child =
            sandbox.command(&args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(stderr).spawn().unwrap();
        let (stdin, stdout) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
        let (send, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = send.send(line);
            }
        });
        Self { child, stdin, lines }
    }

    /// 送一輪並等到它的 `result` 事件。
    #[track_caller]
    pub fn turn(&mut self) -> Value {
        let message = json!({"type": "user", "message": {"role": "user", "content": "go"}});
        writeln!(self.stdin, "{message}").unwrap();
        self.stdin.flush().unwrap();
        loop {
            let line = self.lines.recv_timeout(LIMIT).expect("等不到 result 事件");
            let event: Value = serde_json::from_str(&line).unwrap_or_default();
            if event["type"] == "result" {
                return event;
            }
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
