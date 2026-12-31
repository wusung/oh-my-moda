//! `ommd autocompact [VALUE]` — 顯示／設定自動壓縮視窗（REQ-094）。
//!
//! 無參數：顯示目前視窗（百分比與 token 數），不變更設定。
//! `<value>`：驗證後寫入 settings `autoCompactWindow`，於下一次 compaction 生效。
//!
//! 值格式：token 數（`100000`、`500k`）或百分比（`50%`，百分號必填）；
//! `0` 關閉自動壓縮（之後可用 `/autocompact` 重新開啟）；`auto` 還原預設（整個上下文窗口，REQ-310 FR-310-07）。
//!
//! 生效順序：即時指令＞啟動 flag＞環境變數 `CLAUDE_CODE_AUTOCOMPACT_WINDOW` ＞
//! settings `autoCompactWindow` ＞ 預設（整個窗口）。本子命令即為「即時指令」層。

use crate::*;
use oh_my_moda_agent::Agent;
use oh_my_moda_config::permission_rules::writable_settings_path;
use oh_my_moda_config::settings::statusline::read_settings_object;
use serde_json::{Map, Value};
use std::fs;
use std::fmt::Write;
use std::path::Path;
use std::sync::Arc;

/// 參考模型上下文視窗（tokens），僅用於百分比與 token 數的換算顯示；
/// 實際保留數以當前模型視窗為準（REQ-094 舉例 200K 視窗）。
const REFERENCE_WINDOW_TOKENS: u64 = 200_000;

/// 解析後的自動壓縮視窗。
#[derive(Debug, Clone, PartialEq, Eq)]
enum Window {
    Disabled,   // 0：關閉自動壓縮
    Default,    // auto：還原預設（整個窗口）
    Percent(u64),
    Tokens(u64),
}

