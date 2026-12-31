//! 授權後的回覆格式（SA-047）：以行為單位，每次輸入對應一則回覆。
//!
//! 回覆是零或多行文字，最後一行是結束標示：[`END_OK`]（成功）或 [`END_ERROR`]（失敗）。
//! 內容行若以 [`MARK`] 開頭，前面多加一個 [`MARK`]，因此不會與結束標示混淆。

use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt};

const MARK: char = '\u{4}';
const END_OK: &str = "\u{4}";
const END_ERROR: &str = "\u{4}error";
/// 對話由另一條連線接管（REQ-395 FR-395-06）；之後伺服器關閉連線。
const TAKEN_OVER: &str = "\u{4}taken-over";

/// 用戶端讀到的一行。
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Frame {
    Text(String),
    End { ok: bool },
    TakenOver,
    /// 對方在回覆結束之前關閉連線。
    Disconnected,
}

/// 送出回覆的一段文字；結尾的換行不另成一行。
pub(super) async fn write_text<W: AsyncWrite + Unpin>(writer: &mut W, text: &str) -> std::io::Result<()> {
    let mut out = String::with_capacity(text.len() + 1);
    for line in text.lines() {
        if line.starts_with(MARK) {
            out.push(MARK);
        }
        out.push_str(line);
        out.push('\n');
    }
    writer.write_all(out.as_bytes()).await?;
    writer.flush().await
}

pub(super) async fn write_end<W: AsyncWrite + Unpin>(writer: &mut W, ok: bool) -> std::io::Result<()> {
    let end = if ok { END_OK } else { END_ERROR };
    writer.write_all(format!("{end}\n").as_bytes()).await?;
    writer.flush().await
}

pub(super) async fn write_taken_over<W: AsyncWrite + Unpin>(writer: &mut W) -> std::io::Result<()> {
    writer.write_all(format!("{TAKEN_OVER}\n").as_bytes()).await?;
    writer.flush().await
}

pub(super) async fn read_frame<R: AsyncBufRead + Unpin>(reader: &mut R) -> std::io::Result<Frame> {
    let mut buf = String::new();
    reader.read_line(&mut buf).await?;
    // 沒有換行＝連線在一行中途結束。
    let Some(line) = buf.strip_suffix('\n') else {
        return Ok(if buf.is_empty() { Frame::Disconnected } else { Frame::Text(buf) });
    };
    Ok(match line {
        END_OK => Frame::End { ok: true },
        END_ERROR => Frame::End { ok: false },
        TAKEN_OVER => Frame::TakenOver,
        _ => Frame::Text(line.strip_prefix(MARK).unwrap_or(line).to_string()),
    })
}

#[cfg(test)]
mod tests;
