# SA-188（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-188 第一步：NotebookEdit 的儲格編輯邏輯（REQ-188 FR-188-02～06 的內容處理）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-ommd`（分支 `SA-188-swe-ommd`，已建好）。

## 需求
- 以 cell id 找儲格；沒有 id 的舊格式用 `cell-<位置>`（從 0 起算）。
- 取代：換掉內容，程式碼儲格清除輸出與執行計數，其他欄位保留。
- 插入：在指定儲格之後，沒有指定就在開頭；刪除：移除指定儲格。
- 不是 UTF-8、不是 notebook、找不到儲格都回傳原因。
- 不做：登記成工具、讀寫檔案、權限、畫面。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 3 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/notebook.rs`
```
//! SA-188（REQ-188 FR-188-02～06）：修改 Jupyter notebook 的單一儲格。
//! 這裡只處理內容；讀寫檔案、權限與工具登記由呼叫端負責。

use serde::Serialize;
use serde_json::ser::{PrettyFormatter, Serializer};
use serde_json::{Value, json};

const NEWLINE: char = 10u8 as char;

/// 對一個儲格的操作。
pub enum Change<'a> {
    /// 換掉內容；程式碼儲格同時清除輸出與執行計數。
    Replace { cell_id: &'a str, source: &'a str },
    /// 插在 `after` 之後；沒有指定就插在開頭。
    Insert { after: Option<&'a str>, cell_type: &'a str, source: &'a str },
    Delete { cell_id: &'a str },
}

/// 修改後的檔案內容，以及被改到的儲格。
#[derive(Debug)]
pub struct Edited {
    pub text: String,
    pub cell_id: String,
}

/// 套用 `change`。失敗時回傳原因，呼叫端不應寫檔。
pub fn edit(bytes: &[u8], change: &Change) -> Result<Edited, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("invalid UTF-8: {e}"))?;
    let mut book: Value = serde_json::from_str(text).map_err(|e| format!("not a Jupyter notebook: {e}"))?;
    let needs_id = (book["nbformat"].as_u64(), book["nbformat_minor"].as_u64()) >= (Some(4), Some(5));
    let cells = book.get_mut("cells").and_then(Value::as_array_mut).ok_or("not a Jupyter notebook: no cells")?;
    if !cells.iter().all(Value::is_object) {
        return Err("not a Jupyter notebook: a cell is not an object".to_string());
    }
    let cell_id = match change {
        Change::Replace { cell_id, source } => {
            let at = find(cells, cell_id)?;
            replace(&mut cells[at], source);
            cell_id.to_string()
        }
        Change::Insert { after, cell_type, source } => {
            let at = match after {
                Some(id) => find(cells, id)? + 1,
                None => 0,
            };
            let cell = new_cell(cells, cell_type, source, needs_id)?;
            cells.insert(at, cell);
            name(&cells[at], at)
        }
        Change::Delete { cell_id } => {
            let at = find(cells, cell_id)?;
            cells.remove(at);
            cell_id.to_string()
        }
    };
    Ok(Edited { text: render(&book, text)?, cell_id })
}

/// 儲格的 id；舊格式沒有 id，用從 0 起算的位置表示。
fn name(cell: &Value, at: usize) -> String {
    cell["id"].as_str().map_or_else(|| format!("cell-{at}"), str::to_string)
}

fn find(cells: &[Value], id: &str) -> Result<usize, String> {
    let found = cells.iter().enumerate().position(|(at, cell)| name(cell, at) == id);
    found.ok_or_else(|| format!("cell not found: {id}"))
}

fn replace(cell: &mut Value, source: &str) {
    cell["source"] = lines(source);
    if cell["cell_type"] == "code" {
        cell["execution_count"] = Value::Null;
        cell["outputs"] = json!([]);
    }
}

fn new_cell(cells: &[Value], cell_type: &str, source: &str, needs_id: bool) -> Result<Value, String> {
    if !matches!(cell_type, "code" | "markdown") {
        return Err(format!("cell_type must be code or markdown, not {cell_type}"));
    }
    let mut cell = json!({"cell_type": cell_type, "metadata": {}});
    replace(&mut cell, source);
    if needs_id {
        let unused = (1..).map(|n| format!("ommd-{n}")).find(|id| cells.iter().all(|cell| cell["id"] != id.as_str()));
        cell["id"] = json!(unused);
    }
    Ok(cell)
}

/// Jupyter 把內容存成一行一個字串，換行留在行尾。
fn lines(source: &str) -> Value {
    source.split_inclusive(NEWLINE).collect()
}

