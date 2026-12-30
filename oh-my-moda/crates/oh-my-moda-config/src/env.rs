//! REQ-184：ommd 環境變數解析與舊名（`OMD_*`／`ANTHROPIC_*`）後備。
//!
//! 規則（FR-184-06／NFR-184-01）：
//! - 新名（`OMMD_*`）永遠優先；新舊同設時以新名為準。
//! - 舊名僅作後備；命中時於 stderr 印出**一次**棄用警告（每程序一次），
//!   訊息不含任何實際值（避免洩漏金鑰）。
//! - 全新名稱：見 [`LEGACY_NAMES`] 的第一欄。

use std::collections::HashSet;
use std::env;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

pub mod subprocess;

static LEGACY_ENV_WARNED: AtomicBool = AtomicBool::new(false);
static CLAUDE_SETTINGS_WARNED: AtomicBool = AtomicBool::new(false);
static IGNORED_KEY_WARNED: AtomicBool = AtomicBool::new(false);

/// 載入設定時登記的供應商 `env` 變數名（由 `settings.rs` 在載入後填入）。
/// `remove_inherited_credentials` 會一併移除這些變數，避免供應商金鑰洩漏給子程序（FR-323-18）。
pub(crate) static SUPPLIER_ENV_VARS: OnceLock<HashSet<String>> = OnceLock::new();

/// 登記已定義供應商的 `env` 變數名。載入設定時呼叫一次；之後不可覆寫。
pub(crate) fn register_supplier_env_vars(vars: impl IntoIterator<Item = String>) {
    let _ = SUPPLIER_ENV_VARS.set(vars.into_iter().collect());
}

/// 新名 → 舊名（依序後備）。順序僅影響同名碰撞時的優先序，各新名的舊名互不重疊。
/// `ANTHROPIC_*` 的金鑰變數不在這裡：能否使用取決於端點，只由 `key_policy` 判斷（D-242）。
pub const LEGACY_NAMES: &[(&str, &[&str])] = &[
    ("OMMD_BASE_URL", &["ANTHROPIC_BASE_URL"]),
    ("OMMD_CUSTOM_HEADERS", &["ANTHROPIC_CUSTOM_HEADERS"]),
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
        crate::terminal_output::note();
    }
}

/// `~/.claude/settings.json` 作為後備來源被實際讀取時的一次性警告（每程序至多一次）。
pub fn warn_claude_settings_once() {
    if !CLAUDE_SETTINGS_WARNED.swap(true, Ordering::SeqCst) {
        eprintln!(
            "warning: 已從 ~/.claude/settings.json 讀取後備設定；\
             請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）"
        );
        crate::terminal_output::note();
    }
}

/// 忽略 `ANTHROPIC_*` 金鑰變數時的提示（FR-184-08；每程序至多一次）。
pub(crate) fn warn_ignored_key_once(notice: &str) {
    if !IGNORED_KEY_WARNED.swap(true, Ordering::SeqCst) {
        eprintln!("{notice}");
        crate::terminal_output::note();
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

/// 第三方子程序不得繼承的敏感憑證變數；移除一律經由
/// [`subprocess::remove_inherited_credentials`]。
/// 主程序仍可透過環境變數取得 API 金鑰（`credentials.rs` 每次模型請求會讀取），
/// 僅子行程不得繼承，避免模型或任務程式碼經由 SHELL=/bin/bash 將憑證外洩。
pub const SENSITIVE_ENV_VARS: &[&str] = &[
    "OMMD_AUTH_TOKEN",
    "ANTHROPIC_AUTH_TOKEN",
    "OMMD_API_KEY",
    "ANTHROPIC_API_KEY",
    "MODA_API_KEY",
    "OMMD_REMOTE_KEY",
    "OMMD_REMOTE_KEYS",
    "OMD_REMOTE_KEY",
    "OMD_REMOTE_KEYS",
    "MCP_CLIENT_SECRET",
    crate::trust::TRUST_ENV, // D-113：單次信任只屬於本行程（不是憑證）
];

/// 建立目錄並將權限設為 0o700（僅擁有者可存取），避免 session 檔案中
/// 可能包含的敏感中繼資料被其他使用者讀取。非 Unix 平台僅建立目錄。
/// 在 Unix 平台上，若目錄已存在，會將其權限改為 0o700；若建立新目錄，
/// 則新目錄與中間目錄會依 umask 建立，隨後僅目標目錄被設為 0o700。
pub fn ensure_dir_700(dir: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let metadata = std::fs::metadata(dir)?;
        let mut permissions = metadata.permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(dir, permissions)?;
    }
    Ok(())
}
