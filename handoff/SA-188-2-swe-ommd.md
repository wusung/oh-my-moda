# SA-188-2（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-188 第二步：NotebookEdit 工具本體（REQ-188 FR-188-01、02、09）。接續 SA-188-swe-ommd 的 57d89c5ad。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-188-2-swe-ommd`（分支 `SA-188-2-swe-ommd`，已建好）。

## 需求
- 參數與 Claude Code 相同：`notebook_path`、`cell_id`、`new_source`、`cell_type`、`edit_mode`（預設 replace）。
- 只接受 `.ipynb`；失敗時原檔不變。
- 先寫暫存檔再改名；連結與檔案權限保留，唯讀檔不改。
- 結果含 `success`、`path`、`operation`、`cell_id`。
- 不做：登記成工具、權限判定、畫面。

## 規則
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 用 Write 建立新檔時，內容直接換行，不要把換行寫成兩個字元；寫完用 `wc -l` 確認不是 1 行。
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 3 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-188-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/notebook/tool.rs`
```
//! SA-188（REQ-188 FR-188-01、02、09）：NotebookEdit 工具，參數名稱與 Claude Code 相同。
//! 尚未登記：登記前，config 的權限判定（工作目錄圍欄、模式、worktree）要先認得這個工具。

use super::{Change, edit};
use crate::tool::{AccessKind, FileUse, Tool};
use anyhow::{Context, anyhow, bail};
use async_trait::async_trait;
use serde_json::{Value, json};
use std::any::Any;
use std::fs;
use std::io::Write;
use std::path::Path;

pub struct NotebookEditTool;

#[async_trait]
impl Tool for NotebookEditTool {
    fn name(&self) -> String {
        "notebookedit".to_string()
    }

    fn description(&self) -> String {
        "Replace, insert or delete one cell of a Jupyter notebook (.ipynb file).".to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "notebook_path": {
                    "type": "string",
                    "description": "The path of the notebook to edit"
                },
                "cell_id": {
                    "type": "string",
                    "description": "The id of the cell to edit; a cell without an id is cell-N, counting from 0. With insert, the new cell goes after this cell, or at the top if omitted"
                },
                "new_source": {
                    "type": "string",
                    "description": "The new content of the cell; ignored with delete"
                },
                "cell_type": {
                    "type": "string",
                    "enum": ["code", "markdown"],
                    "description": "The type of the new cell; required with insert, ignored otherwise"
                },
                "edit_mode": {
                    "type": "string",
                    "enum": ["replace", "insert", "delete"],
                    "description": "Defaults to replace"
                }
            },
            "required": ["notebook_path", "new_source"]
        })
    }

    fn file_use(&self, args: &Value) -> FileUse {
        FileUse::path(AccessKind::Write, "notebook_path", args)
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let shown = required(&args, "notebook_path")?;
        let path = Path::new(shown);
        if path.extension().is_none_or(|extension| extension != "ipynb") {
            bail!("Not a .ipynb file: {shown}");
        }
        let mode = text(&args, "edit_mode").unwrap_or("replace");
        let change = change(mode, &args)?;
        let bytes = fs::read(path).with_context(|| format!("Cannot read {shown}"))?;
        let edited = edit(&bytes, &change).map_err(|reason| anyhow!("{shown}: {reason}"))?;
        save(path, &edited.text).with_context(|| format!("Cannot write {shown}"))?;
        Ok(json!({ "success": true, "path": shown, "operation": mode, "cell_id": edited.cell_id }))
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn text<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

fn required<'a>(args: &'a Value, key: &str) -> anyhow::Result<&'a str> {
    text(args, key).ok_or_else(|| anyhow!("Missing or invalid '{key}' argument"))
}

fn change<'a>(mode: &str, args: &'a Value) -> anyhow::Result<Change<'a>> {
    Ok(match mode {
        "replace" => Change::Replace { cell_id: required(args, "cell_id")?, source: required(args, "new_source")? },
        "insert" => Change::Insert {
            after: text(args, "cell_id"),
            cell_type: required(args, "cell_type")?,
            source: required(args, "new_source")?,
        },
        "delete" => Change::Delete { cell_id: required(args, "cell_id")? },
        other => bail!("edit_mode must be replace, insert or delete, not {other}"),
    })
}

