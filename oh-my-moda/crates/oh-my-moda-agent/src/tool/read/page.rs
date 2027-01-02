//! SA-313：Read 的分頁、行號與輸出上限（REQ-250 FR-250-01、REQ-294 FR-294-06）。
//!
//! - 沒有指定範圍：檔案超過 256 KB 報錯；超過 token 上限時回傳第一頁與 `PARTIAL view` 提示。
//! - 有指定範圍：逐行讀取，不把整檔載入記憶體；結果超過 token 上限報錯。
//! - 單行就超過上限一律報錯，不截斷。

use crate::history::tokens_for_chars;
use crate::tool::output_limit;
use anyhow::{anyhow, bail, Context, Result};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;

/// 沒有指定範圍時可讀取的檔案大小上限。
const MAX_FILE_BYTES: u64 = 256 * 1024;
const DEFAULT_MAX_TOKENS: u64 = 25_000;
pub const MAX_TOKENS_ENV: &str = "CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS";
const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";

/// 解析 token 上限的環境變數值；只採用正整數，其餘用預設。
pub fn parse_max_tokens(value: Option<&str>) -> u64 {
    value
        .and_then(|v| v.trim().parse().ok())
        .filter(|n| *n > 0)
        .unwrap_or(DEFAULT_MAX_TOKENS)
}

/// 模型指定的範圍；兩者都是 `None` 表示讀整檔。
#[derive(Debug, Clone, Copy, Default)]
pub struct Range {
    /// 起始行號，從 1 起算；0 視為 1。
    pub offset: Option<u64>,
    pub limit: Option<u64>,
}

/// Read 的結果。`notice` 只在回傳部分內容時出現，與檔案內容分開。
#[derive(Debug, PartialEq, Eq)]
pub struct Output {
    pub content: String,
    pub notice: Option<String>,
}

/// 讀取 `path`，每行輸出為「行號＋Tab＋內容」。
pub fn read_file(path: &Path, range: Range, max_tokens: u64) -> Result<Output> {
    let file = File::open(path).with_context(|| format!("Cannot open {}", path.display()))?;
    if file.metadata()?.is_dir() {
        bail!("Path is a directory, not a file: {}", path.display());
    }
    if range.offset.is_none() && range.limit.is_none() {
        read_whole(file, max_tokens)
    } else {
        read_range(BufReader::new(file), range, max_tokens)
    }
}

fn read_whole(file: File, max_tokens: u64) -> Result<Output> {
    let mut bytes = Vec::new();
    // 以實際讀到的量判斷，/proc 這類回報大小為 0 的檔案也受限。
    file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        bail!(
            "File content exceeds the maximum size of 256 KB for reading a whole file. \
             Use the offset and limit parameters to read part of it, or use the grep tool to search for specific content."
        );
    }
    std::str::from_utf8(&bytes).map_err(|_| not_utf8())?;

    let page = match take_page(bytes.as_slice(), 1, None, max_tokens)? {
        Taken::Page(page) => page,
        Taken::PastEnd { total } => return Ok(past_end(1, total)),
    };
    if page.end == End::Done {
        return Ok(Output { content: page.text, notice: None });
    }
    if page.lines == 0 {
        return Err(line_too_long(1, max_tokens));
    }
    let next = page.lines + 1;
    let next_lines = match take_page(bytes.as_slice(), next, None, max_tokens)? {
        Taken::Page(p) => p.lines.max(1),
        Taken::PastEnd { .. } => 1,
    };
    let total = count_lines(&bytes);
    let notice = format!(
        "PARTIAL view: showing lines 1-{shown} ({shown} of {total} lines) because the whole file exceeds {max_tokens} tokens. \
         To continue, call read with offset={next} limit={next_lines}.",
        shown = page.lines
    );
    Ok(Output { content: page.text, notice: Some(notice) })
}

fn read_range(reader: impl BufRead, range: Range, max_tokens: u64) -> Result<Output> {
    let offset = range.offset.unwrap_or(1).max(1);
    let page = match take_page(reader, offset, range.limit, max_tokens)? {
        Taken::Page(page) => page,
        Taken::PastEnd { total } => return Ok(past_end(offset, total)),
    };
    match page.end {
        End::Done => Ok(Output { content: page.text, notice: None }),
        End::OverLimit if page.lines == 0 => Err(line_too_long(offset, max_tokens)),
        End::OverLimit => Err(anyhow!(
            "The requested range exceeds the maximum of {max_tokens} tokens. \
             Use a smaller range (offset={offset} limit={} fits), or use the grep tool to search for specific content.",
            page.lines
        )),
    }
}

fn past_end(offset: u64, total: u64) -> Output {
    Output { content: no_content(offset, Some(total)), notice: None }
}

/// 沒有任何一行可回傳時的說明；`total` 是檔案的行數，不知道時為 `None`。
pub(crate) fn no_content(offset: u64, total: Option<u64>) -> String {
    match total {
        Some(0) => "The file exists but is empty (0 lines).".to_string(),
        Some(total) => format!("No content at offset {offset}: the file has only {total} lines."),
        None => format!("No content at offset {offset}."),
    }
}

