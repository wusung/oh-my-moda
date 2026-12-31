//! D-090：`cost.total_lines_added/removed` 從會話檔 `line_changes` 行累計，不進
//! 工具結果（不送模型）。`-p` 與 `--continue` 皆記錄。
//! 對照：`edit` 的 `old_string` 不存在時不寫 `line_changes` 行。

use crate::d217_support::{stub::Reply, stub::Stub, Sandbox};
use serde_json::json;
use std::fs;

fn new_txt(sb: &Sandbox) -> String {
    sb.path("proj/new.txt").to_str().unwrap().to_string()
}

fn write_block(id: &str, path: &str, content: &str) -> json::Value {
    json!({"type":"tool_use","id":id,"name":"write","input":{"path":path,"content":content}})
}

fn edit_block(id: &str, path: &str, old_string: &str, new_string: &str) -> json::Value {
    json!({"type":"tool_use","id":id,"name":"edit","input":{"path":path,"old_string":old_string,"new_string":new_string}})
}

fn text_block(t: &str) -> json::Value {
    json!({"type":"text","text":t})
}

fn line_changes_rows(transcript: &str) -> Vec<&str> {
    transcript
        .lines()
        .filter(|l| l.contains("\"type\":\"line_changes\""))
        .collect()
}

#[test]
fn d090_write_then_edit_records_two_line_changes_and_success_result() {
    let sb = Sandbox::new();
    let path = new_txt(&sb);
    let (_stub, port) = Stub::start(vec![
        Reply::Json(vec![write_block("w1", &path, "a\nb\n")]),
        Reply::Json(vec![edit_block("e1", &path, "a\n", "ax\n")]),
        Reply::Json(vec![text_block("done")]),
    ]);
    assert!(sb.print(port, &["-p", "write new.txt then change line 1"], &[]));

    let transcript = fs::read_to_string(sb.transcript()).unwrap();
    let lc = line_changes_rows(&transcript);
    assert_eq!(lc.len(), 2, "transcript:\n{transcript}");
    assert!(lc[0].contains("\"added\":2") && lc[0].contains("\"removed\":0"), "{lc:?}");
    assert!(lc[1].contains("\"added\":1") && lc[1].contains("\"removed\":1"), "{lc:?}");
    // 工具結果仍是 {"success":true}，不含 lines_added/lines_removed（不送模型）。
    assert!(!transcript.contains("lines_added"), "transcript:\n{transcript}");
    assert!(transcript.contains(r#"{"success":true}"#));

    // 接回會話：--continue 再改一行，兩次的行數都還在紀錄檔。
    let (_stub2, port2) = Stub::start(vec![
        Reply::Json(vec![edit_block("e2", &path, "ax\n", "bxa\n")]),
        Reply::Json(vec![text_block("done2")]),
    ]);
    assert!(sb.print(port2, &["-p", "--continue", "change again"], &[]));

    let transcript2 = fs::read_to_string(sb.transcript()).unwrap();
    let lc2 = line_changes_rows(&transcript2);
    assert_eq!(lc2.len(), 3, "transcript2:\n{transcript2}");
    assert!(!transcript2.contains("lines_added"));
}

#[test]
fn d090_edit_missing_old_string_records_no_line_changes() {
    let sb = Sandbox::new();
    let path = new_txt(&sb);
    fs::write(&path, "hello\n").unwrap();
    let (_stub, port) = Stub::start(vec![
        Reply::Json(vec![edit_block("e1", &path, "not-present\n", "x\n")]),
        Reply::Json(vec![text_block("done")]),
    ]);
    assert!(sb.print(port, &["-p", "edit missing"], &[]));

    let transcript = fs::read_to_string(sb.transcript()).unwrap();
    let lc = line_changes_rows(&transcript);
    assert_eq!(lc.len(), 0, "transcript:\n{transcript}");
}
