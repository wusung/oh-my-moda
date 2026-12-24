# SA-329-2（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-329 第二步：把 `@路徑` 引用變成要附上的文字（REQ-301 FR-301-03～05）。接續 SA-329-swe-ommd 的 d2e68b621。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-2-swe-ommd`（分支 `SA-329-2-swe-ommd`，已建好）。

## 需求
- 檔案：用 Read 的讀檔函式與行號格式，標明工具名稱、絕對路徑與行範圍。
- 目錄：只列這一層的名稱，依名稱排序，最多 1,000 項並註明總數；不可見的項目不列。
- 不存在、二進位、超過 256 KB、超過 token 上限、不是一般檔案：回傳不附的原因。
- 不做：權限判斷、去除重複、接到輸入流程。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 雙引號前面不要加任何字元；本單的程式碼沒有跳脫字元。
- 指令或 Edit 沒有效果時，先逐字核對自己抄的內容與本單是否相同，不要假設本單寫錯。
- 同一個檔案有多處修改時，依編號逐一用 Edit 完成，不要合併，也不要整檔重寫；新內容要抄到最後一行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 3 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions/content.rs`
```
//! SA-329（REQ-301 FR-301-03～05）：把一個引用變成要附上的文字。
//! 讀取權限由呼叫端先判斷；這裡只用 `visible` 排除目錄清單中不可見的項目。

use super::{Lines, Mention};
use crate::tool::read::page::{Range, read_file};
use serde_json::json;
use std::fs::{self, DirEntry};
use std::path::Path;

/// 目錄最多列出的項目數。
const MAX_ENTRIES: usize = 1000;
const NEWLINE: char = 10u8 as char;
const NUL: char = 0u8 as char;

/// 失敗時回傳不附的原因；訊息仍應照常送出。
pub fn attach(mention: &Mention, max_tokens: u64, visible: &dyn Fn(&Path) -> bool) -> Result<String, String> {
    let path = &mention.path;
    let kind = fs::metadata(path).map_err(|e| e.to_string())?;
    if kind.is_dir() {
        return list(path, visible);
    }
    // FIFO 與裝置檔開啟後可能卡住，不讀取。
    if !kind.is_file() {
        return Err("not a regular file".to_string());
    }
    file(path, mention.lines, max_tokens)
}

/// 格式與 Read 工具的結果相同；放不進上限時整個不附。
fn file(path: &Path, lines: Option<Lines>, max_tokens: u64) -> Result<String, String> {
    let mut input = json!({"path": path.display().to_string()});
    let mut range = Range::default();
    if let Some(Lines { first, last }) = lines {
        let (offset, limit) = (first as u64, (last - first) as u64 + 1);
        input["offset"] = json!(offset);
        input["limit"] = json!(limit);
        range = Range { offset: Some(offset), limit: Some(limit) };
    }
    let output = read_file(path, range, max_tokens).map_err(|e| format!("{e:#}"))?;
    if output.notice.is_some() {
        return Err(format!("the file exceeds {max_tokens} tokens"));
    }
    if output.content.contains(NUL) {
        return Err("binary file".to_string());
    }
    let call = format!("Called the read tool with the following input: {input}");
    Ok(format!("{call}{NEWLINE}{NEWLINE}Result of calling the read tool:{NEWLINE}{}", output.content))
}

/// 只列這一層的名稱，依名稱排序；目錄名稱後面加 `/`。
fn list(dir: &Path, visible: &dyn Fn(&Path) -> bool) -> Result<String, String> {
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = entries.flatten().filter(|entry| visible(&entry.path())).map(|entry| name(&entry)).collect();
    names.sort_unstable();
    let total = names.len();
    names.truncate(MAX_ENTRIES);
    let count = match names.len() {
        shown if shown < total => format!("first {shown} of {total} entries"),
        _ => format!("{total} entries"),
    };
    let shown = one_line(&dir.display().to_string());
    names.insert(0, format!("Directory listing of {shown} ({count}):"));
    Ok(names.join(&NEWLINE.to_string()))
}

fn name(entry: &DirEntry) -> String {
    let mut name = one_line(&entry.file_name().to_string_lossy());
    if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
        name.push('/');
    }
    name
}

