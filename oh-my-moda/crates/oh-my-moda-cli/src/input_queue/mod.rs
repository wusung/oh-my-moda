//! 工作中排隊的訊息（D-198／REQ-308）：排隊項目的唯一來源。
//!
//! 模型工作中按 Enter 完成的行在這裡成為一個項目；`stdin_gate` 只留還沒按 Enter 的草稿位元組。
//! 畫面顯示、↑ 取回、回合結束後送出都讀這個佇列。只有使用固定底部區時才排入，
//! 逐行輸出時完整的行仍留在 `stdin_gate`，由主輸入迴圈逐行讀取（FR-308-09）。
//!
//! 監看執行緒（回合中）、`Agent`（工具批次結束時取件）與主迴圈（回合之間）都會修改佇列，由 `QUEUE` 的鎖互斥。

use crate::bottom_bar;
use crate::bottom_bar::edit::{plain_text, shown_text, Editor, Fed, Item as Key, PasteItem};
use crate::paste::{fold_paste, strip_zero_width, PasteState};
use crate::render::PRETYPE_BUFFER_MAX;
use oh_my_moda_agent::terminal_text::strip_terminal_controls;
use oh_my_moda_agent::{InboxFuture, UserMessage};
use oh_my_moda_ui::stdin_gate;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub mod checks;
pub mod instant {
    //! 回合進行中不排隊、立即執行的命令（REQ-097 FR-097-03）。

    use std::sync::{Arc, Mutex};

    type Handler = Arc<dyn Fn() + Send + Sync>;

    static STATUS: Mutex<Option<Handler>> = Mutex::new(None);

    /// 回合期間持有；丟棄後恢復為排隊。
    pub struct Installed(());
    impl Drop for Installed {
        fn drop(&mut self) {
            *STATUS.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }

    /// 這個回合進行中輸入的 `/status` 由 `handler` 處理。
    /// `handler` 在讀鍵盤的執行緒上呼叫，而且佇列的鎖被持有：不可等待，也不可存取佇列。
    pub fn during_turn(handler: impl Fn() + Send + Sync + 'static) -> Installed {
        *STATUS.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(handler));
        Installed(())
    }

    /// `text` 是立即執行的命令而且有登記時執行並回 `true`。
    ///
    /// 只比對第一個以空白分開的字是否等於 `/status`；`/statusline` 不算。
    /// 先複製 `Handler`、放開 `STATUS` 的鎖，再呼叫。
    pub(super) fn run(text: &str) -> bool {
        let head = text.split_whitespace().next();
        let handler = {
            let status = STATUS.lock().unwrap_or_else(|e| e.into_inner());
            if head != Some("/status") {
                return false;
            }
            status.as_ref().map(Arc::clone)
        };
        let Some(handler) = handler else { return false };
        handler();
        true
    }
}
use checks::Check;
use instant::run as run_instant;

const CTRL_D: u8 = 0x04;
const ESC: u8 = 0x1b;

/// 換會話的命令（同 `interactive/session_switch.rs` 的 `command`）與離開的命令。
const LEAVES_SESSION: [&str; 9] =
    ["/clear", "/exit", "/new", "/quit", "/reset", "/resume", "/teleport", "exit", "quit"];

static QUEUE: Mutex<Queue> = Mutex::new(Queue { items: Vec::new(), full: false });

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Message,
    /// `/` 命令，以及與 `/exit` 相同的 `exit`、`quit`。
    Slash,
    /// `!` 命令。
    Bang,
}

/// 一則排隊項目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub kind: Kind,
    /// 自成一個回合，不與相鄰的訊息合併（啟動前預打的行，FR-154-04）。
    alone: bool,
    /// 輸入列的內容；貼上各為一段，取回時仍可整段刪除。
    pub keys: Vec<Key>,
    /// 送出的內容。
    text: String,
    /// 排隊區顯示的文字：長貼上已折疊、控制字元已移除。
    shown: String,
    /// 含不合法的 UTF-8（D-185）：取出時警告並丟棄，不送出。
    invalid: bool,
    /// `UserPromptSubmit` 檢查（SA-346）；`None`＝排隊時沒有檢查，送出前才檢查。
    pub check: Option<Check>,
}

