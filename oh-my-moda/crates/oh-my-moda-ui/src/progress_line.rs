//! 轉圈動畫所在的那一行（D-163）：提示等待輸入期間不輸出，也不清掉提示行。
//!
//! 動畫的「檢查是否有提示＋輸出」與提示的「宣告等待＋清掉動畫」由同一個鎖互斥，因此：
//! - 提示宣告等待之後，動畫不會再輸出；宣告前畫出的動畫已先清掉，提示從空行開始；
//! - 清除只在動畫確實還在畫面上時進行，動畫停止或被中斷都不會清到別人的內容。
//!
//! 鎖只在輸出一行的期間持有，不跨等待輸入，也不跨 `await`。

use crate::stdin_gate::prompt_waiting;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::{Duration, Instant};

const ERASE: &[u8] = b"\r\x1b[2K";
/// 提示結束後隔多久才恢復動畫：讓提示端印完結果（例：`Plan approved.`），被中斷的回合也來得及收掉動畫。
const RESUME_DELAY: Duration = Duration::from_millis(100);

static LINE: Mutex<Line> = Mutex::new(Line { drawn: false, resume_at: None });

struct Line {
    /// 動畫目前在畫面上。
    drawn: bool,
    resume_at: Option<Instant>,
}

impl Line {
    fn draw(&mut self, out: &mut impl Write, now: Instant, text: &str) {
        if self.resume_at.is_some_and(|at| now < at) {
            return;
        }
        self.resume_at = None;
        self.drawn = true;
        emit(out, &[ERASE, text.as_bytes()].concat());
    }

    fn erase(&mut self, out: &mut impl Write) {
        if std::mem::take(&mut self.drawn) {
            emit(out, ERASE);
        }
    }
}

fn emit(out: &mut impl Write, bytes: &[u8]) {
    let _ = out.write_all(bytes).and_then(|()| out.flush());
}

fn lock() -> MutexGuard<'static, Line> {
    LINE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// 重畫動畫；有提示在等待輸入，或 `stopped` 已設定時不輸出。
pub fn draw(stopped: &AtomicBool, text: &str) {
    let mut line = lock();
    if !stopped.load(Ordering::SeqCst) && !prompt_waiting() {
        line.draw(&mut io::stdout(), Instant::now(), text);
    }
}

/// 清掉畫面上的動畫；沒有動畫時不輸出。先設定 `draw` 的 `stopped` 再呼叫，之後就不會再出現。
pub fn erase() {
    lock().erase(&mut io::stdout());
}

/// 清掉畫面上的動畫後執行 `write`；執行期間動畫不會輸出。`write` 不得呼叫本模組。
///
/// 呼叫端可能持有底部區，而 [`unless_prompting`] 的 `paint` 會取得底部區，所以只等一小段時間：
/// 等不到就直接輸出，不會互相等待。
pub fn print_above(write: impl FnOnce()) {
    let mut line = None;
    for _ in 0..50 {
        match LINE.try_lock() {
            Ok(held) => line = Some(held),
            Err(TryLockError::Poisoned(e)) => line = Some(e.into_inner()),
            Err(TryLockError::WouldBlock) => {
                std::thread::sleep(Duration::from_millis(1));
                continue;
            }
        }
        break;
    }
    if let Some(line) = line.as_mut() {
        line.erase(&mut io::stdout());
    }
    write();
}

/// 沒有提示在等待輸入時執行 `paint`；執行期間提示不會開始、動畫不會輸出。
/// 供重畫對話區既有內容使用（工具標記，D-215）。`paint` 不得呼叫本模組或等待輸入。
pub fn unless_prompting(paint: impl FnOnce()) {
    let _line = lock();
    if !prompt_waiting() {
        paint();
    }
}

/// 以 `mark` 宣告提示開始等待，並清掉畫面上的動畫。
pub(crate) fn prompt_begins<T>(mark: impl FnOnce() -> T) -> T {
    let mut line = lock();
    let result = mark();
    line.erase(&mut io::stdout());
    result
}

/// 以 `mark` 宣告提示結束；動畫稍後恢復。
pub(crate) fn prompt_ends<T>(mark: impl FnOnce() -> T) -> T {
    let mut line = lock();
    line.resume_at = Some(Instant::now() + RESUME_DELAY);
    mark()
}

#[cfg(test)]
mod tests;
