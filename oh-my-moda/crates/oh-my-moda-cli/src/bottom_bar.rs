//! 固定底部區（SA-210／REQ-207 FR-207-11、FR-207-14）。
//!
//! 由上到下：進度列、分隔線、輸入列、分隔線、狀態列、模式列。以捲動區域（DECSTBM）
//! 把這幾列留在畫面底部，對話與工具輸出照常 `println!`，只在上方捲動；不使用
//! alternate screen，捲出的內容留在終端的捲動歷史。
//!
//! 游標有兩種狀態：
//! - 停在輸入列（等待輸入）：對話區的游標存於終端的 DECSC；
//! - 停在對話區（turn、指令執行中）：重繪前後以 DECSC／DECRC 存回。
//!
//! 終端大小未知、太小，或 `TERM` 未設／`dumb` 時不啟用，改用 [`legacy`] 的逐行輸出。

pub mod edit;
mod layout;
mod legacy;
mod progress;
mod term;

pub use term::{emergency_restore, KeyMode};

use layout::{Content, Layout};
use oh_my_moda_agent::history::HistoryRecorder;
use oh_my_moda_ui::stdin_gate;
use std::io::{self, IsTerminal, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use term::{AT_INPUT, INSTALLED};

/// 本輪使用底部區（否則逐行輸出）。
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// turn 進行中：Esc 監看器代讀鍵盤，ECHO 關閉。
static BUSY: AtomicBool = AtomicBool::new(false);
static BAR: Mutex<Bar> = Mutex::new(Bar::new());

struct Bar {
    content: Content,
    /// 目前畫面上的底部區；`None`＝要整個重畫。
    drawn: Option<Layout>,
    /// `drawn` 對應的終端大小。
    size: (u16, u16),
    progress: Option<progress::Progress>,
    /// 提示期間（y/n、選單）暫停重繪。
    paused: bool,
    /// 提示期間收起的打字內容。
    draft: Vec<u8>,
    /// 逐行輸出模式：讀到輸入後要補印的狀態列。
    legacy_status: Option<String>,
}

impl Bar {
    const fn new() -> Self {
        let content = Content {
            progress: String::new(),
            label: String::new(),
            input: String::new(),
            status: Vec::new(),
            mode: String::new(),
            draw_caret: false,
        };
        Self { content, drawn: None, size: (0, 0), progress: None, paused: false, draft: Vec::new(), legacy_status: None }
    }

    /// 依目前內容更新畫面：必要時（首次、縮放、Ctrl+Z 後）重設捲動區域，否則只重畫有變的列。
    fn paint(&mut self) {
        let Some(size) = term::size().filter(|s| layout::fits(*s)) else {
            self.release();
            ACTIVE.store(false, Ordering::SeqCst);
            if BUSY.load(Ordering::SeqCst) {
                // 已鍵入的字改留在對話區；之後的字由終端回顯（`sync_echo`）。
                emit(&self.content.input);
            }
            return;
        };
        let new = layout::compose(&self.content, size);
        let at_input = AT_INPUT.load(Ordering::SeqCst);
        let mut out = String::new();
        let installed = INSTALLED.load(Ordering::SeqCst);
        if installed && size != self.size {
            out.push_str(&self.detach(size, at_input));
        }
        let height = new.rows.len() as u16;
        let bottom = size.1 - height;
        let old_rows = match &self.drawn {
            Some(old) if installed && size == self.size => old.rows.clone(),
            _ => Vec::new(),
        };
        if old_rows.len() == new.rows.len() {
            if !at_input {
                out.push_str("\x1b7");
            }
        } else {
            // 換高度：先在對話區讓出空間，再改捲動區域。IND／CUU 不改變欄位置。
            if at_input && !old_rows.is_empty() {
                out.push_str("\x1b8");
            }
            if old_rows.is_empty() {
                out.push_str("\x1b[J");
            }
            let grow = new.rows.len().saturating_sub(old_rows.len());
            if grow > 0 {
                out.push_str(&"\x1bD".repeat(grow));
                out.push_str(&format!("\x1b[{grow}A"));
            }
            out.push_str(&format!("\x1b7\x1b[1;{bottom}r"));
            for row in (size.1 + 1 - old_rows.len() as u16)..=bottom {
                out.push_str(&format!("\x1b[{row};1H\x1b[0m\x1b[2K"));
            }
        }
        let same_height = old_rows.len() == new.rows.len();
        for (i, row) in new.rows.iter().enumerate() {
            if !same_height || old_rows[i] != *row {
                out.push_str(&format!("\x1b[{};1H\x1b[0m\x1b[2K{row}\x1b[0m", bottom + 1 + i as u16));
            }
        }
        if at_input {
            out.push_str(&format!("\x1b[{};{}H", bottom + 1 + new.caret.0, new.caret.1 + 1));
        } else {
            out.push_str("\x1b8");
        }
        emit(&out);
        INSTALLED.store(true, Ordering::SeqCst);
        self.size = size;
        self.drawn = Some(new);
    }

    /// 終端大小變了：取消捲動區域、清掉舊底部區，游標停在對話內容之後。
    fn detach(&self, size: (u16, u16), at_input: bool) -> String {
        let mut out = String::from("\x1b7\x1b[r\x1b8");
        if at_input {
            // 縮放後 DECSC 的位置不可靠；游標仍跟著輸入列，由此往上找底部區第一列。
            let up = self.drawn.as_ref().map_or(0, |old| layout::rows_above_caret(old, size.0));
            out.push('\r');
            if up > 0 {
                out.push_str(&format!("\x1b[{up}A"));
            }
        }
        out.push_str("\x1b[0m\x1b[J");
        out
    }

    /// 等待輸入中放不下底部區：改印逐行提示符。
    fn fall_back(&mut self) {
        legacy::print_prompt(&format!("{}{}", self.content.label, self.content.input));
        self.legacy_status = Some(self.content.mode.clone());
    }

    /// 移除底部區並還原捲動區域。
    fn release(&mut self) {
        let at_input = AT_INPUT.swap(false, Ordering::SeqCst);
        if INSTALLED.swap(false, Ordering::SeqCst) {
            let resized = term::size().is_some_and(|s| s != self.size);
            match (resized, at_input) {
                (true, true) => {
                    let size = term::size().unwrap_or(self.size);
                    emit(&format!("{}\x1b[?25h", self.detach(size, true)));
                }
                _ => emit(term::release_seq(at_input)),
            }
        }
        self.drawn = None;
    }

    /// 提示結束（或 turn 結束時提示仍未歸還）：放回收起的字，恢復重繪。未暫停時不動作。
    fn resume(&mut self) {
        if !std::mem::replace(&mut self.paused, false) {
            return;
        }
        let typed_later = stdin_gate::take_pending_bytes();
        stdin_gate::push_pending(&std::mem::take(&mut self.draft));
        stdin_gate::push_pending(&typed_later);
    }

    /// 游標移到輸入列（對話區游標存入 DECSC）。
    fn enter_input(&mut self) {
        if INSTALLED.load(Ordering::SeqCst) && !AT_INPUT.swap(true, Ordering::SeqCst) {
            emit("\x1b7");
        }
    }

    /// 游標回到對話區。
    fn leave_input(&mut self) {
        if AT_INPUT.swap(false, Ordering::SeqCst) && INSTALLED.load(Ordering::SeqCst) {
            emit("\x1b8");
        }
    }
}

fn bar() -> MutexGuard<'static, Bar> {
    BAR.lock().unwrap_or_else(|e| e.into_inner())
}

