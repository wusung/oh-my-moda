//! D-335（REQ-250 §5.3）：Edit 的 `replace_all`，以及失敗訊息中的行號。模型是本機 stub，HOME 與工作目錄均隔離。
#![cfg(target_os = "linux")]

use crate::d184_support::{tool, tool_result, Sandbox};
use crate::d196_support::{rewrite, Case};
use serde_json::{json, Value};

const FILE: &str = "f.txt";
const THREE: &str = "foo\nfoo\nfoo\n";

fn edit(old: &str, new: &str) -> Value {
    json!({"path": FILE, "old_string": old, "new_string": new})
}

fn with(mut input: Value, key: &str, value: Value) -> Value {
    input[key] = value;
    input
}

fn case(content: &str) -> Case {
    let case = Case::new("bypassPermissions");
    case.put("work/f.txt", content);
    case
}

fn content(case: &Case) -> String {
    std::fs::read_to_string(case.work(FILE)).unwrap()
}

/// 不唯一時失敗，檔案不變，模型的下一個請求有三個行號；只差 `replace_all` 時三處都改。
#[test]
fn d335_ambiguous_edit_lists_lines_unless_replace_all() {
    let once = case(THREE).call("edit", edit("foo", "bar"));
    let run = once.run();
    assert!(run.result.contains("\"is_error\":true"), "{}", run.result);
    assert!(run.result.contains("Found 3 matches of the string to replace, but replace_all is false."), "{}", run.result);
    assert!(run.result.contains("Matches start at lines 1, 2, 3."), "{}", run.result);
    assert_eq!(content(&once), THREE);

    let all = case(THREE).call("edit", with(edit("foo", "bar"), "replace_all", json!(true)));
    let run = all.run();
    assert!(!run.result.contains("\"is_error\":true"), "{}", run.result);
    assert_eq!(content(&all), "bar\nbar\nbar\n");
}

/// 核准提示列出全部會改的地方；核准後的檔案與提示一致。
#[test]
fn d335_prompt_shows_every_change() {
    let sb = Sandbox::new();
    let path = sb.path("proj/f.txt");
    std::fs::write(&path, THREE).unwrap();
    let input = json!({"path": path, "old_string": "foo", "new_string": "bar", "replace_all": true});
    let (mut tui, stub) = sb.turn(&[], vec![tool("edit", input)]);
    let prompt = tui.prompt();
    let changes = ["    1 - foo", "    2 - foo", "    3 - foo", "    1 + bar", "    2 + bar", "    3 + bar"];
    assert_eq!(&prompt.0[1..7], changes, "{}", prompt.unfolded());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), THREE, "核准之前不可寫入");
    tui.send("y\r");
    let result = tool_result(&stub.request(2));
    assert!(result.contains("success"), "{result}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "bar\nbar\nbar\n");
}

/// 找不到時只給行號，不給檔案內容。`Read(檔案)` 被拒絕時 Edit 也被拒絕，連行號都沒有。
#[test]
fn d335_failures_do_not_reveal_file_content() {
    let run = |permissions: Value| {
        let case = case("alpha\nSECRET-IN-FILE\ngamma\n").permissions(permissions).call("edit", edit("alpha\nbeta\ngamma", "x"));
        let run = case.run();
        assert!(run.result.contains("\"is_error\":true"), "{}", run.result);
        assert!(!json!(run.requests).to_string().contains("SECRET-IN-FILE"), "{}", run.result);
        run.result
    };
    let closest = "The closest text is at lines 1-3; line 2 of old_string does not match.";
    let allowed = run(json!({"allow": ["Edit"]}));
    assert!(allowed.contains(closest), "{allowed}");
    let denied = run(json!({"allow": ["Edit"], "deny": ["Read(f.txt)"]}));
    assert!(!denied.contains("closest text"), "{denied}");
}

/// 模型把 `replace_all` 寫成字串、或由 `PreToolUse` 改成 true，都改三處；`PostToolUse` 執行一次，收到布林值。
#[test]
fn d335_hooks_see_a_boolean_replace_all() {
    let text = with(edit("foo", "bar"), "replace_all", json!("true"));
    let rewritten = with(edit("foo", "bar"), "replace_all", json!(true));
    let cases = [
        ("字串", case(THREE).hook(&json!({})).event("PostToolUse", "*").hook(&json!({})).call("edit", text)),
        ("hook 改寫", case(THREE).hook(&rewrite(json!({}), rewritten)).event("PostToolUse", "*").hook(&json!({})).call("edit", edit("foo", "bar"))),
    ];
    for (name, case) in cases {
        let run = case.run();
        assert!(!run.result.contains("\"is_error\":true"), "{name}：{}", run.result);
        assert_eq!(content(&case), "bar\nbar\nbar\n", "{name}");
        let after = case.inputs(1);
        assert_eq!(after.len(), 1, "{name}");
        assert_eq!(after[0]["tool_response"]["replaceAll"], json!(true), "{name}：{}", after[0]);
    }
}
