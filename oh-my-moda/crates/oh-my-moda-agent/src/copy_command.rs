//! `/copy [N]` — 將最後一則（或倒數第 N 則）助手回應複製到剪貼簿（REQ-095，對標 Claude Code `/copy`）。
//!
//! - 無參數複製最後一則助手回應的原始 Markdown；`/copy N` 複製倒數第 N 則。N 只計入助手回應
//!   （不含工具結果／系統訊息），不修改 transcript（FR-095-01、NFR-095-01）。
//! - N 超出範圍：報錯並說明可用則數，剪貼簿不變（AC-095-02）。
//! - 回應含程式碼圍欄或區塊引用：互動式選擇器列出各區塊＋整則（FR-095-02，見 `picker`）；
//!   單一區塊內容不含外層圍欄行（REQ-095 開放問題的預設）。
//! - 選擇器中 `w`：將選取內容寫入檔案，路徑由使用者輸入或採 cwd 下預設檔名，並顯示最終路徑（FR-095-03）。
//! - 剪貼簿不可用：提示改用 `w` 寫檔，不靜默失敗、不假裝成功（FR-095-04）。
//! - 回應進行中輸入的 `/copy`：REPL 逐行處理輸入，回合結束後才讀到並執行，複製剛完成的回應（AC-095-05）。

mod blocks;
mod clipboard;
mod picker;

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use crate::agent::Agent;
use crate::history::HistoryEntry;
use crate::prompt_text::visible_inline;
use blocks::{extract_items, CopyItem};
use picker::PickerAction;

/// 剪貼簿寫入函式：成功回傳工具名稱，失敗回傳原因。
type ClipboardFn<'a> = &'a dyn Fn(&str) -> Result<String, String>;

/// `/copy` 的輸入／輸出與環境，抽出以便測試（選擇器、寫檔提示、剪貼簿）。
struct CopyIo<'a, R, W> {
    input: &'a mut R,
    out: &'a mut W,
    clipboard: ClipboardFn<'a>,
    cwd: PathBuf,
}

/// 從 transcript 取出所有助手回應原文（舊→新），只計入 Assistant 訊息。
fn assistant_texts(entries: &[HistoryEntry]) -> Vec<String> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            HistoryEntry::Assistant { text, .. } if !text.trim().is_empty() => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// 讀取 agent 目前 session 的助手回應清單。
fn assistant_responses(agent: &Agent) -> Vec<String> {
    let Some(recorder) = &agent.history_recorder else { return Vec::new() };
    assistant_texts(&recorder.full_snapshot())
}

/// 解析 `/copy [N]` 的 N；缺省為 1；N 必須 ≥ 1。
fn parse_copy_n(parts: &[&str]) -> Result<usize, String> {
    match parts.get(1) {
        None => Ok(1),
        Some(s) => match s.parse::<usize>() {
            Ok(0) => Err("用法：/copy [N] —— N 必須是大於等於 1 的整數（例如 `/copy 2`）".to_string()),
            Ok(n) => Ok(n),
            Err(_) => Err(format!("用法：/copy [N] —— 無效的 N：『{s}』，例如 `/copy 2`")),
        },
    }
}

/// 依 N 選出回應；超出範圍時回傳說明可用則數的錯誤訊息。
fn select_response(responses: &[String], n: usize) -> Result<&str, String> {
    let len = responses.len();
    if len == 0 {
        return Err("目前沒有助手回應可複製。".to_string());
    }
    if n > len {
        return Err(format!(
            "找不到倒數第 {n} 則助手回應：目前只有 {len} 則（/copy 1 為最後一則，/copy {len} 為最早一則），剪貼簿未變更。"
        ));
    }
    Ok(&responses[len - n])
}

/// 預設寫檔路徑：`<cwd>/ommd-copy-<N>.md`；已存在則改用 `ommd-copy-<N>-<k>.md`，不覆蓋既有檔案。
fn default_copy_path(cwd: &Path, n: usize) -> PathBuf {
    let first = cwd.join(format!("ommd-copy-{n}.md"));
    if !first.exists() {
        return first;
    }
    (2..)
        .map(|k| cwd.join(format!("ommd-copy-{n}-{k}.md")))
        .find(|p| !p.exists())
        .unwrap_or(first)
}

