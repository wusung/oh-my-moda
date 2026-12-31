//! `/permissions add`／`remove` 的寫入目標（REQ-322）。
//!
//! `$OMMD_SETTINGS_FILE` 為 opt-out，明確指定時以它為準；否則寫專案本機層
//! `.claude/settings.local.json`（信任單位之下），不寫版控的 `ommd.json`／
//! `.claude/settings.json`。無專案情境時仍建立 `.claude/settings.local.json`
//!（見 [`local_rules::settings_path`]）。

use std::path::PathBuf;

use crate::env::lookup_env;
use crate::local_rules::settings_path;

/// `/permissions add`／`remove` 與「不再詢問」的預設寫入目標。
///
/// `$OMMD_SETTINGS_FILE` 明確指定時以它為準（使用者自選，視為 opt-out）；
/// 否則回傳 `cwd` 所屬專案的 `.claude/settings.local.json`。
pub fn permission_destination() -> PathBuf {
    if let Some(f) = lookup_env("OMMD_SETTINGS_FILE") {
        return PathBuf::from(f);
    }
    settings_path(&std::env::current_dir().unwrap_or_default())
}
