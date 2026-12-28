//! 主 checkout 的 `settings.local.json`（REQ-316 FR-316-15；SA-355 B2a，lead 2026-12-29 裁決）。
//!
//! 從 worktree 或 repo 子目錄啟動時，[`crate::local_rules::settings_path`] 指向 repo 根目錄的同名檔。
//! 這個檔案**不**加進 `candidate_settings_paths`：那份清單還供 hooks、env、MCP 等模組使用，加進去會讓
//! 其他鍵也生效。這裡只讀 `permissions.allow`、`ask`、`deny`，併入合併後的設定。
//!
//! - 與 cwd 的 `.claude/settings.local.json` 是同一檔時不重複讀（已在合併清單中）。
//! - `--setting-sources` 未含 `local` 時不讀。
//! - allow 受 D-114 信任檢查（資料夾未確切受信任時不生效）；deny、ask 一律生效。
//! - 整檔無法解析、或三個清單型別不符：標記 fail-closed，與 local 層既有處理相同。

use super::Settings;
use crate::link_registry;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// 讀取結果。
pub(super) enum Extra {
    /// 不讀：檔案不存在、與 cwd 的 local 層同檔、或 `--setting-sources` 未含 local。
    Absent,
    /// 讀到的檔案與其 permissions 三個清單（已經 [`Settings::from_obj`] 驗證）。
    Loaded(PathBuf, Box<Settings>),
    /// 檔案損壞或清單型別錯誤。
    Broken(PathBuf, String),
}

/// 依 `cwd` 判定要讀的檔案。
pub(super) fn load(cwd: &Path) -> Extra {
    if !local_in_sources(crate::env::lookup_env("OMMD_SETTING_SOURCES").as_deref()) {
        return Extra::Absent;
    }
    let path = crate::local_rules::settings_path(cwd);
    if !link_registry::exists(&path) || is_cwd_local_file(&path, cwd) {
        return Extra::Absent;
    }
    let text = match link_registry::read_to_string(&path) {
        Ok(text) => text,
        Err(e) => return Extra::Broken(path.clone(), format!("無法讀取：{e}")),
    };
    match rules_object(&text) {
        Ok(obj) => {
            let parsed = Settings::from_obj(obj, &path);
            if parsed.fail_closed {
                return Extra::Broken(path, "permissions 區段無法解析".to_string());
            }
            Extra::Loaded(path, Box::new(parsed.settings))
        }
        Err(reason) => Extra::Broken(path, reason),
    }
}

/// 併入 `settings`；回傳 fail-closed 來源（`Some` 表示應設 fail-closed）。
pub(super) fn merge_into(settings: &mut Settings, extra: &Extra, warnings: &mut Vec<String>) -> Option<String> {
    match extra {
        Extra::Absent => None,
        Extra::Broken(path, reason) => {
            warnings.push(format!("settings 檔無法解析（fail-closed）：{}：{reason}；權限相關呼叫將被拒絕", path.display()));
            Some(path.display().to_string())
        }
        Extra::Loaded(path, parsed) => {
            if crate::trust::project_allow_applies() {
                settings.permissions.allow.extend(parsed.permissions.allow.iter().cloned());
            } else if !parsed.permissions.allow.is_empty() {
                warnings.push(format!(
                    "Ignoring {} permissions.allow entries from {}: this folder is not trusted.",
                    parsed.permissions.allow.len(),
                    path.display()
                ));
            }
            settings.permissions.ask.extend(parsed.permissions.ask.iter().cloned());
            settings.permissions.deny.extend(parsed.permissions.deny.iter().cloned());
            None
        }
    }
}

/// `--setting-sources` 未設定時三層都讀；設定時必須含 `local`。
fn local_in_sources(sources: Option<&str>) -> bool {
    sources.is_none_or(|s| s.split(',').any(|item| item.trim() == "local"))
}

/// `path` 與 `cwd/.claude/settings.local.json` 是同一個檔案。
fn is_cwd_local_file(path: &Path, cwd: &Path) -> bool {
    let local = cwd.join(".claude").join(crate::local_rules::FILE_NAME);
    match (path.canonicalize(), local.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => path == local,
    }
}

/// 只取 `permissions` 的 allow、ask、deny 三個鍵，組成只含這三個清單的物件。
fn rules_object(text: &str) -> Result<Map<String, Value>, String> {
    let root: Value = serde_json::from_str(text).map_err(|e| format!("不是合法的 JSON（{e}）"))?;
    let Value::Object(root) = root else {
        return Err("頂層必須是 JSON 物件".to_string());
    };
    let Some(permissions) = root.get("permissions") else {
        return Ok(Map::new());
    };
    let Value::Object(permissions) = permissions else {
        return Err("permissions 必須是 JSON 物件".to_string());
    };
    let mut picked = Map::new();
    for key in ["allow", "ask", "deny"] {
        match permissions.get(key) {
            None => {}
            Some(Value::Array(list)) => {
                picked.insert(key.to_string(), Value::Array(list.clone()));
            }
            Some(_) => return Err(format!("permissions.{key} 必須是陣列")),
        }
    }
    let mut out = Map::new();
    out.insert("permissions".to_string(), Value::Object(picked));
    Ok(out)
}
