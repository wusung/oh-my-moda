//! `--append-system-prompt-file`（REQ-030 FR-030-04、05）：啟動時讀檔，併入 `--append-system-prompt`。

use crate::Args;
use oh_my_moda_config::link_registry;
use std::path::Path;

fn not_found(path: &Path) -> String {
    format!("Append system prompt file not found: {}", path.display())
}

/// 只確認檔案存在；內容由 [`load`] 讀取一次，因此也能指定管線（例：`<(…)`）。
pub(super) fn check(args: &Args, base: &Path) -> Result<(), String> {
    match &args.append_system_prompt_file {
        Some(path) if !link_registry::exists(&base.join(path)) => Err(not_found(path)),
        _ => Ok(()),
    }
}

/// 檔案內容在前、旗標文字在後，中間空一行，與參數順序無關。只有檔案時保留檔尾換行。
pub(super) fn load(args: &mut Args, base: &Path) -> Result<(), String> {
    let Some(path) = args.append_system_prompt_file.take() else { return Ok(()) };
    let bytes = std::fs::read(base.join(&path)).map_err(|_| not_found(&path))?;
    let file = String::from_utf8_lossy(&bytes);
    if file.is_empty() {
        return Ok(());
    }
    args.append_system_prompt = Some(match args.append_system_prompt.take() {
        Some(text) => format!("{}\n\n{text}", file.trim_end_matches(['\r', '\n'])),
        None => file.into_owned(),
    });
    Ok(())
}
