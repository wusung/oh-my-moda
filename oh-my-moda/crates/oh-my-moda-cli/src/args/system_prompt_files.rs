//! `--system-prompt[-file]` 與 `--append-system-prompt[-file]`（REQ-030）：啟動時讀檔。
//! 兩組旗標共用 `check` 與 `load`，錯誤訊息分別由各自的旗標簽決定。

use crate::Args;
use oh_my_moda_config::link_registry;
use std::path::{Path, PathBuf};

/// 只確認檔案存在；內容由 [`load`] 讀取一次，因此也能指定管線（例：`<(…)`）。
pub(super) fn check(args: &Args, base: &Path) -> Result<(), String> {
    check_file_flag(args, base, &args.system_prompt_file, "System prompt file not found")?;
    check_file_flag(args, base, &args.append_system_prompt_file, "Append system prompt file not found")?;
    Ok(())
}

/// 針對單一 `-file` 旗標確認檔案存在（目錄或讀不到也視為找不到，訊息相同）。
fn check_file_flag(args: &Args, base: &Path, path: &Option<PathBuf>, msg: &str) -> Result<(), String> {
    let Some(path) = path else { return Ok(()) };
    let full = base.join(path);
    let exists = link_registry::exists(&full);
    let is_file = exists && std::fs::metadata(&full).map(|m| m.is_file()).unwrap_or(false);
    if !is_file {
        return Err(format!("{}: {}", msg, path.display()));
    }
    Ok(())
}

/// 檔案內容在前、旗標文字在後，中間空一行，與參數順序無關。只有檔案時保留檔尾換行。
///
/// 取代旗標（`--system-prompt[-file]`）：空檔案時結果必須是 `Some("")`（取代成空）。
/// 附加旗標（`--append-system-prompt[-file]`）：空檔案時維持現狀（不動既有文字）。
pub(super) fn load(args: &mut Args, base: &Path) -> Result<(), String> {
    // --system-prompt-file：取代系統提示
    if let Some(path) = args.system_prompt_file.take() {
        let bytes = std::fs::read(base.join(&path)).map_err(|_| format!("System prompt file not found: {}", path.display()))?;
        let file = String::from_utf8_lossy(&bytes);
        args.system_prompt = Some(match args.system_prompt.take() {
            Some(text) => format!("{}\n\n{}", file.trim_end_matches(['\r', '\n']), text),
            None => file.into_owned(),
        });
    }
    // --append-system-prompt-file：附加到系統提示末尾
    if let Some(path) = args.append_system_prompt_file.take() {
        let bytes = std::fs::read(base.join(&path)).map_err(|_| format!("Append system prompt file not found: {}", path.display()))?;
        let file = String::from_utf8_lossy(&bytes);
        if file.is_empty() {
            return Ok(());
        }
        args.append_system_prompt = Some(match args.append_system_prompt.take() {
            Some(text) => format!("{}\n\n{text}", file.trim_end_matches(['\r', '\n'])),
            None => file.into_owned(),
        });
    }
    Ok(())
}
