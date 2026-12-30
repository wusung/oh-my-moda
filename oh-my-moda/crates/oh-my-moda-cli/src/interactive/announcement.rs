//! 組織公告顯示（REQ-340 FR-340-02）：互動模式啟動時顯示公告。
//!
//! `pick` 是純函式：空清單回 `None`；`first` 時回第一則；否則回 `random % 長度`。
//! `show` 只在互動模式呼叫；清單空則直接返回，不建立任何檔案。第一次（標記檔
//! `announcements-shown` 不存在）顯示第一則，之後隨機；顯示後建立空的標記檔。

use dirs::home_dir;
use oh_my_moda_agent::terminal_text::for_stdout;
use oh_my_moda_config::company_announcements;
use oh_my_moda_config::trust;
use rand::Rng;
use std::io::{self, Write};

const MARKER: &str = "announcements-shown";

/// 從清單挑一則：`first` 時回第一則；否則回 `random % 長度`。空清單回 `None`。
pub(super) fn pick(list: &[String], first: bool, random: usize) -> Option<&str> {
    if list.is_empty() {
        return None;
    }
    if first {
        return list.first().map(|s| s.as_str());
    }
    list.get(random % list.len()).map(|s| s.as_str())
}

/// 顯示組織公告（僅互動模式呼叫）。清單空則直接返回，不建立任何檔案。
/// 第一次顯示第一則，之後隨機；顯示後建立空的標記檔（需要時建立目錄）。
/// 寫入失敗不報錯，也不影響啟動。
pub(super) fn show() {
    let Some(home) = home_dir() else { return };
    let dir = trust::list_path(&home).parent().unwrap().to_path_buf();
    let marker = dir.join(MARKER);
    let first = !marker.exists();

    let list = company_announcements::load();
    let Some(text) = pick(&list, first, rand::thread_rng().gen_range(0..usize::MAX)) else {
        return;
    };
    println!("{}", for_stdout(&format!("Announcement: {text}")));
    let _ = io::stdout().flush();
    let _ = (|| {
        std::fs::create_dir_all(&dir)?;
        std::fs::write(&marker, "")
    })();
}

#[cfg(test)]
mod tests;
