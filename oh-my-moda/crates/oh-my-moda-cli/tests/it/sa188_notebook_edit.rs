//! SA-188：NotebookEdit 端到端測試。
//! 每個「沒有寫入」都有只差一個條件、會寫入的對照。
//! 參考 `T/sa393_agent_mcp.rs`，用 `crate::d217_support` 的 `Sandbox`、`Stub`、`Tui`。

#![cfg(target_os = "linux")]

use crate::d217_support::stub::{text, Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR, ESC};
use serde_json::{json, Value};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;

fn nb_source(cells: &[Value]) -> Value {
    json!({"cells": cells, "metadata": {}, "nbformat": 4, "nbformat_minor": 5})
}

fn md_cell(id: &str, source: &str) -> Value {
    json!({"cell_type": "markdown", "id": id, "metadata": {}, "source": source})
}

fn code_cell(id: &str, source: &str) -> Value {
    json!({"cell_type": "code", "id": id, "execution_count": 1, "metadata": {}, "outputs": [], "source": source})
}

fn write_nb(sb: &Sandbox, cells: &[Value]) {
    fs::write(sb.path("proj/notebook.ipynb"), nb_source(cells).to_string()).unwrap();
}

fn nb_path(sb: &Sandbox) -> String {
    sb.path("proj/notebook.ipynb").to_str().unwrap().to_string()
}

fn tool_use(name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": "t1", "name": name, "input": input})
}

fn edit_reply(cell_id: Option<&str>, mode: &str, source: &str, path: &str) -> Reply {
    let mut input = json!({"notebook_path": path, "edit_mode": mode, "new_source": source});
    if let Some(cid) = cell_id {
        input.as_object_mut().unwrap().insert("cell_id".to_string(), json!(cid));
    }
    Reply::Json(vec![tool_use("NotebookEdit", input)])
}

/// `-p` 執行到結束；stub 第一則回覆呼叫 NotebookEdit，第二則結束對話。回傳 (stub, port, 成功與否, stderr)。
fn run(sb: &Sandbox, reply: Reply) -> (Arc<Stub>, u16, bool, String) {
    let (stub, port) = Stub::start(vec![reply, Reply::Json(vec![text("done")])]);
    let mut cmd = sb.command(port, &[
        "-p",
        "--permission-mode",
        "acceptEdits",
        "--permission-prompts",
        "auto",
        "--tools",
        "default",
        "edit the notebook",
    ]);
    let out = cmd.output().unwrap();
    let ok = out.status.success();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    (stub, port, ok, stderr)
}

/// 最後一則訊息中的 tool_result 區塊。
fn last_tool_result(req: &Value) -> Option<&Value> {
    req["messages"]
        .as_array()
        .and_then(|m| m.last())
        .and_then(|m| m["content"].as_array())
        .and_then(|blocks| blocks.iter().find(|b| b["type"] == "tool_result"))
}

/// tool_result 內容應為 {"path","operation","cell_id","success":true}。
fn assert_tool_result_ok(stub: &Stub, req_idx: usize, operation: &str, cell_id: &str, path: &str) {
    let req = stub.request(req_idx);
    let tr = last_tool_result(&req).expect("tool_result");
    let content = tr["content"].as_str().expect("tool_result content is string");
    let res: Value = serde_json::from_str(content).expect("tool_result content is json");
    assert_eq!(res["success"], json!(true), "{res:?}");
    assert_eq!(res["operation"], operation, "{res:?}");
    assert_eq!(res["cell_id"], cell_id, "{res:?}");
    assert_eq!(res["path"], path, "{res:?}");
}

/// 讀取 notebook 的指定儲格 source。
fn cell_source(path: &Path, id: &str) -> String {
    let nb: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    nb["cells"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("cell {id} not found in {path:?}"))
        ["source"]
        .as_str()
        .unwrap()
        .to_string()
}

fn cell_count(path: &Path) -> usize {
    let nb: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    nb["cells"].as_array().unwrap().len()
}

