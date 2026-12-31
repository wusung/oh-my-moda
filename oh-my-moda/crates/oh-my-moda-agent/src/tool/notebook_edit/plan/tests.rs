use super::{plan, CellPlan};
use serde_json::{json, Value};

/// 兩個儲格的 notebook；`ids` 決定是 4.5（有 id）或 4.4（沒有 id）格式。
fn book(ids: bool) -> Value {
    let mut book = json!({
        "cells": [
            {"cell_type": "code", "execution_count": 3, "metadata": {"tags": ["x"]}, "outputs": [{"text": "1"}], "source": ["a = 1\n", "print(a)"]},
            {"cell_type": "markdown", "metadata": {"keep": true}, "source": "說明"},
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

/// 把 `bytes` 存成 `name` 後計算修改。
fn plan_file(name: &str, bytes: &[u8], args: Value) -> anyhow::Result<CellPlan> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    plan(&path, &args, |p| std::fs::read(p))
}

fn run(book: &Value, args: Value) -> (Value, CellPlan) {
    let edited = plan_file("n.ipynb", book.to_string().as_bytes(), args).unwrap();
    (serde_json::from_slice(&edited.notebook).unwrap(), edited)
}

fn error(bytes: &[u8], args: Value) -> String {
    plan_file("n.ipynb", bytes, args).err().expect("應該失敗").to_string()
}

#[test]
fn replace_clears_code_outputs_and_keeps_the_rest() {
    let (out, edited) = run(&book(true), json!({"cell_id": "a", "new_source": "x = 1\nprint(x)"}));
    let mut expected = book(true);
    expected["cells"][0]["source"] = json!("x = 1\nprint(x)");
    expected["cells"][0]["execution_count"] = Value::Null;
    expected["cells"][0]["outputs"] = json!([]);
    assert_eq!(out, expected);
    assert_eq!((edited.operation, edited.cell_id.as_str()), ("replace", "a"));
    assert_eq!((edited.before.as_str(), edited.after.as_str()), ("a = 1\nprint(a)", "x = 1\nprint(x)"));
}

#[test]
fn replace_markdown_adds_no_code_fields() {
    let (out, edited) = run(&book(true), json!({"edit_mode": "replace", "cell_id": "b", "new_source": "新"}));
    let mut expected = book(true);
    expected["cells"][1]["source"] = json!("新");
    assert_eq!(out, expected);
    assert_eq!(edited.before, "說明");
}

#[test]
fn insert_goes_to_the_top_or_after_a_cell() {
    for args in [json!({}), json!({"cell_id": ""})] {
        let mut args = args;
        args["edit_mode"] = json!("insert");
        args["cell_type"] = json!("markdown");
        args["new_source"] = json!("# 標題");
        let (out, edited) = run(&book(true), args);
        assert_eq!(
            out["cells"][0],
            json!({"cell_type": "markdown", "id": edited.cell_id, "metadata": {}, "source": "# 標題"})
        );
        assert_eq!(out["cells"].as_array().unwrap()[1..], book(true)["cells"].as_array().unwrap()[..]);
        assert_eq!((edited.operation, edited.before.as_str(), edited.after.as_str()), ("insert", "", "# 標題"));
    }
    // 沒有 new_source 時是空的儲格。
    let (out, edited) = run(&book(true), json!({"edit_mode": "insert", "cell_id": "a", "cell_type": "code"}));
    assert_eq!(
        out["cells"][1],
        json!({"cell_type": "code", "execution_count": null, "id": edited.cell_id, "metadata": {}, "outputs": [], "source": ""})
    );
    assert_eq!(out["cells"][2], book(true)["cells"][1]);
}

#[test]
fn delete_removes_only_that_cell() {
    let (out, edited) = run(&book(true), json!({"edit_mode": "delete", "cell_id": "a"}));
    let mut expected = book(true);
    expected["cells"].as_array_mut().unwrap().remove(0);
    assert_eq!(out, expected);
    assert_eq!((edited.operation, edited.cell_id.as_str()), ("delete", "a"));
    assert_eq!((edited.before.as_str(), edited.after.as_str()), ("a = 1\nprint(a)", ""));
}

#[test]
fn cells_without_ids_are_addressed_by_position() {
    let insert = json!({"edit_mode": "insert", "cell_id": "cell-0", "cell_type": "markdown", "new_source": "x"});
    let (out, edited) = run(&book(false), insert);
    assert_eq!(out["cells"][1], json!({"cell_type": "markdown", "metadata": {}, "source": "x"}));
    assert_eq!(edited.cell_id, "cell-1");

    let delete = json!({"edit_mode": "delete", "cell_id": "cell-0"});
    let (out, edited) = run(&book(false), delete.clone());
    assert_eq!(out["cells"], json!([book(false)["cells"][1]]));
    assert_eq!(edited.cell_id, "cell-0");
    // 有 id 的儲格不能用位置指定。
    assert_eq!(error(book(true).to_string().as_bytes(), delete), "cell not found: cell-0");
}

/// 只有 4.5 以後的格式才加 `id`：8 個十六進位字元，不與現有的重複。
#[test]
fn new_cells_get_an_id_only_in_newer_formats() {
    let insert = json!({"edit_mode": "insert", "cell_type": "code"});
    for (major, minor, has_id) in [(4, 4, false), (4, 5, true), (5, 0, true), (3, 9, false)] {
        let mut book = book(false);
        book["nbformat"] = json!(major);
        book["nbformat_minor"] = json!(minor);
        let (out, edited) = run(&book, insert.clone());
        assert_eq!(out["cells"][0].get("id").is_some(), has_id, "{major}.{minor}");
        if has_id {
            assert!(edited.cell_id.len() == 8 && edited.cell_id.chars().all(|c| c.is_ascii_hexdigit()));
            assert_ne!(run(&out, insert.clone()).1.cell_id, edited.cell_id);
        }
    }
}

#[test]
fn rejects_files_that_are_not_notebooks() {
    let delete = json!({"edit_mode": "delete", "cell_id": "a"});
    assert!(error(b"\xff\xfe", delete.clone()).starts_with("invalid UTF-8: "));
    for text in ["", "{\"secret-text\"", "[]", "{}", r#"{"cells": 1}"#, r#"{"cells": ["secret-text"]}"#] {
        let message = error(text.as_bytes(), delete.clone());
        assert!(message.starts_with("Not a valid notebook: ") && !message.contains("secret-text"), "{text}: {message}");
    }
    let notebook = book(true).to_string();
    let message = plan_file("n.json", notebook.as_bytes(), delete.clone()).err().unwrap().to_string();
    assert!(message.starts_with("Not a .ipynb file: "), "{message}");
    assert!(plan_file("N.IPYNB", notebook.as_bytes(), delete.clone()).is_ok());

    let unread = |_: &std::path::Path| -> std::io::Result<Vec<u8>> { panic!("不應讀檔") };
    for (path, reason) in [("/nonexistent/n.txt", "Not a .ipynb file: "), ("/nonexistent/n.ipynb", "File does not exist: ")] {
        let message = plan(path.as_ref(), &delete, unread).err().unwrap().to_string();
        assert_eq!(message, format!("{reason}{path}"));
    }
}

#[test]
fn rejects_bad_arguments() {
    let notebook = book(true).to_string();
    let cell_type = "cell_type must be code or markdown when inserting";
    for (args, message) in [
        (json!({"edit_mode": "move", "cell_id": "a"}), "edit_mode must be replace, insert or delete"),
        (json!({"edit_mode": "insert", "cell_type": "raw"}), cell_type),
        (json!({"edit_mode": "insert"}), cell_type),
        (json!({"edit_mode": "insert", "cell_type": "code", "cell_id": "z"}), "cell not found: z"),
        (json!({"edit_mode": "delete", "cell_id": "z"}), "cell not found: z"),
        (json!({"cell_id": "z", "new_source": "x"}), "cell not found: z"),
        (json!({"edit_mode": "delete"}), "Missing or invalid 'cell_id' argument"),
        (json!({"new_source": "x"}), "Missing or invalid 'cell_id' argument"),
        (json!({"cell_id": "a"}), "Missing or invalid 'new_source' argument"),
    ] {
        assert_eq!(error(notebook.as_bytes(), args.clone()), message, "{args}");
    }
}

/// 縮排 1 格；開頭的 BOM 與結尾換行跟原檔相同。
#[test]
fn keeps_the_file_format() {
    let source = book(true).to_string();
    for (start, end) in [("", ""), ("\u{feff}", "\n")] {
        let file = format!("{start}{source}{end}");
        let edited = plan_file("n.ipynb", file.as_bytes(), json!({"edit_mode": "delete", "cell_id": "b"})).unwrap();
        let text = String::from_utf8(edited.notebook).unwrap();
        assert!(text.starts_with(&format!("{start}{{\n \"")), "{text}");
        assert!(text.ends_with(&format!("\n}}{end}")), "{text}");
    }
}
