//! 用戶端憑證（mTLS）：讀取 PEM 憑證與私鑰，供 rustls 每次 TLS 交握使用。
//!
//! 支援 PKCS#8、PKCS#1、SEC1 私鑰；PKCS#8 加密私鑰以
//! `CLAUDE_CODE_CLIENT_KEY_PASSPHRASE` 解密。
//!
//! 私鑰內容與密碼不進入任何問題文字、Debug 輸出或 debug log。

use std::ffi::OsString;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};

use rustls::crypto::ring::sign::any_supported_type;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::pki_types::pem::PemObject;
use rustls::sign::CertifiedKey;

const CERT_ENV: &str = "CLAUDE_CODE_CLIENT_CERT";
const KEY_ENV: &str = "CLAUDE_CODE_CLIENT_KEY";
const PASSPHRASE_ENV: &str = "CLAUDE_CODE_CLIENT_KEY_PASSPHRASE";
const DISABLE_RELOAD_ENV: &str = "CLAUDE_CODE_DISABLE_MTLS_RELOAD_ON_STALE_CONNECTION";

/// 目前使用的用戶端憑證；rustls 每次交握都來問，所以換憑證不必重建 HTTP client。
pub(super) struct ClientIdentity {
    cert_path: Option<PathBuf>,
    key_path: Option<PathBuf>,
    passphrase: Option<String>,
    state: RwLock<State>,
}

struct State {
    current: Option<Loaded>,
    problem: Option<String>,
}

struct Loaded {
    key: Arc<CertifiedKey>,
    cert_pem: Vec<u8>,
    key_pem: Vec<u8>,
}

impl ClientIdentity {
    /// 兩個路徑變數都沒設（或是空白）→ None。
    pub fn load(
        env: impl Fn(&str) -> Option<OsString>,
        read: impl Fn(&Path) -> io::Result<Vec<u8>>,
    ) -> Option<Self> {
        let cert_path = env(CERT_ENV).and_then(trimmed_path);
        let key_path = env(KEY_ENV).and_then(trimmed_path);
        let passphrase = env(PASSPHRASE_ENV)
            .filter(|p| !p.to_string_lossy().is_empty())
            .map(|p| p.to_string_lossy().into_owned());

        let (Some(cert_path), Some(key_path)) = (&cert_path, &key_path) else {
            return None;
        };

        let cert_pem = match read(&cert_path) {
            Ok(bytes) => bytes,
            Err(e) => {
                return Some(Self {
                    cert_path: Some(cert_path.clone()),
                    key_path: Some(key_path.clone()),
                    passphrase,
                    state: RwLock::new(State {
                        current: None,
                        problem: Some(format!(
                            "{CERT_ENV}: could not read {}: {e}",
                            cert_path.display()
                        )),
                    }),
                });
            }
        };

        let key_pem = match read(&key_path) {
            Ok(bytes) => bytes,
            Err(e) => {
                return Some(Self {
                    cert_path: Some(cert_path.clone()),
                    key_path: Some(key_path.clone()),
                    passphrase,
                    state: RwLock::new(State {
                        current: None,
                        problem: Some(format!(
                            "{KEY_ENV}: could not read {}: {e}",
                            key_path.display()
                        )),
                    }),
                });
            }
        };

        let cert_ders: Vec<rustls::pki_types::CertificateDer<'static>> =
            CertificateDer::pem_slice_iter(&cert_pem).filter_map(|item| item.ok()).collect();
        if cert_ders.is_empty() {
            return Some(Self {
                cert_path: Some(cert_path.clone()),
                key_path: Some(key_path.clone()),
                passphrase,
                state: RwLock::new(State {
                    current: None,
                    problem: Some(format!(
                        "{CERT_ENV}: no PEM certificate in {}",
                        cert_path.display()
                    )),
                }),
            });
        }

        let (key_der, _) = match parse_private_key(&key_pem, &passphrase, &key_path) {
            Ok(k) => k,
            Err(problem) => {
                return Some(Self {
                    cert_path: Some(cert_path.clone()),
                    key_path: Some(key_path.clone()),
                    passphrase,
                    state: RwLock::new(State { current: None, problem: Some(problem) }),
                });
            }
        };

        let signing_key = match any_supported_type(&key_der) {
            Ok(k) => k,
            Err(_) => {
                return Some(Self {
                    cert_path: Some(cert_path.clone()),
                    key_path: Some(key_path.clone()),
                    passphrase,
                    state: RwLock::new(State {
                        current: None,
                        problem: Some(format!(
                            "{KEY_ENV}: no usable PEM private key in {}",
                            key_path.display()
                        )),
                    }),
                });
            }
        };

        let certified_key = CertifiedKey::new(cert_ders, signing_key);
        if certified_key.keys_match().is_err() {
            return Some(Self {
                cert_path: Some(cert_path.clone()),
                key_path: Some(key_path.clone()),
                passphrase,
                state: RwLock::new(State {
                    current: None,
                    problem: Some(format!(
                        "{CERT_ENV} and {KEY_ENV} do not match"
                    )),
                }),
            });
        }

        Some(Self {
            cert_path: Some(cert_path.clone()),
            key_path: Some(key_path.clone()),
            passphrase,
            state: RwLock::new(State {
                current: Some(Loaded { key: Arc::new(certified_key), cert_pem, key_pem }),
                problem: None,
            }),
        })
    }