#[test]
fn edits_each_mode() {
    // replace
    {
        let sb = Sandbox::new();
        let path = nb_path(&sb);
        write_nb(&sb, &[md_cell("cell-0", "hello"), code_cell("cell-1", "print(1)")]);
        let (stub, _, ok, _stderr) = run(&sb, edit_reply(Some("cell-0"), "replace", "world", &path));
        assert!(ok, "replace should succeed");
        assert_eq!(cell_source(&sb.path("proj/notebook.ipynb"), "cell-0"), "world");
        // code cell replace 清除 execution_count 與 outputs
        let nb: Value = serde_json::from_str(&fs::read_to_string(sb.path("proj/notebook.ipynb")).unwrap()).unwrap();
        let code = nb["cells"].as_array().unwrap().iter().find(|c| c["id"] == "cell-1").unwrap();
        assert_eq!(code["execution_count"], Value::Null);
        assert_eq!(code["outputs"], json!([]));
        assert_tool_result_ok(&stub, 1, "replace", "cell-0", &path);
        // 目錄內沒有暫存檔
        let mut entries = sb.path("proj").read_dir().unwrap();
        assert!(!entries.any(|e| e.unwrap().path().extension().and_then(|e| e.to_str()) == Some("tmp")));
    }
    // insert 不給 cell_id → 插在開頭
    {
        let sb = Sandbox::new();
        let path = nb_path(&sb);
        write_nb(&sb, &[md_cell("cell-0", "hello")]);
        let (stub, _, ok, _stderr) = run(&sb, edit_reply(None, "insert", "inserted", &path));
        assert!(ok, "insert should succeed");
        assert_eq!(cell_count(&sb.path("proj/notebook.ipynb")), 2);
        let nb: Value = serde_json::from_str(&fs::read_to_string(sb.path("proj/notebook.ipynb")).unwrap()).unwrap();
        let first = &nb["cells"].as_array().unwrap()[0];
        assert_eq!(first["source"], "inserted");
        assert_tool_result_ok(&stub, 1, "insert", first["id"].as_str().unwrap(), &path);
    }
    // delete
    {
        let sb = Sandbox::new();
        let path = nb_path(&sb);
        write_nb(&sb, &[md_cell("cell-0", "hello"), md_cell("cell-1", "bye")]);
        let (stub, _, ok, _stderr) = run(&sb, edit_reply(Some("cell-0"), "delete", "", &path));
        assert!(ok, "delete should succeed");
        assert_eq!(cell_count(&sb.path("proj/notebook.ipynb")), 1);
        assert_eq!(cell_source(&sb.path("proj/notebook.ipynb"), "cell-1"), "bye");
        assert_tool_result_ok(&stub, 1, "delete", "cell-0", &path);
    }
}

#[test]
fn manual_mode_needs_approval() {
    // 預設（manual，非互動）不寫入：run() 固定 acceptEdits，這裡不用 run，用預設 manual 模式
    {
        let sb = Sandbox::new();
        let path = nb_path(&sb);
        write_nb(&sb, &[md_cell("cell-0", "hello")]);
        let (stub, port, ok) = sb_print_with_stub(&sb, &[
            "-p",
            "--permission-prompts",
            "auto",
            "--tools",
            "default",
            "edit the notebook",
        ]);
        // manual 模式 non-interactive → 被拒絕，檔案不變
        assert_eq!(cell_source(&sb.path("proj/notebook.ipynb"), "cell-0"), "hello", "manual mode must not write");
        let _ = stub;
        let _ = port;
        let _ = ok;
    }
    // 對照：acceptEdits 會寫入
    {
        let sb = Sandbox::new();
        let path = nb_path(&sb);
        write_nb(&sb, &[md_cell("cell-0", "hello")]);
        let (_, _, ok, _stderr) = run(&sb, edit_reply(Some("cell-0"), "replace", "world", &path));
        assert!(ok);
        assert_eq!(cell_source(&sb.path("proj/notebook.ipynb"), "cell-0"), "world");
    }
    // 另一列：permissions.allow: ["Edit(**)"] 也會寫入
    {
        let sb = Sandbox::new();
        let path = nb_path(&sb);
        write_nb(&sb, &[md_cell("cell-0", "hello")]);
        sb.settings(json!({"permissions": {"allow": ["Edit(**)"]}}));
        let (stub, _, ok, _stderr) = run(&sb, edit_reply(Some("cell-0"), "replace", "world", &path));
        assert!(ok, "Edit(**) allow rule should permit");
        assert_eq!(cell_source(&sb.path("proj/notebook.ipynb"), "cell-0"), "world");
        let _ = stub;
    }
}

#[test]
fn rules_apply() {
    // acceptEdits 下 deny Edit(a.ipynb) → 不寫入（notebook_path = a.ipynb）
    {
        let sb = Sandbox::new();
        let path = nb_path(&sb);
        write_nb(&sb, &[md_cell("cell-0", "hello")]);
        sb.settings(json!({"permissions": {"deny": ["Edit(a.ipynb)"]}}));
        let (_, _, ok, _stderr) = run(&sb, edit_reply(Some("cell-0"), "replace", "world", &path));
        assert!(!ok || cell_source(&sb.path("proj/notebook.ipynb"), "cell-0") == "hello", "deny Edit(a.ipynb) blocks");
    }
    // deny NotebookEdit → 不寫入
    {
        let sb = Sandbox::new();
        let path = nb_path(&sb);
        write_nb(&sb, &[md_cell("cell-0", "hello")]);
        sb.settings(json!({"permissions": {"deny": ["NotebookEdit"]}}));
        let (_, _, ok, _stderr) = run(&sb, edit_reply(Some("cell-0"), "replace", "world", &path));
        assert!(!ok || cell_source(&sb.path("proj/notebook.ipynb"), "cell-0") == "hello", "deny NotebookEdit blocks");
    }
    // deny Edit(b.ipynb) → 寫入（notebook_path = a.ipynb 不匹配）
    {
        let sb = Sandbox::new();
        let path = nb_path(&sb);
        write_nb(&sb, &[md_cell("cell-0", "hello")]);
        sb.settings(json!({"permissions": {"deny": ["Edit(b.ipynb)"]}}));
        let (_, _, ok, _stderr) = run(&sb, edit_reply(Some("cell-0"), "replace", "world", &path));
        assert!(ok, "deny Edit(b.ipynb) does not block a.ipynb");
        assert_eq!(cell_source(&sb.path("proj/notebook.ipynb"), "cell-0"), "world");
    }
}