/// 先寫暫存檔再改名，中途失敗時原檔不變。連結寫到它指向的檔案，檔案權限保留。
fn save(path: &Path, text: &str) -> anyhow::Result<()> {
    let target = path.canonicalize()?;
    // 改名不檢查原檔能不能寫，所以先以寫入方式開啟一次。
    let permissions = fs::OpenOptions::new().write(true).open(&target)?.metadata()?.permissions();
    let folder = target.parent().context("no parent directory")?;
    let mut temp = tempfile::NamedTempFile::new_in(folder)?;
    temp.write_all(text.as_bytes())?;
    temp.as_file().set_permissions(permissions)?;
    temp.persist(&target)?;
    Ok(())
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-188-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/notebook/tool/tests.rs`
```
use super::*;
use std::os::unix::fs::{PermissionsExt, symlink};

const BOOK: &str = r#"{"cells": [{"cell_type": "markdown", "id": "a", "metadata": {}, "source": ["old"]}], "metadata": {}, "nbformat": 4, "nbformat_minor": 5}"#;

fn folder() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("n.ipynb");
    fs::write(&path, BOOK).unwrap();
    let path = path.to_str().unwrap().to_string();
    (dir, path)
}

fn cells(path: &str) -> Value {
    let book: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    book["cells"].clone()
}

async fn error(args: Value) -> String {
    format!("{:#}", NotebookEditTool.invoke(args).await.unwrap_err())
}

#[tokio::test]
async fn replaces_inserts_and_deletes() {
    let (_dir, path) = folder();
    let done = |mode: &str, id: &str| json!({"success": true, "path": path, "operation": mode, "cell_id": id});
    let out = NotebookEditTool.invoke(json!({"notebook_path": path, "cell_id": "a", "new_source": "new"})).await.unwrap();
    assert_eq!((out, &cells(&path)[0]["source"]), (done("replace", "a"), &json!(["new"])));

    let insert = json!({"notebook_path": path, "edit_mode": "insert", "cell_type": "code", "new_source": "1"});
    assert_eq!(NotebookEditTool.invoke(insert).await.unwrap(), done("insert", "ommd-1"));
    assert_eq!(cells(&path)[0]["cell_type"], "code");

    let delete = json!({"notebook_path": path, "edit_mode": "delete", "cell_id": "a", "new_source": ""});
    assert_eq!(NotebookEditTool.invoke(delete).await.unwrap(), done("delete", "a"));
    assert_eq!(cells(&path).as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn failures_leave_the_file_alone() {
    let (dir, path) = folder();
    let missing = json!({"notebook_path": path, "cell_id": "z", "new_source": ""});
    assert!(error(missing).await.contains("cell not found: z"));
    let untyped = json!({"notebook_path": path, "edit_mode": "insert", "new_source": ""});
    assert!(error(untyped).await.contains("cell_type"));
    let unknown = json!({"notebook_path": path, "edit_mode": "move", "new_source": ""});
    assert!(error(unknown).await.contains("edit_mode"));
    assert!(error(json!({"notebook_path": "a.json", "new_source": ""})).await.contains("Not a .ipynb file"));
    assert_eq!(fs::read_to_string(&path).unwrap(), BOOK);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[tokio::test]
async fn keeps_the_link_and_the_permissions() {
    let (dir, path) = folder();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    let link = dir.path().join("link.ipynb");
    symlink(&path, &link).unwrap();
    NotebookEditTool.invoke(json!({"notebook_path": link, "cell_id": "a", "new_source": "new"})).await.unwrap();
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(cells(&path)[0]["source"], json!(["new"]));
    assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o640);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[test]
fn declares_the_notebook_as_written() {
    let used = NotebookEditTool.file_use(&json!({"notebook_path": "a.ipynb"}));
    assert_eq!(used, FileUse::Path { kind: AccessKind::Write, key: "notebook_path" });
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-188-2-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/tool/notebook.rs`（1 處，用 Edit）

1. 舊：
```
#[cfg(test)]
mod tests;
```
新：
```
pub mod tool;

#[cfg(test)]
mod tests;
```

## 步驟 4：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-2-swe-ommd status --short`（應為 1 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-2-swe-ommd add oh-my-moda/crates`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-2-swe-ommd commit -m 'SA-188: 新增 NotebookEdit 工具本體（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-2-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-2-swe-ommd show --stat HEAD`（應為 3 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-188-2-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit b4caa1379f74420e869e38f48aef3974c4ad080b

git status --short（第 4 項）：（無輸出）
git show --stat HEAD（第 4 項）：
commit b4caa1379f74420e869e38f48aef3974c4ad080b
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 15:03:28 2026 +0800

    SA-188: 新增 NotebookEdit 工具本體（試跑）

 .../crates/oh-my-moda-agent/src/tool/notebook.rs   |   2 +
 .../oh-my-moda-agent/src/tool/notebook/tool.rs     | 115 +++++++++++++++++++++
 .../src/tool/notebook/tool/tests.rs                |  70 +++++++++++++
 3 files changed, 187 insertions(+)

測試：未跑測試（交接單規定不跑 cargo、不執行 ommd）
