use crate::*;
use oh_my_moda_agent::auth::{self, AuthManager, Credential, CredentialView};
use oh_my_moda_config::settings::Settings;
use serde::Serialize;
use std::path::Path;
use std::process;

/// `ommd auth status [--json|--text]`
///
/// Prints the local authentication status. Read-only: no network request is
/// issued (NFR-221-04). Defaults to JSON; `--text` gives human-readable output.
/// The secret value is never included (NFR-221-01).
///
/// 欄位依 FR-221-06：`loggedIn`、`activeProvider`、`method`（api-key｜oauth｜device｜none）、
/// `source`（config:<路徑>｜credential-store｜env:<變數>｜none，不洩漏值）、
/// `credentials`（非機密檢視陣列）。
pub(crate) fn run(json: bool, text: bool) {
    let report = Settings::load_with_report(false);
    let settings = &report.settings;
    let config_path = report.sources.first().map(|s| s.path.as_path());
    let provider = auth::active_provider(settings);

    let mgr = match AuthManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Error: 無法開啟憑證庫：{e}");
            process::exit(1);
        }
    };
    let credentials = mgr.list().unwrap_or_default();

    let summary = build_status_report(settings, &credentials, &provider, config_path);

    if text {
        println!("Logged in: {}", summary.logged_in);
        println!("Active provider: {}", summary.active_provider);
        println!("Method: {}", summary.method);
        println!("Source: {}", summary.source);
        if !summary.credentials.is_empty() {
            println!("Credentials:");
            for v in &summary.credentials {
                println!("  - {} ({})", v.provider, v.method.as_str());
            }
        }
    } else {
        println!("{}", serde_json::to_string(&summary).expect("serialize status"));
    }
}

/// 組裝 `auth status` 的可測試摘要：不發網路請求、不洩漏密鑰值。
/// 權威來源依 FR-221-08 優先順序：設定檔 > 憑證庫 OAuth/裝置碼 > 憑證庫 API key > 環境變數 > none。
pub(crate) fn build_status_report(
    settings: &Settings,
    credentials: &[Credential],
    provider: &str,
    config_path: Option<&Path>,
) -> StatusSummary {
    let source = auth::resolve_auth_source(settings, credentials, provider, config_path);
    // logged_in 以「是否有任何可用認證來源」為準：憑證庫中即使只有與 active_provider
    // 名稱不同的憑證（單一 provider 階段模型名與 provider 名不等），使用者仍視為已登入。
    let logged_in = source.logged_in() || !credentials.is_empty();
    StatusSummary {
        logged_in,
        active_provider: provider.to_string(),
        method: source.method().as_str().to_string(),
        source: source.source_str(),
        credentials: credentials.iter().map(Credential::view).collect(),
    }
}

/// `auth status` 輸出摘要（JSON 序列化；文字輸出由 `run` 格式化）。
#[derive(Serialize)]
pub(crate) struct StatusSummary {
    #[serde(rename = "loggedIn")]
    pub(crate) logged_in: bool,
    #[serde(rename = "activeProvider")]
    pub(crate) active_provider: String,
    pub(crate) method: String,
    pub(crate) source: String,
    pub(crate) credentials: Vec<CredentialView>,
}
