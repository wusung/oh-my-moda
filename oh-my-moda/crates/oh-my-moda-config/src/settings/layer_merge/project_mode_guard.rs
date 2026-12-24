//! D-117（REQ-293 FR-293-13）：專案層設定不得放寬權限模式。
//!
//! `project`／`local` 層的 `permissions.defaultMode`（舊鍵 `mode`）為 `bypassPermissions`／`auto`，
//! 或 `permissions.prompts` 為 `auto` 時，在合併前移除，較低優先層的值因此保留。
//! 與資料夾是否受信任無關。使用者層、`custom`（`--settings`）、managed 與命令列旗標不受影響。
use crate::link_registry::canonicalize;
use crate::permission_mode::PermissionMode;
use crate::permission_prompts::PermissionPrompts;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

pub(super) struct ProjectModeGuard {
    /// 使用者層與 `custom` 層檔案的實際路徑。從家目錄啟動時 `./.claude/settings.json` 就是
    /// `~/.claude/settings.json`；`--settings ommd.json` 也會同時命中專案候選。同一個檔算使用者層。
    user_files: Vec<PathBuf>,
}

impl ProjectModeGuard {
    pub(super) fn new(candidates: &[(String, PathBuf)]) -> Self {
        let user_files = candidates
            .iter()
            .filter(|(layer, _)| !is_project_layer(layer))
            .filter_map(|(_, path)| canonicalize(path).ok())
            .collect();
        Self { user_files }
    }

    /// 移除專案層不允許的值；有移除時回傳一行警告。
    /// `obj` 須為 `normalize_default_mode` 之前的原始物件，警告才能指出實際寫的鍵名。
    pub(super) fn strip(&self, layer: &str, path: &Path, obj: &mut Map<String, Value>) -> Option<String> {
        if !self.is_project_file(layer, path) {
            return None;
        }
        let ignored = strip_loosening(obj.get_mut("permissions")?.as_object_mut()?);
        (!ignored.is_empty()).then(|| {
            format!(
                "專案層設定不得放寬權限模式，已忽略 {} 的 {}；如需使用，請寫在使用者設定 ~/.ommd/settings.json，或加上 --permission-mode <模式>",
                path.display(),
                ignored.join("、")
            )
        })
    }

    /// 內容由 repo 控制的檔：專案層候選，且不是使用者層或 `custom` 的同一個檔。
    pub(super) fn is_project_file(&self, layer: &str, path: &Path) -> bool {
        is_project_layer(layer) && !self.is_user_file(path)
    }

    fn is_user_file(&self, path: &Path) -> bool {
        canonicalize(path).is_ok_and(|real| self.user_files.contains(&real))
    }
}

fn is_project_layer(layer: &str) -> bool {
    matches!(layer, "project" | "local")
}

/// 移除放寬權限的鍵，回傳 `permissions.<鍵>: "<值>"` 清單。
fn strip_loosening(perms: &mut Map<String, Value>) -> Vec<String> {
    let mut ignored = Vec::new();
    // 兩鍵並存時以 `defaultMode` 為準；生效值被忽略時兩鍵都移除，改用較低優先層的值。
    let mode_key = if perms.contains_key("defaultMode") { "defaultMode" } else { "mode" };
    if let Some(value) = perms.get(mode_key).and_then(Value::as_str).filter(|v| is_loose_mode(v)) {
        ignored.push(format!("permissions.{mode_key}: \"{value}\""));
        perms.remove("defaultMode");
        perms.remove("mode");
    }
    if let Some(value) = perms.get("prompts").and_then(Value::as_str).filter(|v| is_auto_prompts(v)) {
        ignored.push(format!("permissions.prompts: \"{value}\""));
        perms.remove("prompts");
    }
    ignored
}

fn is_loose_mode(value: &str) -> bool {
    matches!(
        PermissionMode::from_str_value(value),
        Ok(PermissionMode::BypassPermissions | PermissionMode::Auto)
    )
}

fn is_auto_prompts(value: &str) -> bool {
    PermissionPrompts::from_str_value(value) == Ok(PermissionPrompts::Auto)
}
