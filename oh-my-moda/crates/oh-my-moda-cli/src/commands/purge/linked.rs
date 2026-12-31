//! D-401（FR-069-21）：專案資料目錄 `<key>` 是連結時不穿過它刪除目標的內容。
//!
//! `~/.claude` 與 `projects` 是連結時照常跟隨（使用者的 dotfiles 佈局）；末層目錄本身是連結時只刪連結。

use super::{PurgeItem, DATA_SUBDIRS};
use std::io::ErrorKind;

impl PurgeItem {
    /// 這個項目不可刪除的原因。
    pub(super) fn refusal(&self) -> Option<String> {
        if !self.files.is_empty() || !DATA_SUBDIRS.contains(&self.category) {
            return None;
        }
        let key = self.path.parent()?;
        match key.symlink_metadata() {
            Ok(meta) if meta.is_symlink() => Some(format!("{} is a symbolic link; nothing under it was deleted", key.display())),
            Err(e) if e.kind() != ErrorKind::NotFound => Some(format!("cannot check {}: {e}; nothing under it was deleted", key.display())),
            _ => None,
        }
    }

    /// 清單中接在項目後面的說明。
    pub(super) fn kept_note(&self) -> String {
        self.refusal().map_or_else(String::new, |reason| format!(" - {reason}"))
    }

    pub(super) fn dry_run_label(&self) -> &'static str {
        match self.refusal() {
            Some(_) => "Would NOT delete ",
            None => "Would delete ",
        }
    }
}
