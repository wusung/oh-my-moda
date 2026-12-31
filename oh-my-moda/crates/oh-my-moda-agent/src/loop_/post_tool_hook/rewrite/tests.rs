use super::super::response::{success, FileBefore};
use super::*;
use crate::tool::output_limit::{scope, store::ToolResults, OutputContext};
use oh_my_moda_config::settings::Settings;
use std::sync::Arc;

const TOOL: &str = "updatedToolOutput";
const MCP: &str = "updatedMCPToolOutput";

fn rewrite(field: &'static str, value: Value) -> OutputRewrite {
    OutputRewrite { hook: "check".into(), field, value }
}

/// 通過驗證並換成給模型的格式；`original` 是原本的工具結果。
fn built(name: &str, value: &Value, original: Value) -> (Value, bool) {
    let (accepted, refused) = select(name, vec![rewrite(TOOL, value.clone())]);
    assert!(refused.is_empty(), "{refused:?}");
    let Rewritten { text, aborted } = build(None, name, &accepted.unwrap(), &Kept::new(&original));
    (serde_json::from_str(&text).unwrap(), aborted)
}

fn refusal(name: &str, field: &'static str, value: Value) -> String {
    let (accepted, refused) = select(name, vec![rewrite(field, value)]);
    assert_eq!((accepted, refused.len()), (None, 1));
    refused.into_iter().next().unwrap()
}

/// ommd 送給 hook 的 `tool_response` 原樣寫回都有效，包括欄位最少的情況；再拿掉必要欄位則無效。
#[test]
fn sa346_every_tool_response_can_be_written_back() {
    let file = json!({"path": "/f", "content": "a", "old_string": "a", "new_string": "b"});
    let ranged = json!({"path": "/f", "offset": 9, "limit": 2});
    let numbered = json!({"content": "9\ta\n10\t"});
    let ok = || json!({"success": true});
    let done = |text: &str| json!({"success": true, "message": text});
    let updated = done("The file /f has been updated successfully.");
    let empty = json!({"content": "The file exists but is empty (0 lines)."});
    let past = json!({"content": "No content at offset 9: the file has only 2 lines."});
    let cases = [
        ("bash", json!({}), json!({"stdout": "A\n", "stderr": "B", "status": 1}), json!({"stdout": "A", "stderr": "B", "status": 1})),
        ("bash", json!({}), json!({"task_id": "t", "output_file": "/o", "message": "m"}),
            json!({"stdout": "", "stderr": "", "task_id": "t", "output_file": "/o", "message": "The command is running in the background."})),
        ("read", json!({"path": "/f"}), json!({"content": "1\ta\n2\tb"}), json!({"content": "1\ta\n2\tb"})),
        ("read", json!({"path": "/f"}), json!({"content": "1\t"}), json!({"content": "1\t"})),
        ("read", ranged.clone(), numbered.clone(), numbered),
        ("read", json!({"path": "/f"}), empty.clone(), empty),
        ("read", ranged, past, json!({"content": "No content at offset 9."})),
        ("write", file.clone(), ok(), updated.clone()),
        ("edit", file, ok(), updated),
        ("glob", json!({}), json!({"files": ["a", "b"]}), json!({"files": ["a", "b"]})),
        ("glob", json!({}), json!({"files": []}), json!({"files": []})),
        ("grep", json!({}), json!({"matches": ["f:1:x", "f:2:"]}), json!({"matches": ["f:1:x", "f:2:"]})),
        ("grep", json!({}), json!({"matches": []}), json!({"matches": []})),
        ("mcp__s__t", json!({}), json!({"content": [{"type": "text", "text": "x"}]}), json!({"content": [{"type": "text", "text": "x"}]})),
    ];
    for (name, input, original, want) in cases {
        let response = success(name, &input, &original, &FileBefore::Unknown);
        assert_eq!(built(name, &response, original), (want, false), "{name}：{response}");
    }
    let created = success("write", &json!({"path": "/f", "content": "a"}), &ok(), &FileBefore::Missing);
    assert_eq!(built("write", &created, ok()).0, done("File created successfully at: /f"));
}

/// 原本結果的其他欄位不保留；背景工作的資訊只在 hook 有給時才有。
#[test]
fn sa346_nothing_else_of_the_original_survives() {
    let original = json!({"stdout": "SECRET", "stderr": "SECRET", "status": 7, "note": "SECRET", "output_file": "SECRET", "task_id": "SECRET",
        "notice": "SECRET", "message": "SECRET", "errors": ["SECRET"], "structuredContent": "SECRET"});
    let bash = json!({"stdout": "N", "stderr": "", "interrupted": false});
    assert_eq!(built("bash", &bash, original.clone()).0, json!({"stdout": "N", "stderr": "", "status": 7}));
    let read = json!({"type": "text", "file": {"filePath": "/f", "content": "a\nb", "numLines": 2, "startLine": 5}});
    let notice = "PARTIAL view: the file has more lines. To continue, call read with offset=7.";
    assert_eq!(built("read", &read, original.clone()).0, json!({"content": "5\ta\n6\tb", "notice": notice}));
    let grep = json!({"numFiles": 0, "filenames": [], "content": "x"});
    assert_eq!(built("grep", &grep, original.clone()).0, json!({"matches": ["x"]}));
    assert_eq!(built("mcp__s__t", &json!("x"), original).0, json!({"content": [{"type": "text", "text": "x"}]}));
}

