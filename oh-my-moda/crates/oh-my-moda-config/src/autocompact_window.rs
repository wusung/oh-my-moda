//! REQ-094：自動壓縮視窗（auto-compact window）值的解析、優先序與 settings 讀寫。
//!
//! 值格式（`/autocompact`、`--autocompact`、`CLAUDE_CODE_AUTOCOMPACT_WINDOW`、
//! settings `autoCompactWindow` 一致，FR-094-05）：
//! - token 數：`100000`，或 k 後綴 `500k`
//! - 上下文百分比：`50%`（百分號必填，1～100）
//! - `0`（或 `0%`）：關閉自動壓縮
//! - `auto`：還原預設（整個上下文窗口，REQ-310 FR-310-07）
//! - 相容舊格式：`tokens:<N>`、`disabled`
//!
//! 優先序（FR-094-02）：`/autocompact`（即時，直接改 live agent）＞ `--autocompact`
//! ＞ 環境變數 ＞ settings `autoCompactWindow` ＞ 舊鍵 `context.autocompact` ＞ 預設 50%。

use serde_json::Value;
use std::path::{Path, PathBuf};

/// 環境變數名稱（FR-094-02）。
pub const ENV_VAR: &str = "CLAUDE_CODE_AUTOCOMPACT_WINDOW";
/// settings 鍵名（FR-094-02）。
pub const SETTINGS_KEY: &str = "autoCompactWindow";
/// 尚無模型專屬上下文窗口資訊時採用的窗口大小（與 `/context` 一致）。
pub const ASSUMED_CONTEXT_WINDOW: u64 = 128_000;

/// 解析後的自動壓縮視窗。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutocompactWindow {
    /// `auto`（預設）：整個上下文窗口（FR-310-07）。
    Auto,
    /// `0`：關閉自動壓縮。
    Off,
    /// 佔上下文窗口的百分比（1～100）。
    Percent(u8),
    /// 絕對 token 數（> 0）。
    Tokens(u64),
}

impl Default for AutocompactWindow {
    fn default() -> Self {
        AutocompactWindow::Auto
    }
}

impl AutocompactWindow {
    /// 標準字串形式（寫回 settings 與顯示用）：`50%`、`100000`、`0`。
    pub fn canonical(&self) -> String {
        match self {
            AutocompactWindow::Auto => "auto".to_string(),
            AutocompactWindow::Off => "0".to_string(),
            AutocompactWindow::Percent(p) => format!("{p}%"),
            AutocompactWindow::Tokens(n) => n.to_string(),
        }
    }

    /// 依上下文窗口換算為保留 token 數（FR-094-03）；`Off` 回傳 `None`。
    /// 百分比依窗口換算；token 數超過窗口時保留整個窗口。
    pub fn effective_tokens(&self, context_window: u64) -> Option<u64> {
        match self {
            AutocompactWindow::Auto => Some(context_window),
            AutocompactWindow::Off => None,
            AutocompactWindow::Percent(p) => Some(context_window * u64::from(*p) / 100),
            AutocompactWindow::Tokens(n) => Some((*n).min(context_window)),
        }
    }

    /// 佔上下文窗口的百分比（顯示用，四捨五入，上限 100）。
    pub fn percent_of(&self, context_window: u64) -> u64 {
        match self.effective_tokens(context_window) {
            None => 0,
            Some(_) if context_window == 0 => 0,
            Some(t) => ((t * 100 + context_window / 2) / context_window).min(100),
        }
    }
}

/// 解析視窗值；非法值（`abc`、`101%`、負數、空字串）回傳錯誤訊息（NFR-094-02）。
pub fn parse_window(raw: &str) -> Result<AutocompactWindow, String> {
    let v = raw.trim();
    let lower = v.to_ascii_lowercase();
    let invalid = || {
        format!(
            "無效的 auto-compact 視窗值：`{raw}`（接受 token 數如 `100000`／`500k`、百分比如 `50%`、`0` 關閉、`auto` 還原預設）"
        )
    };
    if lower.is_empty() {
        return Err(invalid());
    }
    if lower == "auto" {
        return Ok(AutocompactWindow::Auto);
    }
    if lower == "disabled" {
        return Ok(AutocompactWindow::Off);
    }
    if let Some(pct) = lower.strip_suffix('%') {
        return match pct.trim().parse::<u8>() {
            Ok(0) => Ok(AutocompactWindow::Off),
            Ok(p) if p <= 100 => Ok(AutocompactWindow::Percent(p)),
            _ => Err(invalid()),
        };
    }
    let digits = lower.strip_prefix("tokens:").map(str::trim).unwrap_or(&lower);
    let (digits, mult) = match digits.strip_suffix('k') {
        Some(d) => (d.trim(), 1_000u64),
        None => (digits, 1u64),
    };
    match digits.parse::<u64>().ok().and_then(|n| n.checked_mul(mult)) {
        Some(0) => Ok(AutocompactWindow::Off),
        Some(n) => Ok(AutocompactWindow::Tokens(n)),
        None => Err(invalid()),
    }
}

