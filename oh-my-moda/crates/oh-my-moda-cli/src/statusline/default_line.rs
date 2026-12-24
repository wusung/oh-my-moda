//! 沒設定 `statusLine` 時的狀態列（REQ-207 FR-207-14）：cwd、git 分支、模型、context 用量。

use crate::render::tint;
use serde_json::Value;
use std::path::Path;

/// 由 statusLine JSON 組出預設狀態列；不在 git 倉庫時省略分支。
pub fn default_line(payload: &Value) -> String {
    let cwd = payload["workspace"]["current_dir"].as_str().unwrap_or(".");
    let branch = oh_my_moda_agent::environment_injection::git_branch(Path::new(cwd));
    format_line(&short_dir(cwd, dirs::home_dir().as_deref()), branch.as_deref(), payload)
}

pub(super) fn format_line(dir: &str, branch: Option<&str>, payload: &Value) -> String {
    let model = payload["model"]["display_name"].as_str().unwrap_or("");
    // 第一次回應前與壓縮後為 `null`：顯示 `--`，不顯示成 0%（D-243）。
    let used = payload["context_window"]["used_percentage"].as_u64().map_or("--".to_string(), |used| format!("{used}%"));
    let mut parts = vec![tint("34", dir)];
    parts.extend(branch.map(|b| tint("35", b)));
    if !model.is_empty() {
        parts.push(tint("36", model));
    }
    parts.push(format!("ctx {used}"));
    // 目錄與分支名可含控制字元；只放行 SGR。
    super::sanitize::sanitize(&parts.join("  ")).replace('\n', " ")
}

/// 家目錄縮寫為 `~`。
pub(super) fn short_dir(cwd: &str, home: Option<&Path>) -> String {
    match home.and_then(|h| Path::new(cwd).strip_prefix(h).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(rest) => format!("~/{}", rest.display()),
        None => cwd.to_string(),
    }
}

#[cfg(test)]
mod tests;
