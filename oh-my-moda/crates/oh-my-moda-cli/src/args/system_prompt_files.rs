//! `--system-prompt[-file]` 與 `--append-system-prompt[-file]`（REQ-030）：啟動時讀檔。
//! 兩組旗標共用 `check` 與 `load`，錯誤訊息分別由各自的旗標簽決定。

use crate::Args;
use oh_my_moda_config::link_registry;
use std::path::{Path, PathBuf};

const REPLACE_MISSING: &str = "System prompt file not found";
const APPEND_MISSING: &str = "Append system prompt file not found";

/// 只確認檔案存在；內容由 [`load`] 讀取一次，因此也能指定管線（例：`<(…)`）。
pub(super) fn check(args: &Args, base: &Path) -> Result<(), String> {
    check_file_flag(base, &args.system_prompt_file, REPLACE_MISSING)?;
    check_file_flag(base, &args.append_system_prompt_file, APPEND_MISSING)?;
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
/// 空檔案視為沒有檔案（保留既有 `text`；取代旗標的空檔案在 `load` 中另行設為 `Some("")`）。
fn join(path: Option<PathBuf>, text: Option<String>, base: &Path, missing: &str) -> Result<Option<String>, String> {
    let Some(path) = path else { return Ok(text) };
    let bytes = std::fs::read(base.join(&path)).map_err(|_| format!("{missing}: {}", path.display()))?;
    let file = String::from_utf8_lossy(&bytes);
    Ok(match text {
        text if file.is_empty() => text,
        Some(text) => Some(format!("{}\n\n{text}", file.trim_end_matches(['\r', '\n']))),
        None => Some(file.into_owned()),
    })
}

pub(super) fn load(args: &mut Args, base: &Path) -> Result<(), String> {
    let replaced_by_file = args.system_prompt_file.is_some();
    args.system_prompt = join(args.system_prompt_file.take(), args.system_prompt.take(), base, REPLACE_MISSING)?;
    if replaced_by_file {
        // 空的取代檔＝取代成空，不是沿用預設提示。
        args.system_prompt.get_or_insert_with(String::new);
    }
    args.append_system_prompt = join(args.append_system_prompt_file.take(), args.append_system_prompt.take(), base, APPEND_MISSING)?;
    Ok(())
}
