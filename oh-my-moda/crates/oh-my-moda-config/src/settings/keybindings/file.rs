//! `/keybindings` 的檔案建立與報告 (REQ-078 FR-078-02、FR-078-06)。
//!
//! CLI 子命令 `ommd keybindings` 與互動模式 `/keybindings` 共用：檔案不存在時以範本建立，
//! 然後輸出路徑、綁定摘要與逐條驗證警告（含保留鍵 reserved 警告，AC-078-04）。

use super::default_keybindings_path;
use super::reload::load_effective;
use std::fs;
use std::io;
use std::path::Path;

/// 首次建立時寫入的範本：格式與 Claude Code 相同，因此沿用其 JSON Schema。
pub const TEMPLATE: &str = r#"{
  "$schema": "https://www.schemastore.org/claude-code-keybindings.json",
  "$docs": "https://code.claude.com/docs/en/keybindings",
  "bindings": []
}
"#;

/// 檔案不存在時以 [`TEMPLATE`] 建立（含上層目錄）。回傳是否新建。
pub fn ensure_keybindings_file(path: &Path) -> io::Result<bool> {
    if crate::link_registry::exists(path) {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, TEMPLATE)?;
    Ok(true)
}

/// 建立（必要時）並驗證 `path`，回傳給使用者看的報告。
pub fn keybindings_report(path: &Path) -> Result<String, String> {
    let created = ensure_keybindings_file(path)
        .map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    let (effective, report) = load_effective(path);
    let mut out = format!(
        "Keybindings file: {}{}\n",
        path.display(),
        if created { " (created)" } else { "" }
    );
    out.push_str(&format!(
        "{} custom binding(s), {} unbound, {} binding(s) defined in config file; \
        bindings are verifiable but not yet applied to input\n",
        report.index.len(),
        report.unbound.len(),
        effective.len()
    ));
    if report.warnings.is_empty() {
        out.push_str("No problems found.");
    } else {
        out.push_str("Warnings:");
        for w in &report.warnings {
            out.push_str("\n  - ");
            out.push_str(w);
        }
    }
    Ok(out)
}

/// `/keybindings`：對 `~/.claude/keybindings.json` 產生報告；錯誤以文字回傳。
pub fn keybindings_command_output() -> String {
    match default_keybindings_path() {
        Some(path) => keybindings_report(&path).unwrap_or_else(|e| format!("Error: {e}")),
        None => "Error: cannot determine home directory for keybindings file".to_string(),
    }
}
