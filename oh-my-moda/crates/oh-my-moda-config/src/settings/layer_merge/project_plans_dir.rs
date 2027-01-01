//! D-378：專案層與 local 層的 `plansDirectory` 解析後在專案根（工作目錄）之外時忽略，改用較低層或預設值。
//! 計畫檔寫入、保留期清理與 `purge` 都讀合併後的值，因此在合併時處理。
//! 使用者層、`custom`（`--settings`）與 managed 不受限。

use super::project_mode_guard::ProjectModeGuard;
use crate::permission::lexical_normalize;
use crate::permission::resolve::resolve_path;
use serde_json::{Map, Value};
use std::path::Path;

const KEYS: [&str; 2] = ["plansDirectory", "plans_directory"];

/// 移除指到專案外的值；有移除時回傳一行警告。
pub(super) fn strip(guard: &ProjectModeGuard, layer: &str, path: &Path, obj: &mut Map<String, Value>) -> Option<String> {
    if !guard.is_project_file(layer, path) {
        return None;
    }
    let cwd = std::env::current_dir().ok();
    let permissions = obj.get_mut("permissions")?.as_object_mut()?;
    let mut ignored = Vec::new();
    for key in KEYS {
        let outside = permissions.get(key).and_then(Value::as_str).is_some_and(|value| {
            !value.is_empty() && !cwd.as_deref().is_some_and(|cwd| stays_inside(value, cwd))
        });
        if outside {
            permissions.remove(key);
            ignored.push(format!("permissions.{key}"));
        }
    }
    (!ignored.is_empty()).then(|| {
        format!(
            "專案層設定的計畫目錄不得在專案之外，已忽略 {} 的 {}，改用預設目錄；如需使用，請寫在使用者設定 ~/.ommd/settings.json",
            path.display(),
            ignored.join("、")
        )
    })
}

/// 解析符號連結後是否在 `cwd` 之下。字面整理 `..` 與作業系統逐層解析的結果可能不同，兩者都要在內。
/// 目錄還不存在時，以存在的上層解析。無法解析視為在外。
fn stays_inside(value: &str, cwd: &Path) -> bool {
    let (Ok(dir), Ok(root)) = (crate::plans_dir::resolve_plans_dir(value), cwd.canonicalize()) else { return false };
    let dir = cwd.join(dir);
    [dir.clone(), lexical_normalize(&dir)].iter().all(|d| resolve_path(d, cwd).is_some_and(|real| real.starts_with(&root)))
}
