//! 互動畫面的輸出次數：工具執行期間可能寫到終端的程式，印出後呼叫 [`note`]。
//!
//! 工具標頭的標記要在原位更新（REQ-315 FR-315-08），必須知道標頭印出之後有沒有其他輸出。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

static PRINTED: AtomicU64 = AtomicU64::new(0);
static PRINTER: OnceLock<Printer> = OnceLock::new();

/// 收起畫面上暫時的內容後執行一次輸出。
pub type Printer = fn(&mut dyn FnMut());

/// 登記 UI 的處理方式。只有第一次有效。
pub fn set_printer(printer: Printer) {
    let _ = PRINTER.set(printer);
}

/// 執行一次輸出並記下。模型回覆串流期間其他執行緒也可能印出的程式都用這個：
/// 尚未確定的回覆畫在對話區（REQ-315 FR-315-07），直接印出會疊在上面。
pub fn print(write: impl FnOnce()) {
    let mut write = Some(write);
    let mut run = || {
        if let Some(write) = write.take() {
            write();
        }
    };
    match PRINTER.get() {
        Some(printer) => printer(&mut run),
        None => run(),
    }
    note();
}

/// 記下一次輸出，回傳目前的次數。
pub fn note() -> u64 {
    PRINTED.fetch_add(1, Ordering::SeqCst) + 1
}

/// 目前的次數。
pub fn count() -> u64 {
    PRINTED.load(Ordering::SeqCst)
}
