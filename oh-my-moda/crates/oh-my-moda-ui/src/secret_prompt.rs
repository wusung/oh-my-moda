//! 不回顯地詢問憑證（D-258／REQ-221 NFR-221-01）；`/login`、`ommd auth login`、`ommd setup-token` 共用。
//!
//! 提示只能經 [`Ask::ask`] 印出，而 [`SecretPrompt`] 只有在確認終端已不回顯之後才拿得到，
//! 所以不會先印提示、後關閉回顯。從 [`SecretPrompt::open`] 到結束只有這一個讀取端：
//! - 開啟前已到達的輸入照樣採用（選擇與金鑰可以一次貼上）；
//! - 沒有呼叫 [`Ask::accept`] 就結束時，丟棄所有還沒讀的輸入，不讓金鑰成為下一則訊息或 shell 命令；
//! - 任何結束方式（含 panic、Ctrl+C、終止訊號）都還原終端設定。

use std::io::{BufRead, Write};
use std::time::Duration;

#[cfg(unix)]
#[path = "secret_prompt/unix.rs"]
mod imp;
#[cfg(unix)]
mod signals;
#[cfg(not(unix))]
#[path = "secret_prompt/windows.rs"]
mod imp;

pub use imp::SecretPrompt;

/// 登入流程的預設期限（NFR-221-03）。
pub const TIMEOUT: Duration = Duration::from_secs(5 * 60);

const PASTE_START: &str = "\x1b[200~";
const PASTE_END: &str = "\x1b[201~";

/// 一次詢問的結果。
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    /// 一行輸入，不含換行與 bracketed paste 標記。
    Line(String),
    /// 不是有效的 UTF-8。
    Unreadable,
    /// 輸入已結束或讀取失敗。
    Closed,
    TimedOut,
    /// Ctrl+C。
    Interrupted,
}

/// 印出提示並讀一行。
pub trait Ask {
    fn ask(&mut self, out: &mut dyn Write, prompt: &str) -> Answer;

    /// 結束提示所在的那一列；不回顯時使用者的輸入與 Enter 都看不到，由 `shown` 代替。
    fn end_line(&mut self, out: &mut dyn Write, shown: &str);

    /// 憑證已儲存：之後的輸入留給後續讀取者。
    fn accept(&mut self);
}

/// stdin 不是終端時（管線）逐行讀取。
pub struct PipedLines<'a>(pub &'a mut dyn BufRead);

impl Ask for PipedLines<'_> {
    fn ask(&mut self, out: &mut dyn Write, prompt: &str) -> Answer {
        show(out, prompt);
        let mut line = Vec::new();
        match self.0.read_until(b'\n', &mut line) {
            Ok(n) if n > 0 => decode(line),
            _ => Answer::Closed,
        }
    }

    fn end_line(&mut self, _out: &mut dyn Write, _shown: &str) {}

    fn accept(&mut self) {}
}

/// 丟棄 stdin 終端裡還沒讀的輸入；用在憑證讀完之後才失敗的情況。stdin 不是終端時不動作。
pub fn discard_typed() {
    drop(SecretPrompt::open(Duration::ZERO));
}

fn show(out: &mut dyn Write, text: &str) {
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}

fn decode(line: Vec<u8>) -> Answer {
    match String::from_utf8(line) {
        Ok(text) => Answer::Line(text.trim_end_matches(['\n', '\r']).replace(PASTE_START, "").replace(PASTE_END, "")),
        Err(_) => Answer::Unreadable,
    }
}

#[cfg(all(test, unix))]
mod tests;
