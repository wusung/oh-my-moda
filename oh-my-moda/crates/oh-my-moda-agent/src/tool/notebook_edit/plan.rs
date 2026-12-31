//! SA-188（REQ-188 FR-188-02～06）：修改 Jupyter notebook 的單一儲格。
//! 純邏輯，不寫檔；執行、核准提示與結果預覽共用。

use anyhow::{anyhow, bail, Context};
use serde::Serialize;
use serde_json::{Value, json};
use serde_json::ser::{PrettyFormatter, Serializer};
use std::path::Path;
use uuid::Uuid;

/// 一次儲格修改；不寫檔。執行、核准提示與結果預覽共用。
pub(crate) struct CellPlan {
    pub operation: &'static str,   // "replace"、"insert"、"delete"
    pub cell_id: String,           // 受影響的儲格；沒有 id 時是 `cell-<index>`
    pub before: String,            // 儲格原本的內容；insert 為空
    pub after: String,             // 新內容；delete 為空
    pub notebook: Vec<u8>,         // 要寫入的整個檔案
}

/// 依序檢查參數與檔案，算出要寫入的整個 notebook 與受影響的儲格。
/// 失敗時回傳原因，呼叫端不應寫檔。
pub(crate) fn plan(
    path: &Path,
    args: &Value,
    read: impl FnOnce(&Path) -> std::io::Result<Vec<u8>>,
) -> anyhow::Result<CellPlan> {
    let path_text = path.display().to_string();

    // 1. 副檔名必須是 .ipynb（不分大小寫），不讀檔。
    if path.extension().is_none_or(|ext| ext.to_string_lossy().to_ascii_lowercase() != "ipynb") {
        bail!("Not a .ipynb file: {path_text}");
    }

    // 2. edit_mode 必須是三者之一。
    let mode = args.get("edit_mode").and_then(Value::as_str).unwrap_or("replace");
    if !matches!(mode, "replace" | "insert" | "delete") {
        bail!("edit_mode must be replace, insert or delete");
    }

    // 3. 檔案必須存在。
    if !path.exists() {
        bail!("File does not exist: {path_text}");
    }

    // 4. 讀檔、UTF-8、去掉開頭 BOM（寫回時保留）。
    let bytes = read(path).with_context(|| format!("Cannot read {path_text}"))?;
    let (bom, bytes) = strip_bom(&bytes);
    let text = std::str::from_utf8(bytes).map_err(|e| anyhow!("invalid UTF-8: {path_text}"))?;

    // 5. JSON 與 notebook 結構。
    let mut book: Value = serde_json::from_str(text).map_err(|e| {
        anyhow!("Not a valid notebook: line {}, column {}", e.line(), e.column())
    })?;
    let Value::Object(_) = book else {
        bail!("Not a valid notebook: top level is not an object");
    };
    let cells = book
        .get_mut("cells")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| anyhow!("Not a valid notebook: cells is not an array"))?;
    if !cells.iter().all(Value::is_object) {
        bail!("Not a valid notebook: a cell is not an object");
    }

    let needs_id = notebook_needs_id(&book);

    // 6. insert 時 cell_type 必須是 code 或 markdown。
    if mode == "insert" {
        let cell_type = args.get("cell_type").and_then(Value::as_str).unwrap_or("");
        if !matches!(cell_type, "code" | "markdown") {
            bail!("cell_type must be code or markdown when inserting");
        }
    }

    let part = match mode {
        "replace" => do_replace(cells, args)?,
        "insert" => do_insert(cells, args, needs_id)?,
        "delete" => do_delete(cells, args)?,
        _ => unreachable!(),
    };

    // 寫出：縮排 1 個空格，原檔有結尾換行才加結尾換行。
    let mut out = Vec::new();
    if let Some(b) = bom {
        out.extend_from_slice(&b);
    }
    let mut serializer = Serializer::with_formatter(&mut out, PrettyFormatter::with_indent(b" "));
    book.serialize(&mut serializer).map_err(|e| anyhow!("{e}"))?;
    let mut notebook = String::from_utf8(out).map_err(|e| anyhow!("{e}"))?;
    if text.ends_with('\n') {
        notebook.push('\n');
    }

    Ok(CellPlan {
        operation: part.operation,
        cell_id: part.cell_id,
        before: part.before,
        after: part.after,
        notebook: notebook.into_bytes(),
    })
}

struct Part {
    operation: &'static str,
    cell_id: String,
    before: String,
    after: String,
}

