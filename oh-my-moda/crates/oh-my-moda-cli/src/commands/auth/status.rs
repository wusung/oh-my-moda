use crate::*;
use super::chatgpt;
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

    // ChatGPT 帳號不發網路請求；讀取失敗時在 stderr 印警告，其他內容照印。
    let chatgpt_accounts = chatgpt::accounts();

    let summary = build_status_report(settings, &credentials, &provider, config_path, chatgpt_accounts);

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
        if !summary.chatgpt_accounts.is_empty() {
            println!("ChatGPT accounts:");
            for v in &summary.chatgpt_accounts {
                let active = if v.active { " (active)" } else { "" };
                let signed_in = if v.signed_in { "" } else { " (signed out)" };
                println!("  - {}{}{}", v.account.as_deref().unwrap_or("null"), active, signed_in);
            }
        }
    } else {
        println!("{}", serde_json::to_string(&summary).expect("serialize status"));
    }
}

/// 組裝 `auth status` 的可測試摘要：不發網路請求、不洩漏密鑰值。
/// 權威來源依 FR-221-08 優先順序：設定檔（providers.<id>.apiKey／model.api_key）> 憑證庫 OAuth/裝置碼 > 憑證庫 API key > 環境變數 > none。
pub(crate) fn build_status_report(
    settings: &Settings,
    credentials: &[Credential],
    provider: &str,
    config_path: Option<&Path>,
    chatgpt_accounts: Vec<ChatGPTAccountView>,
) -> StatusSummary {
    // 與模型請求路徑共用同一個解析器（FR-221-08），source 即實際送出金鑰的來源。
    let source = auth::resolve_auth_source(settings, credentials, provider, config_path);
    let logged_in = source.logged_in();
    StatusSummary {
        logged_in,
        active_provider: provider.to_string(),
        method: source.method().as_str().to_string(),
        source: source.source_str(),
        credentials: credentials.iter().map(Credential::view).collect(),
        chatgpt_accounts: if chatgpt_accounts.is_empty() { None } else { Some(chatgpt_accounts) },
    }
}

/// ChatGPT 帳號在 `auth status` 中的檢視（JSON 欄位：account／active／signedIn）。
#[derive(Serialize)]
pub(crate) struct ChatGPTAccountView {
    pub(crate) account: Option<String>,
    #[serde(rename = "active")]
    pub(crate) active: bool,
    #[serde(rename = "signedIn")]
    pub(crate) signed_in: bool,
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
    #[serde(rename = "chatgptAccounts", skip_serializing_if = "Option::is_none")]
    pub(crate) chatgpt_accounts: Option<Vec<ChatGPTAccountView>>,
}
