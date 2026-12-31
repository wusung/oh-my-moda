//! 會話開始時帶入 `MEMORY.md` 的內容載入與截斷（SA-178）。

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::tool::memory::MemoryTool;

/// 主會話要帶入的記憶索引；關閉、檔案不存在或只有空白時為 `None`。
pub(crate) struct Loaded {
    pub path: PathBuf,
    pub text: String,
}

/// 讀取上限：最多 200 列。
const LINE_LIMIT: usize = 200;
/// 讀取上限：最多 25,000 個字元（每列包含 `> ` 前綴）。
const CHAR_LIMIT: usize = 25_000;
/// 最多讀取 1 MiB。
const MAX_READ: u64 = 1_048_576;
/// 字元上限警告中固定顯示的 KB。
const CHAR_LIMIT_KB: f64 = 24.4;
/// 截斷標記最多保留的字元數。
const CUT_LINE_MAX: usize = 60;

/// 讀取並排版 `MEMORY.md`；`enabled` 為關閉、檔案不存在或只有空白時回 `None`。
pub(crate) fn load(cwd: &Path, home: Option<&Path>, warnings: &mut Vec<String>) -> Option<Loaded> {
    if !oh_my_moda_config::auto_memory::enabled() {
        return None;
    }
    let dir = MemoryTool::dir_from_env(cwd, home)?;
    let path = dir.join("MEMORY.md");
    let metadata = match path.metadata() {
        Ok(m) if m.is_file() => m,
        _ => return None,
    };
    let mut file = match File::open(&path) {
        Ok(f) => f,
        Err(e) => {
            warnings.push(format!(
                "ommd: warning: cannot read MEMORY.md '{}': {}",
                path.display(),
                e
            ));
            return None;
        }
    };
    let mut buf = Vec::new();
    let _ = file.take(MAX_READ).read_to_end(&mut buf);
    let is_truncated = buf.len() < metadata.len() as usize;
    let content = match std::str::from_utf8(&buf) {
        Ok(s) => s.to_string(),
        Err(e) if is_truncated => {
            // 1 MiB 讀取上限可能切在字元中間：退到上一個合法字元邊界。
            String::from_utf8_lossy(&buf[..e.valid_up_to()]).into_owned()
        }
        Err(e) => {
            warnings.push(format!(
                "ommd: warning: MEMORY.md '{}' is not UTF-8 ({e})",
                path.display()
            ));
            return None;
        }
    };
    if content.trim().is_empty() {
        return None;
    }
    let rendered = render(&path, &content);
    Some(Loaded { path, text: rendered })
}

/// 純函式：排版與截斷（逐字比對用）。
fn render(path: &Path, content: &str) -> String {
    // 檔尾的換行不算一列。
    let body = content.strip_suffix('\n').unwrap_or(content);
    let all_lines: Vec<&str> = body.split('\n').collect();
    let total_lines = all_lines.len();

    // 先取前 200 列。
    let candidates: Vec<&str> = all_lines.iter().copied().take(LINE_LIMIT).collect();
    let line_limited = total_lines > LINE_LIMIT;

    // 再以 25,000 字元截斷（每列包含 "> " 前綴；第一列本身超過時才切中間）。
    let mut kept: Vec<String> = Vec::new();
    let mut char_count: usize = 0;
    let mut char_limited = false;
    let mut first_line_cut = false;

    for (i, line) in candidates.iter().enumerate() {
        let rendered = format!("> {line}");
        let rendered_len = rendered.chars().count();
        if i == 0 && rendered_len > CHAR_LIMIT {
            kept.push(rendered.chars().take(CHAR_LIMIT).collect());
            first_line_cut = true;
            char_limited = true;
            break;
        }
        if char_count + rendered_len > CHAR_LIMIT {
            char_limited = true;
            break;
        }
        char_count += rendered_len;
        kept.push(rendered);
    }

    let file_kb = path
        .metadata()
        .map(|m| m.len() as f64 / 1024.0)
        .unwrap_or(0.0);

    let mut out = String::new();
    out.push_str("Auto-memory is shown below.\n\n");
    out.push_str(&format!(
        "Contents of {} (user's auto-memory, persists across conversations):\n\n",
        path.display()
    ));
    out.push_str("Each line's leading \"> \" was added here: leave it out of edits to the file.\n\n");
    for line in &kept {
        out.push_str(line);
        out.push('\n');
    }

    if char_limited || line_limited {
        let kept_lines = kept.len();
        let cut_lines = total_lines.saturating_sub(kept_lines);
        let start_line = kept_lines + 1;
        let first_cut = all_lines
            .get(kept_lines)
            .map(|s| truncate_line(s, CUT_LINE_MAX))
            .unwrap_or_default();
        if first_line_cut {
            out.push_str(&format!(
                "> WARNING: MEMORY.md is {file_kb:.1}KB (limit: {CHAR_LIMIT_KB}) — index entries are too long. Only part of it was loaded: everything after the first {CHAR_LIMIT} characters of line 1 was cut off. Keep index entries to one line under ~200 chars; move detail into topic files.\n"
            ));
        } else if char_limited {
            out.push_str(&format!(
                "> WARNING: MEMORY.md is {file_kb:.1}KB (limit: {CHAR_LIMIT_KB}) — index entries are too long. Only part of it was loaded: {cut_lines} of {total_lines} lines were cut off, starting at line {start_line} (\"{first_cut}\"). Keep index entries to one line under ~200 chars; move detail into topic files.\n"
            ));
        } else {
            out.push_str(&format!(
                "> WARNING: MEMORY.md is {total_lines} lines (limit: {LINE_LIMIT}). Only part of it was loaded: {cut_lines} of {total_lines} lines were cut off, starting at line {start_line} (\"{first_cut}\"). Keep index entries to one line under ~200 chars; move detail into topic files.\n"
            ));
        }
    }

    out
}

/// 最多保留 `max` 個字元，更長時加 `…`。
fn truncate_line(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        s.to_string()
    } else {
        format!("{}{}", chars.into_iter().take(max).collect::<String>(), "…")
    }
}

#[cfg(test)]
mod tests;
