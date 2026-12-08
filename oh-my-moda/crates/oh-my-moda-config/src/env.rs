//! REQ-184：ommd 環境變數解析與舊名（`OMD_*`／`ANTHROPIC_*`）後備。
//!
//! 規則（FR-184-06／NFR-184-01）：
//! - 新名（`OMMD_*`）永遠優先；新舊同設時以新名為準。
//! - 舊名僅作後備；命中時於 stderr 印出**一次**棄用警告（每程序一次），
//!   訊息不含任何實際值（避免洩漏金鑰）。
//! - 全新名稱：見 [`LEGACY_NAMES`] 的第一欄。

use std::env;
use std::sync::atomic::{AtomicBool, Ordering};

static LEGACY_ENV_WARNED: AtomicBool = AtomicBool::new(false);
static CLAUDE_SETTINGS_WARNED: AtomicBool = AtomicBool::new(false);

/// 新名 → 舊名（依序後備）。順序僅影響同名碰撞時的優先序，各新名的舊名互不重疊。
pub const LEGACY_NAMES: &[(&str, &[&str])] = &[
    ("OMMD_BASE_URL", &["ANTHROPIC_BASE_URL"]),
    ("OMMD_AUTH_TOKEN", &["ANTHROPIC_AUTH_TOKEN"]),
    ("OMMD_API_KEY", &["ANTHROPIC_API_KEY"]),
    ("OMMD_MODEL", &["ANTHROPIC_MODEL"]),
    ("OMMD_DEFAULT_OPUS_MODEL", &["ANTHROPIC_DEFAULT_OPUS_MODEL"]),
    (
        "OMMD_DEFAULT_SONNET_MODEL",
        &["ANTHROPIC_DEFAULT_SONNET_MODEL"],
    ),
    (
        "OMMD_DEFAULT_HAIKU_MODEL",
        &["ANTHROPIC_DEFAULT_HAIKU_MODEL"],
    ),
    ("OMMD_SETTINGS_FILE", &["OMD_SETTINGS_FILE"]),
    ("OMMD_MANAGED_SETTINGS_FILE", &["OMD_MANAGED_SETTINGS_FILE"]),
    ("OMMD_BASH_TIMEOUT_SECS", &["OMD_BASH_TIMEOUT_SECS"]),
    ("OMMD_HISTORY_BUDGET", &["OMD_HISTORY_BUDGET"]),
    ("OMMD_MAX_ITERATIONS", &["OMD_MAX_ITERATIONS"]),
    ("OMMD_NO_PROGRESS_LIMIT", &["OMD_NO_PROGRESS_LIMIT"]),
    ("OMMD_REMOTE_KEY", &["OMD_REMOTE_KEY"]),
    ("OMMD_REMOTE_KEYS", &["OMD_REMOTE_KEYS"]),
    ("OMMD_REMOTE_BIND", &["OMD_REMOTE_BIND"]),
    ("OMMD_NONINTERACTIVE", &["OMD_NONINTERACTIVE"]),
    ("OMMD_SESSIONS_DIR", &["OMD_SESSIONS_DIR"]),
    ("OMMD_MEMORY_DIR", &["OMD_MEMORY_DIR"]),
    ("OMMD_DEBUG", &["OMD_DEBUG"]),
    ("OMMD_SKILL_NAME", &["OMD_SKILL_NAME"]),
    ("OMMD_SKILL_DIR", &["OMD_SKILL_DIR"]),
];

/// 新名對應的舊名清單（無對應舊名時回傳空切片）。
pub fn legacy_names(new_name: &str) -> &'static [&'static str] {
    LEGACY_NAMES
        .iter()
        .find(|(name, _)| *name == new_name)
        .map(|(_, legacy)| *legacy)
        .unwrap_or(&[])
}

/// 後備命中時的一次性警告（每程序至多一次）。不含任何設定值。
pub fn warn_legacy_env_once() {
    if !LEGACY_ENV_WARNED.swap(true, Ordering::SeqCst) {
        eprintln!(
            "warning: 偵測到舊版環境變數（OMD_*／ANTHROPIC_*），已以後備方式套用；\
             請改用 OMMD_* 新名（見 README「相容策略／棄用說明」）"
        );
    }
}

/// `~/.claude/settings.json` 作為後備來源被實際讀取時的一次性警告（每程序至多一次）。
pub fn warn_claude_settings_once() {
    if !CLAUDE_SETTINGS_WARNED.swap(true, Ordering::SeqCst) {
        eprintln!(
            "warning: 已從 ~/.claude/settings.json 讀取後備設定；\
             請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）"
        );
    }
}

/// 解析環境變數：新名優先，未設時依序嘗試舊名（命中即警告一次）。
///
/// 不含 `~/.claude/settings.json` `env` 區塊的後備（由 settings 層處理）。
/// 回傳空字串視同未設。
pub fn lookup_env(new_name: &str) -> Option<String> {
    if let Ok(v) = env::var(new_name) {
        if !v.is_empty() {
            return Some(v);
        }
    }
    for legacy in legacy_names(new_name) {
        if let Ok(v) = env::var(legacy) {
            if !v.is_empty() {
                warn_legacy_env_once();
                return Some(v);
            }
        }
    }
    None
}
