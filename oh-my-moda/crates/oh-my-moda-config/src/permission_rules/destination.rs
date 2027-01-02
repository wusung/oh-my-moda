//! `/permissions add`／`remove` 的寫入目標（REQ-322）。
//!
//! `$OMMD_SETTINGS_FILE` 為 opt-out，明確指定時以它為準；否則寫專案本機層
//! `.claude/settings.local.json`（信任單位之下），不寫版控的 `ommd.json`／
//! `.claude/settings.json`。無專案情境時仍建立 `.claude/settings.local.json`
//! （見 [`local_rules::settings_path`]）。

use std::path::PathBuf;

use dirs;

use crate::env::lookup_env;
use crate::local_rules::settings_path;
use crate::sandbox_placeholder::settings_exists;

use super::{AddOutcome, RuleList, add_rule_to_file, remove_rule_from_file};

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

/// 尋找可寫入的設定檔路徑（不建立檔案）。
///
/// 順序：$OMMD_SETTINGS_FILE → ./ommd.json → ./.claude/settings.json →
/// ./ommd.yaml|yml → ./.claude/settings.yaml|yml → ~/.ommd/settings.json。
/// （`$OMMD_SETTINGS_FILE` 的舊名 `OMD_SETTINGS_FILE` 後備，命中時警告一次。）
/// 回傳的路徑可能尚不存在（此時代表將新建 ~/.ommd/settings.json）。
pub fn writable_settings_path() -> PathBuf {
    if let Some(f) = lookup_env("OMMD_SETTINGS_FILE") {
        return PathBuf::from(f);
    }
    for f in ["ommd.json", ".claude/settings.json"] {
        let p = PathBuf::from(f);
        if settings_exists(&p) {
            return p;
        }
    }
    for f in [
        "ommd.yaml",
        "ommd.yml",
        ".claude/settings.yaml",
        ".claude/settings.yml",
    ] {
        let p = PathBuf::from(f);
        if settings_exists(&p) {
            return p;
        }
    }
    if let Some(home) = dirs::home_dir() {
        return home.join(".ommd").join("settings.json");
    }
    PathBuf::from(".claude/settings.json")
}

/// `/permissions add|remove <list> <rule>` 的本機處理（`-p` 與斜線指令共用，不送模型）。
/// 寫入目標為 `permission_destination()`（專案本機層 `.claude/settings.local.json`；
/// `$OMMD_SETTINGS_FILE` 為 opt-out）；錯誤時不寫入任何 settings 檔。
pub fn permission_add_remove(adding: bool, list: RuleList, rule: &str) -> Result<String, String> {
    let target = permission_destination();
    if adding {
        match add_rule_to_file(&target, list, rule) {
            Ok(AddOutcome::Added { ignore_warning }) => {
                let mut msg = format!("已新增 {list} 規則 '{rule}' 至 {}（下次啟動生效）", target.display());
                if let Some(w) = ignore_warning {
                    msg.push_str(&format!("\n警告：{w}"));
                }
                Ok(msg)
            }
            Ok(AddOutcome::AlreadyPresent) => Ok(format!("規則 '{rule}' 已存在於 {}，未重複新增", target.display())),
            Err(e) => Err(format!("拒絕：{e}\n未寫入任何 settings 檔案。")),
        }
    } else {
        match remove_rule_from_file(&target, list, rule) {
            Ok(true) => Ok(format!("已從 {} 移除 {list} 規則 '{rule}'", target.display())),
            Ok(false) => Ok(format!("{} 的 {list} 清單中找不到規則 '{rule}'，可用 /permissions list 查看規則所在的檔案。", target.display())),
            Err(e) => Err(format!("移除失敗：{e}")),
        }
    }
}
