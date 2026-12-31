//! SA-376（REQ-327 FR-327-05、06、12）：用戶端憑證（mTLS）。
//!
//! 讀取 PEM 憑證與私鑰，供 rustls 每次 TLS 交握使用。私鑰接受 PKCS#8、PKCS#1、SEC1；
//! PKCS#8 加密的私鑰以 `CLAUDE_CODE_CLIENT_KEY_PASSPHRASE` 解密。
//! 設定有問題時照常啟動，問題文字留給 debug log 與連線失敗的訊息。
//!
//! 私鑰內容、密碼與解析器的原始錯誤不進入問題文字、`Debug` 輸出或 debug log。

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};

use rustls::InconsistentKeys;
use rustls::crypto::ring::sign::any_supported_type;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::sign::CertifiedKey;

const CERT_ENV: &str = "CLAUDE_CODE_CLIENT_CERT";
const KEY_ENV: &str = "CLAUDE_CODE_CLIENT_KEY";
const PASSPHRASE_ENV: &str = "CLAUDE_CODE_CLIENT_KEY_PASSPHRASE";
const DISABLE_RELOAD_ENV: &str = "CLAUDE_CODE_DISABLE_MTLS_RELOAD_ON_STALE_CONNECTION";

const ENCRYPTED_BEGIN: &str = "-----BEGIN ENCRYPTED PRIVATE KEY-----";
const ENCRYPTED_END: &str = "-----END ENCRYPTED PRIVATE KEY-----";
/// OpenSSL 舊格式的加密標頭（`BEGIN RSA PRIVATE KEY` 內），不支援。
const LEGACY_ENCRYPTED: &str = "Proc-Type: 4,ENCRYPTED";

/// 目前使用的用戶端憑證；rustls 每次交握都來問，所以換憑證不必重建 HTTP client。
pub(super) struct ClientIdentity {
    cert_path: Option<PathBuf>,
    key_path: Option<PathBuf>,
    passphrase: Option<Vec<u8>>,
    state: RwLock<State>,
}

#[derive(Default)]
struct State {
    current: Option<Loaded>,
    problem: Option<String>,
}

struct Loaded {
    key: Arc<CertifiedKey>,
    /// 原始內容，用來判斷檔案有沒有變。
    cert_pem: Vec<u8>,
    key_pem: Vec<u8>,
}

impl ClientIdentity {
    /// 兩個路徑變數都沒設（或是空白）→ `None`。設定有問題時仍回 `Some`，見 [`Self::problem`]。
    pub fn load(
        env: impl Fn(&str) -> Option<OsString>,
        read: impl Fn(&Path) -> io::Result<Vec<u8>>,
    ) -> Option<Self> {
        let path = |name| env(name).and_then(|value| trimmed_path(&value));
        let identity = Self {
            cert_path: path(CERT_ENV),
            key_path: path(KEY_ENV),
            passphrase: env(PASSPHRASE_ENV).map(OsString::into_encoded_bytes).filter(|p| !p.is_empty()),
            state: RwLock::default(),
        };
        if identity.cert_path.is_none() && identity.key_path.is_none() {
            return None;
        }
        let state = match identity.read_pair(read) {
            Ok(loaded) => State { current: Some(loaded), problem: None },
            Err(problem) => State { current: None, problem: Some(problem) },
        };
        Some(Self { state: RwLock::new(state), ..identity })
    }

    /// 內容改變而且可用時換成新憑證並回 `Ok(true)`，內容沒變回 `Ok(false)`；
    /// 新檔不能用時維持原狀並回原因。
    pub fn reload(&self, read: impl Fn(&Path) -> io::Result<Vec<u8>>) -> Result<bool, String> {
        let loaded = self.read_pair(read)?;
        let mut state = self.state.write().unwrap();
        let same = state.current.as_ref().is_some_and(|c| c.cert_pem == loaded.cert_pem && c.key_pem == loaded.key_pem);
        if !same {
            *state = State { current: Some(loaded), problem: None };
        }
        Ok(!same)
    }

    /// 讀取並檢查兩個檔；`Err` 是問題文字。
    fn read_pair(&self, read: impl Fn(&Path) -> io::Result<Vec<u8>>) -> Result<Loaded, String> {
        let (cert_path, key_path) = match (&self.cert_path, &self.key_path) {
            (Some(cert), Some(key)) => (cert, key),
            (Some(_), None) => return Err(format!("{CERT_ENV} is set but {KEY_ENV} is not; set both")),
            (None, _) => return Err(format!("{KEY_ENV} is set but {CERT_ENV} is not; set both")),
        };
        let open = |name, path: &Path| read(path).map_err(|e| format!("{name}: could not read {}: {e}", path.display()));
        let cert_pem = open(CERT_ENV, cert_path)?;
        let key_pem = open(KEY_ENV, key_path)?;
        let certs = parse_certs(&cert_pem, cert_path)?;
        let private = parse_key(&key_pem, self.passphrase.as_deref(), key_path)?;
        let signer = any_supported_type(&private).map_err(|_| no_usable_key(key_path))?;
        let key = CertifiedKey::new(certs, signer);
        match key.keys_match() {
            // Unknown：這種金鑰無法比對，不代表不相符。
            Ok(()) | Err(rustls::Error::InconsistentKeys(InconsistentKeys::Unknown)) => {}
            Err(_) => return Err(format!("{CERT_ENV} and {KEY_ENV} do not match")),
        }
        Ok(Loaded { key: Arc::new(key), cert_pem, key_pem })
    }

    /// 目前的問題文字（`None`＝沒有問題）。
    pub fn problem(&self) -> Option<String> {
        self.state.read().unwrap().problem.clone()
    }