/// 一次寫出整段控制序列，避免與其他輸出交錯。
fn emit(seq: &str) {
    let mut out = io::stdout().lock();
    let _ = out.flush();
    let _ = out.write_all(seq.as_bytes());
    let _ = out.flush();
}

/// 本輪是否使用固定底部區。
pub fn active() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

/// 互動會話期間持有；Drop 時還原終端。
pub struct Session(());

/// 互動會話開始時呼叫一次；非 TTY 不做任何事。
pub fn session() -> Session {
    if supported() {
        term::arm();
        stdin_gate::set_prompt_hook(on_prompt);
    }
    Session(())
}

impl Drop for Session {
    fn drop(&mut self) {
        bar().release();
        ACTIVE.store(false, Ordering::SeqCst);
    }
}

fn supported() -> bool {
    let term_ok = std::env::var("TERM").is_ok_and(|t| !t.is_empty() && t != "dumb");
    term_ok && io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// 逐行輸出的唯一原因是終端太小時回傳 `Some(現在是否已放得下)`。
pub fn space_available() -> Option<bool> {
    if !supported() {
        return None;
    }
    term::size().map(layout::fits)
}

/// 顯示提示框前呼叫：決定本輪使用底部區或逐行輸出。
pub fn prepare() -> bool {
    let on = space_available() == Some(true);
    if !on {
        bar().release();
    }
    ACTIVE.store(on, Ordering::SeqCst);
    on
}

/// 顯示提示框並等待輸入。`label` 是輸入列提示符，`mode` 是模式列。
pub fn show_prompt(label: String, mode: String) {
    let mut b = bar();
    if !active() {
        b.content.label = label;
        b.content.mode = mode;
        b.content.input.clear();
        b.fall_back();
        return;
    }
    b.content.label = label;
    b.content.mode = mode;
    b.content.input = edit::Editor::replay(&stdin_gate::peek_pending());
    // 指令輸出可能清過畫面：整個重畫一次。
    if let Some(old) = b.drawn.as_mut() {
        old.rows.iter_mut().for_each(|r| *r = "\0".to_string());
    }
    b.paint();
    b.enter_input();
    b.paint();
    if !active() {
        b.fall_back();
    }
}

/// 等待輸入期間更新輸入列；同時處理縮放與 Ctrl+Z 恢復。
/// 回傳 `false`＝終端已放不下底部區，已改印逐行提示符。
pub fn update_input(text: &str, keys: &KeyMode) -> bool {
    let mut b = bar();
    let resumed = term::take_resumed();
    if resumed {
        keys.apply();
        b.drawn = None;
        b.paint();
        b.enter_input();
    }
    if resumed || b.content.input != text || term::size() != Some(b.size) {
        b.content.input = text.to_string();
        b.paint();
    }
    if !active() {
        b.fall_back();
    }
    active()
}

/// 離開提示框：清空輸入列，游標回到對話區。
pub fn leave_prompt() {
    let mut b = bar();
    if active() && AT_INPUT.load(Ordering::SeqCst) {
        b.content.input.clear();
        b.leave_input();
        b.paint();
    }
}

/// 等待輸入期間在對話區印一行。
pub fn note(text: &str) {
    let mut b = bar();
    let at_input = AT_INPUT.load(Ordering::SeqCst);
    b.leave_input();
    println!("{text}");
    if at_input {
        b.enter_input();
        b.paint();
    }
}

/// 讀到輸入後呼叫：逐行模式補印下分隔線與模式列。
pub fn after_input() {
    if let Some(status) = bar().legacy_status.take() {
        legacy::print_status(&status);
    }
}

/// 在對話區印出送出的使用者訊息（`> `，FR-207-02）；逐行模式已由終端回顯，不重印。
pub fn echo_user(text: &str) {
    if !active() {
        return;
    }
    let clean: String = text.trim().chars().filter(|c| matches!(c, '\n' | '\t') || !c.is_control()).collect();
    if !clean.is_empty() {
        println!("> {}", clean.replace('\n', "\n  "));
    }
}

/// 更新狀態列。
pub fn set_status(lines: Vec<String>) {
    let mut b = bar();
    b.content.status = lines;
    if INSTALLED.load(Ordering::SeqCst) && !b.paused {
        b.paint();
    }
}

/// turn 期間持有；Drop 時恢復 ECHO 與游標。
pub struct Turn(());

/// turn 開始：顯示進度列、關閉 ECHO，由底部區畫出已鍵入的文字。未啟用時回傳 `None`。
pub fn begin_turn(recorder: Option<HistoryRecorder>) -> Option<Turn> {
    if !active() {
        return None;
    }
    BUSY.store(true, Ordering::SeqCst);
    term::set_echo(false);
    oh_my_moda_agent::set_model_progress_in_ui(true);
    let mut b = bar();
    b.progress = Some(progress::Progress::new(recorder));
    b.content.draw_caret = true;
    emit("\x1b[?25l");
    drop(b);
    tick();
    Some(Turn(()))
}

impl Drop for Turn {
    fn drop(&mut self) {
        BUSY.store(false, Ordering::SeqCst);
        oh_my_moda_agent::set_model_progress_in_ui(false);
        let mut b = bar();
        b.resume();
        b.progress = None;
        b.content.progress.clear();
        b.content.draw_caret = false;
        if active() {
            b.paint();
        }
        term::set_echo(true);
        emit("\x1b[?25h");
    }
}

/// turn 期間定期呼叫（Esc 監看器每個週期）：更新進度、已鍵入文字，處理縮放與 Ctrl+Z 恢復。
pub fn tick() {
    if !BUSY.load(Ordering::SeqCst) {
        return;
    }
    let mut b = bar();
    if b.paused || !active() {
        return;
    }
    if term::take_resumed() {
        b.drawn = None;
        emit("\x1b[?25l");
    }
    if let Some(p) = b.progress.as_mut() {
        b.content.progress = p.line();
    }
    b.content.input = edit::Editor::replay(&stdin_gate::peek_pending());
    b.paint();
}

/// Esc 監看器讀鍵前呼叫（持有 stdin 鎖）：提示結束或 Ctrl+Z 恢復後重新關閉 ECHO；
/// 終端縮到放不下底部區時改由終端回顯。
pub fn sync_echo() {
    if BUSY.load(Ordering::SeqCst) {
        term::set_echo(!active());
    }
}

/// y/n 提示與選單開始（`true`）／結束（`false`）：turn 期間暫停底部區，把終端交給提示。
/// 打到一半的字先收起，不會被當成答案，結束後放回。turn 中縮到放不下時同樣適用。
fn on_prompt(waiting: bool) {
    let busy = BUSY.load(Ordering::SeqCst);
    if waiting {
        if !busy {
            return;
        }
        // 等監看器讀完這一週期；之後它看到提示等待中就不再讀 stdin、不再改 termios。
        let stdin = io::stdin().lock();
        let mut b = bar();
        b.paused = true;
        b.draft = stdin_gate::take_pending_bytes();
        term::set_echo(true);
        emit("\x1b[?25h");
        drop(stdin);
    } else {
        // 提示可能比 turn 晚結束：是否還原只看 `paused`，不看 `BUSY`。
        let mut b = bar();
        b.resume();
        if busy && active() {
            emit("\x1b[?25l");
        }
    }
}

#[cfg(test)]
mod tests;
