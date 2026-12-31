//! SA-188（REQ-188）：`NotebookEdit` 端到端測試。
//!
//! 每個「沒有寫入」都比對檔案內容不變、確認工具呼叫有得到結果，並有只差一個條件、會寫入的對照。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{self, Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::{json, Value};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const EDITS: &[&str] = &["--permission-mode", "acceptEdits"];
const OLD: &str = "old-source-188";
const NEW: &str = "new-source-188";

fn notebook() -> Value {
    json!({
        "cells": [
            {"cell_type": "code", "id": "first", "execution_count": 7, "metadata": {}, "source": OLD,
             "outputs": [{"output_type": "stream", "name": "stdout", "text": "1"}]},
            {"cell_type": "markdown", "id": "second", "metadata": {}, "source": "keep"},
        ],
        "metadata": {}, "nbformat": 4, "nbformat_minor": 5
    })
}

/// 專案內有一份 `a.ipynb`。
fn sandbox() -> Sandbox {
    let sb = Sandbox::new();
    write(&sb.path("proj/a.ipynb"));
    sb
}

fn write(path: &Path) {
    std::fs::write(path, notebook().to_string()).unwrap();
}

fn load(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// 把 `first` 的內容換成 [`NEW`]。
fn replace(path: &str) -> Value {
    json!({"notebook_path": path, "cell_id": "first", "new_source": NEW})
}

fn call(input: &Value) -> Reply {
    Reply::Json(vec![json!({"type": "tool_use", "id": "t1", "name": "NotebookEdit", "input": input})])
}

/// 以 `-p` 執行一次 `NotebookEdit`，回傳送回模型的工具結果（去掉跳脫字元）。
#[track_caller]
fn edit(sb: &Sandbox, input: &Value, args: &[&str]) -> String {
    let (stub, port) = Stub::start(vec![call(input)]);
    sb.print(port, &[&["-p", "go"], args].concat(), &[]);
    stub::result(&stub.request(2), "t1").replace('\\', "")
}

#[track_caller]
fn assert_written(path: &Path, result: &str) {
    assert_eq!(load(path)["cells"][0]["source"], NEW, "{result}");
}

#[track_caller]
fn assert_untouched(path: &Path, result: &str) {
    assert_eq!(load(path), notebook(), "{result}");
    assert!(!result.contains("\"success\":true"), "{result}");
}

#[test]
fn edits_each_mode() {
    let sb = sandbox();
    let path = sb.path("proj/a.ipynb");

    let result = edit(&sb, &replace("a.ipynb"), EDITS);
    let first = &load(&path)["cells"][0];
    assert_eq!((&first["source"], &first["outputs"], &first["execution_count"]), (&json!(NEW), &json!([]), &Value::Null));
    for field in [r#""success":true"#, r#""operation":"replace""#, r#""cell_id":"first""#] {
        assert!(result.contains(field), "{field}：{result}");
    }
    assert!(result.contains(&format!(r#""path":"{}""#, path.display())), "{result}");

    let insert = json!({"notebook_path": "a.ipynb", "edit_mode": "insert", "cell_type": "markdown", "new_source": "top"});
    let result = edit(&sb, &insert, EDITS);
    let cells = load(&path)["cells"].clone();
    assert_eq!(cells.as_array().unwrap().len(), 3);
    assert_eq!((&cells[0]["source"], &cells[0]["cell_type"]), (&json!("top"), &json!("markdown")));
    let id = cells[0]["id"].as_str().unwrap();
    assert!(result.contains(r#""operation":"insert""#) && result.contains(id), "{result}");

    let result = edit(&sb, &json!({"notebook_path": "a.ipynb", "edit_mode": "delete", "cell_id": "first"}), EDITS);
    let cells = load(&path)["cells"].clone();
    let left: Vec<_> = cells.as_array().unwrap().iter().map(|cell| cell["source"].clone()).collect();
    assert_eq!(left, ["top", "keep"]);
    assert!(result.contains(r#""operation":"delete""#), "{result}");

    let names: Vec<_> = std::fs::read_dir(sb.path("proj")).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert!(names.iter().all(|name| name == "a.ipynb" || name == ".git" || name == ".ommd"), "留下暫存檔：{names:?}");
}

#[test]
fn manual_mode_needs_approval() {
    let sb = sandbox();
    let path = sb.path("proj/a.ipynb");
    assert_untouched(&path, &edit(&sb, &replace("a.ipynb"), &[]));
    sb.settings(json!({"permissions": {"allow": ["Edit(**)"]}}));
    assert_written(&path, &edit(&sb, &replace("a.ipynb"), &[]));
}

#[test]
fn deny_rules_apply() {
    for (rule, written) in [("Edit(a.ipynb)", false), ("NotebookEdit", false), ("Edit(b.ipynb)", true)] {
        let sb = sandbox();
        let path = sb.path("proj/a.ipynb");
        sb.settings(json!({"permissions": {"deny": [rule]}}));
        let result = edit(&sb, &replace("a.ipynb"), EDITS);
        if written {
            assert_written(&path, &result);
        } else {
            assert_untouched(&path, &result);
        }
    }
}

#[test]
fn plan_mode_refuses() {
    let sb = sandbox();
    let path = sb.path("proj/a.ipynb");
    assert_untouched(&path, &edit(&sb, &replace("a.ipynb"), &["--permission-mode", "plan"]));
    assert_written(&path, &edit(&sb, &replace("a.ipynb"), EDITS));
}

#[test]
fn outside_and_protected_paths_ask() {
    let sb = sandbox();
    std::fs::create_dir_all(sb.path("proj/.git")).unwrap();
    std::fs::create_dir_all(sb.path("proj/sub")).unwrap();
    for (place, written) in [("outside.ipynb", false), ("proj/.git/x.ipynb", false), ("proj/sub/x.ipynb", true)] {
        let path = sb.path(place);
        write(&path);
        let result = edit(&sb, &replace(path.to_str().unwrap()), EDITS);
        if written {
            assert_written(&path, &result);
        } else {
            assert_untouched(&path, &result);
        }
    }
}

/// 權限只看 `notebook_path`；模型多帶的 `path`、`file_path` 不能讓工作目錄外的檔案通過。
#[test]
fn extra_path_arguments_are_ignored() {
    let sb = sandbox();
    let (inside, outside) = (sb.path("proj/a.ipynb"), sb.path("outside.ipynb"));
    write(&outside);
    let forged = |real: &Path, claimed: &Path| {
        let mut input = replace(real.to_str().unwrap());
        input["path"] = json!(claimed);
        input["file_path"] = json!(claimed);
        input
    };
    let result = edit(&sb, &forged(&outside, &inside), EDITS);
    assert_untouched(&outside, &result);
    assert_untouched(&inside, &result);
    assert_written(&inside, &edit(&sb, &forged(&inside, &outside), EDITS));
    assert_eq!(load(&outside), notebook());
}

#[test]
fn hooks_get_the_absolute_path() {
    for (code, written) in [(2, false), (0, true)] {
        let sb = sandbox();
        let path = sb.path("proj/a.ipynb");
        let hook = |matcher: &str, file: &str, code: i32| {
            let command = format!("cat >> {}; exit {code}", sb.path(file).display());
            json!({"matcher": matcher, "hooks": [{"type": "command", "command": command}]})
        };
        sb.settings(json!({"hooks": {"PreToolUse": [hook("NotebookEdit", "own.json", code), hook("Edit", "edit.json", 2)]}}));
        let result = edit(&sb, &replace("a.ipynb"), EDITS);
        let input = load(&sb.path("own.json"));
        assert_eq!(input["tool_name"], "NotebookEdit", "{input}");
        assert_eq!(input["tool_input"]["notebook_path"], json!(path), "{input}");
        assert!(!sb.path("edit.json").exists(), "matcher Edit 不該觸發");
        if written {
            assert_written(&path, &result);
        } else {
            assert_untouched(&path, &result);
        }
    }
}

#[test]
fn a_link_keeps_pointing_to_the_file() {
    let sb = sandbox();
    let (real, link) = (sb.path("proj/a.ipynb"), sb.path("proj/link.ipynb"));
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o640)).unwrap();
    std::os::unix::fs::symlink("a.ipynb", &link).unwrap();
    assert_written(&real, &edit(&sb, &replace("link.ipynb"), EDITS));
    assert_eq!(std::fs::read_link(&link).unwrap(), Path::new("a.ipynb"));
    assert_eq!(std::fs::metadata(&real).unwrap().permissions().mode() & 0o777, 0o640);
}

#[test]
fn the_prompt_shows_the_cell_change() {
    let sb = sandbox();
    let path = sb.path("proj/a.ipynb");
    let (stub, port) = Stub::start(vec![call(&replace("a.ipynb"))]);
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.send("go\r");
    tui.wait("核准選單", || tui.screen().contains("1. Yes"));
    let screen = tui.screen();
    for shown in ["Edit notebook", "a.ipynb", "cell_id", "first", OLD, NEW] {
        assert!(screen.contains(shown), "缺少 {shown}：\n{screen}");
    }
    assert_eq!(load(&path), notebook(), "核准前不能寫入");
    tui.send("1");
    assert_written(&path, &stub::result(&stub.request(2), "t1"));
    tui.wait("工具標題列", || tui.screen().contains("NotebookEdit(a.ipynb)"));
}
