//! 固定底部區（SA-210／REQ-207 FR-207-11、FR-207-14）。
//!
//! 由上到下：排隊中的訊息（有才顯示，D-198）、進度列、分隔線、輸入列、分隔線、狀態列、模式列。以捲動區域（DECSTBM）
//! 把這幾列留在畫面底部，對話與工具輸出照常 `println!`，只在上方捲動；不使用
//! alternate screen，捲出的內容留在終端的捲動歷史。
//!
//! 游標有兩種狀態：
//! - 停在輸入列（等待輸入）：對話區的游標存於終端的 DECSC；
//! - 停在對話區（turn、指令執行中）：重繪前後以 DECSC／DECRC 存回。
//!
//! 終端大小未知、太小，或 `TERM` 未設／`dumb` 時不啟用，改用 [`legacy`] 的逐行輸出。

mod divider;
pub mod edit;
mod layout;
mod legacy;
mod live;
mod menu;
pub mod mode_line;
mod question;
mod queue;
mod resize;
mod term;

pub(crate) use live::{can_show_live, finish_live};
pub use question::set_question;
pub use resize::{can_return, leave_lines};
pub use term::{emergency_restore, set_bracketed_paste, KeyMode};

use crate::{dialogue, input_queue};
use layout::{Content, Layout};
use oh_my_moda_agent::terminal_text::strip_terminal_controls;
use oh_my_moda_config::terminal_output;
use oh_my_moda_ui::stdin_gate::{self, PromptPhase};
use oh_my_moda_ui::theme::ColorDepth;
use std::io::{self, IsTerminal, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use term::{AT_INPUT, INSTALLED};

/// 本輪使用底部區（否則逐行輸出）。
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// turn 進行中：Esc 監看器代讀鍵盤，ECHO 關閉。
pub static BUSY: AtomicBool = AtomicBool::new(false);
static BAR: Mutex<Bar> = Mutex::new(Bar::new());

struct Bar {
    content: Content,
    /// 目前畫面上的底部區；`None`＝要整個重畫。
    drawn: Option<Layout>,
    /// `drawn` 對應的終端大小，以及當時收到的縮放次數。
    size: (u16, u16),
    resizes: u64,
    /// 游標已畫在輸入列（`AT_INPUT` 之後至少重繪過一次）。
    on_caret: bool,
    /// 提示期間（y/n、選單）暫停重繪。
    paused: bool,
    /// 逐行輸出模式：等待輸入的提示框。
    lines: Option<resize::Lines>,
    /// 回合中改為逐行輸出，或以逐行輸出開始回合時的輸出次數。
    echoed_at: u64,
    /// 下一次重繪時接著寫進對話區的列（FR-315-07）。
    dialogue: String,
    /// 回覆尚未確定的部分，畫在對話區游標的位置（`live`）。
    preview: Vec<String>,
    /// 目前畫面上的暫時區。
    shown: Vec<String>,
}

impl Bar {
    const fn new() -> Self {
        let content = Content {
            progress: String::new(),
            label: String::new(),
            name: None,
            input: edit::Shown { text: String::new(), caret: 0 },
            queue: Vec::new(),
            queue_full: false,
            asking: false,
            menu: None,
            question: None,
            status: Vec::new(),
            mode: String::new(),
            draw_caret: false,
            depth: ColorDepth::None,
        };
        Self {
            content,
            drawn: None,
            size: (0, 0),
            resizes: 0,
            on_caret: false,
            paused: false,
            lines: None,
            echoed_at: 0,
            dialogue: String::new(),
            preview: Vec::new(),
            shown: Vec::new(),
        }
    }

    /// 取得目前的草稿與排隊項目。
    fn load_input(&mut self) {
        let width = layout::input_width(&self.content.label, self.size.0);
        self.content.input = edit::Editor::replay(&stdin_gate::peek_pending(), width);
        (self.content.queue, self.content.queue_full) = input_queue::display();
    }

    /// 更新模式列（REQ-315 FR-315-10），回傳是否有變。詢問核准時按 Esc 不會中斷，不顯示提示。
    fn refresh_mode(&mut self) -> bool {
        let working = BUSY.load(Ordering::SeqCst) && !self.content.asking;
        let Some(mode) = mode_line::current(working).filter(|mode| *mode != self.content.mode) else { return false };
        self.content.mode = mode;
        true
    }

    /// 依目前內容更新畫面：必要時（首次、縮放、Ctrl+Z 後）重設捲動區域，否則只重畫有變的列。
    fn paint(&mut self) {
        // 整次重繪只用這一份大小；次數先讀，之後才縮放的話下一次會再重畫。
        let (resizes, size) = (term::resizes(), term::size());
        let Some(size) = size.filter(|s| layout::fits(*s)) else { return self.give_up(size) };
        let same = size == self.size && resizes == self.resizes;
        self.content.depth = dialogue::depth();
        self.refresh_mode();
        let new = layout::compose(&self.content, size);
        let at_input = AT_INPUT.load(Ordering::SeqCst);
        let mut out = String::new();
        let installed = INSTALLED.load(Ordering::SeqCst);
        if installed && !same {
            out.push_str(&self.detach(size, at_input));
        }
        let height = new.rows.len() as u16;
        let bottom = size.1 - height;
        let old_rows = match &self.drawn {
            Some(old) if installed && same => old.rows.clone(),
            _ => Vec::new(),
        };
        if old_rows.is_empty() {
            self.shown.clear(); // `detach`、`release` 與下面的 ED 都會清到畫面底部
        }
        let preview = if at_input { Vec::new() } else { layout::preview(&self.preview, size, new.rows.len()) };
        let redraw = preview != self.shown || old_rows.len() != new.rows.len() || !self.dialogue.is_empty();
        if redraw {
            out.push_str(&self.erase_preview());
        }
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
            out.push_str(&std::mem::take(&mut self.dialogue));
            if redraw {
                out.push_str(&self.draw_preview(preview));
            }
        }
        emit(&out);
        INSTALLED.store(true, Ordering::SeqCst);
        term::HIDDEN.store(false, Ordering::SeqCst);
        (self.size, self.resizes, self.on_caret) = (size, resizes, at_input);
        self.drawn = Some(new);
    }

    /// 終端大小變了：取消捲動區域、清掉舊底部區，游標停在對話內容之後。
    fn detach(&self, size: (u16, u16), at_input: bool) -> String {
        terminal_output::note(); // 對話內容可能已重新折行
        let mut out = String::from("\x1b7\x1b[r\x1b8");
        if at_input && self.on_caret {
            // 縮放後 DECSC 的位置不可靠；游標仍跟著輸入列，由此往上找底部區第一列。
            let up = self.drawn.as_ref().map_or(0, |old| layout::rows_above_caret(old, size.0));
            out.push('\r');
            if up > 0 {
                out.push_str(&format!("\x1b[{up}A"));
            }
        }
        out.push_str(resize::CLEAR_BELOW);
        out
    }

    /// 移除底部區並還原捲動區域。`size` 為目前的終端大小。
    fn release(&mut self, size: Option<(u16, u16)>) {
        terminal_output::note();
        let at_input = AT_INPUT.swap(false, Ordering::SeqCst);
        let hidden = term::HIDDEN.swap(false, Ordering::SeqCst);
        if INSTALLED.swap(false, Ordering::SeqCst) || hidden {
            match size.filter(|s| at_input && (*s != self.size || term::resizes() != self.resizes)) {
                Some(size) => emit(&format!("{}\x1b[?25h", self.detach(size, true))),
                None => emit(term::release_seq(at_input)),
            }
        }
        self.drawn = None;
        self.on_caret = false;
        self.shown.clear();
    }

    /// 游標移到輸入列（對話區游標存入 DECSC）。
    fn enter_input(&mut self) {
        if INSTALLED.load(Ordering::SeqCst) && !AT_INPUT.swap(true, Ordering::SeqCst) {
            emit("\x1b7");
        }
    }

    /// 游標回到對話區。
    fn leave_input(&mut self) {
        self.on_caret = false;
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
    oh_my_moda_agent::set_assistant_renderer(crate::render::assistant_reply); // REQ-315 FR-315-06
    if supported() {
        term::arm();
        oh_my_moda_agent::live_reply::set_live_reply(crate::live_reply::on_event);
        oh_my_moda_agent::set_marker_repaint(repaint_marker);
        oh_my_moda_agent::set_user_echo(echo_user);
        terminal_output::set_printer(live::print_above);
        stdin_gate::set_prompt_hook(on_prompt);
        stdin_gate::menu::set_menu_host(menu::host());
        stdin_gate::set_prompt_idle(resize::tick_prompt);
    }
    Session(())
}

impl Drop for Session {
    fn drop(&mut self) {
        bar().release(term::size());
        ACTIVE.store(false, Ordering::SeqCst);
        term::set_echo(true); // SA-303 A.6：離開會話後 shell 回顯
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
    resize::wait_settled();
    let on = space_available() == Some(true);
    if !on {
        bar().release(term::size());
    }
    ACTIVE.store(on, Ordering::SeqCst);
    // 不使用底部區時恢復終端回顯（逐行模式）；使用時由 `quiet_idle` 在讀完預打輸入後才關閉。
    if !on {
        term::set_echo(true);
    }
    on
}

/// 底部區使用時關閉閒置輸入的回顯（SA-303 A.6）。須在讀完預打的輸入之後呼叫：先關 ICANON，
/// 核心緩衝區裡預打的 Ctrl+D 會變成 NUL 而遺失（AC-285-07）。
pub fn quiet_idle() {
    if active() {
        term::set_echo(false);
    }
}

/// 顯示提示框並等待輸入。`label` 是輸入列提示符，`name` 是會話名稱（上分隔線），`mode` 是模式列。
pub fn show_prompt(label: String, name: Option<&str>, mode: String) {
    // SA-303 A.5：測試用 panic，只在 debug_assertions 建置有效，不進入出版執行檔。
    // OMMD_TEST_PANIC=<n>：第 n 次顯示提示框時 panic（未設定或非數字時為 1）。
    #[cfg(debug_assertions)]
    if let Some(v) = std::env::var_os("OMMD_TEST_PANIC") {
        static PROMPTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let at = v.to_str().and_then(|s| s.trim().parse::<usize>().ok()).unwrap_or(1);
        if PROMPTS.fetch_add(1, Ordering::SeqCst) + 1 == at {
            panic!("OMMD_TEST_PANIC: 測試用 panic（REQ-285 AC-285-08(f)）");
        }
    }
    let mut b = bar();
    b.content.label = label;
    b.content.name = name.map(str::to_string);
    b.content.mode = mode;
    if !active() {
        // 打到一半的字會與之後打的字一起送出，也要顯示；已完成的行接著就會處理。
        let typed = stdin_gate::peek_pending();
        let width = layout::input_width(&b.content.label, b.size.0);
        b.content.input = if typed.contains(&b'\n') { edit::Shown::default() } else { edit::Editor::replay(&typed, width) };
        b.fall_back();
        return;
    }
    b.load_input();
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
pub fn update_input(input: &edit::Shown, keys: &KeyMode) -> bool {
    let mut b = bar();
    let resumed = term::take_resumed();
    if resumed {
        keys.apply();
        b.drawn = None;
        b.paint();
        b.enter_input();
    }
    // 打字立即顯示；只是縮放時，等停下來再重畫。
    let typed = b.content.input != *input;
    if !resumed && !typed && b.resized() && !resize::settled() {
        return true;
    }
    if b.refresh_mode() || resumed || typed || b.resized() {
        b.content.input = input.clone();
        b.paint();
    }
    if !active() {
        resize::test_stop("before");
        b.fall_back();
        resize::test_stop("after");
    }
    active()
}

/// 離開提示框：清空輸入列，游標回到對話區。
pub fn leave_prompt() {
    let mut b = bar();
    if active() && AT_INPUT.load(Ordering::SeqCst) {
        b.content.input = edit::Shown::default();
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

/// 送出 `/` 或 `!` 命令前呼叫：命令可能讀整行（`/resume`、`/copy`）或啟動子程序，須開啟回顯（SA-303 A.6）。
/// 命令做完回到 [`prepare`] 時會再關閉。
pub fn command_echo() {
    term::set_echo(true);
}

/// 離開按鍵模式、改為逐行輸入時呼叫：開啟回顯與行緩衝。先關再開，核心才會把切換期間收到、
/// 還不成一行的字交出來（D-325）。
pub fn enter_line_mode() {
    term::set_echo(false);
    term::set_echo(true);
}

/// 讀到輸入後呼叫：逐行模式補印下分隔線與模式列。
pub fn after_input() {
    if let Some(lines) = bar().lines.take() {
        legacy::print_status(&lines.status);
    }
}

/// 接著處理排隊項目時代替 [`show_prompt`]：更新底部區，不顯示閒置提示框。
pub fn show_between_turns(label: String, name: Option<&str>, mode: String) {
    let mut b = bar();
    b.content.label = label;
    b.content.name = name.map(str::to_string);
    b.content.mode = mode;
    if active() {
        b.load_input();
        b.paint();
    }
}

/// 佇列在回合之間被取走後重畫排隊區。
pub fn refresh_queue() {
    let mut b = bar();
    b.load_input();
    if INSTALLED.load(Ordering::SeqCst) {
        b.paint();
    }
}

/// 工作中完成的行是否放進 `input_queue`（否則逐行處理，FR-308-09）。
pub(crate) fn queues_input() -> bool {
    BUSY.load(Ordering::SeqCst) && active()
}

/// 輸入列目前可用的欄數。
pub(crate) fn input_width() -> usize {
    let b = bar();
    layout::input_width(&b.content.label, b.size.0)
}

/// 取出並清空輸入列草稿。縮小到放不下底部區時，未送出的草稿須留在輸入管道，
/// 讓後續輸入能與它合併（例如「dr」+「aft」=「draft」）。
pub fn take_input_draft() -> Vec<u8> {
    let mut b = bar();
    std::mem::take(&mut b.content.input).text.into_bytes()
}

pub(crate) fn fits_one_row(text: &str, width: usize) -> bool {
    oh_my_moda_ui::line_editor::rows::wrap(text, width).len() == 1
}

/// 在對話區印出送出的使用者訊息（REQ-315 FR-315-02）；逐行模式已由終端回顯，不重印。
pub fn echo_user(text: &str) {
    if active() {
        echo_queued(&[text]);
    }
}

/// 在對話區印出由佇列送出的訊息，各則之間空一列；排入時終端沒有回顯，逐行模式也要印。
pub fn echo_queued<S: AsRef<str>>(texts: &[S]) {
    let cols = term::size().map_or(80, |(cols, _)| cols as usize);
    let shown = |text: &S| {
        let text = strip_terminal_controls(text.as_ref());
        (!text.trim().is_empty()).then(|| dialogue::user_message(text.trim(), cols, dialogue::depth()))
    };
    let shown: Vec<String> = texts.iter().filter_map(shown).collect();
    if !shown.is_empty() {
        println!("{}", shown.join("\n\n"));
        oh_my_moda_agent::user_message_shown();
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

/// turn 開始：顯示進度列、關閉 ECHO，由底部區畫出已鍵入的文字。終端太小時維持逐行輸出，
/// 期間放大就啟用（`sync_echo`）；因其他原因未啟用時回傳 `None`。
pub fn begin_turn() -> Option<Turn> {
    if !active() {
        space_available()?;
        bar().echoed_at = terminal_output::count();
        BUSY.store(true, Ordering::SeqCst);
        return Some(Turn(()));
    }
    BUSY.store(true, Ordering::SeqCst);
    term::set_echo(false);
    oh_my_moda_agent::set_model_progress_in_ui(true);
    let mut b = bar();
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
        b.paused = false; // 提示可能仍未歸還
        b.content.asking = false;
        b.content.menu = None;
        b.content.progress.clear();
        b.content.draw_caret = false;
        b.preview.clear();
        if active() && !b.hide_while_resizing() {
            b.load_input();
            b.paint();
        }
        // SA-303 A.6（AC-285-04）：底部區仍在用時 ECHO 維持關閉。完成列與提示框之間、閒置讀鍵開始之前，
        // 打的字不得由終端回顯；與 `sync_echo` 相同，只有底部區不在用時才恢復。
        term::set_echo(!active());
        emit("\x1b[?25h");
    }
}

/// turn 期間定期呼叫（Esc 監看器每個週期）：更新進度、已鍵入文字，處理縮放與 Ctrl+Z 恢復。
pub fn tick() {
    if !BUSY.load(Ordering::SeqCst) {
        return;
    }
    let mut b = bar();
    if b.paused {
        return;
    }
    if !active() {
        return b.write_live(); // 回覆顯示到一半時終端變得太小
    }
    if b.hide_while_resizing() {
        return b.write_live();
    }
    if term::take_resumed() {
        terminal_output::note(); // 停止期間 shell 印過字
        b.drawn = None;
        emit("\x1b[?25l");
    }
    b.content.progress = crate::turn_status::progress_line();
    b.load_input();
    b.load_live();
    b.paint();
}

/// 重畫游標上方那一列的第一格（工具標記，REQ-315 FR-315-08）。`printed` 是該列印出時的輸出次數；
/// 之後有其他輸出、提示、縮放或 Ctrl+Z，或底部區沒有在使用時都不重畫。
fn repaint_marker(marker: &str, printed: u64) {
    let b = bar(); // 持有期間底部區不會重畫
    let shown = active() && BUSY.load(Ordering::SeqCst) && INSTALLED.load(Ordering::SeqCst) && b.drawn.is_some();
    let moved = b.paused || AT_INPUT.load(Ordering::SeqCst) || term::resumed() || b.resized();
    if shown && !moved && terminal_output::count() == printed {
        emit(&format!("\r\x1b[A{marker}\r\x1b[B"));
    }
}

/// Esc 監看器讀鍵前呼叫（持有 stdin 鎖）：提示結束或 Ctrl+Z 恢復後重新關閉 ECHO；
/// 終端縮到放不下底部區時改由終端回顯，放大後恢復底部區。
pub fn sync_echo() {
    if BUSY.load(Ordering::SeqCst) {
        if !active() && can_return() {
            resize::resume_turn();
        }
        term::set_echo(!active());
    }
}

/// y/n 提示與選單開始、結束：turn 期間暫停底部區，把終端交給提示。核准選單由底部區自己畫，不回顯按鍵。
/// 打到一半的字由 `stdin_gate` 移到保留區，不會被當成答案，結束後照常顯示。turn 中縮到放不下時同樣適用。
fn on_prompt(phase: PromptPhase) {
    let busy = BUSY.load(Ordering::SeqCst);
    terminal_output::note();
    if phase != PromptPhase::Ended {
        if !busy {
            if phase == PromptPhase::Line {
                term::set_echo(true); // SA-303 A.6：詢問要看得到答案
            }
            return;
        }
        // 等監看器讀完這一週期；之後它看到提示等待中就不再讀 stdin、不再改 termios。
        let stdin = io::stdin().lock();
        let mut b = bar();
        b.content.asking = true;
        b.preview.clear(); // 暫時區不與詢問同時顯示
        if active() {
            b.paint(); // 模式列也要拿掉 `esc to interrupt`
        }
        b.paused = true;
        if phase == PromptPhase::Line {
            term::set_echo(true);
            emit("\x1b[?25h");
        }
        drop(stdin);
    } else {
        let mut b = bar();
        b.paused = false;
        b.content.asking = false;
        let menu = b.content.menu.take().is_some();
        if busy && active() {
            emit("\x1b[?25l");
            if menu && !b.hide_while_resizing() {
                b.content.progress = crate::turn_status::progress_line();
                b.paint(); // 選項立即從畫面移除
            }
        }
        drop(b);
        if busy {
            term::set_echo(!active()); // SA-303 A.6：回合中詢問結束後依底部區是否在用決定回顯；回合外維持開啟，同一命令的下一個詢問才看得到輸入
        }
    }
}

#[cfg(test)]
mod tests;
