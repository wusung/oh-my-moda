//! REQ-285：會話中途讀一行（權限 y/n、確認提示）的單一入口。
//!
//! 互動 TTY 會話期間 stdin 由 cli 的 raw-mode 行編輯器獨佔（讀鍵執行緒持續讀取
//! type-ahead），直接 `stdin().read_line` 會與它搶資料或永遠等不到。cli 進入 raw
//! 時以 [`set_reader`] 註冊讀取函式；函式回 `None`（行編輯器未啟用）或從未註冊時
//! 退回 `stdin().read_line`，非 TTY 行為不變。

use std::io;
use std::sync::OnceLock;

/// 讀一行到 `buf`（含換行），回傳讀到的位元組數；0＝EOF／取消。
/// 回 `None` 表示註冊者目前不接手，改用 stdin。
pub type LineReader = fn(&mut String) -> Option<io::Result<usize>>;

static READER: OnceLock<LineReader> = OnceLock::new();

/// 註冊讀取函式（只有第一次生效）。
pub fn set_reader(reader: LineReader) {
    let _ = READER.set(reader);
}

/// 讀一行：已註冊且接手時走註冊函式，否則 `stdin().read_line`。
pub fn read_line(buf: &mut String) -> io::Result<usize> {
    if let Some(reader) = READER.get() {
        if let Some(result) = reader(buf) {
            return result;
        }
    }
    io::stdin().read_line(buf)
}
