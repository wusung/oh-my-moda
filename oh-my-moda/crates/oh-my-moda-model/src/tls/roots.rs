//! SA-376（REQ-327 FR-327-03、04）：CA 憑證來源（系統、附帶、額外）。
//!
//! `RootSettings` 記錄使用者對 CA 憑證來源的選擇，以及啟動時累積的警告。
//! `load` 讀取環境變數與 PEM 檔案；`roots` 在需要時才呼叫系統憑證庫，檔案只讀一次。

use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::sync::OnceLock;

use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;
use webpki::anchor_from_trusted_cert;
use tracing::debug;
use webpki_root_certs::TLS_SERVER_ROOT_CERTS;

use super::policy::CertRole;

/// CA 憑證來源設定與啟動警告。
pub(super) struct RootSettings {
    pub system: bool,
    pub bundled: bool,
    pub extra: Vec<CertificateDer<'static>>,
    /// 啟動時印到 stderr；不含 `ommd: warning: `。
    pub warnings: Vec<String>,
}

impl RootSettings {
    /// `env` 查詢變數，`read` 讀檔；測試傳入假的。
    pub fn load(env: impl Fn(&str) -> Option<OsString>, read: impl Fn(&Path) -> io::Result<Vec<u8>>) -> Self {
        let mut system = true;
        let mut bundled = true;
        let mut warnings: Vec<String> = Vec::new();

        // CLAUDE_CODE_CERT_STORE
        if let Some(value) = env("CLAUDE_CODE_CERT_STORE") {
            let value = value.to_string_lossy();
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                let mut has_unknown = false;
                system = false;
                bundled = false;
                for item in trimmed.split(',') {
                    match item.trim() {
                        "bundled" => bundled = true,
                        "system" => system = true,
                        _ => has_unknown = true,
                    }
                }
                if !system && !bundled {
                    system = true;
                    bundled = true;
                }
                if has_unknown {
                    warnings.push(
                        "CLAUDE_CODE_CERT_STORE has unknown values that are ignored; use \"bundled\", \"system\" or \"bundled,system\""
                            .to_string(),
                    );
                }
            }
        }

        // NODE_EXTRA_CA_CERTS
        let mut extra: Vec<CertificateDer<'static>> = Vec::new();
        if let Some(value) = env("NODE_EXTRA_CA_CERTS") {
            let value = value.to_string_lossy();
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                let path = Path::new(&*trimmed);
                match read(path) {
                    Ok(bytes) => {
                        let pem_iter = CertificateDer::pem_slice_iter(&bytes);
                        let mut unreadable = 0usize;
                        let mut usable = 0usize;
                        for pem in pem_iter {
                            match pem {
                                Ok(der) => {
                                    if anchor_from_trusted_cert(&der).is_ok() {
                                        extra.push(der);
                                        usable += 1;
                                    } else {
                                        unreadable += 1;
                                    }
                                }
                                Err(_) => {
                                    unreadable += 1;
                                }
                            }
                        }
                        if usable == 0 && unreadable == 0 {
                            warnings.push(format!(
                                "NODE_EXTRA_CA_CERTS: no usable certificate in {}; the file must contain PEM certificates (-----BEGIN CERTIFICATE-----)",
                                path.display()
                            ));
                        } else if unreadable > 0 {
                            warnings.push(format!(
                                "NODE_EXTRA_CA_CERTS: ignored {unreadable} unreadable certificate(s) in {}; the others are used",
                                path.display()
                            ));
                        }
                    }
                    Err(e) => {
                        warnings.push(format!(
                            "NODE_EXTRA_CA_CERTS: could not read {}: {e}; the file must contain PEM certificates",
                            path.display()
                        ));
                    }
                }
            }
        }

        Self { system, bundled, extra, warnings }
    }

    /// `system` 在需要時才呼叫。
    pub fn roots(&self, system: impl FnOnce() -> Vec<CertificateDer<'static>>) -> Vec<CertificateDer<'static>> {
        let mut roots: Vec<CertificateDer<'static>> = Vec::new();

        if self.system {
            for der in system() {
                if crate::tls::policy::check(der.as_ref(), CertRole::Root).is_ok() {
                    roots.push(der);
                }
            }
        }

        // 只選 system 但系統沒有可用 root → 自動回退 bundled
        let need_bundled_fallback = self.system && !self.bundled && roots.is_empty();
        let should_add_bundled = self.bundled || need_bundled_fallback;

        if should_add_bundled {
            for der in TLS_SERVER_ROOT_CERTS {
                if crate::tls::policy::check(der.as_ref(), CertRole::Root).is_ok() {
                    roots.push(der.clone());
                }
            }
        }

        // extra（不論選什麼都加入），以 DER 去除重複
        for der in &self.extra {
            if !roots.iter().any(|existing| existing.as_ref() == der.as_ref()) {
                roots.push(der.clone());
            }
        }

        debug!(system = self.system, bundled = self.bundled, extra = self.extra.len(), roots = roots.len(), "CA roots loaded");
        for warning in &self.warnings {
            debug!("{warning}");
        }

        roots
    }
}

/// 啟動時載入的 CA 設定（一次，供 `client_config` 與 `root_warnings` 共用）。
static ROOT_SETTINGS: OnceLock<RootSettings> = OnceLock::new();

/// 傳回 `root_warnings()`（不含 `ommd: warning: ` 前綴）。
pub fn root_warnings() -> &'static [String] {
    &ROOT_SETTINGS.get_or_init(|| {
        RootSettings::load(|name| std::env::var_os(name), |path| std::fs::read(path))
    }).warnings
}

/// 傳回 `RootSettings`（供 `client_config` 建立 CA root 列表）。
pub(super) fn root_settings() -> &'static RootSettings {
    ROOT_SETTINGS.get_or_init(|| {
        RootSettings::load(|name| std::env::var_os(name), |path| std::fs::read(path))
    })
}

#[cfg(test)]
mod tests;