impl Item {
    /// 只有空白時為 `None`。
    fn new(keys: Vec<Key>, alone: bool) -> Option<Self> {
        let text = strip_zero_width(&plain_text(&keys)).trim().to_string();
        let kind = match text.as_str() {
            "" => return None,
            "exit" | "quit" => Kind::Slash,
            t if t.starts_with('/') => Kind::Slash,
            t if t.starts_with('!') => Kind::Bang,
            _ => Kind::Message,
        };
        let shown = strip_terminal_controls(&shown_text(&keys)).trim().to_string();
        let invalid = keys.iter().any(|k| matches!(k, Key::Invalid(_)));
        Some(Self { kind, alone, keys, text, shown, invalid, check: None })
    }

    /// 排隊區顯示的文字（不合法位元組顯示為 `�`）。
    pub fn shown(&self) -> &str {
        &self.shown
    }

    /// 含不合法 UTF-8，取出時應警告並丟棄（D-185）。
    pub fn is_invalid(&self) -> bool {
        self.invalid
    }

    /// 可以取出：沒有檢查，或檢查已完成。
    fn ready(&self) -> bool {
        self.check.as_ref().is_none_or(Check::ready)
    }

    /// 執行後會換到另一個會話或離開的命令；之後的訊息不屬於目前的會話。
    fn leaves_session(&self) -> bool {
        let head = self.text.split_whitespace().next().unwrap_or("");
        self.kind == Kind::Slash && LEAVES_SESSION.contains(&head)
    }

    /// 輸入列的內容，長貼上存入 `paste` 並換成 `[Pasted text #N +M lines]`（FR-201-04）。
    /// 不合法位元組顯示為 U+FFFD；呼叫端先以 [`Item::is_invalid`] 過濾，不會送出。
    pub fn folded(&self, paste: &mut PasteState) -> String {
        let mut raw = String::new();
        for key in &self.keys {
            match key {
                Key::Char(c) => raw.push(*c),
                Key::Paste(p) => raw.push_str(&fold_paste(paste, p.id, &p.text)),
                Key::Invalid(_) => raw.push('\u{FFFD}'),
            }
        }
        raw
    }
}

/// 輸入的來源，決定同時到達的多行如何切成項目。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    /// 回合進行中讀到的：同一批多行視為沒有標記的貼上，成為一則（同閒置時的規則）。
    Turn,
    /// 提示框出現前已在終端裡的：逐行，且不受上限拒絕（使用者已按過 Enter）。
    Between { alone: bool },
}

#[derive(Debug, Default)]
struct Queue {
    items: Vec<Item>,
    /// 最近一次按 Enter 因超過上限而沒有排入。
    full: bool,
}

impl Queue {
    /// 從 `bytes`（草稿＋新輸入）切出完整的行放進佇列，回傳剩下的草稿。
    /// `one_row`：輸入列目前只有一列，此時 ↑ 取回佇列。
    fn absorb(&mut self, bytes: &[u8], source: Source, one_row: impl Fn(&str) -> bool) -> Vec<u8> {
        // Ctrl+D 只在閒置的空行有意義：最後按下的留給提示框，其餘忽略。
        let ends_with_eof = bytes.last() == Some(&CTRL_D);
        let mut rest: Vec<u8> = bytes.iter().copied().filter(|&b| b != CTRL_D).collect();
        let mut editor = Editor::reporting_up();
        loop {
            match editor.feed(&rest) {
                Fed::Line(line)
                    if source == Source::Turn
                        && !line.invalid
                        && line.rest.contains(&b'\n')
                        && !line.rest.contains(&ESC)
                        && std::str::from_utf8(&line.rest).is_ok() =>
                {
                    let whole = format!("{}\n{}", plain_text(&line.items), String::from_utf8_lossy(&line.rest));
                    rest.clear();
                    editor.prepend(self.push_burst(whole.trim_end()));
                }
                Fed::Line(line) => {
                    rest = line.rest;
                    editor.prepend(self.push(line.items, source));
                }
                Fed::Up(after) => {
                    rest = after;
                    if one_row(&editor.display()) {
                        let recalled = self.recall(editor.is_empty());
                        editor.prepend(recalled);
                    }
                }
                Fed::Pending | Fed::Eof(_) => break,
            }
        }
        let draft = editor.to_bytes();
        if draft.is_empty() && ends_with_eof { vec![CTRL_D] } else { draft }
    }

