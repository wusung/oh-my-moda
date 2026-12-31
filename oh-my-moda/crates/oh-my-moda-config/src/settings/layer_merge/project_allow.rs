//! D-114（REQ-293 FR-293-10、12）：資料夾不是「確切受信任」時，專案層的 allow 規則不生效。
//!
//! 頂層的 `allowedTools` 效果等同 `permissions.allow`，一併處理。deny／ask 不受影響。
//! 一般模式與 safe mode 相同。

use super::project_mode_guard::ProjectModeGuard;
use crate::permission_rules::{check_rule_in, RuleList};
use crate::settings::candidate_settings_paths;
use crate::trust::project_allow_applies;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const ALLOW_KEYS: &[&str] = &["allowedTools", "allowed_tools"];

/// 一個專案設定檔的 allow 規則筆數。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectAllow {
    /// 相對於專案資料夾的路徑。
    pub file: PathBuf,
    pub count: usize,
}

impl ProjectAllow {
    /// 忽略時的說明。不含規則內容。
    pub fn ignored_line(&self) -> String {
        let noun = if self.count == 1 { "entry" } else { "entries" };
        format!(
            "Ignoring {} permissions.allow {noun} from {}: this folder is not trusted. \
             Run ommd in a terminal here once and choose Yes, or add --trust-workspace.",
            self.count,
            self.file.display()
        )
    }
}

/// 移除 allow 規則並回傳筆數。形狀錯誤的 `allow` 保留，由後續解析判為 fail-closed。
pub(super) fn strip(obj: &mut Map<String, Value>) -> usize {
    let mut count = crate::tool_rules::list_from_keys(obj, ALLOW_KEYS).map_or(0, |l| l.len());
    for key in ALLOW_KEYS {
        obj.remove(*key);
    }
    if let Some(perms) = obj.get_mut("permissions").and_then(Value::as_object_mut)
        && let Some(rules) = perms.get("allow").and_then(Value::as_array)
        && rules.iter().all(Value::is_string)
    {
        count += rules.len();
        perms.remove("allow");
    }
    count
}

/// 讀取設定檔的範圍；`None`／空＝沿用本次執行的設定。
#[derive(Default)]
pub struct Scope<'a> {
    /// `--setting-sources` 的值。
    pub sources: Option<&'a str>,
    /// `--settings` 指定的檔：算使用者層，即使它就是專案檔。
    pub custom: Option<&'a Path>,
    /// 紀錄中的 `--restricted`：專案層不讀，因此沒有可忽略的規則（REQ-050）。
    pub restricted: bool,
}

/// `folder` 的專案層設定檔中有哪些 allow 規則。只讀檔案。
pub fn find(folder: &Path, scope: &Scope) -> Vec<ProjectAllow> {
    let listed = |layer: &str| scope.sources.is_none_or(|s| s.split(',').any(|x| x.trim() == layer));
    // 相對路徑的候選都以 `folder` 為準；絕對路徑（使用者層）join 後不變。
    let mut files: Vec<(String, PathBuf)> = candidate_settings_paths()
        .into_iter()
        .filter(|(layer, _)| layer == "custom" || (!scope.restricted && listed(layer)))
        .collect();
    files.extend(scope.custom.map(|p| ("custom".to_string(), p.to_path_buf())));
    files = super::super::local_main::with_main_local(files, folder); // SA-355 B2a：主 checkout 的 local 檔
    let located: Vec<(String, PathBuf)> = files.iter().map(|(l, p)| (l.clone(), folder.join(p))).collect();
    let guard = ProjectModeGuard::new(&located);
    files
        .into_iter()
        .zip(located)
        .filter(|(_, (layer, path))| guard.is_project_file(layer, path))
        .filter_map(|((layer, file), (_, path))| {
            let mut obj = super::read_obj(&path).ok()?;
            if super::super::local_main::is_main_local(&layer, &path, folder) {
                obj = super::super::local_main::reduce(obj);
            }
            let count = strip(&mut obj);
            (count > 0).then_some(ProjectAllow { file, count })
        })
        .collect()
}

/// 本次執行忽略了哪些規則，每個設定檔一行；確切受信任時為空。同一行程只回傳一次。
pub fn ignored_lines_once() -> Vec<String> {
    static REPORTED: AtomicBool = AtomicBool::new(false);
    if project_allow_applies() || REPORTED.swap(true, Ordering::SeqCst) {
        return Vec::new();
    }
    let folder = std::env::current_dir().unwrap_or_default();
    find(&folder, &Scope::default()).iter().map(ProjectAllow::ignored_line).collect()
}

/// `/permissions` 顯示用：規則不生效的原因。
pub(in crate::settings) fn inspect_error(rule: &str, list: RuleList, layer: &str, path: &Path) -> Option<String> {
    let ignored = list == RuleList::Allow
        && matches!(layer, "project" | "local")
        && !project_allow_applies()
        && ProjectModeGuard::new(&candidate_settings_paths()).is_project_file(layer, path);
    if ignored {
        return Some("this folder is not trusted".to_string());
    }
    check_rule_in(rule, list).err()
}

#[cfg(test)]
mod tests;