/// 依優先序決定啟動時的視窗：flag ＞ 環境變數 ＞ settings ＞ 舊鍵 ＞ 預設。
/// 非法值略過並回傳警告，改用下一層（NFR-094-02：不因非法值改變設定）。
pub fn resolve(
    flag: Option<&str>,
    env: Option<&str>,
    settings_value: Option<&str>,
    legacy: Option<&str>,
) -> (AutocompactWindow, Vec<String>) {
    let mut warnings = Vec::new();
    let layers = [
        ("--autocompact", flag),
        (ENV_VAR, env),
        (SETTINGS_KEY, settings_value),
        ("context.autocompact", legacy),
    ];
    for (label, value) in layers {
        let Some(value) = value.filter(|v| !v.trim().is_empty()) else {
            continue;
        };
        match parse_window(value) {
            Ok(w) => return (w, warnings),
            Err(e) => warnings.push(format!("warning: {label}：{e}；已略過")),
        }
    }
    (AutocompactWindow::default(), warnings)
}

/// 讀取 `autoCompactWindow` 的設定檔候選（依優先序：自訂 → 專案 local → 專案 → 使用者）。
pub fn settings_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(f) = crate::env::lookup_env("OMMD_SETTINGS_FILE") {
        out.push(PathBuf::from(f));
    }
    if crate::restricted::active() {
        return out; // REQ-050 FR-050-06
    }
    for f in [".claude/settings.local.json", ".claude/settings.json", "ommd.json"] {
        out.push(PathBuf::from(f));
    }
    if let Some(home) = dirs::home_dir() {
        out.push(home.join(".ommd").join("settings.json"));
        out.push(home.join(".claude").join("settings.json"));
    }
    out
}

/// 預設寫回位置：`OMMD_SETTINGS_FILE`，否則使用者層 `~/.ommd/settings.json`。
pub fn default_write_path() -> PathBuf {
    if let Some(f) = crate::env::lookup_env("OMMD_SETTINGS_FILE") {
        return PathBuf::from(f);
    }
    match dirs::home_dir() {
        Some(home) => home.join(".ommd").join("settings.json"),
        None => PathBuf::from(".claude/settings.json"),
    }
}

/// 自候選檔中找出第一個設定 `autoCompactWindow` 的 JSON 檔，回傳（值, 檔案）。
/// 設定鍵為頂層 `autoCompactWindow`（REQ-094 FR-094-02）；舊鍵 `context.autoCompactWindow`
/// 作為相容 fallback，讓舊版寫入的設定檔仍可生效。
pub fn read_settings_value(candidates: &[PathBuf]) -> Option<(String, PathBuf)> {
    fn str_or_number(v: &Value) -> Option<String> {
        match v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        }
    }
    candidates.iter().find_map(|path| {
        let text = crate::link_registry::read_to_string(path).ok()?;
        let json: serde_json::Value = serde_json::from_str(&text).ok()?;
        let value = match json.get(SETTINGS_KEY) {
            Some(v) => str_or_number(v),
            None => json
                .get("context")
                .and_then(Value::as_object)
                .and_then(|c| c.get(SETTINGS_KEY).and_then(str_or_number)),
        }?;
        Some((value, path.clone()))
    })
}

/// 頂層開關 `autoCompactEnabled`（REQ-310 FR-310-10）：層級規則與 `autoCompactWindow` 相同，
/// 第一個設定此鍵的候選檔生效；值不是布林時視為未設定。
pub fn read_auto_compact_enabled(candidates: &[PathBuf]) -> Option<bool> {
    candidates.iter().find_map(|path| {
        let text = crate::link_registry::read_to_string(path).ok()?;
        let json: serde_json::Value = serde_json::from_str(&text).ok()?;
        json.get("autoCompactEnabled")?.as_bool()
    })
}

/// 把視窗寫回 settings（FR-094-06）：保留檔內其他鍵，只改 `autoCompactWindow`。
pub fn persist_window(path: &Path, window: AutocompactWindow) -> anyhow::Result<()> {
    crate::restricted::check_write().map_err(anyhow::Error::msg)?;
    let is_yaml = matches!(path.extension().and_then(|e| e.to_str()), Some("yaml" | "yml"));
    if is_yaml {
        anyhow::bail!("不支援寫回 YAML 設定檔：{}", path.display());
    }
    let mut json = match crate::link_registry::read_to_string(path) {
        Ok(text) if !text.trim().is_empty() => serde_json::from_str::<serde_json::Value>(&text)
            .map_err(|e| anyhow::anyhow!("設定檔不是合法 JSON，未寫入：{}：{e}", path.display()))?,
        _ => serde_json::json!({}),
    };
    let Some(obj) = json.as_object_mut() else {
        anyhow::bail!("設定檔頂層不是 JSON 物件，未寫入：{}", path.display());
    };
    obj.insert(SETTINGS_KEY.to_string(), serde_json::Value::String(window.canonical()));
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(&json)? + "\n")?;
    Ok(())
}

/// 啟動時解析（供 CLI `load_settings` 呼叫）：回傳要寫入 `settings.context.autocompact`
/// 的標準字串與警告。屬一般設定，safe mode 照常套用（REQ-051 FR-051-07）。
pub fn resolve_startup(flag: Option<&str>, legacy: &str) -> (String, Vec<String>) {
    let env = std::env::var(ENV_VAR).ok();
    let from_settings = read_settings_value(&settings_candidates()).map(|(v, _)| v);
    let (window, warnings) = resolve(flag, env.as_deref(), from_settings.as_deref(), Some(legacy));
    (window.canonical(), warnings)
}

#[cfg(test)]
mod tests;