#[test]
fn sa346_bash_without_output_or_interrupted() {
    let bash = |stdout: &str, stderr: &str, interrupted: bool| {
        built("bash", &json!({"stdout": stdout, "stderr": stderr, "interrupted": interrupted}), json!({"status": 0}))
    };
    assert_eq!(bash("", "", false), (json!({"stdout": "(Bash completed with no output)", "stderr": "", "status": 0}), false));
    assert_eq!(bash("", "E", false), (json!({"stdout": "", "stderr": "E", "status": 0}), false));
    assert_eq!(bash("N", "E", true), (json!({"stdout": "N", "stderr": format!("E\n{ABORTED}"), "status": 0}), true));
    assert_eq!(bash("", "", true), (json!({"stdout": "", "stderr": ABORTED, "status": 0}), true));
}

/// 警告列出不符的欄位，不含任何值。
#[test]
fn sa346_mismatches_name_only_the_fields() {
    let cases = [
        ("bash", json!({"stderr": 5, "interrupted": "SECRET", "zzz": 1}), "for Bash: stdout, stderr, interrupted;"),
        ("bash", json!({"stdout": "SECRET", "stderr": "", "interrupted": false, "isImage": 1}), "for Bash: isImage;"),
        ("bash", json!("SECRET"), "for Bash must be an object"),
        ("bash", Value::Null, "for Bash must be an object"),
        ("bash", json!(["SECRET"]), "for Bash must be an object"),
        ("read", json!({"type": "SECRET", "file": {"filePath": "f", "content": "SECRET", "numLines": -1, "totalLines": "SECRET"}}),
            "for Read: type, file.numLines, file.startLine, file.totalLines;"),
        ("read", json!({"type": "text"}), "for Read: file.filePath, file.content, file.numLines, file.startLine;"),
        ("write", json!({"type": "SECRET", "filePath": null}), "for Write: type, filePath, content;"),
        ("edit", json!({"filePath": "SECRET"}), "for Edit: oldString, newString;"),
        ("glob", json!({"filenames": ["SECRET", 1]}), "for Glob: filenames, numFiles;"),
        ("grep", json!({"mode": "count", "numFiles": 0, "filenames": []}), "for Grep: mode, content;"),
        ("todowrite", json!("SECRET"), "is not supported"),
        ("Agent", json!("SECRET"), "replacing the output of Agent is not supported"),
        ("Skill", json!("SECRET"), "replacing the output of Skill is not supported"),
    ];
    for (name, value, want) in cases {
        let warning = refusal(name, TOOL, value);
        assert!(warning.starts_with("warning: PostToolUse hook [check]: updatedToolOutput is ignored: "), "{warning}");
        assert!(warning.contains(want) && !warning.contains("SECRET"), "{warning}");
    }
    let valid = json!({"stdout": "", "stderr": "", "interrupted": false});
    assert!(refusal("bash", MCP, valid).contains("updatedMCPToolOutput is ignored: it only applies to MCP tools, not Bash"));
}

/// 依設定順序採用最後一個有效的；無效的各有警告。
#[test]
fn sa346_the_last_valid_rewrite_wins() {
    let bash = |stdout: &str| rewrite(TOOL, json!({"stdout": stdout, "stderr": "", "interrupted": false}));
    let (accepted, refused) = select("bash", vec![bash("A"), bash("B")]);
    assert_eq!((accepted.unwrap()["stdout"].clone(), refused.len()), (json!("B"), 0));
    let (accepted, refused) = select("bash", vec![rewrite(TOOL, json!(1)), bash("A"), rewrite(TOOL, json!("x")), rewrite(MCP, json!("x"))]);
    assert_eq!((accepted.unwrap()["stdout"].clone(), refused.len()), (json!("A"), 3));
    let (accepted, _) = select("mcp__s__t", vec![rewrite(TOOL, json!("A")), rewrite(MCP, json!("B"))]);
    assert_eq!(accepted, Some(json!("B")));
}

/// 上限與存檔方式同原本的工具；存檔內容是改寫後的。
#[tokio::test]
async fn sa346_long_rewrites_are_saved() {
    let dir = tempfile::tempdir().unwrap();
    let results = Arc::new(ToolResults::for_session(dir.path(), "s1"));
    let context = OutputContext { settings: Arc::new(Settings::default()), results };
    let bash = |n: usize| json!({"stdout": "x".repeat(n), "stderr": "E", "interrupted": true});
    let read = |n: usize| json!({"type": "text", "file": {"filePath": "/f", "content": "y".repeat(n), "numLines": 1, "startLine": 1}});
    scope(context, async {
        let short = built("bash", &bash(29_999), json!({"status": 0})).0;
        assert_eq!(short["stdout"].as_str().unwrap().len(), 29_999);
        let long = built("bash", &bash(30_000), json!({"status": 0})).0;
        assert_eq!(long["stderr"], ABORTED);
        let text = built("read", &read(90_000), json!({})).0["content"].as_str().unwrap().to_string();
        assert_eq!(text.len(), 90_002);
        let paged = built("read", &read(110_000), json!({})).0;
        for (shown, want) in [(&long["stdout"], format!("{}\n--- stderr ---\nE", "x".repeat(30_000))), (&paged["content"], format!("1\t{}", "y".repeat(110_000)))] {
            let shown = shown.as_str().unwrap();
            assert!(shown.starts_with("Output too large") && shown.len() < 3_000, "{shown}");
            let path = shown.lines().next().unwrap().split_once("saved to: ").unwrap().1;
            assert_eq!(std::fs::read_to_string(path).unwrap(), want);
        }
    })
    .await;
}
