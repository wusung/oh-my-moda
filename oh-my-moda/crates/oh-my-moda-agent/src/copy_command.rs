//! `/copy [N]` — 將最後一則（或第 N 新的）助手回應複製到剪貼簿（REQ-095）。
//!
//! 行為（對標 Claude Code `/copy`）：
//! - 無參數：複製最後一則助手回應的原始 Markdown；`/copy N` 複製倒數第 N 則（N 只計入助手回應訊息，不含工具結果/系統訊息；不修改 transcript）。
//! - N 超出範圍：回報錯誤並說明可用則數，剪貼簿不變。
//! - 回應含程式碼圍欄（```）或區塊引用（>）時：列互動式選擇器（各區塊＋整則），再依選擇複製；單一區塊內容不含外層圍欄。
//! - 選擇器中 `w [<路徑>]`：將整則回應寫入檔案（預設於 cwd 的 `ommd-copy-<N>.md`），並顯示最終路徑。
//! - 剪貼簿不可用（無 xclip/pbcopy/clip、SSH/headless 或寫入失敗）：提示改用 `w`，不靜默失敗、不假裝成功。
//!
//! 選擇器以逐行讀取（read_line）呈現，配合 ommd 的 TTY 行練（D-018）：
//! 輸入區塊編號複製該區塊；`w [<路徑>]` 寫入檔案；空行或非法輸入取消。

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

use crate::agent::Agent;
use crate::history::HistoryEntry;

/// 可供選擇複製的區塊：程式碼圍欄或區塊引用。
#[derive(Clone, Debug)]
enum CopyItem {
    Block {
        index: usize,
        lang: Option<String>,
        /// 圍欄內容本身，不含外層 ``` 行；區塊引用已去除開頭 `>`。
        content: String,
    },
    Full,
}

/// 選擇器使用者的動作。
enum PickerAction {
    Cancel,
    Copy(CopyItem),
    /// 寫入整則回應到檔案；`None` 表示用預設路徑。
    WriteFile(Option<PathBuf>),
}

/// 剪貼簿工具候選，依優先順序：xclip（Linux）、pbcopy（macOS）、clip（Windows）。
const CLIPBOARD_COMMANDS: &[(&str, &[&str])] = &[
    ("xclip", &["-selection", "clipboard"]),
    ("pbcopy", &[]),
    ("clip", &[]),
];

/// 從 agent 的 session transcript 中取出所有助手回應（舊→新），只計入 Assistant 訊息。
fn assistant_texts(entries: &[HistoryEntry]) -> Vec<String> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            HistoryEntry::Assistant { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// 讀取 agent 目前 session 的助手回應清單。
fn assistant_responses(agent: &Agent) -> Vec<String> {
    let Some(recorder) = &agent.history_recorder else { return Vec::new() };
    assistant_texts(&recorder.snapshot())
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

/// 從 Markdown 文字中擷取可獨立複製的區塊。
/// 程式碼圍欄：首尾 ``` 行不計入內容，語言標記取首個分詞。
/// 區塊引用：連續 `>` 開頭行視為一個選項，內容去除開頭 `>` 與選擇性空格。
/// 若同時存在，程式碼圍欄優先；若無任何區塊，回傳空 vec。
fn extract_items(text: &str) -> Vec<CopyItem> {
    let lines: Vec<&str> = text.lines().collect();
    let mut items: Vec<CopyItem> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].starts_with("```") {
            let lang = lines[i]
                .trim_start_matches('`')
                .trim()
                .split_whitespace()
                .next()
                .map(|s| s.to_string());
            let mut j = i + 1;
            while j < lines.len() && !lines[j].starts_with("```") {
                j += 1;
            }
            let content = lines[i + 1..j].join("\n");
            items.push(CopyItem::Block {
                index: items.len(),
                lang,
                content,
            });
            i = j + 1;
            continue;
        }
        i += 1;
    }
    if !items.is_empty() {
        return items;
    }
    let mut block: Vec<&str> = Vec::new();
    for line in &lines {
        if line.starts_with('>') {
            block.push(line.trim_start_matches('>').trim_start());
        } else if !block.is_empty() {
            break;
        }
    }
    if !block.is_empty() {
        items.push(CopyItem::Block {
            index: 0,
            lang: None,
            content: block.join("\n"),
        });
    }
    items
}

