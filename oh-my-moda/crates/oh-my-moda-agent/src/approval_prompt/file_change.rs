//! `write`、`edit` 會對檔案做的改變（REQ-307 FR-307-01、04）。
//!
//! 差異比較的是磁碟上的原內容與實際會寫入的內容；`edit` 的結果由工具本身的函式算出。
//! 每一列內容的行號都從 4 格縮排起、靠左對齊，折行的續行縮排更深，因此：
//! - 該欄是數字的列才是內容；其他文字（`(empty)`、`⋯`、`\ No newline…`）是程式寫的；
//! - 檔案內容、路徑與參數的續行到不了這一欄，無法冒充另一行內容或提示。

pub(crate) mod diff;

use super::body::{Body, CONTINUATION};
use crate::prompt_text::{fold_rows, Row, INDENT};
use crate::tool::edit;
use diff::Change;
use oh_my_moda_config::permission::resolve::resolve_path;
use oh_my_moda_config::tool_names::path_key;
use serde_json::{Map, Value};
use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::path::Path;

/// `write` 的既有檔案超過這個大小時不顯示差異。
pub(crate) const MAX_EXISTING: u64 = 10 * 1024 * 1024;
/// 改變前後各顯示幾行相同的內容。
pub(crate) const CONTEXT: usize = 3;
pub(crate) const NO_NEWLINE: &str = r"\ No newline at end of file";

/// 一次 `write` 或 `edit` 呼叫會做的事。建立時讀檔一次，之後重複顯示不再讀檔。
pub(crate) struct FileChange {
    action: &'static str,
    path: String,
    /// 路徑經過符號連結時，實際寫入的位置。
    links_to: Option<String>,
    /// 工具不認得的參數。
    unknown: Map<String, Value>,
    content: Content,
}

enum Content {
    /// 沒有既有檔案。
    New(String),
    /// 既有檔案無法顯示；只有新內容。
    Unreadable(String),
    Diff { old: String, new: String, changes: Vec<Change> },
    /// `edit` 算不出結果；只有兩個參數（replace_all 為 true 時一併顯示）。
    Strings { old: Value, new: Value, replace_all: bool },
}

impl FileChange {
    /// 不是 `write`、`edit`，或必要參數缺少、型別不對時回 `None`。`args` 的路徑是工具實際開啟的位置。
    pub fn read(tool: &str, args: &Value) -> Option<Self> {
        let text = |key: &str| args.get(key).and_then(Value::as_str);
        let path_key = path_key(tool);
        let path = text(&path_key).filter(|path| !path.is_empty())?;
        let (known, (action, content)): (&[&str], _) = match tool {
            "write" => (&["path", "content"], written(Path::new(path), text("content")?)),
            "edit" => {
                let replace_all = edit::replace_all(args).unwrap_or(false);
                let content = edited(Path::new(path), text("old_string")?, text("new_string")?, replace_all);
                (&["path", "old_string", "new_string", "replace_all"], ("Edit file", content))
            }
            "NotebookEdit" => {
                let plan = crate::tool::notebook_edit::plan::plan(Path::new(path), args, |p| read_regular(p, u64::MAX))
                    .ok()?;
                let content = compare(plan.before, plan.after);
                (&["notebook_path", "new_source"], ("Edit notebook", content))
            }
            _ => return None,
        };
        let mut unknown = args.as_object()?.clone();
        unknown.retain(|key, _| !known.contains(&key.as_str()));
        Some(Self { action, path: path.to_string(), links_to: links_to(Path::new(path)), unknown, content })
    }

    /// 工具實際開啟的位置。
    pub(super) fn path(&self) -> &str {
        &self.path
    }

    /// `Create file`、`Overwrite file` 或 `Edit file`。
    pub(super) fn action(&self) -> &'static str {
        self.action
    }

    pub fn summary(&self) -> String {
        format!("{}: {}", self.action, self.path)
    }

    /// 摘要之後的內容。
    pub(super) fn show(&self, body: &mut Body) {
        if let Some(real) = &self.links_to {
            body.push(fold_rows(&format!("{INDENT}links to: "), real, CONTINUATION, body.width));
        }
        for (key, value) in &self.unknown {
            body.parameter(key, value);
        }
        match &self.content {
            Content::New(content) => show_all(body, content),
            Content::Unreadable(content) => {
                body.note("existing file cannot be shown");
                show_all(body, content);
            }
            Content::Diff { old, new, .. } if old == new => body.note("(no changes)"),
            Content::Diff { old, new, changes } => {
                for (name, text) in [("existing file", old), ("new content", new)] {
                    if text.is_empty() {
                        body.note(&format!("{name}: (empty)"));
                    }
                }
                body.push_limited(diff_rows(&lines(old), &lines(new), changes, body.width));
            }
            Content::Strings { old, new, replace_all } => {
                body.note("change cannot be shown as a diff");
                body.parameter("old_string", old);
                body.parameter("new_string", new);
                if *replace_all {
                    body.parameter("replace_all", &Value::Bool(true));
                }
            }
        }
    }
}

