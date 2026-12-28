//! `plugin validate` 的 hook 檢查（REQ-311 FR-311-26）。規則在 `oh_my_moda_agent::plugin::hooks::check`。

use super::{manifests, Report};
use oh_my_moda_agent::plugin::hooks::check;
use oh_my_moda_agent::plugin::manifest::ManifestProblems;
use std::path::Path;

/// 目錄：檢查 `hooks/hooks.json` 與清單的 `hooks`。回傳是否有 `hooks/hooks.json`（存在即算，AC-311-03）。
pub(super) fn check_dir(dir: &Path, report: &mut Report) -> bool {
    collect(check::check_dir(dir), report);
    check::has_hook_file(dir)
}

/// 直接指定的清單檔（FR-063-06）：只檢查行內事件表與路徑是否以 `./` 開頭，不開啟其他檔案。
pub(super) fn check_file(file: &Path, report: &mut Report) {
    // 讀取與語法錯誤已由 manifests::check_file 回報。
    let Ok(text) = std::fs::read_to_string(file) else { return };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else { return };
    if manifests::is_marketplace(file, &value) || value.get("hooks").is_none() {
        return;
    }
    collect(check::check_manifest(&value, &file.display().to_string()), report);
}

fn collect(problems: ManifestProblems, report: &mut Report) {
    report.errors.extend(problems.errors.into_iter().map(|e| format!("Error: PLG_VALIDATE_HOOK {e}")));
    report.warnings.extend(problems.warnings.into_iter().map(|w| format!("warning: {w}")));
}