    /// 是否已載入可用的憑證。
    pub fn is_loaded(&self) -> bool {
        self.state.read().unwrap().current.is_some()
    }

    fn summary(&self) -> Vec<String> {
        let loaded = self.is_loaded();
        let line = |name, path: &Option<PathBuf>| {
            path.as_ref().map(|path| format!("{name}: {} (loaded: {loaded})", path.display()))
        };
        let problem = self.problem().map(|problem| format!("client certificate not used: {problem}"));
        [line(CERT_ENV, &self.cert_path), line(KEY_ENV, &self.key_path), problem].into_iter().flatten().collect()
    }
}

impl rustls::client::ResolvesClientCert for ClientIdentity {
    fn resolve(&self, _root_hints: &[&[u8]], _schemes: &[rustls::SignatureScheme]) -> Option<Arc<CertifiedKey>> {
        self.state.read().unwrap().current.as_ref().map(|c| Arc::clone(&c.key))
    }

    fn has_certs(&self) -> bool {
        self.is_loaded()
    }
}

/// 只印路徑與是否已載入。
impl fmt::Debug for ClientIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientIdentity")
            .field("cert_path", &self.cert_path)
            .field("key_path", &self.key_path)
            .field("loaded", &self.is_loaded())
            .finish_non_exhaustive()
    }
}

/// 檔案中的憑證，順序保留（第一張是用戶端憑證，其後是中繼憑證）。
fn parse_certs(pem: &[u8], path: &Path) -> Result<Vec<CertificateDer<'static>>, String> {
    let certs = CertificateDer::pem_slice_iter(pem)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| format!("{CERT_ENV}: unreadable PEM certificate in {}", path.display()))?;
    if certs.is_empty() {
        return Err(format!("{CERT_ENV}: no PEM certificate in {}", path.display()));
    }
    Ok(certs)
}

fn parse_key(pem: &[u8], passphrase: Option<&[u8]>, path: &Path) -> Result<PrivateKeyDer<'static>, String> {
    let text = String::from_utf8_lossy(pem);
    let Some(encrypted) = encrypted_block(&text) else {
        if text.contains(LEGACY_ENCRYPTED) {
            return Err(format!(
                "{KEY_ENV}: {} uses an unsupported encryption format; convert it with `openssl pkcs8 -topk8`",
                path.display()
            ));
        }
        return PrivateKeyDer::from_pem_slice(pem).map_err(|_| no_usable_key(path));
    };
    let passphrase =
        passphrase.ok_or_else(|| format!("{KEY_ENV}: {} is encrypted; set {PASSPHRASE_ENV}", path.display()))?;
    let (_, document) = pkcs8::SecretDocument::from_pem(encrypted).map_err(|_| no_usable_key(path))?;
    let info = pkcs8::EncryptedPrivateKeyInfo::try_from(document.as_bytes()).map_err(|_| no_usable_key(path))?;
    let key = info
        .decrypt(passphrase)
        .map_err(|_| format!("{KEY_ENV}: could not decrypt {}; check {PASSPHRASE_ENV}", path.display()))?;
    Ok(PrivatePkcs8KeyDer::from(key.as_bytes().to_vec()).into())
}

/// `BEGIN ENCRYPTED PRIVATE KEY` 到對應 `END` 的區塊；前後可以有其他文字。
fn encrypted_block(text: &str) -> Option<&str> {
    let block = &text[text.find(ENCRYPTED_BEGIN)?..];
    Some(&block[..block.find(ENCRYPTED_END)? + ENCRYPTED_END.len()])
}

/// 去掉前後空白；空白視為未設定。
fn trimmed_path(value: &OsStr) -> Option<PathBuf> {
    match value.to_str().map(str::trim) {
        Some("") => None,
        Some(path) => Some(PathBuf::from(path)),
        None => Some(PathBuf::from(value)),
    }
}

fn no_usable_key(path: &Path) -> String {
    format!("{KEY_ENV}: no usable PEM private key in {}", path.display())
}

fn read_file(path: &Path) -> io::Result<Vec<u8>> {
    std::fs::read(path)
}

/// 本行程的用戶端憑證；第一次使用時載入。
pub(super) fn identity() -> Option<&'static Arc<ClientIdentity>> {
    static IDENTITY: OnceLock<Option<Arc<ClientIdentity>>> = OnceLock::new();
    IDENTITY.get_or_init(|| ClientIdentity::load(|name| std::env::var_os(name), read_file).map(Arc::new)).as_ref()
}

/// 重試前呼叫：重新讀取憑證檔，並記錄結果。沒有設定或以變數關閉時不做事。
pub(crate) fn reload_client_identity() {
    let disabled = std::env::var_os(DISABLE_RELOAD_ENV).is_some_and(|v| v == "1" || v == "true");
    let Some(identity) = identity().filter(|_| !disabled) else { return };
    let message = match identity.reload(read_file) {
        Ok(true) => "client certificate reloaded".to_string(),
        Ok(false) => "client certificate files are unchanged".to_string(),
        Err(problem) => format!("client certificate not reloaded: {problem}"),
    };
    if let Some(log) = LOGGER.get() {
        log(&message);
    }
}

/// 給 debug log：路徑、是否載入、問題。沒有設定時為空。
pub fn client_identity_summary() -> Vec<String> {
    identity().map(|identity| identity.summary()).unwrap_or_default()
}

type Logger = Box<dyn Fn(&str) + Send + Sync>;
static LOGGER: OnceLock<Logger> = OnceLock::new();

/// 登記 debug log 函式（本 crate 不相依 config）；只有第一次有效。
pub fn set_client_identity_logger(log: impl Fn(&str) + Send + Sync + 'static) {
    let _ = LOGGER.set(Box::new(log));
}

#[cfg(test)]
mod tests;