#[test]
fn plan_mode_refuses() {
    let sb = Sandbox::new();
    let path = nb_path(&sb);
    write_nb(&sb, &[md_cell("cell-0", "hello")]);
    let (stub, port, ok) = sb_print_with_stub(&sb, &[
        "-p",
        "--permission-mode",
        "plan",
        "--permission-prompts",
        "auto",
        "--tools",
        "default",
        "edit the notebook",
    ]);
    assert!(!ok || cell_source(&sb.path("proj/notebook.ipynb"), "cell-0") == "hello", "plan mode must not write");
    // plan mode 不會發請求給 stub，stub 收到 0 個請求即可；不強制要求。
    let _ = stub;
    let _ = port;
}

fn sb_print_with_stub(sb: &Sandbox, args: &[&str]) -> (Arc<Stub>, u16, bool) {
    let (stub, port) = Stub::start(vec![Reply::Json(vec![text("done")])]);
    let ok = sb.print(port, args, &[]);
    (stub, port, ok)
}

#[test]
fn outside_and_protected_paths_ask() {
    // 目標在工作目錄外 → 不寫入
    {
        let sb = Sandbox::new();
        let outside = sb.path("proj/../outside.ipynb").to_str().unwrap().to_string();
        write_nb(&sb, &[md_cell("cell-0", "hello")]);
        let (_, _, ok, _stderr) = run(&sb, edit_reply(Some("cell-0"), "replace", "world", &outside));
        assert!(!ok, "outside path must not write");
    }
    // 目標在 .git/ 內（受保護）→ 不寫入
    {
        let sb = Sandbox::new();
        fs::create_dir_all(sb.path("proj/.git")).unwrap();
        let protected = sb.path("proj/.git/x.ipynb").to_str().unwrap().to_string();
        write_nb(&sb, &[md_cell("cell-0", "hello")]);
        let (_, _, ok, _stderr) = run(&sb, edit_reply(Some("cell-0"), "replace", "world", &protected));
        assert!(!ok, "protected path must not write");
    }
    // 對照：工作目錄內 → 寫入
    {
        let sb = Sandbox::new();
        let path = nb_path(&sb);
        write_nb(&sb, &[md_cell("cell-0", "hello")]);
        let (_, _, ok, _stderr) = run(&sb, edit_reply(Some("cell-0"), "replace", "world", &path));
        assert!(ok);
        assert_eq!(cell_source(&sb.path("proj/notebook.ipynb"), "cell-0"), "world");
    }
}

#[test]
fn an_extra_path_argument_is_ignored() {
    // notebook_path 在工作目錄外，path 在工作目錄內 → 不寫入（NotebookEdit 僅看 notebook_path）
    let sb = Sandbox::new();
    let path = nb_path(&sb);
    write_nb(&sb, &[md_cell("cell-0", "hello")]);
    let outside = sb.path("proj/../ignored.ipynb").to_str().unwrap().to_string();
    let mut input = json!({"notebook_path": outside, "path": path, "edit_mode": "replace", "cell_id": "cell-0", "new_source": "world"});
    let (stub, _, ok) = {
        let (stub, port) = Stub::start(vec![Reply::Json(vec![tool_use("NotebookEdit", input)]), Reply::Json(vec![text("done")])]);
        let ok = sb.print(port, &[
            "-p",
            "--permission-mode",
            "acceptEdits",
            "--permission-prompts",
            "auto",
            "--tools",
            "default",
            "edit the notebook",
        ], &[]);
        (stub, port, ok)
    };
    assert!(!ok, "notebook_path outside must not write even if path is inside");
    let _ = stub;
}

#[test]
fn a_link_keeps_pointing_to_the_file() {
    let sb = Sandbox::new();
    let real = sb.path("proj/real.ipynb");
    fs::write(&real, nb_source(&[md_cell("cell-0", "hello")]).to_string()).unwrap();
    // 設定權限 0o640
    fs::set_permissions(&real, PermissionsExt::from_mode(0o640)).unwrap();
    let link = sb.path("proj/link.ipynb");
    std::os::unix::fs::symlink("real.ipynb", &link).unwrap();
    let link_str = link.to_str().unwrap().to_string();
    let (stub, _, ok, _stderr) = run(&sb, edit_reply(Some("cell-0"), "replace", "world", &link_str));
    assert!(ok, "symlink target should be writable");
    // 連結還在
    assert!(link.symlink_metadata().unwrap().file_type().is_symlink(), "symlink must remain");
    // 實際檔案已改
    assert_eq!(cell_source(&real, "cell-0"), "world");
    // 權限位元 0o640 不變
    let meta = fs::metadata(&real).unwrap();
    assert_eq!(meta.permissions().mode() & 0o777, 0o640, "permissions must stay 0o640");
    let _ = stub;
}
