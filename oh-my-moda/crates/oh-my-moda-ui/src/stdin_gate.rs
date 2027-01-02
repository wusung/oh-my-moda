//! stdin 閘門（SA-118／REQ-109 AC-109-01）。
//!
//! turn 執行中，CLI 的 Esc 監看器會讀 stdin 偵測中斷鍵；turn 內的詢問
//! （權限、worktree、plan mode）也要讀 stdin。兩者以本模組協調：
//! - 詢問一律經 [`ask_line`]（選單為 `select_menu`）：先宣告「提示等待中」，監看器看到就不讀 stdin；
//! - 監看器讀到但不是 Esc 的位元組（預先輸入）存入 pending，主輸入迴圈先取用，不遺失使用者輸入；
//! - 詢問顯示之前輸入的內容移到保留區（D-149），不會成為答案；主輸入迴圈取用時排在 pending 之前。

use std::io::{self, BufRead};
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

mod answer;
pub mod cancel;
#[cfg(unix)]
mod esc_key;
pub mod menu;
pub mod permission;
mod prompt;

pub use prompt::ask_line;
use prompt::cancelled;
pub(crate) use prompt::{Kind, Prompt};

const ESC: u8 = 0x1b;

static PROMPT_WAITING: AtomicUsize = AtomicUsize::new(0);
/// 每次 [`cancel_prompts`] 加一；等待中的詢問發現改變就放棄讀取。
static CANCELS: AtomicUsize = AtomicUsize::new(0);
static TYPED: Mutex<Typed> = Mutex::new(Typed { held: Vec::new(), pending: Vec::new() });
/// 有 turn 正在監看 Esc（見 [`listen_esc`]）。
static ESC_LISTENING: AtomicBool = AtomicBool::new(false);
static ESC_SEEN: AtomicBool = AtomicBool::new(false);
static PROMPT_HOOK: OnceLock<fn(PromptPhase)> = OnceLock::new();
static PROMPT_IDLE: OnceLock<fn()> = OnceLock::new();

/// 使用者已輸入、尚未取用的位元組。`held` 早於 `pending`。
struct Typed {
    /// 保留區：某次詢問顯示之前的輸入，只有主輸入迴圈可取用。
    held: Vec<u8>,
    pending: Vec<u8>,
}

/// 提示的進行階段，傳給 [`set_prompt_hook`] 登記的回呼。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptPhase {
    /// 提示自己讀終端：整行答案，或 `select_menu`。
    Line,
    /// 由固定底部區畫出選單，不回顯按鍵（[`menu`]）。
    Menu,
    Ended,
}

/// 登記提示開始／結束時的回呼（SA-210：暫停／恢復固定底部區）。
/// 巢狀 guard 只在最外層呼叫；只能登記一次。
pub fn set_prompt_hook(hook: fn(PromptPhase)) {
    let _ = PROMPT_HOOK.set(hook);
}

/// 登記詢問等待按鍵期間每 20 ms 呼叫一次的函式（D-252：處理終端縮放）。監看器可能正卡在詢問持有的
/// stdin 鎖，所以由詢問自己呼叫；函式不得讀 stdin。只能登記一次。
pub fn set_prompt_idle(idle: fn()) {
    let _ = PROMPT_IDLE.set(idle);
}

/// 是否已登記提示回呼：登記者負責在提示期間開啟終端 ECHO，提示端不必自己回顯答案。
pub fn prompt_hook_installed() -> bool {
    PROMPT_HOOK.get().is_some()
}

/// 提示等待中的 RAII 標記；存在期間監看器不讀 stdin。
struct PromptGuard(());

impl PromptGuard {
    fn new(phase: PromptPhase) -> Self {
        // 宣告等待的同時清掉轉圈動畫；之後動畫不再輸出（D-163）。
        if crate::progress_line::prompt_begins(|| PROMPT_WAITING.fetch_add(1, Ordering::SeqCst)) == 0 {
            if let Some(hook) = PROMPT_HOOK.get() {
                hook(phase);
            }
        }
        PromptGuard(())
    }
}

impl Drop for PromptGuard {
    fn drop(&mut self) {
        if PROMPT_WAITING.load(Ordering::SeqCst) == 1 {
            if let Some(hook) = PROMPT_HOOK.get() {
                hook(PromptPhase::Ended);
            }
        }
        crate::progress_line::prompt_ends(|| PROMPT_WAITING.fetch_sub(1, Ordering::SeqCst));
    }
}

/// 是否有提示正在等待 stdin（監看器據此讓出 stdin）。
pub fn prompt_waiting() -> bool {
    PROMPT_WAITING.load(Ordering::SeqCst) > 0
}

/// 只通知等待中的詢問放棄讀取，不等它結束。
pub fn request_cancel() {
    CANCELS.fetch_add(1, Ordering::SeqCst);
}

