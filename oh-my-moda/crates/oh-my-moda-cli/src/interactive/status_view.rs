//! 互動模式的 `/status`（REQ-097，第 1 段）：顯示版本、模型、帳號與連線狀態。
//!
//! 第 2 段（另開單）：回應進行中立即執行、背景會話的 `Session kind`。

use oh_my_moda_agent::auth::{self, AuthManager};
use oh_my_moda_agent::model_access::{self, Route};
use oh_my_moda_agent::terminal_text::for_stdout;
use oh_my_moda_config::settings::Settings;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::timeout;
use uuid::Uuid;

/// `/status` 的全部欄位。`connection` 為最後填入：連線檢查在其他列印出來之後
//! 再進行，避免畫面停住沒有反應。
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
    current_name: Option<&str>,
    session: Option<Uuid>,
    agent: &Arc<Mutex<Agent>>,
) -> bool {
    if !input.starts_with("/status") {
        return false;
    }
    let mut status = collect(current_name, session, agent);
    let (settings, model) = {
        let a = agent.lock().unwrap_or_else(|e| e.into_inner());
        (Arc::clone(&a.settings), status.model.clone())
    };
    // 除了 Connection 以外的列先印出並 flush。
    let lines = render(&status);
    let (head, _) = lines.split_last().expect("render 至少有一列");
    print!("{}", head.join("\n"));
    println!();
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
/// 所有顯示文字皆經 `for_stdout` 過濾終端控制字元。
pub(super) fn render(status: &Status) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("Version:       {}", for_stdout(&status.version)));
    if let Some(name) = &status.session_name {
        lines.push(format!("Session name:  {}", for_stdout(name)));
    }
    lines.push(format!("Session ID:    {}", for_stdout(&status.session_id)));
    lines.push(format!("Directory:     {}", for_stdout(&status.directory)));
    lines.push(format!("Session kind:  {}", for_stdout(&status.session_kind)));
    lines.push(format!("Model:         {}", for_stdout(&status.model)));
    lines.push(format!("Provider:      {}", for_stdout(&status.provider)));
    lines.push(format!("Account:       {}", for_stdout(&status.account)));
    lines.push(format!("Connection:    {}", for_stdout(&status.connection)));
    lines
}

/// 連線檢查：查詢目前模型端點的模型清單，外包 5 秒逾時。每次都重新檢查，不使用快取。
async fn check_connection(settings: &Settings, model: &str) -> String {
    match model_access::route(settings, model) {
        Ok(Route::Unavailable(u)) => return format!("failed ({})", u.reason),
        Ok(Route::Moda(name)) => {
            let probe = model_access::anthropic(settings, name);
            match timeout(Duration::from_secs(5), probe.list_models()).await {
                Ok(Ok(_)) => "OK".to_string(),
                Ok(Err(e)) => format!("failed ({})", first_line(&e.to_string())),
                Err(_) => "unknown (no response within 5s)".to_string(),
            }
        }
        Ok(Route::Custom(target)) => match model_access::models(settings, &target.provider).await {
            (_list, Some(reason)) => format!("failed ({reason})"),
            (_list, None) => "OK".to_string(),
        },
        Err(e) => format!("failed ({e})"),
    }
}

/// 錯誤訊息的第一行，最多 200 字元。
fn first_line(s: &str) -> String {
    let line = s.lines().next().unwrap_or(s).trim_end();
    if line.chars().count() > 200 {
        line.chars().take(200).collect()
    } else {
        line.to_string()
    }
}

#[cfg(test)]
mod tests;
