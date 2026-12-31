//! SA-188（REQ-188 FR-188-01、02、09）：NotebookEdit 工具，參數名稱與 Claude Code 相同。

pub mod plan;

use crate::tool::{AccessKind, FileUse, Tool};
use anyhow::{anyhow, Context};
use async_trait::async_trait;
use oh_my_moda_config::file_update::in_place;
use serde_json::{Value, json};
use std::any::Any;
use std::fs;
use std::path::Path;

/// NotebookEdit 工具：修改 Jupyter notebook（`.ipynb`）的單一儲格。
/// `cell_id` 可以從讀取檔案得到；舊格式沒有 id 的儲格用 `cell-<index>`（從 0 起算）。
pub struct NotebookEditTool;

#[async_trait]
impl Tool for NotebookEditTool {
    fn name(&self) -> String {
        "NotebookEdit".to_string()
    }

    fn description(&self) -> String {
        "Replace, insert or delete one cell of a Jupyter notebook (.ipynb file). \
         cell_id identifies the cell; cells without an id are addressed as cell-N counting from 0.".to_string()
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
            "required": ["notebook_path"]
        })
    }

    fn file_use(&self, args: &Value) -> FileUse {
        FileUse::path(AccessKind::Write, "notebook_path", args)
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let shown = required(&args, "notebook_path")?;
        let path = Path::new(shown);
        let edited = plan::plan(path, &args, |p| fs::read(p))?;
        let text = std::str::from_utf8(&edited.notebook).map_err(|e| anyhow!("{e}"))?;
        save(path, text).with_context(|| format!("Cannot write {shown}"))?;
        Ok(json!({ "success": true, "path": shown, "operation": edited.operation, "cell_id": edited.cell_id }))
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

/// 原地寫入（D-375），中途失敗時寫回舊內容。連結寫到它指向的檔案，檔案權限保留。
fn save(path: &Path, text: &str) -> anyhow::Result<()> {
    anyhow::ensure!(in_place::overwrite(path, text.as_bytes(), None)?, "file no longer exists");
    Ok(())
}

#[cfg(test)]
mod tests;
