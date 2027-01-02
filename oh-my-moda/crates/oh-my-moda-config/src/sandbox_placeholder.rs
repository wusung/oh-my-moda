//! 沙箱佔位檔的辨識：`writable_settings_path()` 必須跳過沙箱命令期間暫放的
//! 設定檔（例如 `ommd.json` 的佔位），否則 `/permissions add` 等會把規則
//! 寫進被佔位的版控檔（D-230 / REQ-322）。
//!
//! 佔位內容與 `oh-my-moda-agent` `tool/sandbox/placeholder.rs` 的 `MARKS`
//! 同步（此處 `JSON_MARK` ＝ `MARKS[0]`）。

use std::path::Path;

use crate::link_registry;

/// JSON 佔位檔的內容（`{}\n \n  \n`，與 agent `placeholder.rs::MARKS[0]` 一致）。
pub const JSON_MARK: &[u8] = b"{}\n \n  \n";

/// 任一種已知佔位內容的最大長度（位元）。
pub const MAX_MARK: u64 = 64;

/// 已知的佔位檔內容（與 agent `placeholder.rs::MARKS` 同步）。
pub const MARKS: [&[u8]; 3] = [
    b"{}\n \n  \n",
    b"# ommd sandbox placeholder (safe to delete)\n",
    b".\n\n",
];

/// `path` 存在且**不是**沙箱佔位檔。
pub fn settings_exists(path: &Path) -> bool {
    link_registry::exists(path) && !is_placeholder(path)
}

/// `path` 的內容是否為已知的沙箱佔位標記。
///
/// 符號連結、非一般檔案、或超過長度上限的皆視為非佔位（連結由寫入端
/// 另行拒絕，避免誤判）。
pub fn is_placeholder(path: &Path) -> bool {
    let Ok(meta) = path.symlink_metadata() else { return false };
    if !meta.is_file() || meta.len() > MAX_MARK {
        return false;
    }
    let Ok(text) = link_registry::read_to_string(path) else { return false };
    MARKS.iter().any(|m| text.as_bytes() == *m)
}

#[cfg(test)]
mod tests;
