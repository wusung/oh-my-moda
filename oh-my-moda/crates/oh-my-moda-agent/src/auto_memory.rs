//! 會話開始時帶入 `MEMORY.md`（SA-178）。排版、上限與警告文字取自 Claude Code 2.1.357 實測。

use crate::tool::memory_dir;
use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};

const MAX_LINES: usize = 200;
const MAX_CHARS: usize = 25_000;
/// 警告裡的字元上限；固定文字，等於 `MAX_CHARS / 1024`。
const MAX_CHARS_SHOWN: &str = "24.4KB";
/// 最多讀取的位元組數；遠大於 `MAX_CHARS`，只用來避免讀進巨大的檔案。
const MAX_READ: u64 = 1 << 20;
/// 警告引用被截掉的第一行時，最多顯示的字元數。
const MAX_QUOTE: usize = 60;

pub(crate) struct Loaded {
    pub path: PathBuf,
    pub text: String,
}

/// 主會話要帶入的記憶索引；關閉、檔案不存在或只有空白時為 `None`。
pub(crate) fn load(cwd: &Path, home: Option<&Path>, warnings: &mut Vec<String>) -> Option<Loaded> {
    if !oh_my_moda_config::auto_memory::enabled() {
        return None;
    }
    let home = home.unwrap_or(Path::new(""));
    let dir = memory_dir::resolve_memory_dir(cwd, home, None)?;
    let index = dir.join("MEMORY.md");
    if memory_dir::symlink_outside(&index, &dir) {
        warnings.push(format!(
            "ommd: warning: skipping MEMORY.md symlink pointing outside memory directory: {}",
            index.display()
        ));
        return None;
    }
    load_file(index, warnings)
}

/// 讀不到時加一行警告（不含檔案內容），會話照常開始。
fn load_file(path: PathBuf, warnings: &mut Vec<String>) -> Option<Loaded> {
    match read(&path) {
        Ok(Some((content, bytes))) if !content.trim().is_empty() => Some(Loaded { text: render(&path, &content, bytes), path }),
        Ok(_) => None,
        Err(e) => {
            warnings.push(format!("ommd: warning: cannot read {}: {e}", path.display()));
            None
        }
    }
}

/// 回傳內容與檔案大小。不存在或不是一般檔案（目錄、FIFO 等）時為 `None`。
fn read(path: &Path) -> io::Result<Option<(String, u64)>> {
    let size = match std::fs::metadata(path) {
        Ok(meta) if meta.is_file() => meta.len(),
        Ok(_) => return Ok(None),
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => return Ok(None),
        Err(e) => return Err(e),
    };
    let mut bytes = Vec::new();
    File::open(path)?.take(MAX_READ).read_to_end(&mut bytes)?;
    if let Err(e) = std::str::from_utf8(&bytes) {
        // 只有讀到上限、最後一個字元被切開時才捨棄結尾。
        if e.error_len().is_some() || (bytes.len() as u64) < MAX_READ {
            return Err(io::Error::new(ErrorKind::InvalidData, "not valid UTF-8"));
        }
        bytes.truncate(e.valid_up_to());
    }
    let size = size.max(bytes.len() as u64);
    Ok(String::from_utf8(bytes).ok().map(|content| (content, size)))
}

/// 排版並截斷；`bytes` 是檔案大小。結尾沒有換行。
fn render(path: &Path, content: &str, bytes: u64) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let kept = kept_lines(&lines);
    let mut rows: Vec<String> = lines[..kept].iter().map(|line| format!("> {line}")).collect();
    if kept == 0 {
        rows.push(format!("> {}", lines[0].chars().take(MAX_CHARS).collect::<String>()));
    }
    if let Some(warning) = warning(&lines, kept, bytes) {
        rows.push("> ".to_string());
        rows.push(format!("> WARNING: {warning}"));
    }
    format!(
        "Auto-memory is shown below.\n\n\
         Contents of {} (user's auto-memory, persists across conversations):\n\n\
         Each line's leading \"> \" was added here: leave it out of edits to the file.\n\n{}",
        path.display(),
        rows.join("\n")
    )
}

/// 兩個上限之內的完整行數；第一行就超過字元上限時為 0。字元數包含行與行之間的換行。
fn kept_lines(lines: &[&str]) -> usize {
    let mut used = 0;
    let fits = |(i, line): &(usize, &&str)| {
        used += line.chars().count() + usize::from(*i > 0);
        used <= MAX_CHARS
    };
    lines.iter().enumerate().take(MAX_LINES).take_while(fits).count()
}

fn warning(lines: &[&str], kept: usize, bytes: u64) -> Option<String> {
    let total = lines.len();
    if kept == total {
        return None;
    }
    let limit = if kept == MAX_LINES {
        format!("{total} lines (limit: {MAX_LINES}).")
    } else {
        format!("{:.1}KB (limit: {MAX_CHARS_SHOWN}) — index entries are too long.", bytes as f64 / 1024.0)
    };
    let cut = if kept == 0 {
        format!("everything after the first {MAX_CHARS} characters of line 1 was cut off")
    } else {
        let quote = quote(lines[kept]);
        format!("{} of {total} lines were cut off, starting at line {} (\"{quote}\")", total - kept, kept + 1)
    };
    Some(format!(
        "MEMORY.md is {limit} Only part of it was loaded: {cut}. \
         Keep index entries to one line under ~200 chars; move detail into topic files."
    ))
}

fn quote(line: &str) -> String {
    match line.char_indices().nth(MAX_QUOTE) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line.to_string(),
    }
}

#[cfg(test)]
mod tests;
