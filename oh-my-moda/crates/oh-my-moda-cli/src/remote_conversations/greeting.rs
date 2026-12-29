//! 授權後交換對話代號的兩行（REQ-395 FR-395-02）。
//!
//! 用戶端在 `OK` 之後可以先送 `\x04conversation` 或 `\x04conversation <代號>`，
//! 伺服器回覆 `\x04conversation <new|resumed|lost> <代號>`。不送這一行的用戶端
//! （`-p` 與自行連線的程式）沒有代號，斷線後不能接回，其他行為不變。

const WORD: &str = "\u{4}conversation";

/// 這段對話從哪裡來。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    New,
    Resumed,
    /// 附了代號，但對話不存在、已過期或伺服器已重新啟動。
    Lost,
}

/// 用戶端要求的一行，含換行。
pub fn request(code: Option<&str>) -> String {
    code.map_or_else(|| format!("{WORD}\n"), |code| format!("{WORD} {code}\n"))
}

/// 這一行是要求時回傳附上的代號；一般輸入回傳 `None`。
pub fn parse_request(line: &str) -> Option<Option<&str>> {
    let mut words = line.split_whitespace();
    (words.next() == Some(WORD)).then(|| words.next())
}

/// 伺服器回覆的一行，含換行。
pub fn answer(origin: Origin, code: &str) -> String {
    let origin = match origin {
        Origin::New => "new",
        Origin::Resumed => "resumed",
        Origin::Lost => "lost",
    };
    format!("{WORD} {origin} {code}\n")
}

pub fn parse_answer(line: &str) -> Option<(Origin, &str)> {
    let mut words = line.split_whitespace();
    if words.next() != Some(WORD) {
        return None;
    }
    let origin = match words.next()? {
        "new" => Origin::New,
        "resumed" => Origin::Resumed,
        "lost" => Origin::Lost,
        _ => return None,
    };
    Some((origin, words.next()?))
}