/// 將 `content` 寫入 `path`（會建立父目錄）。
fn write_file(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(path, content)
}

/// 訊息中的選取描述（例：`第 1 則助手回應的區塊 2`）。
fn describe(item: &CopyItem, n: usize) -> String {
    match item {
        CopyItem::Block { index, .. } => format!("倒數第 {n} 則助手回應的區塊 {}", index + 1),
        CopyItem::Full => format!("倒數第 {n} 則助手回應"),
    }
}

/// 寫檔（FR-095-03）：無路徑時詢問，Enter 採用預設；回報最終絕對路徑。
fn write_selection<R: BufRead, W: Write>(
    item: &CopyItem,
    text: &str,
    n: usize,
    path: Option<PathBuf>,
    io: &mut CopyIo<'_, R, W>,
) -> io::Result<String> {
    let path = match path {
        Some(p) => p,
        None => match picker::prompt_path(&default_copy_path(&io.cwd, n), io.input, io.out)? {
            Some(p) => p,
            None => return Ok("已取消寫入檔案，未建立任何檔案。".to_string()),
        },
    };
    let path = if path.is_absolute() { path } else { io.cwd.join(path) };
    let shown = visible_inline(&path.display().to_string()); // 目錄名稱可能含控制字元（D-186）
    Ok(match write_file(&path, item.text(text)) {
        Ok(()) => format!("已將{}寫入檔案：{}", describe(item, n), shown),
        Err(e) => format!("寫入檔案 {shown} 失敗：{e}"),
    })
}

/// 複製到剪貼簿；不可用時提示改用 `w`（FR-095-04）。
fn copy_or_offer<R: BufRead, W: Write>(item: &CopyItem, text: &str, n: usize, io: &mut CopyIo<'_, R, W>) -> io::Result<String> {
    let content = item.text(text);
    match (io.clipboard)(content) {
        Ok(tool) => Ok(format!(
            "已將{}複製到剪貼簿（{tool}，{} 字元）。",
            describe(item, n),
            content.chars().count()
        )),
        Err(why) => match picker::offer_write(&why, io.input, io.out)? {
            Some(path) => write_selection(item, text, n, path, io),
            None => Ok(format!("未複製：{why}。剪貼簿未變更。")),
        },
    }
}

/// `/copy` 的核心流程：含區塊時走選擇器，否則直接複製整則。
fn run_copy<R: BufRead, W: Write>(text: &str, n: usize, io: &mut CopyIo<'_, R, W>) -> io::Result<String> {
    let items = extract_items(text);
    let action = if items.is_empty() {
        PickerAction::Copy(CopyItem::Full)
    } else {
        picker::pick(&items, io.input, io.out)?
    };
    match action {
        PickerAction::Cancel => Ok("已取消 /copy，剪貼簿未變更。".to_string()),
        PickerAction::Copy(item) => copy_or_offer(&item, text, n, io),
        PickerAction::Write { item, path } => write_selection(&item, text, n, path, io),
    }
}

/// 處理 `/copy [N]` 斜線命令（REQ-095）。
pub(crate) async fn handle_copy_command(parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
    let n = match parse_copy_n(&parts) {
        Ok(n) => n,
        Err(e) => return Ok(Some(e)),
    };
    let responses = assistant_responses(agent);
    let text = match select_response(&responses, n) {
        Ok(text) => text,
        Err(e) => return Ok(Some(e)),
    };
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut out = io::stdout();
    let mut io = CopyIo {
        input: &mut input,
        out: &mut out,
        clipboard: &clipboard::write_to_clipboard,
        cwd: copy_cwd()?,
    };
    Ok(Some(run_copy(text, n, &mut io)?))
}

/// 相對寫檔路徑與預設檔名的基準：目前執行單元的目錄（D-284，EnterWorktree 後指向 worktree）。
fn copy_cwd() -> io::Result<PathBuf> {
    crate::exec_cwd::current()
}

#[cfg(test)]
mod tests;
