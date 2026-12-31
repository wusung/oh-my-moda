//! 終端標題（D-206）。名稱可能含控制序列，一律從這裡輸出。

use oh_my_moda_config::terminal_chars::without_hidden;
use std::io::Write;

/// 把終端標題設為 `name`；去掉看不見的字元後是空的就不變。
pub fn set(name: &str) {
    let name = without_hidden(name);
    if !name.is_empty() {
        print!("\x1b]0;{name}\x1b\\");
        let _ = std::io::stdout().flush();
    }
}