    /// 排入一則；超過上限時不排入並交回內容。排入的一般訊息立即開始檢查（SA-346）。
    fn push(&mut self, keys: Vec<Key>, source: Source) -> Vec<Key> {
        let alone = source == Source::Between { alone: true };
        let Some(mut item) = Item::new(keys, alone) else { return Vec::new() };
        if source == Source::Turn && item.kind == Kind::Slash && !item.invalid && run_instant(&item.text) {
            return Vec::new();
        }
        let used: usize = self.items.iter().map(|i| i.text.len()).sum();
        if source == Source::Turn && used + item.text.len() > PRETYPE_BUFFER_MAX {
            self.full = true;
            return item.keys;
        }
        if item.kind == Kind::Message && !alone && !item.invalid {
            item.check = Check::start(&item.text);
        }
        self.items.push(item);
        Vec::new()
    }

    /// 同一批到達的多行：一則；含 `/` 命令時逐行（與閒置時相同）。放不下的部分交回。
    fn push_burst(&mut self, whole: &str) -> Vec<Key> {
        if !whole.lines().any(|l| l.trim_start().starts_with('/')) {
            return self.push(vec![Key::Paste(PasteItem::new(whole.to_string()))], Source::Turn);
        }
        let mut lines = whole.lines();
        while let Some(line) = lines.next() {
            let left = self.push(line.chars().map(Key::Char).collect(), Source::Turn);
            if !left.is_empty() {
                let more = lines.collect::<Vec<_>>().join("\n");
                return if more.is_empty() { left } else { vec![Key::Paste(PasteItem::new(format!("{line}\n{more}")))] };
            }
        }
        Vec::new()
    }

    /// ↑：取出訊息與 `/` 命令，每則一行。`!` 命令只有在沒有其他項目且輸入列為空時才取出。
    /// 輸入列還有字時，結尾附換行以接在草稿前面。
    fn recall(&mut self, input_empty: bool) -> Vec<Key> {
        let only_bang = self.items.iter().all(|i| i.kind == Kind::Bang);
        if self.items.is_empty() || (only_bang && !input_empty) {
            return Vec::new();
        }
        let (taken, kept) = std::mem::take(&mut self.items).into_iter().partition(|i| only_bang || i.kind != Kind::Bang);
        self.items = kept;
        self.full = false;
        // 換行以一段貼上表示，才不會被當成 Enter；Backspace 可刪除。
        let line_break = || Key::Paste(PasteItem::new("\n".to_string()));
        let taken: Vec<Item> = taken;
        let mut keys = Vec::new();
        for (i, item) in taken.into_iter().enumerate() {
            if i > 0 {
                keys.push(line_break());
            }
            keys.extend(item.keys);
        }
        if !input_empty {
            keys.push(line_break());
        }
        keys
    }

    /// D-199：工具批次結束後送出的一般訊息（啟動前預打的除外）；`/` 與 `!` 命令留在佇列。
    /// 遇到換會話或離開的命令就停止：之後的訊息留在佇列（AC-308-06）。
    /// 遇到還在檢查的訊息也停止，順序才不變；等下一次工具批次或回合結束。
    fn take_mid_turn(&mut self) -> Vec<Item> {
        let sent = |i: &Item| i.kind == Kind::Message && !i.alone;
        let end = self.items.iter().position(|i| i.leaves_session() || (sent(i) && !i.ready())).unwrap_or(self.items.len());
        let later = self.items.split_off(end);
        let (taken, kept): (Vec<Item>, Vec<Item>) = std::mem::take(&mut self.items).into_iter().partition(sent);
        self.items = kept;
        self.items.extend(later);
        if !taken.is_empty() {
            self.full = false;
        }
        taken
    }

    /// 下一個回合要處理的項目：前面連續的一般訊息合成一批，命令各自一則。
    /// 還在檢查的，以及與第一則不同樣有（或沒有）檢查的留到下一批。
    fn next_batch(&mut self) -> Vec<Item> {
        self.full = false;
        let joins = |i: &Item| i.kind == Kind::Message && !i.alone;
        let n = match self.items.first() {
            None => 0,
            Some(first) if joins(first) => {
                let checked = first.check.is_some();
                let more = self.items[1..].iter().take_while(|i| joins(i) && i.ready() && i.check.is_some() == checked);
                1 + more.count()
            }
            Some(_) => 1,
        };
        self.items.drain(..n).collect()
    }
}

fn queue() -> MutexGuard<'static, Queue> {
    QUEUE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// 回合中每個監看週期呼叫（持有 stdin 鎖）。`fresh`：這個週期讀到新的輸入。