/// turn 被中斷時呼叫：讓仍在等答案的詢問放棄讀取，並等它歸還 stdin 與提示狀態。
/// 讀取在 `spawn_blocking` 執行緒，丟棄 turn future 不會停止它；不取消會吃掉使用者的下一行。
/// 只在已登記提示回呼（固定底部區），或詢問改了終端設定時等待。
pub fn cancel_prompts() {
    request_cancel();
    #[cfg(unix)]
    let must_wait = || prompt_hook_installed() || esc_key::active();
    #[cfg(not(unix))]
    let must_wait = prompt_hook_installed;
    let deadline = Instant::now() + Duration::from_millis(500);
    while must_wait() && prompt_waiting() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// turn 開始（`true`）／結束（`false`）監看 Esc 時呼叫；兩者都清掉先前的按鍵紀錄。
pub fn listen_esc(on: bool) {
    ESC_SEEN.store(false, Ordering::SeqCst);
    ESC_LISTENING.store(on, Ordering::SeqCst);
}

/// 詢問是否讀到 Esc（詢問期間，或移走既有輸入時發現的）：監看器讀不到，由此得知要中斷 turn。
pub fn esc_seen() -> bool {
    ESC_SEEN.load(Ordering::SeqCst)
}

/// 記下詢問讀到的 Esc，或效果相同的拒絕（FR-316-23）：turn 隨後被中斷。沒有 turn 在監看時回傳 `false`。
pub fn report_esc() -> bool {
    let listening = ESC_LISTENING.load(Ordering::SeqCst);
    if listening {
        ESC_SEEN.store(true, Ordering::SeqCst);
    }
    listening
}

/// 拆出 Esc 按鍵：回傳 `(是否按下 Esc, 其餘位元組)`。
/// 單獨的 ESC（位於結尾或緊接另一個 ESC）＝按鍵；`ESC [ A` 等序列原樣保留。
pub fn split_esc(bytes: &[u8]) -> (bool, Vec<u8>) {
    let mut rest = Vec::with_capacity(bytes.len());
    let mut pressed = false;
    for (i, &b) in bytes.iter().enumerate() {
        let next = bytes.get(i + 1);
        if !pressed && b == ESC && (next.is_none() || next == Some(&ESC)) {
            pressed = true;
        } else {
            rest.push(b);
        }
    }
    (pressed, rest)
}

/// 監看器存入讀到的預先輸入位元組（依讀取順序附加）。
pub fn push_pending(bytes: &[u8]) {
    if bytes.is_empty() {
        return;
    }
    lock_typed().pending.extend_from_slice(bytes);
}

/// 就地改寫保留區與 pending，不改變兩者的區分（詢問仍拿不到保留區的字）。
pub fn rewrite_typed(rewrite: impl Fn(&[u8]) -> Vec<u8>) {
    let mut typed = lock_typed();
    typed.held = rewrite(&typed.held);
    typed.pending = rewrite(&typed.pending);
}

/// 把 pending 與隨後的 `later` 依序移到保留區。
fn hold(later: &[u8]) {
    let mut typed = lock_typed();
    let pending = std::mem::take(&mut typed.pending);
    typed.held.extend_from_slice(&pending);
    typed.held.extend_from_slice(later);
}

/// 主輸入迴圈取出一行（保留區在前）：回傳 `(位元組, 是否已含完整一行)`。含 `\n` 時只取到
/// 第一個 `\n`（含），其餘留在 pending；不含時全部取出，呼叫方再從 stdin 讀完該行。
pub fn take_pending_line() -> (Vec<u8>, bool) {
    let mut bytes = take_pending_bytes();
    match bytes.iter().position(|&b| b == b'\n') {
        Some(pos) => {
            lock_typed().pending.splice(..0, bytes.drain(pos + 1..));
            (bytes, true)
        }
        None => (bytes, false),
    }
}

/// 是否有尚未取用的位元組（REQ-092：有預先輸入時不進入焦點監看；REQ-091：讀 fd 前先確認，避免較晚的 fd 資料插到 pending 前面）。
pub fn has_pending() -> bool {
    let typed = lock_typed();
    !typed.held.is_empty() || !typed.pending.is_empty()
}

/// 複製尚未取用的位元組（不取出）：底部區用來畫出 turn 期間已鍵入的文字（SA-210）。
pub fn peek_pending() -> Vec<u8> {
    let typed = lock_typed();
    [typed.held.as_slice(), typed.pending.as_slice()].concat()
}

/// 主輸入迴圈取出全部位元組（保留區在前）。
pub fn take_pending_bytes() -> Vec<u8> {
    let mut typed = lock_typed();
    let mut bytes = std::mem::take(&mut typed.held);
    bytes.append(&mut typed.pending);
    bytes
}

fn lock_typed() -> std::sync::MutexGuard<'static, Typed> {
    TYPED.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests;
