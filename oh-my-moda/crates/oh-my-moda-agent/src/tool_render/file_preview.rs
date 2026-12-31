//! `write`、`edit` 成功後的顯示：行數、內容開頭與差異（REQ-315 FR-315-09）。
//!
//! 原內容在工具執行之前讀取，差異到印出時才計算；讀不到時只顯示行數與說明，不影響工具。

use std::io::ErrorKind;
use std::ops::Range;
use std::path::Path;

use oh_my_moda_ui::theme::{Color, Style};
use serde_json::Value;

use super::header::shown_path;
use super::result::{Look, START};
use super::text::{clean_line, wrap};
use crate::approval_prompt::file_change::diff::{self, Change};
use crate::approval_prompt::file_change::{CONTEXT, MAX_EXISTING, NO_NEWLINE, lines, read_regular};
use crate::prompt_text::visible_inline;
use crate::tool::edit;
use oh_my_moda_config::tool_names::path_key;

/// 新檔顯示幾行內容。
const NEW_FILE_LINES: usize = 3;
/// 差異最多顯示的終端列數；超過時標示省略行數。
pub(super) const MAX_DIFF_ROWS: usize = 50;
const NOT_SHOWN: &str = "(diff not shown: the previous content is over 10 MB or is not UTF-8 text)";

/// 執行前取得的內容。
pub(crate) struct FilePreview {
    path: String,
    content: Content,
}

enum Content {
    Created(String),
    /// 覆寫，但原內容無法顯示；只有新內容。
    Overwritten(String),
    /// 編輯，但原內容無法顯示。
    Edited,
    Known { old: String, new: String },
}

impl FilePreview {
    /// 執行前取得的內容（只供 write/edit 用，含 `-p` 非終端）；顯示時與畫面共用同一份，不重複讀檔。
    pub(crate) fn capture(tool: &str, args: &Value) -> Option<Self> {
        let text = |key: &str| args.get(key).and_then(Value::as_str);
        let path_key = path_key(tool);
        let raw = text(&path_key).filter(|raw| !raw.is_empty())?;
        let path = Path::new(raw);
        let content = match tool {
            "write" => {
                let new = text("content")?.to_string();
                match std::fs::metadata(path) {
                    Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Content::Created(new),
                    _ => match read_regular(path, MAX_EXISTING).ok().and_then(|bytes| String::from_utf8(bytes).ok()) {
                        Some(old) => Content::Known { old, new },
                        None => Content::Overwritten(new),
                    },
                }
            }
            "edit" => {
                let replace_all = edit::replace_all(args).unwrap_or(false);
                match edit::plan(path, text("old_string")?, text("new_string")?, replace_all, |path| read_regular(path, MAX_EXISTING)) {
                    Ok(plan) => Content::Known { old: plan.before, new: plan.after },
                    Err(_) => Content::Edited,
                }
            }
            "NotebookEdit" => match crate::tool::notebook_edit::plan::plan(path, args, |p| read_regular(p, MAX_EXISTING)) {
                Ok(plan) => Content::Known { old: plan.before, new: plan.after },
                Err(_) => Content::Edited,
            }
            _ => return None,
        };
        Some(Self { path: visible_inline(&shown_path(raw)), content })
    }

    /// 增刪行數（不送模型，僅寫會話紀錄與狀態列）。
    /// `Created`：(內容行數, 0)；`Known`：用 `diff::changes` 加總，與 `summary` 共用同一段計算；
    /// `Overwritten`、`Edited`：None。
    pub(crate) fn line_counts(&self) -> Option<(u64, u64)> {
        match &self.content {
            Content::Created(content) => Some((lines(content).len() as u64, 0)),
            Content::Known { old, new } => {
                let changes = diff::changes(&lines(old), &lines(new));
                let added: u64 = changes.iter().map(|c| c.new.len() as u64).sum();
                let removed: u64 = changes.iter().map(|c| c.old.len() as u64).sum();
                Some((added, removed))
            }
            Content::Overwritten(_) | Content::Edited => None,
        }
    }

    /// 結果區塊的各列（不含 `⎿` 與縮排）。
    pub(super) fn rows(&self, look: Look) -> Vec<String> {
        let wrote = |content: &str| wrap(&format!("Wrote {} to {}", count(lines(content).len()), self.path), START, look.width);
        match &self.content {
            Content::Created(content) => {
                let mut rows = wrote(content);
                rows.extend(first_lines(content, look));
                rows
            }
            Content::Overwritten(content) => {
                let mut rows = wrote(content);
                rows.extend(note(NOT_SHOWN, look));
                rows
            }
            Content::Edited => {
                let mut rows = wrap(&format!("Updated {}", self.path), START, look.width);
                rows.extend(note(NOT_SHOWN, look));
                rows
            }
            Content::Known { old, new } if old == new => vec!["No changes".to_string()],
            Content::Known { old, new } => {
                let (old_lines, new_lines) = (lines(old), lines(new));
                let changes = diff::changes(&old_lines, &new_lines);
                let mut rows = vec![summary(&changes)];
                if old.contains('\r') != new.contains('\r') && old.replace("\r\n", "\n") == new.replace("\r\n", "\n") {
                    rows.extend(note("(only line endings changed)", look));
                } else {
                    rows.extend(diff_rows(&old_lines, &new_lines, &changes, look));
                }
                rows
            }
        }
    }
}

