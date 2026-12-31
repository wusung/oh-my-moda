use super::{plan, CellPlan};
use serde_json::{Value, json};
use std::path::Path;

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

/// 將 notebook 寫成臨時檔並回傳路徑（plan 需要真實存在的檔案）。
fn write_tmp(book: &Value) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let text = serde_json::to_string_pretty(book).unwrap();
    let path = dir.path().join("n.ipynb");
    std::fs::write(&path, text).unwrap();
    (dir, path)
}

fn run(bytes: &[u8], mode: &str, cell_id: &str, new_source: &str, cell_type: Option<&str>) -> (Value, CellPlan) {
    let (_dir, path) = write_tmp(&serde_json::from_slice(bytes).unwrap());
    let mut args = json!({"edit_mode": mode, "cell_id": cell_id, "new_source": new_source});
    if let Some(ct) = cell_type {
        args["cell_type"] = json!(ct);
    }
    let edited = plan(&path, &args, |p| std::fs::read(p)).unwrap();
    (serde_json::from_str(&String::from_utf8(edited.notebook.clone()).unwrap()).unwrap(), edited)
}

fn error(bytes: &[u8], mode: &str, cell_id: &str, new_source: &str, cell_type: Option<&str>) -> String {
    let (_dir, path) = write_tmp(&serde_json::from_slice(bytes).unwrap());
    let mut args = json!({"edit_mode": mode, "cell_id": cell_id, "new_source": new_source});
    if let Some(ct) = cell_type {
        args["cell_type"] = json!(ct);
    }
    plan(&path, &args, |p| std::fs::read(p)).unwrap_err().to_string()
}

#[test]
fn replace_clears_code_outputs_and_keeps_rest() {
    let (out, edited) = run(&serde_json::to_vec(&book(true)).unwrap(), "replace", "a", "x = 1\n\nprint(x)", None);
    assert_eq!(out["cells"][0]["source"], json!(["x = 1\n", "\n", "print(x)"]));
    assert_eq!(out["cells"][0]["execution_count"], Value::Null);
    assert_eq!(out["cells"][0]["outputs"], json!([]));
    assert_eq!(out["cells"][0]["metadata"], json!({"tags": ["x"]}));
    assert_eq!(out["cells"][0]["id"], json!("a"));
    assert_eq!(edited.operation, "replace");
    assert_eq!(edited.cell_id, "a");
    assert_eq!(edited.before, "print(1)");
    assert_eq!(edited.after, "x = 1\n\nprint(x)");
    // markdown 儲格與 metadata 逐欄相同，沒有動到
    assert_eq!(out["cells"][1], book(true)["cells"][1]);
}

#[test]
fn replace_markdown_does_not_clear_counts() {
    let (out, _) = run(&serde_json::to_vec(&book(true)).unwrap(), "replace", "b", "新內容", None);
    assert_eq!(out["cells"][1]["source"], json!(["新內容"]));
    assert_eq!(out["cells"][1].get("execution_count"), None);
    assert_eq!(out["cells"][1].get("outputs"), None);
}

#[test]
fn insert_goes_to_top_or_after_a_cell() {
    let base = serde_json::to_vec(&book(true)).unwrap();
    let (top, edited) = run(&base, "insert", "a", "# 標題", Some("markdown"));
    assert_eq!(
        top["cells"][0],
        json!({"cell_type": "markdown", "id": "ommd-0", "metadata": {}, "source": ["# 標題"]})
    );
    assert_eq!(edited.cell_id, "ommd-0");
    assert_eq!(top["cells"].as_array().unwrap().len(), 3);

    let (next, _) = run(&serde_json::to_vec(&top).unwrap(), "insert", "a", "", Some("code"));
    assert_eq!(
        next["cells"][2],
        json!({"cell_type": "code", "execution_count": null, "outputs": [], "metadata": {}, "source": []})
    );
}

#[test]
fn insert_without_cell_id_goes_to_top() {
    let (top, _) = run(&serde_json::to_vec(&book(true)).unwrap(), "insert", "", "# 頂", Some("markdown"));
    assert_eq!(top["cells"][0]["cell_type"], "markdown");
    assert_eq!(top["cells"][0]["source"], json!(["# 頂"]));
}

#[test]
fn cells_without_ids_are_addressed_by_position() {
    let (after, edited) = run(
        &serde_json::to_vec(&book(false)).unwrap(),
        "insert",
        "cell-0",
        "x",
        Some("markdown"),
    );
    assert_eq!(after["cells"][1].get("id"), None);
    assert_eq!(edited.cell_id, "cell-1");

    let (after, _) = run(&serde_json::to_vec(&book(false)).unwrap(), "delete", "cell-0", "", None);
    assert_eq!(after["cells"], json!([book(false)["cells"][1]]));

    // 有 id 的儲格不能用 cell-<index> 指定。
    let err = error(&serde_json::to_vec(&book(true)).unwrap(), "delete", "cell-0", "", None);
    assert_eq!(err, "cell not found: cell-0");
}