/// `ommd autocompact [VALUE]` 進入點。`None`＝僅顯示目前值，不變更。
pub(crate) fn run(value: Option<String>) {
    if value.is_some() {
        crate::setup::restricted_mode::exit_if_write_refused("autocompact");
    }
    match run_with_path(&writable_settings_path(), value.as_deref()) {
        Ok(text) => print!("{text}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}

/// 以指定 settings 路徑執行（供測試使用；`value` 為 `None` 時僅顯示）。
/// 回傳要印給使用者的文字，由呼叫端決定輸出去處。
pub(crate) fn run_with_path(path: &Path, value: Option<&str>) -> Result<String, String> {
    match value {
        None => show_window(path),
        Some(v) => set_window(path, v),
    }
}

/// `/autocompact` 斜線命令：在互動回合中顯示／設定視窗，並立即對 live agent 生效。
/// 回傳 `true` 表示主迴圈應繼續（錯誤僅印出，不中斷會話）。
pub fn handle(input: &str, agent: &Arc<std::sync::Mutex<Agent>>) -> bool {
    let value = match input {
        "/autocompact" => None,
        rest if rest.starts_with("/autocompact ") => {
            let v = rest["/autocompact ".len()..].trim();
            if v.is_empty() {
                None
            } else {
                Some(v.to_string())
            }
        }
        _ => None,
    };
    let path = writable_settings_path();
    let session_only = value.is_some() && oh_my_moda_config::restricted::active();
    match run_with_path(&path, value.as_deref().filter(|_| !session_only)) {
        Ok(text) => print!("{text}"),
        Err(e) => {
            eprintln!("{e}");
            return true;
        }
    }
    if session_only {
        println!("{}；新的設定只在本次會話生效。", oh_my_moda_config::restricted::WRITE_REFUSED);
    }
    // 即時生效：覆寫 live agent 的 settings.context.autocompact，使本會話下一次
    // compaction 即採用新視窗（優先序：/autocompact ＞ flag ＞ env ＞ settings ＞ 預設）。
    if let Some(v) = value.as_deref() {
        let canonical = match parse_window(v) {
            Ok(Window::Disabled) => "0".to_string(),
            Ok(Window::Default) => "auto".to_string(),
            Ok(Window::Percent(p)) => format!("{p}%"),
            Ok(Window::Tokens(n)) => n.to_string(),
            Err(_) => return true, // run_with_path 已回報錯誤，此處不可達
        };
        let mut guard = agent.lock().expect("agent lock poisoned");
        let mut settings = (*guard.settings).clone();
        settings.context.autocompact = canonical;
        guard.settings = Arc::new(settings);
    }
    true
}

/// 顯示目前視窗（環境變數 > settings > 預設），不變更設定。
/// 回傳要印給使用者的文字，由呼叫端決定輸出去處。
fn show_window(path: &Path) -> Result<String, String> {
    let (window, source) = effective_window(path)?;
    let mut out = String::new();
    match window {
        Window::Disabled => {
            writeln!(
                out,
                "自動壓縮視窗：0（已關閉；上下文塞滿後不會自動壓縮，請以 /autocompact 重新開啟，或以 /clear 開啟新對話；/clear 不保留對話內容）。"
            )
            .unwrap();
        }
        Window::Default => {
            writeln!(out, "/autocompact — 自動壓縮視窗：auto（整個上下文窗口；{source}）。").unwrap();
        }
        Window::Percent(p) => {
            writeln!(
                out,
                "/autocompact — 自動壓縮視窗：{p}%（約 {} tokens，200K 視窗；{source}）。",
                REFERENCE_WINDOW_TOKENS * p / 100
            )
            .unwrap();
        }
        Window::Tokens(t) => {
            let pct = if REFERENCE_WINDOW_TOKENS > 0 {
                t * 100 / REFERENCE_WINDOW_TOKENS
            } else {
                0
            };
            writeln!(
                out,
                "/autocompact — 自動壓縮視窗：{t} tokens（約 {pct}%，200K 視窗；{source}）。"
            )
            .unwrap();
        }
    }
    Ok(out)
}

/// 下次 compaction 的生效視窗：環境變數 > settings > 預設。
fn effective_window(path: &Path) -> Result<(Window, &'static str), String> {
    if let Ok(v) = std::env::var("CLAUDE_CODE_AUTOCOMPACT_WINDOW") {
        if !v.is_empty() {
            return Ok((parse_window(&v)?, "環境變數 CLAUDE_CODE_AUTOCOMPACT_WINDOW"));
        }
    }
    let root = read_settings_object(path)?;
    // 設定鍵 `autoCompactWindow` 於頂層（REQ-094 FR-094-02）；舊鍵 `context.autoCompactWindow`
    // 保留相容，讓舊版寫入的設定檔仍可生效。
    if let Some(v) = root.get("autoCompactWindow").and_then(Value::as_str) {
        if !v.is_empty() {
            return Ok((parse_window(v)?, "settings autoCompactWindow"));
        }
    }
    if let Some(context) = root.get("context").and_then(Value::as_object) {
        if let Some(v) = context.get("autoCompactWindow").and_then(Value::as_str) {
            if !v.is_empty() {
                return Ok((parse_window(v)?, "settings autoCompactWindow"));
            }
        }
    }
    Ok((Window::Default, "預設（整個窗口）"))
}

/// 設定視窗並寫回 settings 檔（即時指令：寫入即對下一次 compaction 生效，
/// 不中斷進行中的回合）。
fn set_window(path: &Path, value: &str) -> Result<String, String> {
    let window = parse_window(value)?;
    let mut root = read_settings_object(path)?;
    let mut out = String::new();
    match window {
        Window::Default => {
            root.remove("autoCompactWindow");
            writeln!(
                out,
                "自動壓縮視窗：已還原預設（整個上下文窗口；已移除 autoCompactWindow，新 session 以預設值生效）。"
            )
            .unwrap();
        }
        Window::Disabled => {
            root
                .insert("autoCompactWindow".to_string(), Value::String("0".to_string()));
            writeln!(
                out,
                "自動壓縮視窗：0（已關閉；上下文塞滿後不會自動壓縮，請以 /autocompact 重新開啟，或以 /clear 開啟新對話；/clear 不保留對話內容）。"
            )
            .unwrap();
        }
        Window::Percent(p) => {
            root
                .insert("autoCompactWindow".to_string(), Value::String(format!("{p}%")));
            writeln!(
                out,
                "自動壓縮視窗：{p}%（約 {} tokens，200K 視窗；已寫入 settings，下一次 compaction 生效）。",
                REFERENCE_WINDOW_TOKENS * p / 100
            )
            .unwrap();
        }
        Window::Tokens(t) => {
            root
                .insert("autoCompactWindow".to_string(), Value::String(t.to_string()));
            let pct = if REFERENCE_WINDOW_TOKENS > 0 {
                t * 100 / REFERENCE_WINDOW_TOKENS
            } else {
                0
            };
            writeln!(
                out,
                "自動壓縮視窗：{t} tokens（約 {pct}%，200K 視窗；已寫入 settings，下一次 compaction 生效）。"
            )
            .unwrap();
        }
    }
    write_settings_object(path, &root)?;
    Ok(out)
}

/// 寫回 settings 檔（保留其他鍵，建立缺失的母目錄）。
fn write_settings_object(path: &Path, root: &Map<String, Value>) -> Result<(), String> {
    oh_my_moda_config::restricted::check_write()?;
    let content = serde_json::to_string_pretty(&Value::Object(root.clone()))
        .map_err(|e| format!("無法序列化 settings：{e}"))?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("無法建立目錄 {}：{e}", parent.display()))?;
        }
    }
    fs::write(path, content).map_err(|e| format!("無法寫入 {}：{e}", path.display()))?;
    Ok(())
}

