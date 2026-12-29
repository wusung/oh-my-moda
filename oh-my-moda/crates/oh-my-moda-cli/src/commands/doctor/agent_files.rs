//! `ommd doctor` 的代理定義檔區段（REQ-332 FR-332-03）：列出略過的檔案與原因，以及載入警告。
//! 所有文字都經 `Skipped::path_text`／`files::clean`，檔名與內容不能改寫終端機畫面。

use oh_my_moda_agent::subagent::files::{self, AgentDirs};

/// 區段列（不含標題）。`dirs` 由呼叫方給定，測試可用暫存目錄。
pub(super) fn lines_for(dirs: &AgentDirs) -> Vec<String> {
    let loaded = files::load(dirs);
    let mut out: Vec<String> = loaded.warnings.clone();
    if loaded.skipped.is_empty() {
        out.push("- none skipped".to_string());
    }
    for skipped in &loaded.skipped {
        out.push(format!("- {}: {}", skipped.path_text(), files::clean(&skipped.reason)));
    }
    out
}

/// 正式版的來源：managed、工作目錄往上到 repo 根、使用者家目錄。
pub(super) fn lines() -> Vec<String> {
    lines_for(&AgentDirs {
        managed: Some(std::path::PathBuf::from(files::MANAGED_AGENTS_DIR)),
        home: dirs::home_dir(),
        cwd: std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")),
        add_dirs: Vec::new(),
        include_project: true,
        include_user: true,
    })
}

#[cfg(test)]
mod tests;