fn do_replace(cells: &mut Vec<Value>, args: &Value) -> anyhow::Result<Part> {
    let cell_id = required_str(args, "cell_id")?;
    let source = required_str(args, "new_source")?;
    let at = find_cell(cells, cell_id)?;
    let before = source_to_string(&cells[at]);
    cells[at]["source"] = lines(source);
    if cells[at]["cell_type"] == "code" {
        cells[at]["execution_count"] = Value::Null;
        cells[at]["outputs"] = json!([]);
    }
    Ok(Part {
        operation: "replace",
        cell_id: name(&cells[at], at),
        before,
        after: source.to_string(),
    })
}

fn do_insert(cells: &mut Vec<Value>, args: &Value, needs_id: bool) -> anyhow::Result<Part> {
    let after = args.get("cell_id").and_then(Value::as_str);
    let cell_type = required_str(args, "cell_type")?;
    let source = required_str(args, "new_source")?;
    let at = match after {
        Some(id) => find_cell(cells, id)? + 1,
        None => 0,
    };
    let cell = new_cell(cells, cell_type, source, needs_id)?;
    cells.insert(at, cell);
    Ok(Part {
        operation: "insert",
        cell_id: name(&cells[at], at),
        before: String::new(),
        after: source.to_string(),
    })
}

fn do_delete(cells: &mut Vec<Value>, args: &Value) -> anyhow::Result<Part> {
    let cell_id = required_str(args, "cell_id")?;
    let at = find_cell(cells, cell_id)?;
    let before = source_to_string(&cells[at]);
    let cell_id_out = name(&cells[at], at);
    cells.remove(at);
    Ok(Part {
        operation: "delete",
        cell_id: cell_id_out,
        before,
        after: String::new(),
    })
}

/// 先比對 id；沒有符合時，`cell-<index>` 只能指向沒有 id 的儲格。
fn find_cell(cells: &[Value], cell_id: &str) -> anyhow::Result<usize> {
    if let Some(at) = cells.iter().position(|c| c.get("id").and_then(Value::as_str) == Some(cell_id)) {
        return Ok(at);
    }
    if let Some(index) = cell_id.strip_prefix("cell-").and_then(|s| s.parse::<usize>().ok()) {
        if let Some(cell) = cells.get(index) {
            if cell.get("id").is_none() {
                return Ok(index);
            }
        }
    }
    bail!("cell not found: {cell_id}")
}

fn name(cell: &Value, at: usize) -> String {
    cell.get("id").and_then(Value::as_str).map_or_else(|| format!("cell-{at}"), ToString::to_string)
}

fn source_to_string(cell: &Value) -> String {
    match &cell["source"] {
        Value::String(s) => s.clone(),
        Value::Array(arr) => arr.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(""),
        _ => String::new(),
    }
}

/// Jupyter 把內容存成一行一個字串，換行留在行尾。
fn lines(source: &str) -> Value {
    source.split_inclusive('\n').map(|s| Value::String(s.to_string())).collect()
}

fn new_cell(
    cells: &[Value],
    cell_type: &str,
    source: &str,
    needs_id: bool,
) -> anyhow::Result<Value> {
    if !matches!(cell_type, "code" | "markdown") {
        bail!("cell_type must be code or markdown when inserting");
    }
    let mut cell = json!({"cell_type": cell_type, "metadata": {}});
    cell["source"] = lines(source);
    if cell_type == "code" {
        cell["execution_count"] = Value::Null;
        cell["outputs"] = json!([]);
    }
    if needs_id {
        let id = loop {
            let candidate = Uuid::new_v4().to_string();
            let id = &candidate[..8];
            if cells.iter().all(|c| c.get("id").and_then(Value::as_str) != Some(id)) {
                break id.to_string();
            }
        };
        cell["id"] = json!(id);
    }
    Ok(cell)
}

/// nbformat > 4，或等於 4 且 nbformat_minor ≥ 5 時需要 id。
fn notebook_needs_id(book: &Value) -> bool {
    match book.get("nbformat").and_then(Value::as_u64) {
        Some(4) => book.get("nbformat_minor").and_then(Value::as_u64).unwrap_or(0) >= 5,
        Some(n) => n > 4,
        None => false,
    }
}

fn strip_bom(bytes: &[u8]) -> (Option<Vec<u8>>, &[u8]) {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return (Some(bytes[..3].to_vec()), &bytes[3..]);
    }
    (None, bytes)
}

fn required_str<'a>(args: &'a Value, key: &str) -> anyhow::Result<&'a str> {
    args.get(key).and_then(Value::as_str)
        .ok_or_else(|| anyhow!("Missing or invalid '{key}' argument"))
}

#[cfg(test)]
mod tests;