/// 沿用原檔的縮排與結尾換行；看不出縮排時用 Jupyter 的 1 個空格。
fn render(book: &Value, original: &str) -> Result<String, String> {
    let second = original.lines().nth(1).unwrap_or_default();
    let indent = match &second[..second.len() - second.trim_start().len()] {
        "" => " ",
        found => found,
    };
    let mut out = Vec::new();
    let mut serializer = Serializer::with_formatter(&mut out, PrettyFormatter::with_indent(indent.as_bytes()));
    book.serialize(&mut serializer).map_err(|e| e.to_string())?;
    let mut text = String::from_utf8(out).map_err(|e| e.to_string())?;
    if original.ends_with(NEWLINE) {
        text.push(NEWLINE);
    }
    Ok(text)
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/notebook/tests.rs`
```
use super::{Change, NEWLINE, edit};
use serde_json::{Value, json};

/// 兩個儲格：`a` 是有輸出的程式碼，另一個是 markdown。`ids` 決定有沒有 id。
fn book(ids: bool) -> Value {
    let mut book = json!({
        "cells": [
            {"cell_type": "code", "execution_count": 3, "metadata": {"tags": ["x"]}, "outputs": [{"text": "1"}], "source": ["print(1)"]},
            {"cell_type": "markdown", "metadata": {"keep": true}, "source": ["說明"]},
        ],
        "metadata": {"kernelspec": {"name": "python3"}},
        "nbformat": 4,
        "nbformat_minor": if ids { 5 } else { 4 },
    });
    if ids {
        book["cells"][0]["id"] = json!("a");
        book["cells"][1]["id"] = json!("b");
    }
    book
}

fn run(book: &Value, change: Change) -> (Value, String) {
    let edited = edit(book.to_string().as_bytes(), &change).unwrap();
    (serde_json::from_str(&edited.text).unwrap(), edited.cell_id)
}

fn error(bytes: &[u8]) -> String {
    edit(bytes, &Change::Delete { cell_id: "a" }).unwrap_err()
}

#[test]
fn replace_clears_code_results_and_keeps_the_rest() {
    let source = format!("x = 1{NEWLINE}{NEWLINE}print(x)");
    let mut expected = book(true);
    expected["cells"][0]["source"] = json!([format!("x = 1{NEWLINE}"), NEWLINE.to_string(), "print(x)"]);
    expected["cells"][0]["execution_count"] = Value::Null;
    expected["cells"][0]["outputs"] = json!([]);
    assert_eq!(run(&book(true), Change::Replace { cell_id: "a", source: &source }), (expected, "a".to_string()));

    let mut expected = book(true);
    expected["cells"][1]["source"] = json!(["新"]);
    assert_eq!(run(&book(true), Change::Replace { cell_id: "b", source: "新" }).0, expected);
}

#[test]
fn insert_goes_after_the_cell_or_to_the_top() {
    let (top, id) = run(&book(true), Change::Insert { after: None, cell_type: "markdown", source: "# 標題" });
    assert_eq!(top["cells"][0], json!({"cell_type": "markdown", "id": "ommd-1", "metadata": {}, "source": ["# 標題"]}));
    assert_eq!((top["cells"].as_array().unwrap().len(), id.as_str()), (3, "ommd-1"));

    let (next, id) = run(&top, Change::Insert { after: Some("a"), cell_type: "code", source: "" });
    let cell = json!({"cell_type": "code", "execution_count": null, "id": "ommd-2", "metadata": {}, "outputs": [], "source": []});
    assert_eq!((&next["cells"][2], id.as_str()), (&cell, "ommd-2"));

    let raw = Change::Insert { after: None, cell_type: "raw", source: "" };
    assert!(edit(book(true).to_string().as_bytes(), &raw).unwrap_err().contains("cell_type"));
}

#[test]
fn cells_without_ids_are_addressed_by_position() {
    let (after, id) = run(&book(false), Change::Insert { after: Some("cell-0"), cell_type: "markdown", source: "x" });
    assert_eq!((after["cells"][1].get("id"), id.as_str()), (None, "cell-1"));
    let (after, _) = run(&book(false), Change::Delete { cell_id: "cell-0" });
    assert_eq!(after["cells"], json!([book(false)["cells"][1]]));
    // 有 id 的儲格不能用位置指定。
    let by_position = Change::Delete { cell_id: "cell-0" };
    assert_eq!(edit(book(true).to_string().as_bytes(), &by_position).unwrap_err(), "cell not found: cell-0");
}

#[test]
fn rejects_files_that_are_not_notebooks() {
    assert!(error(&[0xff, 0xfe]).contains("invalid UTF-8"));
    for text in ["", "[]", "{}", r#"{"cells": 1}"#, r#"{"cells": ["a"]}"#] {
        assert!(error(text.as_bytes()).contains("not a Jupyter notebook"), "{text}");
    }
}

#[test]
fn keeps_indentation_and_the_final_newline() {
    let pretty = serde_json::to_string_pretty(&book(true)).unwrap();
    for (original, indent) in [(pretty.clone(), "  "), (pretty.replace("  ", "    "), "    "), (book(true).to_string(), " ")] {
        for end in [String::new(), NEWLINE.to_string()] {
            let text = edit(format!("{original}{end}").as_bytes(), &Change::Delete { cell_id: "b" }).unwrap().text;
            let second = text.lines().nth(1).unwrap();
            assert!(second.starts_with(&format!("{indent}{}", '"')), "{second}");
            assert_eq!(text.ends_with(NEWLINE), !end.is_empty());
        }
    }
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/mod.rs`（1 處，用 Edit）

1. 舊：
```
pub mod memory;
```
新：
```
pub mod memory;
pub mod notebook;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-ommd commit -m 'SA-188: 新增 notebook 儲格編輯邏輯（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-188-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

57d89c5ad53e329a03d6cee04e486a3a1120b435

第 4 項原始輸出：
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-ommd status --short
（無輸出）
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-ommd show --stat HEAD
commit 57d89c5ad53e329a03d6cee04e486a3a1120b435
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 14:55:01 2026 +0800

    SA-188: 新增 notebook 儲格編輯邏輯（試跑）

 oh-my-moda/crates/oh-my-moda-agent/src/tool/mod.rs |   1 +
 .../crates/oh-my-moda-agent/src/tool/notebook.rs   | 113 ++++++++++++++++++++
 .../oh-my-moda-agent/src/tool/notebook/tests.rs    |  89 +++++++++++++
 3 files changed, 203 insertions(+)
測試：未跑測試