#[test]
fn rejects_files_that_are_not_notebooks() {
    assert!(error(b"\xff\xfe", "delete", "a", "", None).contains("invalid UTF-8"));
    for text in ["", "[]", "{}", r#"{"cells": 1}"#, r#"{"cells": ["a"]}"#] {
        assert!(
            error(text.as_bytes(), "delete", "a", "", None).contains("Not a valid notebook"),
            "{text}"
        );
    }
}

#[test]
fn rejects_bad_edit_mode_and_cell_type() {
    let bytes = serde_json::to_vec(&book(true)).unwrap();
    assert_eq!(
        error(&bytes, "move", "a", "", None),
        "edit_mode must be replace, insert or delete"
    );
    assert_eq!(
        error(&bytes, "insert", "a", "", Some("raw")),
        "cell_type must be code or markdown when inserting"
    );
}

#[test]
fn rejects_missing_cell() {
    let bytes = serde_json::to_vec(&book(true)).unwrap();
    assert_eq!(error(&bytes, "replace", "z", "x", None), "cell not found: z");
    assert_eq!(error(&bytes, "insert", "z", "x", Some("markdown")), "cell not found: z");
    assert_eq!(error(&bytes, "delete", "z", "", None), "cell not found: z");
}

#[test]
fn rejects_not_ipynb_without_reading() {
    let err = error(b"{}", "replace", "a", "x", None);
    assert_eq!(err, "Not a .ipynb file: n.ipynb");
}

#[test]
fn add_id_only_for_45_and_newer() {
    // 4.5：新儲格加 id
    let mut b45 = book(true);
    b45["nbformat_minor"] = json!(5);
    let (out, _) = run(&serde_json::to_vec(&b45).unwrap(), "insert", "", "x", Some("markdown"));
    assert!(out["cells"][0].get("id").is_some());

    // 4.4：新儲格不加 id
    let mut b44 = book(false);
    b44["nbformat_minor"] = json!(4);
    let (out, _) = run(&serde_json::to_vec(&b44).unwrap(), "insert", "", "x", Some("markdown"));
    assert_eq!(out["cells"][0].get("id"), None);

    // nbformat > 4：加 id
    let mut b6 = book(false);
    b6["nbformat"] = json!(6);
    let (out, _) = run(&serde_json::to_vec(&b6).unwrap(), "insert", "", "x", Some("markdown"));
    assert!(out["cells"][0].get("id").is_some());
}

#[test]
fn generated_ids_are_unique_and_eight_hex() {
    let mut b = book(false);
    b["nbformat_minor"] = json!(5);
    let bytes = serde_json::to_vec(&b).unwrap();
    let (out1, e1) = run(&bytes, "insert", "", "a", Some("markdown"));
    let id1 = e1.cell_id.clone();
    assert!(id1.chars().all(char::is_ascii_hexdigit));
    assert_eq!(id1.len(), 8);

    let bytes1 = serde_json::to_vec(&out1).unwrap();
    let (out2, e2) = run(&bytes1, "insert", "", "b", Some("markdown"));
    assert_ne!(e2.cell_id, id1);
    assert_eq!(e2.cell_id.len(), 8);
}

#[test]
fn keeps_bom_and_trailing_newline() {
    let b = book(true);
    let pretty = serde_json::to_string_pretty(&b).unwrap();
    let dir = tempfile::tempdir().unwrap();

    // 有 BOM 與結尾換行。
    let path = dir.path().join("n.ipynb");
    std::fs::write(&path, format!("\u{feff}{pretty}\n")).unwrap();
    let args = json!({"edit_mode": "delete", "cell_id": "b", "new_source": ""});
    let edited = plan(&path, &args, |p| std::fs::read(p)).unwrap();
    let text = String::from_utf8(edited.notebook).unwrap();
    assert!(text.starts_with('\u{feff}'));
    assert!(text.ends_with('\n'));

    // 無結尾換行時不加。
    let path2 = dir.path().join("n2.ipynb");
    std::fs::write(&path2, pretty).unwrap();
    let edited2 = plan(&path2, &args, |p| std::fs::read(p)).unwrap();
    let text2 = String::from_utf8(edited2.notebook).unwrap();
    assert!(!text2.ends_with('\n'));
}

#[test]
fn one_space_indent() {
    let b = book(true);
    let (_dir, path) = write_tmp(&b);
    let args = json!({"edit_mode": "delete", "cell_id": "b", "new_source": ""});
    let edited = plan(&path, &args, |p| std::fs::read(p)).unwrap();
    let text = String::from_utf8(edited.notebook).unwrap();
    let second = text.lines().nth(1).unwrap_or_default();
    let indent = &second[..second.len() - second.trim_start().len()];
    assert_eq!(indent, " ");
}