/// `1 line`、`N lines`。
fn count(n: usize) -> String {
    format!("{n} line{}", if n == 1 { "" } else { "s" })
}

/// `Added N lines, removed M lines`；沒有的那一邊省略（與 Claude Code 相同）。
fn summary(changes: &[Change]) -> String {
    let added: usize = changes.iter().map(|c| c.new.len()).sum();
    let removed: usize = changes.iter().map(|c| c.old.len()).sum();
    match (added, removed) {
        (_, 0) => format!("Added {}", count(added)),
        (0, _) => format!("Removed {}", count(removed)),
        _ => format!("Added {}, removed {}", count(added), count(removed)),
    }
}

fn note(text: &str, look: Look) -> Vec<String> {
    wrap(text, START, look.width).iter().map(|row| look.muted(row)).collect()
}

/// 新檔開頭的幾行與行號。
fn first_lines(content: &str, look: Look) -> Vec<String> {
    if content.is_empty() {
        return note("(No content)", look);
    }
    let lines = lines(content);
    let digits = lines.len().to_string().len();
    let shown = lines.len().min(NEW_FILE_LINES);
    let mut rows: Vec<String> =
        (0..shown).flat_map(|i| numbered(&format!(" {:>digits$} ", i + 1), lines[i], Kind::Same, look)).collect();
    rows.extend(look.omitted(lines.len() - shown));
    rows
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Same,
    Added,
    Removed,
}

/// 一行內容折成的各列。行號欄之後才是內容，續列的行號欄留白，因此內容無法冒充其他列。
fn numbered(prefix: &str, line: &str, kind: Kind, look: Look) -> Vec<String> {
    let line = line.strip_suffix('\n').unwrap_or(line);
    let line = clean_line(line.strip_suffix('\r').unwrap_or(line), look.ellipsis());
    let blank = " ".repeat(prefix.len());
    let (label, text) = match kind {
        Kind::Same => (Style { dim: true, ..Style::default() }, Style::default()),
        Kind::Added => changed(Color::DiffAdded, Color::DiffAddedBackground),
        Kind::Removed => changed(Color::DiffRemoved, Color::DiffRemovedBackground),
    };
    // 先以底色清到行尾再寫字：不補空白，縮小視窗時才不會折出多餘的列。
    let fill = Style { background: text.background, ..Style::default() }.sgr(look.depth);
    let fill = if fill.is_empty() { fill } else { format!("{fill}\x1b[K") };
    let rows = wrap(&line, START + prefix.len(), look.width);
    let row = |(i, row): (usize, &String)| {
        let label = label.paint(if i == 0 { prefix } else { &blank }, look.depth);
        format!("{fill}{label}{}", text.paint(row, look.depth))
    };
    rows.iter().enumerate().map(row).collect()
}

fn changed(foreground: Color, background: Color) -> (Style, Style) {
    let style = |color| Style { foreground: Some(color), background: Some(background), ..Style::default() };
    (style(foreground), style(Color::MessageText))
}

/// 各段改變與前後文；最多 [`MAX_DIFF_ROWS`] 列，其餘只計行數。
fn diff_rows(old: &[&str], new: &[&str], changes: &[Change], look: Look) -> Vec<String> {
    let digits = old.len().max(new.len()).to_string().len();
    let mut out = DiffRows { look, digits, rows: Vec::new(), hidden: 0 };
    // 已顯示到新內容的第幾行。
    let mut shown = 0;
    for (i, change) in changes.iter().enumerate() {
        let from = change.new.start.saturating_sub(CONTEXT).max(shown);
        if i > 0 && from > shown && out.hidden == 0 {
            out.rows.push(look.muted("..."));
        }
        out.add(Kind::Same, new, from..change.new.start);
        out.add(Kind::Removed, old, change.old.clone());
        out.add(Kind::Added, new, change.new.clone());
        let next = changes.get(i + 1).map_or(new.len(), |next| next.new.start);
        shown = (change.new.end + CONTEXT).min(next);
        out.add(Kind::Same, new, change.new.end..shown);
    }
    let DiffRows { mut rows, hidden, .. } = out;
    rows.extend(look.omitted(hidden));
    rows
}

struct DiffRows {
    look: Look,
    /// 行號欄的寬度。
    digits: usize,
    rows: Vec<String>,
    /// 沒有顯示的行數。
    hidden: usize,
}

impl DiffRows {
    /// 放得下才畫；一旦放不下，之後都只計數。
    fn add(&mut self, kind: Kind, lines: &[&str], range: Range<usize>) {
        for i in range {
            if self.hidden > 0 {
                self.hidden += 1;
                continue;
            }
            let mark = match kind {
                Kind::Same => ' ',
                Kind::Added => '+',
                Kind::Removed => '-',
            };
            let prefix = format!(" {:>digits$} {mark}", i + 1, digits = self.digits);
            let mut rows = numbered(&prefix, lines[i], kind, self.look);
            if kind != Kind::Same && !lines[i].ends_with('\n') {
                rows.extend(note(NO_NEWLINE, self.look));
            }
            if self.rows.len() + rows.len() <= MAX_DIFF_ROWS {
                self.rows.extend(rows);
            } else {
                self.hidden = 1;
            }
        }
    }
}
