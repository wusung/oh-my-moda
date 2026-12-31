//! 互動模式的 `/status`（REQ-097，第 1 段）：顯示版本、模型、帳號與連線狀態。
//!
//! 第 2 段（另開單）：回應進行中立即執行、背景會話的 `Session kind`。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::auth::{self, AuthManager};
use oh_my_moda_agent::model_access::{self, Route};
use oh_my_moda_agent::terminal_text::strip_terminal_controls;
use oh_my_moda_config::settings::Settings;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::timeout;
use uuid::Uuid;

/// `/status` 的全部欄位。`connection` 為最後填入：連線檢查在其他列印出來之後
/// 再進行，避免畫面停住沒有反應。
pub(super) struct Status {
    pub version: String,
    pub session_name: Option<String>,
    pub session_id: String,
    pub directory: String,
    pub session_kind: String,
    pub model: String,
    pub provider: String,
    pub account: String,
    pub connection: String,
}

/// `/status` 處理：`input` 為 `/status`（後面可有參數，忽略）時處理並回 `true`。
///
/// 先取出資料並放開 agent 鎖（持鎖時不跨 `await`），印出除連線以外的列並 flush，
/// 最後再檢查連線並印出 `Connection` 列。
pub(super) async fn command(
    input: &str,
    session: Option<Uuid>,
    current_name: Option<&str>,
    agent: &Arc<Mutex<Agent>>,
) -> bool {
    if input.split_whitespace().next() != Some("/status") {
        return false;
    }
    let status = collect(current_name, session, agent);
    let (settings, model) = {
        let a = agent.lock().unwrap_or_else(|e| e.into_inner());
        (Arc::clone(&a.settings), status.model.clone())
    };
    // 除了 Connection 以外的列先印出並 flush。
    let lines = render(&status);
    for line in &lines[..lines.len() - 1] {
        println!("{line}");
    }
    let _ = std::io::stdout().flush();
    // 連線檢查最後，不阻塞其他列顯示。
    let connection = check_connection(&settings, &model).await;
    println!("Connection:    {connection}");
    let _ = std::io::stdout().flush();
    true
}

/// 收集除連線以外的所有欄位。持有 agent 鎖時不跨 `await`。
fn collect(
    current_name: Option<&str>,
    session: Option<Uuid>,
    agent: &Arc<Mutex<Agent>>,
) -> Status {
    let (model, settings) = {
        let a = agent.lock().unwrap_or_else(|e| e.into_inner());
        (a.model.model_name(), Arc::clone(&a.settings))
    };
    let model = model.unwrap_or_else(|| "not set".to_string());
    let directory = std::env::current_dir()
        .map(|d| d.display().to_string())
        .unwrap_or_else(|_| ".".to_string());
    let session_id = match session {
        Some(id) => id.to_string(),
        None => "not saved".to_string(),
    };
    let (provider, account) = provider_and_account(&settings, &model);
    Status {
        version: crate::ommd_version().to_string(),
        session_name: current_name.map(String::from),
        session_id,
        directory,
        session_kind: "interactive".to_string(),
        model,
        provider,
        account,
        connection: String::new(),
    }
}

/// 根據供應商判斷 `Provider` 與 `Account` 欄位。
fn provider_and_account(settings: &Settings, model: &str) -> (String, String) {
    match model_access::route(settings, model) {
        Ok(Route::Moda(_)) => (
            format!("moda ({})", settings.endpoint().display_host()),
            account_for_moda(settings),
        ),
        Ok(Route::Custom(target)) => {
            let account = match settings.provider_key(&target.provider) {
                Ok(Some(_)) => "key configured".to_string(),
                _ => "no key".to_string(),
            };
            (target.provider.clone(), account)
        }
        Ok(Route::Unavailable(u)) => (u.provider.clone(), "not logged in".to_string()),
        Err(e) => (format!("moda (error: {e})"), "not logged in".to_string()),
    }
}

/// `moda` 供應商的 `Account` 欄位：授權來源，無憑證則 `not logged in`。
fn account_for_moda(settings: &Settings) -> String {
    let provider = auth::active_provider(settings);
    let credentials = AuthManager::new()
        .ok()
        .and_then(|m| m.list().ok())
        .unwrap_or_default();
    let source = auth::resolve_auth_source(settings, &credentials, &provider, None);
    if source.logged_in() {
        source.source_str()
    } else {
        "not logged in".to_string()
    }
}

/// 排版：依序回傳各列（不含換行），`Connection` 為最後一列。
/// 所有顯示文字皆經 `strip_terminal_controls` 過濾終端控制字元。
pub(super) fn render(status: &Status) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("Version:       {}", strip_terminal_controls(&status.version)));
    if let Some(name) = &status.session_name {
        lines.push(format!("Session name:  {}", strip_terminal_controls(name)));
    }
    lines.push(format!("Session ID:    {}", strip_terminal_controls(&status.session_id)));
    lines.push(format!("Directory:     {}", strip_terminal_controls(&status.directory)));
    lines.push(format!("Session kind:  {}", strip_terminal_controls(&status.session_kind)));
    lines.push(format!("Model:         {}", strip_terminal_controls(&status.model)));
    lines.push(format!("Provider:      {}", strip_terminal_controls(&status.provider)));
    lines.push(format!("Account:       {}", strip_terminal_controls(&status.account)));
    lines.push(format!("Connection:    {}", strip_terminal_controls(&status.connection)));
    lines
}

/// 連線檢查：查詢目前模型端點的模型清單，外包 5 秒逾時。每次都重新檢查，不使用快取。
async fn check_connection(settings: &Settings, model: &str) -> String {
    let route = match model_access::route(settings, model) {
        Ok(Route::Unavailable(u)) => return failed(&u.reason),
        Ok(route) => route,
        Err(e) => return failed(&e.to_string()),
    };
    let probe = async {
        match route {
            Route::Custom(target) => model_access::models(settings, &target.provider).await.1,
            Route::Moda(name) => model_access::anthropic(settings, name).list_models().await.err().map(|e| e.to_string()),
            Route::Unavailable(u) => Some(u.reason),
        }
    };
    match timeout(Duration::from_secs(5), probe).await {
        Ok(None) => "OK".to_string(),
        Ok(Some(error)) => failed(&error),
        Err(_) => "unknown (no response within 5s)".to_string(),
    }
}

/// 錯誤訊息只取第一行，最多 200 字元。
fn failed(error: &str) -> String {
    let line: String = error.lines().next().unwrap_or_default().trim_end().chars().take(200).collect();
    format!("failed ({})", strip_terminal_controls(&line))
}

#[cfg(test)]
mod tests;
