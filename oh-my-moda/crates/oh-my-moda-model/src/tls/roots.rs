//! SA-376（REQ-327 FR-327-03、04、12）：CA 憑證來源（系統、附帶、額外）。
//!
//! [`RootSettings::load`] 讀環境變數與 PEM 檔，[`RootSettings::roots`] 組出信任錨清單。
//! 不符 REQ-255 政策的憑證也放進清單，由 `verifier` 排除並說明原因。

use std::collections::HashSet;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;
use webpki_root_certs::TLS_SERVER_ROOT_CERTS;

use super::policy::{self, CertRole};

const CERT_STORE: &str = "CLAUDE_CODE_CERT_STORE";
const EXTRA_CA_CERTS: &str = "NODE_EXTRA_CA_CERTS";

/// CA 憑證來源設定。
pub(super) struct RootSettings {
    pub system: bool,
    pub bundled: bool,
    pub extra: Vec<CertificateDer<'static>>,
    /// 啟動時印到 stderr；不含 `ommd: warning: `。
    pub warnings: Vec<String>,
    /// 寫到 debug log 的摘要（來源、檔案路徑與採用張數）；不含憑證內容。
    pub summary: Vec<String>,
}

impl RootSettings {
    /// `env` 查詢變數，`read` 讀檔；測試傳入假的。
    pub fn load(env: impl Fn(&str) -> Option<OsString>, read: impl Fn(&Path) -> io::Result<Vec<u8>>) -> Self {
        let mut settings =
            Self { system: true, bundled: true, extra: Vec::new(), warnings: Vec::new(), summary: Vec::new() };
        if let Some(value) = env(CERT_STORE) {
            settings.select_stores(&value.to_string_lossy());
        }
        settings.summary.push(format!("CA store: system={}, bundled={}", settings.system, settings.bundled));
        if let Some(path) = env(EXTRA_CA_CERTS).and_then(extra_path) {
            settings.add_extra(&path, read(&path));
        }
        settings
    }

    fn select_stores(&mut self, value: &str) {
        let items: Vec<&str> = value.split(',').map(str::trim).filter(|item| !item.is_empty()).collect();
        let (system, bundled) = (items.contains(&"system"), items.contains(&"bundled"));
        if system || bundled {
            (self.system, self.bundled) = (system, bundled);
        }
        if items.iter().any(|item| !matches!(*item, "system" | "bundled")) {
            self.warnings.push(format!(
                "{CERT_STORE} has unknown values that are ignored; use \"bundled\", \"system\" or \"bundled,system\""
            ));
        }
    }

    fn add_extra(&mut self, path: &Path, content: io::Result<Vec<u8>>) {
        let shown = path.display();
        let bytes = match content {
            Ok(bytes) => bytes,
            Err(e) => {
                self.warnings.push(format!(
                    "{EXTRA_CA_CERTS}: could not read {shown}: {e}; the file must contain PEM certificates"
                ));
                return;
            }
        };
        let mut unreadable = 0usize;
        for item in CertificateDer::pem_slice_iter(&bytes) {
            // PEM 解得開不代表內容是憑證，所以再解析一次。
            match item {
                Ok(der) if webpki::anchor_from_trusted_cert(&der).is_ok() => self.extra.push(der),
                _ => unreadable += 1,
            }
        }
        if self.extra.is_empty() {
            self.warnings.push(format!(
                "{EXTRA_CA_CERTS}: no usable certificate in {shown}; the file must contain PEM certificates (-----BEGIN CERTIFICATE-----)"
            ));
        } else if unreadable > 0 {
            self.warnings.push(format!(
                "{EXTRA_CA_CERTS}: ignored {unreadable} unreadable certificate(s) in {shown}; the others are used"
            ));
        }
        self.summary.push(format!("{EXTRA_CA_CERTS}: using {} certificate(s) from {shown}", self.extra.len()));
    }

    /// 信任錨清單，以 DER 去除重複。`system` 在需要時才呼叫。
    pub fn roots(&self, system: impl FnOnce() -> Vec<CertificateDer<'static>>) -> Vec<CertificateDer<'static>> {
        let mut roots = if self.system { system() } else { Vec::new() };
        // 只選 `system` 而系統沒有合格的憑證時，改用附帶憑證，否則所有連線都會失敗。
        if self.bundled || !roots.iter().any(|der| policy::check(der.as_ref(), CertRole::Root).is_ok()) {
            roots.extend(TLS_SERVER_ROOT_CERTS.iter().cloned());
        }
        roots.extend(self.extra.iter().cloned());
        let mut seen = HashSet::new();
        roots.retain(|der| seen.insert(der.clone()));
        roots
    }
}

/// 空白視為未設定。
fn extra_path(value: OsString) -> Option<PathBuf> {
    match value.to_str().map(str::trim) {
        Some("") => None,
        Some(path) => Some(PathBuf::from(path)),
        None => Some(PathBuf::from(value)),
    }
}

/// 本行程的 CA 設定；第一次使用時載入，檔案只讀一次。
pub(super) fn root_settings() -> &'static RootSettings {
    static SETTINGS: OnceLock<RootSettings> = OnceLock::new();
    SETTINGS.get_or_init(|| RootSettings::load(|name| std::env::var_os(name), |path| std::fs::read(path)))
}

/// CA 設定的警告；不含 `ommd: warning: `。
pub fn root_warnings() -> &'static [String] {
    &root_settings().warnings
}

/// CA 設定的摘要，供呼叫端寫到 debug log。
pub fn root_summary() -> &'static [String] {
    &root_settings().summary
}

#[cfg(test)]
mod tests;