/// 檔名可以含換行，換掉後才不會被看成另一個項目。
fn one_line(name: &str) -> String {
    name.replace(char::is_control, "?")
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions/content/tests.rs`
```
use super::super::{Lines, Mention};
use super::{MAX_ENTRIES, NEWLINE, attach};
use serde_json::json;
use std::fs;
use std::path::Path;

const TAB: char = 9u8 as char;

fn run(path: &Path, lines: Option<(usize, usize)>, max_tokens: u64) -> Result<String, String> {
    let lines = lines.map(|(first, last)| Lines { first, last });
    let visible = |path: &Path| !path.ends_with("secret.txt");
    attach(&Mention { path: path.to_path_buf(), lines }, max_tokens, &visible)
}

#[test]
fn a_file_looks_like_a_read_result() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.txt");
    fs::write(&path, ["one", "two", "three", "four"].join(&NEWLINE.to_string())).unwrap();
    let text = run(&path, None, 1000).unwrap();
    let input = json!({"path": path.display().to_string()});
    assert!(text.starts_with(&format!("Called the read tool with the following input: {input}{NEWLINE}")), "{text}");
    assert!(text.contains(&format!("1{TAB}one{NEWLINE}2{TAB}two")) && text.ends_with(&format!("4{TAB}four")), "{text}");

    let text = run(&path, Some((2, 3)), 1000).unwrap();
    let input = json!({"path": path.display().to_string(), "offset": 2, "limit": 2});
    assert!(text.contains(&input.to_string()), "{text}");
    assert!(text.ends_with(&format!(":{NEWLINE}2{TAB}two{NEWLINE}3{TAB}three")), "{text}");
}

#[test]
fn files_that_cannot_be_attached() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x");
    assert!(run(&path, None, 1000).is_err());
    for bytes in [vec![0xff, 0xfe], vec![b'a', 0, b'b'], vec![b'a'; 300 * 1024]] {
        fs::write(&path, bytes).unwrap();
        assert!(run(&path, None, 1_000_000).is_err());
    }
    // 整檔超過 token 上限時不附第一頁。
    fs::write(&path, format!("some words{NEWLINE}").repeat(200)).unwrap();
    assert!(run(&path, None, 100).unwrap_err().contains("100 tokens"));
    assert!(run(&path, Some((1, 2)), 100).is_ok());
}

#[cfg(unix)]
#[test]
fn special_files_are_not_opened() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("socket");
    let _listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
    assert_eq!(run(&path, None, 1000).unwrap_err(), "not a regular file");
}

#[test]
fn a_directory_lists_visible_names_only() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    for name in ["b.txt", "a.txt", "secret.txt", "sub/deep.txt"] {
        fs::write(dir.path().join(name), "body").unwrap();
    }
    let text = run(dir.path(), None, 1000).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert!(lines[0].ends_with("(3 entries):"), "{text}");
    assert_eq!(lines[1..], ["a.txt", "b.txt", "sub/"]);
}

#[test]
fn a_large_directory_is_cut_with_the_total() {
    let dir = tempfile::tempdir().unwrap();
    for n in 0..MAX_ENTRIES + 5 {
        fs::write(dir.path().join(format!("f{n:04}")), "").unwrap();
    }
    let text = run(dir.path(), None, 1000).unwrap();
    assert!(text.contains("(first 1000 of 1005 entries):") && text.ends_with("f0999"));
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-329-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/mentions.rs`（1 處，用 Edit）

1. 舊：
```
mod range;
```
新：
```
pub mod content;
mod range;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-2-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-2-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-2-swe-ommd commit -m 'SA-329: 產生 @路徑 引用要附上的內容（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-2-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-329-2-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-329-2-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
（OMMD-WATCH 代寫：ommd 提交後端點連續 4 次讀取逾時，沒有寫回報。）
commit b29faa45c4d4776ce2c64d05b00ee1063b822a1f，3 個檔（+157），`status --short` 沒有輸出；3 檔與設計版逐檔相同。
測試：未跑測試（設計版 cargo check 0 錯誤）。
