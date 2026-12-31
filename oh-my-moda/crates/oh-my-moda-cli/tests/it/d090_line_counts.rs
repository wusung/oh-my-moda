//! D-090：Edit／Write 的增刪行數寫在會話紀錄檔的 `line_changes` 行，不進工具結果；
//! 接回會話後，狀態列的 `cost.total_lines_added`／`total_lines_removed` 從先前的累計接著算。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{result, text, Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::{json, Value};

const PRINT: [&str; 3] = ["-p", "--permission-mode", "acceptEdits"];

fn call(id: &str, name: &str, input: Value) -> Reply {
    Reply::Json(vec![json!({"type": "tool_use", "id": id, "name": name, "input": input})])
}

fn write(sb: &Sandbox, id: &str, content: &str) -> Reply {
    call(id, "write", json!({"path": sb.path("proj/new.txt"), "content": content}))
}

fn edit(sb: &Sandbox, id: &str, old: &str, new: &str) -> Reply {
    call(id, "edit", json!({"path": sb.path("proj/new.txt"), "old_string": old, "new_string": new}))
}

fn done() -> Reply {
    Reply::Json(vec![text("done")])
}

/// 會話紀錄檔中每一行 `line_changes` 的 (增, 刪)，依序。
fn recorded(sb: &Sandbox) -> Vec<(u64, u64)> {
    let transcript = std::fs::read_to_string(sb.transcript()).unwrap();
    let rows = transcript.lines().map(|line| serde_json::from_str::<Value>(line).unwrap());
    rows.filter(|v| v["type"] == "line_changes")
        .map(|v| (v["added"].as_u64().unwrap(), v["removed"].as_u64().unwrap()))
        .collect()
}

/// 送給模型的工具結果恰為 `{"success":true}`，沒有行數欄位。
fn assert_plain_success(request: &Value, id: &str) {
    let content = result(request, id).replace('\\', "");
    assert!(content.contains(r#"{"success":true}"#), "{id}：{content}");
}

#[test]
fn d090_counts_survive_a_resume_and_reach_the_status_line() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![write(&sb, "w1", "a\nb\n"), edit(&sb, "e1", "a\n", "ax\n"), done()]);
    assert!(sb.print(port, &[&PRINT[..], &["go"]].concat(), &[]));
    assert_plain_success(&stub.request(2), "w1");
    assert_plain_success(&stub.request(3), "e1");
    assert_eq!(recorded(&sb), [(2, 0), (1, 1)]);

    let (stub, port) = Stub::start(vec![edit(&sb, "e2", "ax\n", "bxa\nc\n"), done()]);
    assert!(sb.print(port, &[&PRINT[..], &["--continue", "again"]].concat(), &[]));
    assert_plain_success(&stub.request(2), "e2");
    assert_eq!(recorded(&sb), [(2, 0), (1, 1), (2, 1)]);

    // 狀態列命令收到的 JSON：先寫暫存檔再改名，讀到的一定完整。
    let out = sb.path("tmp/status.json");
    let command = format!("cat > '{0}.new' && mv '{0}.new' '{0}'", out.display());
    sb.settings(json!({"statusLine": {"type": "command", "command": command}}));
    let (_stub, port) = Stub::start(vec![]);
    let tui = Tui::start(&sb, port, BAR, &["--continue"]);
    tui.wait("狀態列命令執行", || out.exists());
    let status: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    let cost = &status["cost"];
    assert_eq!((&cost["total_lines_added"], &cost["total_lines_removed"]), (&json!(5), &json!(2)), "{status}");
}

/// 對照：編輯失敗不計行數；同一會話內成功的那次照常計入。
#[test]
fn d090_a_failed_edit_is_not_counted() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![write(&sb, "w1", "a\n"), edit(&sb, "e1", "not-present\n", "x\n"), done()]);
    assert!(sb.print(port, &[&PRINT[..], &["go"]].concat(), &[]));
    assert_plain_success(&stub.request(2), "w1");
    let failed = result(&stub.request(3), "e1");
    assert!(failed.contains("error"), "{failed}");
    assert_eq!(recorded(&sb), [(1, 0)]);
}