    /// 內容改變而且可用時換成新憑證並回 true；其他情況維持原狀並回 false。
    pub fn reload(&self, read: impl Fn(&Path) -> io::Result<Vec<u8>>) -> bool {
        let cert_path = match self.cert_path.as_ref() {
            Some(p) => p.clone(),
            None => return false,
        };
        let key_path = match self.key_path.as_ref() {
            Some(p) => p.clone(),
            None => return false,
        };
        let passphrase = self.passphrase.clone();

        let cert_pem = match read(&cert_path) {
            Ok(bytes) => bytes,
            Err(_) => return false,
        };
        let key_pem = match read(&key_path) {
            Ok(bytes) => bytes,
            Err(_) => return false,
        };

        let cert_ders: Vec<rustls::pki_types::CertificateDer<'static>> =
            CertificateDer::pem_slice_iter(&cert_pem).filter_map(|item| item.ok()).collect();
        if cert_ders.is_empty() {
            return false;
        }

        let (key_der, _) = match parse_private_key(&key_pem, &passphrase, &key_path) {
            Ok(k) => k,
            Err(_) => return false,
        };

        let signing_key = match any_supported_type(&key_der) {
            Ok(k) => k,
            Err(_) => return false,
        };

        let certified_key = CertifiedKey::new(cert_ders, signing_key);
        if certified_key.keys_match().is_err() {
            return false;
        }

        let loaded = Loaded { key: Arc::new(certified_key), cert_pem, key_pem };
        let mut state = self.state.write().unwrap();
        let changed = state.current.as_ref().map_or(true, |c| {
            c.cert_pem != loaded.cert_pem || c.key_pem != loaded.key_pem
        });
        if changed {
            state.current = Some(loaded);
            state.problem = None;
        }
        changed
    }

    /// 目前的問題文字（None＝沒有問題）。
    pub fn problem(&self) -> Option<String> {
        self.state.read().unwrap().problem.clone()
    }

    /// 是否已載入可用的憑證。
    pub fn has_certs(&self) -> bool {
        self.state.read().unwrap().current.is_some()
    }
}

impl rustls::client::ResolvesClientCert for ClientIdentity {
    fn resolve(
        &self,
        _root_hint_subjects: &[&[u8]],
        _sigschemes: &[rustls::SignatureScheme],
    ) -> Option<Arc<CertifiedKey>> {
        self.state.read().unwrap().current.as_ref().map(|c| Arc::clone(&c.key))
    }

    fn has_certs(&self) -> bool {
        self.state.read().unwrap().current.is_some()
    }
}

impl fmt::Debug for ClientIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = self.state.read().unwrap();
        f.debug_struct("ClientIdentity")
            .field("cert_path", &self.cert_path)
            .field("key_path", &self.key_path)
            .field("loaded", &state.current.is_some())
            .finish()
    }
}

