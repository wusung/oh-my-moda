//! `--system-prompt[-file]` 與 `--append-system-prompt[-file]`（REQ-030）：啟動時讀檔。
//! 兩組旗標共用 `check` 與 `load`，錯誤訊息分別由各自的旗標簽決定。

use crate::Args;
use oh_my_moda_config::link_registry;
use std::path::{Path, PathBuf};

/// 只確認檔案存在；內容由 [`load`] 讀取一次，因此也能指定管線（例：`<(…)`）。
pub(super) fn check(args: &Args, base: &Path) -> Result<(), String> {
    check_file_flag(base, &args.system_prompt_file, "System prompt file not found")?;
    check_file_flag(base, &args.append_system_prompt_file, "Append system prompt file not found")?;
    Ok(())
}

/// 針對單一 `-file` 旗標確認檔案存在（目錄或讀不到也視為找不到，訊息相同）。
fn check_file_flag(base: &Path, path: &Option<PathBuf>, msg: &str) -> Result<(), String> {
    let Some(path) = path else { return Ok(()) };
    let full = base.join(path);
    if !link_registry::exists(&full) {
        return Err(format!("{}: {}", msg, path.display()));
    }
    Ok(())
}

/// 檔案內容在前、旗標文字在後，中間空一行，與參數順序無關。只有檔案時保留檔尾換行。
///
/// 取代旗標（`--system-prompt[-file]`）：空檔案時結果必須是 `Some("")`（取代成空）。
/// 附加旗標（`--append-system-prompt[-file]`）：空檔案時維持現狀（不動既有文字）。
///
/// 取代與附加的差別只有「檔案是空的而且沒有旗標文字」時，前者為 `Some("")`、後者為 `None`。
fn join(path: Option<PathBuf>, text: Option<String>, base: &Path, missing: &str) -> Result<Option<String>, String> {
    let Some(path) = path else { return Ok(text) };
    let bytes = std::fs::read(base.join(&path)).map_err(|_| format!("{}: {}", missing, path.display()))?;
    let file = String::from_utf8_lossy(&bytes);
    let trimmed = file.trim_end_matches(['\r', '\n']);
    match (trimmed.is_empty(), text) {
        (true, None) => Ok(None),
        (true, Some(t)) => Ok(Some(t)),
        (false, None) => Ok(Some(trimmed.to_string())),
        (false, Some(t)) => Ok(Some(format!("{trimmed}\n\n{t}"))),
    }
}

pub(super) fn load(args: &mut Args, base: &Path) -> Result<(), String> {
    // --system-prompt-file：取代系統提示
    match join(args.system_prompt_file.take(), args.system_prompt.take(), base, "System prompt file not found")? {
        Some(result) => args.system_prompt = Some(result),
        None => args.system_prompt = Some(String::new()),
    }
    // --append-system-prompt-file：附加到系統提示末尾
    if let Some(result) = join(args.append_system_prompt_file.take(), args.append_system_prompt.take(), base, "Append system prompt file not found")? {
        args.append_system_prompt = Some(result);
    }
    Ok(())
}