/// 列印互動式選擇器並讀取一行使用者輸入（阻塞，配合 REPL 的 stdin 行模式）。
fn pick_item(_text: &str, items: &[CopyItem]) -> io::Result<PickerAction> {
    println!("助手回應含 {} 個可獨立複製的區塊，請選擇：", items.len());
    for (idx, item) in items.iter().enumerate() {
        let label = match item {
            CopyItem::Block { lang, .. } => lang.as_deref().unwrap_or("程式碼"),
            CopyItem::Full => "整則",
        };
        println!("  [{}] 區塊 {}（{label}）", idx + 1, idx + 1);
    }
    println!("  [{}] 整則回應", items.len() + 1);
    print!("輸入編號複製；輸入 w [<路徑>] 寫入檔案；空行取消： ");
    io::stdout().flush()?;
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) => return Ok(PickerAction::Cancel),
        Err(_) => return Ok(PickerAction::Cancel),
        Ok(_) => {}
    }
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Ok(PickerAction::Cancel);
    }
    if let Some(rest) = trimmed.strip_prefix('w') {
        let path = rest.trim();
        return Ok(PickerAction::WriteFile(if path.is_empty() {
            None
        } else {
            Some(PathBuf::from(path))
        }));
    }
    match trimmed.parse::<usize>() {
        Ok(m) if m >= 1 && (m as usize) <= items.len() => Ok(PickerAction::Copy(items[m - 1].clone())),
        Ok(m) if m == items.len() + 1 => Ok(PickerAction::Copy(CopyItem::Full)),
        _ => Ok(PickerAction::Cancel),
    }
}

/// 預設寫檔路徑：cwd 下的 `ommd-copy-<N>.md`；檔名已存在則附上秒級時間戳避免覆蓋。
fn default_copy_path(n: usize) -> PathBuf {
    let base = format!("ommd-copy-{n}.md");
    let path = PathBuf::from(&base);
    if path.exists() {
        let ts = SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        PathBuf::from(format!("ommd-copy-{n}-{ts}.md"))
    } else {
        path
    }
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

/// 將文字寫入剪貼簿；成功則回傳所用工具名稱，否則回傳原因說明。
fn write_to_clipboard(text: &str) -> Result<String, String> {
    for (cmd, args) in CLIPBOARD_COMMANDS {
        if run_clipboard(cmd, args, text).is_ok() {
            return Ok(cmd.to_string());
        }
    }
    Err("未偵測到可用的 xclip/pbcopy/clip，或剪貼簿寫入失敗（SSH/headless 環境）。請改用 `w` 寫入檔案。".to_string())
}

/// 單一剪貼簿工具的寫入：將文字餵入 stdin，成功則回傳。
fn run_clipboard(cmd: &str, args: &[&str], text: &str) -> io::Result<()> {
    let mut child = Command::new(cmd)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "剪貼簿工具未開啟 stdin"))?;
        stdin.write_all(text.as_bytes())?;
    }
    let status = child.wait()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::Other,
            format!("{cmd} 結束代碼非零：{status}"),
        ))
    }
}

/// 將 `content` 寫入剪貼簿；剪貼簿不可用時降級為 `w` 寫入檔案，並回傳使用者可讀訊息。
fn copy_content(content: String, n: usize) -> anyhow::Result<Option<String>> {
    match write_to_clipboard(&content) {
        Ok(tool) => Ok(Some(format!(
            "已將第 {n} 則助手回應複製到剪貼簿（{tool}）。"
        ))),
        Err(why) => {
            let target = default_copy_path(n);
            match write_file(&target, &content) {
                Ok(()) => Ok(Some(format!(
                    "此環境無剪貼簿存取（{why}）：內容已改寫入檔案 `{}`，請自行傳回本機。",
                    target.display()
                ))),
                Err(e) => Ok(Some(format!(
                    "剪貼簿寫入失敗（{why}），且寫入檔案 `{}` 也失敗（{e}）。",
                    target.display()
                ))),
            }
        }
    }
}

/// 處理 `/copy [N]` 斜線命令（REQ-095）。
pub(crate) async fn handle_copy_command(parts: Vec<&str>, agent: &mut Agent) -> anyhow::Result<Option<String>> {
    let n = match parse_copy_n(&parts) {
        Ok(n) => n,
        Err(e) => return Ok(Some(e)),
    };
    let responses = assistant_responses(agent);
    let len = responses.len();
    if len == 0 {
        return Ok(Some("目前沒有助手回應可複製。".to_string()));
    }
    if n > len {
        return Ok(Some(format!(
            "找不到第 {n} 則助手回應：目前只有 {len} 則助手回應（/copy 1 為最後一則，/copy {len} 為最舊一則），剪貼簿未變更。"
        )));
    }
    let text = &responses[len - n];
    let items = extract_items(text);
    if !items.is_empty() {
        match pick_item(text, &items)? {
            PickerAction::Cancel => return Ok(Some("已取消 /copy。".to_string())),
            PickerAction::WriteFile(path) => {
                let target = path.unwrap_or_else(|| default_copy_path(n));
                write_file(&target, text)?;
                return Ok(Some(format!(
                    "已將第 {n} 則助手回應寫入檔案：{}",
                    target.display()
                )));
            }
            PickerAction::Copy(item) => {
                let content = match item {
                    CopyItem::Block { content, .. } => content,
                    CopyItem::Full => text.clone(),
                };
                return copy_content(content, n);
            }
        }
    }
    copy_content(text.clone(), n)
}

#[cfg(test)]
mod tests;
