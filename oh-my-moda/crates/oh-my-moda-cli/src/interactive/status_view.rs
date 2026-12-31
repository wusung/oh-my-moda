//! 互動模式的 `/status`（REQ-097，第 1 段）：顯示版本、模型、帳號與連線狀態。
//!
//! 第 2 段（本檔）：回應進行中立即執行，不排隊、不中斷回合。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::auth::{self, AuthManager};
use oh_my_moda_agent::model_access::{self, Route};
use oh_my_moda_agent::terminal_text::strip_terminal_controls;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::terminal_output;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::timeout;
use uuid::Uuid;

use super::bottom_bar;
use oh_my_moda_cli::input_queue::instant::{self, Installed};

/// 會話名稱：由 `goal_command::repl_bottom_prompt` 在每次顯示提示框時更新。
/// 快照從這裡取名稱，避免回合進行中取 agent 鎖。
static NAME: Mutex<Option<String>> = Mutex::new(None);

pub(super) fn set_name(name: Option<&str>) {
    *NAME.lock().unwrap_or_else(|e| e.into_inner()) = name.map(String::from);
}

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

/// 回應進行中立即顯示用的快照：回合開始時取好，不再取 agent 鎖。
#[derive(Clone)]
pub(super) struct Snapshot {
    pub model: Option<String>,
    pub settings: Arc<Settings>,
    pub session: Option<Uuid>,
    pub name: Option<String>,
}

/// `/status` 處理：`input` 為 `/status`（後面可有參數，忽略）時處理並回 `true`。
///
/// 閒置時：取快照並描述為 Status，先印非 Connection 列並 flush，最後檢查連線並印 Connection。
/// 回合進行中：由 `during_turn` 登記的 handler 以 `terminal_output::print` 立即顯示。
pub(super) async fn command(
    input: &str,
    session: Option<Uuid>,
    current_name: Option<&str>,
    agent: &Arc<Mutex<Agent>>,
) -> bool {
    if input.split_whitespace().next() != Some("/status") {
        return false;
    }
    let mut snapshot = {
        let a = agent.lock().unwrap_or_else(|e| e.into_inner());
        snapshot_inner(session, &a)
    };
    // 逐行輸出模式不會呼叫 `set_name`，閒置時以傳入的名稱為準。
    snapshot.name = current_name.map(String::from);
    let status = describe(&snapshot);
    let (settings, model) = (Arc::clone(&snapshot.settings), status.model.clone());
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

/// 收集除連線以外的所有欄位，組成快照。持有 agent 鎖時不跨 `await`。
fn snapshot_inner(session: Option<Uuid>, agent: &Agent) -> Snapshot {
    let model = agent.model.model_name().filter(|m| !m.trim().is_empty()).unwrap_or_else(|| "not set".to_string());
    let settings = Arc::clone(&agent.settings);
    Snapshot {
        model: Some(model),
        settings,
        session,
        name: NAME.lock().unwrap_or_else(|e| e.into_inner()).clone(),
    }
}

/// 依快照產出 `Status`（閒置路徑與 `show` 共用，輸出不變）。
fn describe(snapshot: &Snapshot) -> Status {
    let model = snapshot.model.as_deref().unwrap_or("not set").to_string();
    let directory = std::env::current_dir()
        .map(|d| d.display().to_string())
        .unwrap_or_else(|_| ".".to_string());
    let session_id = match snapshot.session {
        Some(id) => id.to_string(),
        None => "not saved".to_string(),
    };
    let (provider, account) = provider_and_account(&snapshot.settings, &model);
    Status {
        version: oh_my_moda_cli::welcome::version_line(crate::ommd_version()),
        session_name: snapshot.name.clone(),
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

/// 回應進行中立即執行：登記 handler，在 `Installed` 存活期間（回合結束）才恢復排隊。
/// 不取 `agent` 的鎖；資料在回合開始時已以快照取好。
pub(super) fn during_turn(agent: &Agent, session: Option<Uuid>) -> Installed {
    let snapshot = Arc::new(snapshot_inner(session, agent));
    let handle = tokio::runtime::Handle::current();
    instant::during_turn(move || {
        handle.spawn(show((*snapshot).clone()));
    })
}

/// 立即顯示快照：命令與各列在同一次 `terminal_output::print` 內，再分次印 `Connection`。
async fn show(snapshot: Snapshot) {
    terminal_output::print(|| {
        bottom_bar::echo_queued(&["/status"]);
        let status = describe(&snapshot);
        let lines = render(&status);
        for line in &lines[..lines.len() - 1] {
            println!("{line}");
        }
        let _ = std::io::stdout().flush();
    });
    let connection = check_connection(&snapshot.settings, &snapshot.model.as_deref().unwrap_or("not set")).await;
    terminal_output::print(|| {
        println!("Connection:    {connection}");
        let _ = std::io::stdout().flush();
    });
}

#[cfg(test)]
mod tests;
