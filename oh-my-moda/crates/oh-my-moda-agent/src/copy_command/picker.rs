//! `/copy` 的互動式選擇器與寫檔提示（REQ-095 FR-095-02／03／04）。
//!
//! ommd 的 REPL 以終端機行模式讀取輸入（D-018），選擇器因此逐行讀取：
//! - `<編號>` + Enter：複製該項（最後一項為整則回應）。
//! - `w` + Enter：將整則回應寫入檔案；`w <編號>`：寫入該項；`w <路徑>`：整則寫到指定路徑。
//!   未給路徑時再詢問路徑，Enter 採用 cwd 下的預設檔名。
//! - 空行、Esc（`\x1b`）、`q` 或 EOF：取消，剪貼簿與檔案皆不變。

use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use super::blocks::CopyItem;
use crate::prompt_text::{prompt_text, visible_inline};

/// 選擇器的結果。
#[derive(Debug, PartialEq, Eq)]
pub(super) enum PickerAction {
    Cancel,
    Copy(CopyItem),
    /// 寫入檔案；`path` 為 `None` 時再詢問路徑。
    Write { item: CopyItem, path: Option<PathBuf> },
}

/// 讀一行；EOF 回傳 `None`。
fn read_line<R: BufRead>(input: &mut R) -> io::Result<Option<String>> {
    let mut line = String::new();
    if input.read_line(&mut line)? == 0 {
        return Ok(None);
    }
    Ok(Some(line))
}

/// 空行、Esc 或 `q` 視為取消。
fn is_cancel(line: &str) -> bool {
    let t = line.trim();
    t.is_empty() || t.contains('\x1b') || t.eq_ignore_ascii_case("q")
}

/// 編號（1 起算）對應的選項：1..=len 為區塊，len+1 為整則。
fn select(n: usize, items: &[CopyItem]) -> Option<CopyItem> {
    match n {
        0 => None,
        n if n <= items.len() => Some(items[n - 1].clone()),
        n if n == items.len() + 1 => Some(CopyItem::Full),
        _ => None,
    }
}

/// `~/` 開頭的路徑展開為家目錄。
fn expand_tilde(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(path),
    }
}

/// 解析 `w` 之後的參數：空白→整則、編號→該項、其他→整則寫到該路徑。
fn parse_write(rest: &str, items: &[CopyItem]) -> PickerAction {
    let rest = rest.trim();
    if rest.is_empty() {
        return PickerAction::Write { item: CopyItem::Full, path: None };
    }
    let mut tokens = rest.splitn(2, char::is_whitespace);
    let first = tokens.next().unwrap_or_default();
    if let Ok(n) = first.parse::<usize>() {
        let path = tokens.next().map(str::trim).filter(|p| !p.is_empty()).map(expand_tilde);
        return match select(n, items) {
            Some(item) => PickerAction::Write { item, path },
            None => PickerAction::Cancel,
        };
    }
    PickerAction::Write { item: CopyItem::Full, path: Some(expand_tilde(rest)) }
}

/// 解析選擇器的一行輸入。
pub(super) fn parse_choice(line: &str, items: &[CopyItem]) -> PickerAction {
    if is_cancel(line) {
        return PickerAction::Cancel;
    }
    let t = line.trim();
    if let Some(rest) = t.strip_prefix('w').or_else(|| t.strip_prefix('W')) {
        let starts_ok = rest.is_empty() || rest.starts_with(char::is_whitespace) || rest.starts_with(|c: char| c.is_ascii_digit());
        return if starts_ok { parse_write(rest, items) } else { PickerAction::Cancel };
    }
    match t.parse::<usize>().ok().and_then(|n| select(n, items)) {
        Some(item) => PickerAction::Copy(item),
        None => PickerAction::Cancel,
    }
}

/// 列出選項（各區塊＋整則）並讀取使用者選擇。
pub(super) fn pick<R: BufRead, W: Write>(items: &[CopyItem], input: &mut R, out: &mut W) -> io::Result<PickerAction> {
    writeln!(out, "此回應含 {} 個程式碼／引用區塊，請選擇要複製的內容：", items.len())?;
    for (idx, item) in items.iter().enumerate() {
        writeln!(out, "{}", prompt_text(&format!("  [{}] ", idx + 1), &item.label()))?; // 語言標記來自模型（D-181）
    }
    writeln!(out, "  [{}] {}", items.len() + 1, CopyItem::Full.label())?;
    write!(out, "輸入編號後 Enter 複製；w [編號] 改寫入檔案（預設整則，適用 SSH）；Enter／Esc 取消： ")?;
    out.flush()?;
    match read_line(input)? {
        Some(line) => Ok(parse_choice(&line, items)),
        None => Ok(PickerAction::Cancel),
    }
}

/// 詢問寫檔路徑；Enter 採用 `default`，Esc／EOF 取消（回傳 `None`）。
pub(super) fn prompt_path<R: BufRead, W: Write>(default: &Path, input: &mut R, out: &mut W) -> io::Result<Option<PathBuf>> {
    write!(out, "寫入檔案路徑（Enter 使用預設 {}；Esc 取消）： ", visible_inline(&default.display().to_string()))?;
    out.flush()?;
    let Some(line) = read_line(input)? else { return Ok(None) };
    let t = line.trim();
    if t.contains('\x1b') {
        return Ok(None);
    }
    if t.is_empty() {
        return Ok(Some(default.to_path_buf()));
    }
    Ok(Some(expand_tilde(t)))
}

/// 剪貼簿不可用時提示改用 `w`（FR-095-04）。
/// 回傳 `None`＝取消；`Some(path)`＝改寫入檔案（`path` 為 `None` 時再詢問路徑）。
pub(super) fn offer_write<R: BufRead, W: Write>(why: &str, input: &mut R, out: &mut W) -> io::Result<Option<Option<PathBuf>>> {
    writeln!(out, "無法寫入剪貼簿：{why}。")?;
    write!(out, "輸入 w [路徑] 改寫入檔案（適用 SSH）；Enter／Esc 取消： ")?;
    out.flush()?;
    let Some(line) = read_line(input)? else { return Ok(None) };
    match parse_choice(&line, &[]) {
        PickerAction::Write { path, .. } => Ok(Some(path)),
        _ => Ok(None),
    }
}