/// 解析 PEM 私鑰（加密或未加密），回傳 `(PrivateKeyDer, 原始 PEM bytes)`。
fn parse_private_key(
    key_pem: &[u8],
    passphrase: &Option<String>,
    key_path: &Path,
) -> Result<(PrivateKeyDer<'static>, Vec<u8>), String> {
    let pem_str = String::from_utf8_lossy(key_pem);
    if pem_str.contains("-----BEGIN ENCRYPTED PRIVATE KEY-----") {
        let encrypted_pem =
            extract_pem_block(key_pem, "ENCRYPTED PRIVATE KEY")
                .ok_or_else(|| no_usable_key(key_path))?;
        let passphrase = passphrase.as_deref().ok_or_else(|| {
            format!("{KEY_ENV}: {} is encrypted; set {PASSPHRASE_ENV}", key_path.display())
        })?;
        let (_, doc) = pkcs8::SecretDocument::from_pem(&encrypted_pem)
            .map_err(|_| no_usable_key(key_path))?;
        let eki: pkcs8::EncryptedPrivateKeyInfo = doc.decode_msg().map_err(|_| no_usable_key(key_path))?;
        let decrypted = eki.decrypt(passphrase.as_bytes()).map_err(|_| {
            format!("{KEY_ENV}: could not decrypt {}; check {PASSPHRASE_ENV}", key_path.display())
        })?;
        let der_bytes = decrypted.as_bytes().to_vec();
        let key_der = PrivateKeyDer::try_from(der_bytes).map_err(|_| no_usable_key(key_path))?;
        Ok((key_der, key_pem.to_vec()))
    } else {
        let key_der = PrivateKeyDer::from_pem_slice(key_pem)
            .map_err(|_| no_usable_key(key_path))?;
        let der_bytes: Vec<u8> = key_der.secret_der().to_vec();
        let key_der = PrivateKeyDer::try_from(der_bytes).map_err(|_| no_usable_key(key_path))?;
        Ok((key_der, key_pem.to_vec()))
    }
}

/// 從 PEM 內容中取出指定標籤的區塊（從 `-----BEGIN ...-----` 到對應的 `-----END ...-----`）。
fn extract_pem_block(pem: &[u8], label: &str) -> Option<String> {
    let content = String::from_utf8_lossy(pem);
    let begin = format!("-----BEGIN {label}-----");
    let end = format!("-----END {label}-----");
    let start = content.find(&begin)?;
    let rest = &content[start..];
    let end_pos = rest.find(&end)? + start + end.len();
    Some(content[start..end_pos].to_string())
}

/// 空白視為未設定。
fn trimmed_path(value: OsString) -> Option<PathBuf> {
    match value.to_str().map(str::trim) {
        Some("") => None,
        Some(path) => Some(PathBuf::from(path)),
        None => Some(PathBuf::from(value)),
    }
}

fn no_usable_key(key_path: &Path) -> String {
    format!("{KEY_ENV}: no usable PEM private key in {}", key_path.display())
}

/// 本行程的用戶端憑證；第一次使用時載入（寫法照 `roots.rs` 的 `root_settings`）。
pub(crate) fn identity() -> Option<&'static Arc<ClientIdentity>> {
    static IDENTITY: OnceLock<Option<Arc<ClientIdentity>>> = OnceLock::new();
    IDENTITY
        .get_or_init(|| {
            ClientIdentity::load(
                |name| std::env::var_os(name),
                |path| std::fs::read(path),
            )
            .map(Arc::new)
        })
        .as_ref()
}

/// 重試前呼叫：關閉變數有設時不做事。有登記記錄函式時記錄結果。
pub(crate) fn reload_client_identity() {
    if std::env::var_os(DISABLE_RELOAD_ENV)
        .map_or(false, |v| v == "1" || v == "true")
    {
        return;
    }
    let Some(ident) = identity() else { return };
    let changed = ident.reload(|path| std::fs::read(path));
    if let Some(logger) = LOGGER.get() {
        let msg = if changed {
            format!("client identity reloaded: {:?}", ident)
        } else {
            format!("client identity unchanged: {:?}", ident)
        };
        logger(&msg);
    }
}

/// 給 debug log：路徑、是否載入、問題。沒有設定時為空。
pub fn client_identity_summary() -> Vec<String> {
    let Some(ident) = identity() else { return Vec::new() };
    let state = ident.state.read().unwrap();
    let mut lines = Vec::new();
    if let Some(ref path) = ident.cert_path {
        lines.push(format!(
            "CLAUDE_CODE_CLIENT_CERT={} loaded={}",
            path.display(),
            state.current.is_some()
        ));
    }
    if let Some(ref path) = ident.key_path {
        lines.push(format!(
            "CLAUDE_CODE_CLIENT_KEY={} loaded={}",
            path.display(),
            state.current.is_some()
        ));
    }
    if let Some(ref problem) = state.problem {
        lines.push(format!("problem={problem}"));
    }
    lines
}

type Logger = Box<dyn Fn(&str) + Send + Sync>;
static LOGGER: OnceLock<Logger> = OnceLock::new();

/// 登記 debug log 函式（本 crate 不相依 config）；只有第一次有效。
pub fn set_client_identity_logger(log: impl Fn(&str) + Send + Sync + 'static) {
    let _ = LOGGER.set(Box::new(log));
}

#[cfg(test)]
mod tests;