/// hook 改寫後的內容（SA-346）：加上行號，超過 token 上限時存檔。
pub(crate) fn number_lines(content: &str, start: u64) -> String {
    let rows = content.split('\n').zip(start..).map(|(line, number)| format!("{number}\t{line}"));
    let text = rows.collect::<Vec<_>>().join("\n");
    let max_tokens = parse_max_tokens(std::env::var(MAX_TOKENS_ENV).ok().as_deref());
    match output_limit::blocking_current().or_else(|| output_limit::current()) {
        Some(context) if tokens_for_chars(text.chars().count() as u64) > max_tokens => {
            let max_chars = usize::try_from(max_tokens.saturating_mul(4)).unwrap_or(usize::MAX);
            output_limit::save_excerpt(&context.results, "read", &text, max_chars)
        }
        _ => text,
    }
}

fn line_too_long(line: u64, max_tokens: u64) -> anyhow::Error {
    anyhow!(
        "Line {line} alone exceeds the maximum of {max_tokens} tokens and is not returned. \
         Use the grep tool to search for specific content, or continue after it with offset={}.",
        line.saturating_add(1)
    )
}

fn not_utf8() -> anyhow::Error {
    anyhow!("File is not valid UTF-8 text")
}

#[derive(Debug, PartialEq, Eq)]
enum End {
    /// 到檔尾或已取滿 `limit` 行。
    Done,
    /// 下一行放不進 token 上限。
    OverLimit,
}

struct Page {
    text: String,
    lines: u64,
    end: End,
}

enum Taken {
    Page(Page),
    PastEnd { total: u64 },
}

/// 從第 `offset` 行起取行，直到檔尾、`limit` 行或 token 上限。
fn take_page(mut reader: impl BufRead, offset: u64, limit: Option<u64>, max_tokens: u64) -> Result<Taken> {
    for skipped in 0..offset - 1 {
        if !skip_line(&mut reader)? {
            return Ok(Taken::PastEnd { total: skipped });
        }
    }
    // 一個字元最多 4 bytes、一個 token 估 4 字元；超過這個長度的行必定放不下。
    let max_line_bytes = usize::try_from(max_tokens.saturating_mul(16)).unwrap_or(usize::MAX);
    let mut page = Page { text: String::new(), lines: 0, end: End::Done };
    let mut chars = 0u64;
    while limit.is_none_or(|n| page.lines < n) {
        let number = offset + page.lines;
        let mut line = match next_line(&mut reader, max_line_bytes)? {
            Line::Eof if page.lines == 0 => return Ok(Taken::PastEnd { total: offset - 1 }),
            Line::Eof => break,
            Line::TooLong => {
                page.end = End::OverLimit;
                break;
            }
            Line::Bytes(line) => line,
        };
        if number == 1 && line.starts_with(UTF8_BOM) {
            // Edit 比對時也會去掉 BOM。
            line.drain(..UTF8_BOM.len());
        }
        let line = String::from_utf8(line).map_err(|_| not_utf8())?;
        let separator = if page.lines == 0 { "" } else { "\n" };
        let row = format!("{separator}{number}\t{line}");
        chars += row.chars().count() as u64;
        if tokens_for_chars(chars) > max_tokens {
            page.end = End::OverLimit;
            break;
        }
        page.text.push_str(&row);
        page.lines += 1;
    }
    Ok(Taken::Page(page))
}

enum Line {
    Eof,
    TooLong,
    Bytes(Vec<u8>),
}

/// 讀一行並去掉行尾的 `\n` 或 `\r\n`；超過 `max_bytes` 就停止，不繼續累積。
fn next_line(reader: &mut impl BufRead, max_bytes: usize) -> io::Result<Line> {
    let mut line = Vec::new();
    // 多留 2 bytes 給換行字元。
    let cap = (max_bytes as u64).saturating_add(2);
    if reader.by_ref().take(cap).read_until(b'\n', &mut line)? == 0 {
        return Ok(Line::Eof);
    }
    if line.last() == Some(&b'\n') {
        line.pop();
        if line.last() == Some(&b'\r') {
            line.pop();
        }
    }
    Ok(if line.len() > max_bytes { Line::TooLong } else { Line::Bytes(line) })
}

/// 略過一行，不保留內容；已在檔尾時回傳 `false`。
fn skip_line(reader: &mut impl BufRead) -> io::Result<bool> {
    let mut any = false;
    loop {
        let buf = match reader.fill_buf() {
            Ok(buf) => buf,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if buf.is_empty() {
            return Ok(any);
        }
        any = true;
        if let Some(pos) = buf.iter().position(|b| *b == b'\n') {
            reader.consume(pos + 1);
            return Ok(true);
        }
        let len = buf.len();
        reader.consume(len);
    }
}

fn count_lines(bytes: &[u8]) -> u64 {
    let newlines = bytes.iter().filter(|b| **b == b'\n').count() as u64;
    newlines + u64::from(bytes.last().is_some_and(|b| *b != b'\n'))
}

#[cfg(test)]
mod tests;