/// `write` 的動作與內容。
fn written(path: &Path, content: &str) -> (&'static str, Content) {
    let content = content.to_string();
    let existing = match std::fs::metadata(path) {
        // 目標不存在；懸空的符號連結也是，寫入時會建立它指到的檔案。
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            return ("Create file", Content::New(content));
        }
        _ => read_regular(path, MAX_EXISTING).ok().and_then(|bytes| String::from_utf8(bytes).ok()),
    };
    ("Overwrite file", match existing {
        Some(old) => compare(old, content),
        None => Content::Unreadable(content),
    })
}

fn edited(path: &Path, old_string: &str, new_string: &str, replace_all: bool) -> Content {
    // 不限制大小：`edit` 可能改到其他行的換行，只顯示兩個參數會漏掉這些改變。
    match edit::plan(path, old_string, new_string, replace_all, |path| read_regular(path, u64::MAX)) {
        Ok(plan) => {
            let bom = if plan.bom.is_some() { "\u{feff}" } else { "" };
            compare(format!("{bom}{}", plan.before), format!("{bom}{}", plan.after))
        }
        Err(_) => Content::Strings { old: old_string.into(), new: new_string.into(), replace_all },
    }
}

fn compare(old: String, new: String) -> Content {
    let changes = diff::changes(&lines(&old), &lines(&new));
    Content::Diff { old, new, changes }
}

/// 讀取一般檔案。FIFO 與裝置開檔時可能一直等待或有副作用，因此先看類型；檢查之後才被換成
/// FIFO 時，`O_NONBLOCK` 讓開檔立即返回。
pub(crate) fn read_regular(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let check = |meta: std::fs::Metadata| {
        if meta.is_file() && meta.len() <= limit { Ok(()) } else { Err(io::Error::from(ErrorKind::InvalidInput)) }
    };
    check(std::fs::metadata(path)?)?;
    let mut options = File::options();
    options.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NONBLOCK);
    let file = options.open(path)?;
    check(file.metadata()?)?;
    let mut bytes = Vec::new();
    // 多讀一個位元組，才知道檔案在讀取期間變大。
    file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit { Err(ErrorKind::InvalidInput.into()) } else { Ok(bytes) }
}

fn links_to(path: &Path) -> Option<String> {
    let cwd = crate::exec_cwd::current().unwrap_or_default();
    match resolve_path(path, &cwd) {
        Some(real) if real == cwd.join(path) => None,
        Some(real) => Some(real.to_string_lossy().into_owned()),
        None => Some("(cannot be resolved)".to_string()),
    }
}

/// 依 `\n` 分行，保留換行；結尾有沒有換行因此算不同的行。
pub(crate) fn lines(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

/// 全部內容，每行都是新增。
fn show_all(body: &mut Body, content: &str) {
    if content.is_empty() {
        return body.note("(empty)");
    }
    let lines = lines(content);
    let mut rows = Rows::new(lines.len(), body.width);
    rows.add('+', &lines, 0..lines.len());
    body.push_limited(rows.rows);
}

/// 各段改變與前後相同的行；不相鄰的區段之間有分隔行。
fn diff_rows(old: &[&str], new: &[&str], changes: &[Change], width: usize) -> Vec<Row> {
    let mut rows = Rows::new(old.len().max(new.len()), width);
    // 已顯示到新內容的第幾行。
    let mut shown = 0;
    for (i, change) in changes.iter().enumerate() {
        let from = change.new.start.saturating_sub(CONTEXT).max(shown);
        if i > 0 && from > shown {
            rows.note(&format!("⋯ {} unchanged lines ⋯", from - shown));
        }
        rows.add(' ', new, from..change.new.start);
        rows.add('-', old, change.old.clone());
        rows.add('+', new, change.new.clone());
        let next = changes.get(i + 1).map_or(new.len(), |next| next.new.start);
        shown = (change.new.end + CONTEXT).min(next);
        rows.add(' ', new, change.new.end..shown);
    }
    rows.rows
}

/// 帶行號與增刪標記的內容列。
struct Rows {
    rows: Vec<Row>,
    /// 行號欄的寬度。
    digits: usize,
    width: usize,
}

impl Rows {
    fn new(last_line: usize, width: usize) -> Self {
        Self { rows: Vec::new(), digits: last_line.to_string().len(), width }
    }

    fn add(&mut self, mark: char, lines: &[&str], range: std::ops::Range<usize>) {
        for i in range {
            let prefix = format!("{INDENT}{:<digits$} {mark} ", i + 1, digits = self.digits);
            let continuation = " ".repeat(prefix.len() + 2);
            let line = lines[i].strip_suffix('\n');
            self.rows.extend(fold_rows(&prefix, line.unwrap_or(lines[i]), &continuation, self.width));
            match line {
                Some(_) => self.rows.last_mut().expect("至少一列").chars += 1,
                None => self.note(NO_NEWLINE),
            }
        }
    }

    /// 程式自己的說明；不算原文字元。
    fn note(&mut self, text: &str) {
        self.rows.push(Row { text: format!("{INDENT}{text}"), chars: 0 });
    }
}

#[cfg(test)]
mod tests;
