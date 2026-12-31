//! 把沒有送出的內容放回輸入列（REQ-310 FR-310-25）：壓縮被中斷時，使用者可以修改後重送。

use crate::bottom_bar::edit::{Editor, Item, PasteItem};
use crate::paste::{self, mark};
use crate::{bottom_bar, input_queue};
use oh_my_moda_ui::stdin_gate;

/// 放回 `text`，等使用者按 Enter 才送出；回傳是否已放回。監看鍵盤的執行緒必須已結束。
/// 使用者已輸入其他文字或有排隊訊息時不放回。逐行輸出時也不放回：
/// 該模式的輸入由終端編輯，放回的字無法刪除。
pub fn put_back(text: &str) -> bool {
    if !bottom_bar::active() || !input_queue::is_empty() || stdin_gate::has_pending() {
        return false;
    }
    stdin_gate::push_pending(&encode(text));
    true
}

/// 輸入列的位元組。換行與控制字元以貼上表示，才不會被當成按鍵；過長的內容整段折疊。
fn encode(text: &str) -> Vec<u8> {
    let pasted = |text: String| Item::Paste(PasteItem::new(text));
    let chars = |text: &str| -> Vec<Item> {
        text.chars().map(|c| if c.is_control() { pasted(c.to_string()) } else { Item::Char(c) }).collect()
    };
    // D-425：送出時加了標記的訊息換回原樣，再次送出才不會重複標記。
    let segments = mark::original(text);
    let marked = segments.iter().any(|(folded, _)| *folded);
    let items = if marked {
        segments.into_iter().flat_map(|(folded, t)| if folded { vec![pasted(t)] } else { chars(&t) }).collect()
    } else if paste::is_oversized(text) {
        vec![pasted(text.to_string())]
    } else {
        chars(text)
    };
    let mut editor = Editor::default();
    editor.prepend(items);
    editor.to_bytes()
}

#[cfg(test)]
mod tests;
