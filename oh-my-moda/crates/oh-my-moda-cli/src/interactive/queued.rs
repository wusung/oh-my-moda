//! 主迴圈處理的輸入單元，與排隊項目的送出（D-198／REQ-308 FR-308-04）。

use crate::paste::{expand_placeholders, fold_paste, has_lost_placeholder, strip_zero_width, PasteState};
use oh_my_moda_cli::bottom_bar::{self, edit::Item as Key};
use oh_my_moda_cli::input_queue::{self, Item};
use oh_my_moda_cli::render::PretypeGate;

/// 一次交給 `handle_input_line` 的輸入。
pub(super) struct Unit {
    /// 送出的一則；長貼上為 `[Pasted text #N +M lines]`。
    pub(super) raw: String,
    /// 同一回合中排在 `raw` 之前的訊息，已可直接送出。
    pub(super) earlier: Vec<String>,
    queued: bool,
}

impl Unit {
    /// 閒置時輸入的一則。
    pub(super) fn typed(raw: String) -> Self {
        Self { raw, earlier: Vec::new(), queued: false }
    }

    /// 印到對話區；佇列的項目在 [`take`] 已印過。
    pub(super) fn echo(&self) {
        if !self.queued {
            bottom_bar::echo_user(&self.raw);
        }
    }
}

/// 還原貼上內容並整理成要送出的文字。
pub(super) fn resolve(raw: &str, paste: &PasteState, gate: &mut PretypeGate) -> String {
    let mut input = strip_zero_width(&expand_placeholders(paste, raw)).trim().to_string();
    gate.admit(&mut input);
    input.trim().to_string()
}

/// 要送出的一則（FR-201-06）。快取遺失時，`/` 命令與 `!` 命令不得執行：原文留在輸入列，回傳 `None`。
/// 一般文字照常送出（佔位符已移除）。
pub(super) fn submit(raw: &str, paste: &PasteState, gate: &mut PretypeGate) -> Option<String> {
    if has_lost_placeholder(paste, raw) {
        let text = strip_zero_width(&expand_placeholders(paste, raw)).trim().to_string();
        if text.starts_with('/') || text.starts_with('!') {
            bottom_bar::note("ommd: 貼上內容的快取已遺失，命令未執行，原文保留在輸入列");
            oh_my_moda_ui::stdin_gate::push_pending(raw.as_bytes());
            return None;
        }
    }
    Some(resolve(raw, paste, gate))
}

/// 取出佇列的下一批並印到對話區；佇列為空時回傳 `None`。
pub(super) fn take(paste: &mut PasteState, gate: &mut PretypeGate) -> Option<Vec<Unit>> {
    // D-185：輪到含不合法 UTF-8 的項目時警告並丟棄，其後的項目照常送出。
    let mut raws: Vec<String> = input_queue::next_batch()
        .into_iter()
        .filter_map(|item| {
            if item.is_invalid() {
                bottom_bar::note(&oh_my_moda_cli::line_input::invalid_utf8_warning(item.shown()));
                return None;
            }
            Some(fold(item, paste))
        })
        .collect();
    if raws.is_empty() {
        return None;
    }
    bottom_bar::refresh_queue();
    bottom_bar::echo_queued(&raws);
    let raw = raws.pop()?;
    let earlier = raws.iter().map(|raw| resolve(raw, paste, gate)).collect();
    Some(vec![Unit { raw, earlier, queued: true }])
}

fn fold(item: Item, paste: &mut PasteState) -> String {
    let mut raw = String::new();
    for key in item.keys {
        match key {
            Key::Char(c) => raw.push(c),
            Key::Paste(p) => raw.push_str(&fold_paste(paste, p.id, &p.text)),
            // 不合法項目已在 `take` 過濾；這裡只為窮盡比對，不會送出。
            Key::Invalid(_) => raw.push('\u{FFFD}'),
        }
    }
    raw
}

/// 離開會話時說明還有幾則沒有送出。
pub(super) fn report_unsent() {
    match input_queue::len() {
        0 => {}
        1 => println!("1 queued message was not sent."),
        n => println!("{n} queued messages were not sent."),
    }
}
