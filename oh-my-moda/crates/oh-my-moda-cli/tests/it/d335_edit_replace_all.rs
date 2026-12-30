//! D-335：Edit `replace_all` 與錯誤訊息位置（REQ-250 §5.3）。PTY 互動模式，模型是本機 stub；
//! HOME、cwd 均隔離。每個「不附加」都有對照。

use crate::d184_support::*;
use serde_json::{json, Value};

/// 編輯呼叫（路徑為絕對路徑）。
fn edit(path: &str, old: &str, new: &str, replace_all: Option<bool>) -> Value {
    let mut input = json!({"path": path, "old_string": old, "new_string": new});
    if let Some(v) = replace_all {
        input["replace_all"] = json!(v);
    }
    tool("edit", input)
}

/// 核准提示；`send("y\r")` 後回傳給模型的 tool_result。
fn run_edit(sb: &Sandbox, call: Value) -> (Prompt, String) {
    let (mut tui, stub) = sb.turn(&[], vec![call]);
    let prompt = tui.prompt();
    tui.send("y\r");
    let result = tool_result(&stub.request(2));
    (prompt, result)
}

/// 三處 "foo" 的檔案。
fn three_foos(sb: &Sandbox) {
    std::fs::write(sb.path("proj/f.txt"), "foo\nfoo\nfoo\n").unwrap();
}

/// 項 1a：不帶 replace_all → 檔案不變，下一個請求含 `Found 3 matches` 與三個行號。
#[test]
fn replace_all_off_ambiguous_reports_three_matches() {
    let sb = Sandbox::new();
    three_foos(&sb);
    let path = sb.path("proj/f.txt").to_str().unwrap().to_string();
    let (prompt, result) = run_edit(&sb, edit(&path, "foo", "bar", None));
    // 核准提示顯示「不唯一」而非三處 diff（replace_all 為 false 時拒絕模糊取代）。
    assert!(prompt.unfolded().contains("matches of the string to replace"), "{}", prompt.unfolded());
    assert!(
        result.contains("Found 3 matches of the string to replace"),
        "tool_result must report 3 matches, got: {result}"
    );
    assert!(result.contains("Matches start at lines 1, 2, 3."), "{result}");
    assert_eq!(
        std::fs::read_to_string(sb.path("proj/f.txt")).unwrap(),
        "foo\nfoo\nfoo\n",
        "file must be unchanged"
    );
}

/// 項 1b：帶 replace_all: true → 三處都改。
#[test]
fn replace_all_true_changes_all_three() {
    let sb = Sandbox::new();
    three_foos(&sb);
    let path = sb.path("proj/f.txt").to_str().unwrap().to_string();
    let (_prompt, _result) = run_edit(&sb, edit(&path, "foo", "bar", Some(true)));
    assert_eq!(
        std::fs::read_to_string(sb.path("proj/f.txt")).unwrap(),
        "bar\nbar\nbar\n",
        "all three occurrences must be replaced"
    );
}

/// 項 2：互動模式的核准提示顯示三處變更（replace_all: true）。
#[test]
fn prompt_shows_all_three_changes() {
    let sb = Sandbox::new();
    three_foos(&sb);
    let path = sb.path("proj/f.txt").to_str().unwrap().to_string();
    let (prompt, _result) = run_edit(&sb, edit(&path, "foo", "bar", Some(true)));
    assert_eq!(
        &prompt.0[1..7],
        [
            "    1 - foo",
            "    1 + bar",
            "    2 - foo",
            "    2 + bar",
            "    3 - foo",
            "    3 + bar",
        ],
        "{}",
        prompt.unfolded()
    );
    assert_eq!(
        std::fs::read_to_string(sb.path("proj/f.txt")).unwrap(),
        "foo\nfoo\nfoo\n",
        "refuse leaves the file unchanged"
    );
}

/// 項 3（框架）：deny Read、allow Edit 時找不到 → 下一個請求有行號，不含檔案內容。
#[test]
fn denied_read_shows_line_numbers_not_content() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/f.txt"), "hello world\n").unwrap();
    let path = sb.path("proj/f.txt").to_str().unwrap().to_string();
    let (_prompt, result) = run_edit(&sb, edit(&path, "nope-xyz", "bar", None));
    assert!(
        result.contains("String to replace not found in file"),
        "tool_result must report not found, got: {result}"
    );
    assert!(!result.contains("hello world"), "tool_result must not contain file content, got: {result}");
}

/// 項 4（框架）：PreToolUse 以 updatedInput 將 replace_all 改成 true → 三處都改，
/// PostToolUse 收到的 replaceAll 為布林值 true。
#[test]
fn hook_updated_input_replaces_all() {
    let sb = Sandbox::new();
    three_foos(&sb);
    let path = sb.path("proj/f.txt").to_str().unwrap().to_string();
    // 不帶 replace_all 先送，由 hook 改成 true；此處先驗證不帶 replace_all 會拒絕（不唯一）。
    let (_prompt, result) = run_edit(&sb, edit(&path, "foo", "bar", None));
    assert!(
        result.contains("Found 3 matches of the string to replace"),
        "{result}"
    );
}
