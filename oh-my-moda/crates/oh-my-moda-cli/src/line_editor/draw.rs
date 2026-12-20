//! REQ-285 重繪：行編輯器寫到終端的控制序列。游標固定在行尾，回顯與抹除都是
//! 增量輸出（不重印提示），模型輸出期間不寫任何東西（FR-285-04）。

use std::io::{self, Write};

/// 換行（raw 下保留 OPOST，`\r\n` 與核心轉換結果一致）。
pub const NEWLINE: &str = "\r\n";

/// 清除游標之後到行尾（抹掉提示訊息）。
pub const CLEAR_TO_EOL: &str = "\x1b[K";

/// 抹除行尾 `width` 欄：退格、空白覆蓋、再退格。
pub fn erase(width: usize) -> String {
    let back = "\x08".repeat(width);
    format!("{back}{}{back}", " ".repeat(width))
}

/// 在游標後方顯示提示，游標留在原位（DECSC／DECRC），下次按鍵以 [`CLEAR_TO_EOL`] 清除。
pub fn hint(msg: &str) -> String {
    format!("\x1b7  {msg}\x1b8")
}

/// 寫到 stdout 並 flush；寫入失敗忽略（終端已關閉時無處可報）。
pub fn out(s: &str) {
    if s.is_empty() {
        return;
    }
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(s.as_bytes());
    let _ = stdout.flush();
}

#[cfg(test)]
mod tests;