/// 解析 autocompact 值。非法值回傳錯誤，不變更既有設定。
fn parse_window(value: &str) -> Result<Window, String> {
    let v = value.trim();
    if v.is_empty() || v.starts_with('+') {
        return Err(format!(
            "不合法的 autocompact 值 '{value}'：請使用 token 數（如 100000、500k）或百分比（如 50%、百分號必填），或 0／auto"
        ));
    }
    if v.eq_ignore_ascii_case("auto") {
        return Ok(Window::Default);
    }
    if v == "0" {
        return Ok(Window::Disabled);
    }
    if let Some(rest) = v.strip_suffix('%') {
        let rest = rest.trim();
        if rest.is_empty() {
            return Err(format!(
                "不合法的 autocompact 值 '{value}'：百分比前須接數字（如 50%、百分號必填）"
            ));
        }
        let n: u64 = rest
            .parse()
            .map_err(|_| {
                format!(
                    "不合法的 autocompact 值 '{value}'：百分比須為整數（如 50%）"
                )
            })?;
        if n > 100 {
            return Err(format!(
                "不合法的 autocompact 值 '{value}'：百分比必須在 0～100 之間"
            ));
        }
        if n == 0 {
            return Ok(Window::Disabled);
        }
        return Ok(Window::Percent(n));
    }
    if let Some(rest) = v.strip_suffix('k').or_else(|| v.strip_suffix('K')) {
        let rest = rest.trim();
        if rest.is_empty() {
            return Err(format!(
                "不合法的 autocompact 值 '{value}'：k 後綴前須接數字（如 500k）"
            ));
        }
        let n: u64 = rest
            .parse()
            .map_err(|_| {
                format!(
                    "不合法的 autocompact 值 '{value}'：token 數須為整數（如 100000、500k）"
                )
            })?;
        return Ok(Window::Tokens(n.saturating_mul(1000)));
    }
    let n: u64 = v
        .parse()
        .map_err(|_| {
            format!(
                "不合法的 autocompact 值 '{value}'：請使用 token 數（如 100000、500k）或百分比（如 50%、百分號必填），或 0／auto"
            )
        })?;
    Ok(Window::Tokens(n))
}

#[cfg(test)]
mod tests;
