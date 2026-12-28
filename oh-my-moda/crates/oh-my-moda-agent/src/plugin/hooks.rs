//! 外掛附的 hook（D-201、REQ-311）：ommd 尚未執行，載入外掛時警告一次。
//!
//! 來源：`hooks/hooks.json`，以及 manifest 的 `hooks`（路徑、行內物件，或兩者的陣列）。
//! [`load`] 解析並保存（批次 1a，不執行）；[`check`] 供 `plugin validate` 逐項檢查。

pub mod check;
pub mod load;

use super::layout;
use oh_my_moda_config::printable::is_unprintable;
use std::path::{Path, PathBuf};

const DEFAULT_FILE: &str = "hooks/hooks.json";

/// 外掛含有 hook 檔，或 manifest 有 `hooks` 鍵時為真；內容損壞也算（FR-311-02）。
pub(super) fn present(root: &Path) -> bool {
    check::has_hook_file(root) || layout::manifests(root).any(|m| m.get("hooks").is_some())
}

/// 外掛附有 `count` 個 hook 時的警告（D-201）；不含 hook 內容。
pub(super) fn warning(count: usize, name: &str) -> Option<String> {
    let name: String = name.chars().filter(|c| !is_unprintable(*c)).collect();
    (count > 0).then(|| {
        format!("plugin \"{name}\": ommd does not run plugin hooks; its hooks will not run ({count} hook(s)).")
    })
}

/// manifest 的 hook 路徑：須以 `./` 開頭，解析符號連結後仍在外掛目錄內（FR-311-24）。`root` 須已解析符號連結。
/// 失敗時只回傳原因（不含路徑）；整個外掛或該筆如何處理由呼叫端決定。
pub(super) fn manifest_file(root: &Path, path: &str) -> Result<PathBuf, &'static str> {
    if !path.starts_with("./") {
        return Err("路徑必須以 ./ 開頭");
    }
    let file = root.join(path).canonicalize().map_err(|_| "路徑不存在")?;
    if !file.starts_with(root) {
        return Err("路徑解析後在外掛目錄外");
    }
    Ok(file)
}

#[cfg(test)]
mod tests;
