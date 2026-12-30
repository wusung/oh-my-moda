//! `-p` 的提示詞：位置參數與 stdin 合併（REQ-031 FR-031-02）。
//!
//! stdin 不是終端時一律讀取，與 Claude Code 相同：`git diff | ommd -p "review this"` 兩者都送出。
//! 管線開著卻一直沒有資料時最多等 [`LIMIT`]；收到第一筆資料後改為讀到 EOF，沒有上限。

use std::io::{self, ErrorKind, IsTerminal, Read};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(3);
const WARNING: &str = "Warning: no stdin data received in 3s, proceeding without it. If piping from a slow command, \
                       redirect stdin explicitly: < /dev/null to skip, or wait longer.";
const NO_INPUT: &str = "Error: Input must be provided either through stdin or as a prompt argument when using --print";

/// 組出要送給模型的提示詞；兩者都沒有內容時回傳空字串，由呼叫端報錯。`known` 是已經讀好的 stdin。
/// 等不到 stdin 又沒有位置參數，或內容不是 UTF-8 時，印出原因並以 1 結束。
pub fn resolve(positional: &str, known: Option<&str>) -> String {
    let piped = match known {
        Some(text) => text.to_string(),
        None if io::stdin().is_terminal() => String::new(),
        None => match read_within(io::stdin(), LIMIT) {
            Ok(Some(text)) => text,
            Ok(None) => {
                eprintln!("{WARNING}");
                if positional.is_empty() {
                    fail(NO_INPUT);
                }
                String::new()
            }
            // 有位置參數時，stdin 讀不到（例如是目錄）不影響執行；讀到了卻不是文字則不可默默丟掉
            Err(e) if !positional.is_empty() && e.kind() != ErrorKind::InvalidData => String::new(),
            Err(e) => fail(&format!("ommd: error: failed to read stdin as UTF-8: {e}")),
        },
    };
    merge(positional, piped)
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(1)
}

fn merge(positional: &str, piped: String) -> String {
    match (positional.is_empty(), piped.trim()) {
        (true, "") => String::new(),
        // 斜線指令由 stdin 傳入時，檢查沒有去空白的 `piped`：前面有空白（如 "  /help\n"）
        // 不當成指令，原文不變（FR-296-04）；內容用 trim_end() 去掉結尾換行。
        (true, _) if piped.starts_with('/') => piped.trim_end().to_string(),
        (true, _) => piped,
        (false, _) if piped.is_empty() => positional.to_string(),
        (false, _) => format!("{positional}\n{piped}"),
    }
}

/// 讀到 EOF；`limit` 內沒有任何資料也沒有 EOF 時回傳 `None`，之後才到的資料不採用。
/// 讀取放在另一個執行緒：管線的阻塞讀取無法中途取消，逾時後留著它，行程結束時一併消失。
fn read_within(mut source: impl Read + Send + 'static, limit: Duration) -> io::Result<Option<String>> {
    let (tx, rx) = mpsc::channel::<io::Result<Vec<u8>>>();
    std::thread::spawn(move || {
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let part = match source.read(&mut buf) {
                Ok(0) => return,
                Ok(n) => Ok(buf[..n].to_vec()),
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => Err(e),
            };
            if tx.send(part).is_err() {
                return;
            }
        }
    });
    let mut bytes = match rx.recv_timeout(limit) {
        Ok(first) => first?,
        Err(RecvTimeoutError::Timeout) => return Ok(None),
        Err(RecvTimeoutError::Disconnected) => return Ok(Some(String::new())),
    };
    for part in rx {
        bytes.extend(part?);
    }
    String::from_utf8(bytes).map(Some).map_err(|_| io::Error::new(ErrorKind::InvalidData, "stream did not contain valid UTF-8"))
}

#[cfg(test)]
mod tests;