pub(crate) fn absorb(fresh: bool) {
    let width = bottom_bar::input_width();
    let bytes = stdin_gate::take_pending_bytes();
    let mut queue = queue();
    queue.full &= !fresh;
    let draft = queue.absorb(&bytes, Source::Turn, |text| bottom_bar::fits_one_row(text, width));
    stdin_gate::push_pending(&draft);
}

/// 每次顯示提示框前呼叫：使用底部區時，`stdin_gate` 內完整的行依序排入，草稿留下。
/// 會話第一次呼叫時為啟動前預打的行，各成一個回合。
pub fn absorb_typed_ahead() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    let alone = !STARTED.swap(true, Ordering::SeqCst);
    if !bottom_bar::active() {
        return;
    }
    absorb_between(alone);
}

/// 回合中終端放大、恢復底部區時呼叫：逐行輸出期間完成的行依序排入，各成一則。
pub(crate) fn absorb_lines() {
    absorb_between(false);
}

fn absorb_between(alone: bool) {
    let bytes = stdin_gate::take_pending_bytes();
    let draft = queue().absorb(&bytes, Source::Between { alone }, |_| false);
    stdin_gate::push_pending(&draft);
}

/// D-199：工具批次結束時由 `Agent` 呼叫的函式。取走排隊中的一般訊息，印到對話區（長貼上折疊）並回傳全文；
/// 命令留在佇列。被 hook 擋下的訊息印出理由，不回傳（SA-346）。
pub fn mid_turn_inbox(paste: &PasteState) -> impl Fn() -> InboxFuture + Send + Sync + 'static {
    let paste = paste.clone();
    move || {
        let items = queue().take_mid_turn();
        let taken = !items.is_empty();
        let (mut shown, mut messages) = (Vec::new(), Vec::new());
        for item in items {
            // D-185：含不合法 UTF-8 的項目警告並丟棄，不送給模型（與 `queued::take` 一致）。
            if item.is_invalid() {
                bottom_bar::note(&crate::line_input::invalid_utf8_warning(item.shown()));
                continue;
            }
            let mut contexts = Vec::new();
            if let Some(finished) = item.check.as_ref().map(Check::finish) {
                finished.notices.iter().for_each(|n| bottom_bar::note(n.text()));
                match finished.result {
                    Ok(message) => contexts = message.contexts,
                    Err(refused) => {
                        bottom_bar::note(&refused.message);
                        continue;
                    }
                }
            }
            shown.push(item.folded(&mut paste.clone()));
            messages.push(UserMessage { text: item.text, contexts });
        }
        if taken {
            bottom_bar::refresh_queue();
        }
        if !shown.is_empty() {
            bottom_bar::echo_queued(&shown);
        }
        Box::pin(std::future::ready(messages))
    }
}

/// 取出下一個回合要處理的項目；佇列為空時回傳空的。
pub fn next_batch() -> Vec<Item> {
    queue().next_batch()
}

pub fn is_empty() -> bool {
    queue().items.is_empty()
}

pub fn len() -> usize {
    queue().items.len()
}

/// 佇列第一則還在檢查；完成後才能取出。
pub fn waiting_for_check() -> bool {
    queue().items.first().is_some_and(|i| !i.ready())
}

/// 等待檢查時被中斷：排隊的內容放回輸入列，排在草稿前面；執行中的檢查隨之終止。
/// 監看鍵盤的執行緒必須已結束。逐行輸出時無法編輯放回的字，內容丟棄並回傳 `false`。
pub fn recall_to_input() -> bool {
    let bytes = if bottom_bar::active() { stdin_gate::take_pending_bytes() } else { Vec::new() };
    let mut queue = queue();
    let draft = queue.absorb(&bytes, Source::Between { alone: false }, |_| false);
    let mut editor = Editor::default();
    editor.feed(&draft);
    let recalled = queue.recall(editor.is_empty());
    if !bottom_bar::active() {
        return false;
    }
    editor.prepend(recalled);
    stdin_gate::push_pending(&editor.to_bytes());
    true
}

/// 排隊區要顯示的文字，與「超過上限」提示是否成立。
pub(crate) fn display() -> (Vec<String>, bool) {
    let queue = queue();
    (queue.items.iter().map(|i| i.shown.clone()).collect(), queue.full)
}

#[cfg(test)]
mod tests;
