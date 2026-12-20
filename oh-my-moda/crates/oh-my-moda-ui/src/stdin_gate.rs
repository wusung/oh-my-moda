//! stdin 閘門（SA-118／REQ-109 AC-109-01）。
//!
//! turn 執行中，CLI 的 Esc 監看器會讀 stdin 偵測中斷鍵；turn 內的 y/n 提示
//! （權限、worktree、plan mode）也要讀 stdin。兩者以本模組協調：
//! - 提示一律經 [`read_line`]：先宣告「提示等待中」，監看器看到就不讀 stdin；
//! - 監看器讀到但不是 Esc 的位元組（預先輸入）存入 pending，下一次
//!   [`read_line`]／[`take_pending_line`] 先取用，不遺失使用者輸入。
//!
//! REQ-285：互動 TTY 會話期間 stdin 由 cli 的 raw-mode 行編輯器獨佔（讀鍵執行緒
//! 持續讀取 type-ahead），此時監看器不啟動，提示改由行編輯器讀：cli 進入 raw 時以
//! [`set_reader`] 註冊讀取函式；函式回 `None`（行編輯器未啟用）或從未註冊時走上述
//! pending＋stdin 路徑，非 TTY 行為不變。

use std::io::{self, BufRead};
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicUsize, Ordering};

static PROMPT_WAITING: AtomicUsize = AtomicUsize::new(0);
static PENDING: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static READER: OnceLock<LineReader> = OnceLock::new();

/// 讀一行到 `buf`（含換行），回傳讀到的位元組數；0＝EOF／取消。
/// 回 `None` 表示註冊者目前不接手，改用 stdin。
pub type LineReader = fn(&mut String) -> Option<io::Result<usize>>;

/// 註冊讀取函式（REQ-285 行編輯器；只有第一次生效）。
pub fn set_reader(reader: LineReader) {
    let _ = READER.set(reader);
}

/// 提示等待中的 RAII 標記；存在期間監看器不讀 stdin。
pub struct PromptGuard(());

impl PromptGuard {
    pub fn new() -> Self {
        PROMPT_WAITING.fetch_add(1, Ordering::SeqCst);
        PromptGuard(())
    }
}

impl Default for PromptGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for PromptGuard {
    fn drop(&mut self) {
        PROMPT_WAITING.fetch_sub(1, Ordering::SeqCst);
    }
}

/// 是否有提示正在等待 stdin（監看器據此讓出 stdin）。
pub fn prompt_waiting() -> bool {
    PROMPT_WAITING.load(Ordering::SeqCst) > 0
}

/// 監看器存入讀到的預先輸入位元組（依讀取順序附加）。
pub fn push_pending(bytes: &[u8]) {
    if bytes.is_empty() {
        return;
    }
    lock_pending().extend_from_slice(bytes);
}

/// 取出 pending：回傳 `(位元組, 是否已含完整一行)`。含 `\n` 時只取到第一個 `\n`
///（含），其餘留在 pending；不含時全部取出，呼叫方再從 stdin 讀完該行。
pub fn take_pending_line() -> (Vec<u8>, bool) {
    let mut pending = lock_pending();
    match pending.iter().position(|&b| b == b'\n') {
        Some(pos) => (pending.drain(..=pos).collect(), true),
        None => (std::mem::take(&mut *pending), false),
    }
}

/// pending 是否還有位元組（REQ-091：讀 fd 前先確認，避免較晚的 fd 資料插到 pending 前面）。
pub fn has_pending() -> bool {
    !lock_pending().is_empty()
}

/// 取出全部 pending 位元組（逐鍵讀取的選單用，見 `select_menu`）。
pub fn take_pending_bytes() -> Vec<u8> {
    std::mem::take(&mut *lock_pending())
}

/// 提示用的 `read_line`：已註冊的行編輯器接手時由它讀；否則宣告等待、先取 pending，再從 stdin 讀完該行。
/// 回傳值同 [`std::io::Stdin::read_line`]（本次附加的位元組數）。
pub fn read_line(buf: &mut String) -> io::Result<usize> {
    if let Some(result) = READER.get().and_then(|reader| reader(buf)) {
        return result;
    }
    let _guard = PromptGuard::new();
    let (mut bytes, complete) = take_pending_line();
    if !complete {
        io::stdin().lock().read_until(b'\n', &mut bytes)?;
    }
    let text = String::from_utf8_lossy(&bytes);
    buf.push_str(&text);
    Ok(text.len())
}

fn lock_pending() -> std::sync::MutexGuard<'static, Vec<u8>> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests;
