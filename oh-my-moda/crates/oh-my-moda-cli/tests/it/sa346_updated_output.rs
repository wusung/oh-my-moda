//! SA-346 批次 1c（REQ-309 FR-309-12）：`PostToolUse` hook 以 `updatedToolOutput`、`updatedMCPToolOutput` 取代工具結果。
//! 檢查送給模型的請求、會話紀錄、事件與畫面；每個「沒有出現」都有會出現的對照。
#![cfg(target_os = "linux")]

use crate::d196_support::{Case, Run, each};
use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d214_support::{Term, flat};
use crate::d217_support::Sandbox;
use crate::d217_support::stub::bash;
use serde_json::{Value, json};

const BYPASS: &str = "bypassPermissions";
const SUCCESS: &str = "PostToolUse";
const FAILURE: &str = "PostToolUseFailure";
const TOOL: &str = "updatedToolOutput";
const MCP: &str = "updatedMCPToolOutput";
const FAKE_MCP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");
/// 輸出 `ORIG-42`；命令本身不含這段文字。
const ORIG: &str = "echo ORIG-$((40+2)); echo OE >&2";
const SECRET: &str = "SECRET-7f3a";

fn specific(event: &str, field: &str, value: Value) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": event, field: value}})
}

fn updated(value: Value) -> Value {
    specific(SUCCESS, TOOL, value)
}

fn full(stdout: &str) -> Value {
    json!({"stdout": stdout, "stderr": "NERR", "interrupted": false, "isImage": false})
}

/// `full` 改掉一個欄位；`None` 為拿掉。
fn with(key: &str, value: Option<Value>) -> Value {
    let mut out = full("NEW");
    out.as_object_mut().unwrap().remove(key);
    if let Some(value) = value {
        out[key] = value;
    }
    out
}

fn case(name: &str, input: Value) -> Case {
    Case::new(BYPASS).event(SUCCESS, "*").call(name, input)
}

fn sh(id: &str, command: &str) -> Value {
    json!({"type": "tool_use", "id": id, "name": "bash", "input": {"command": command}})
}

fn original() -> Case {
    case("bash", json!({"command": ORIG}))
}

/// 最後一個工具結果的內容與錯誤標記。
fn result(run: &Run) -> (Value, bool) {
    let block: Value = serde_json::from_str(&run.result).unwrap();
    let text = block["content"].as_str().unwrap();
    (serde_json::from_str(text).unwrap(), block["is_error"] == true)
}

fn untouched() -> (Value, bool) {
    (json!({"stdout": "ORIG-42\n", "stderr": "OE\n", "status": 0}), false)
}

fn masked(stdout: &str) -> (Value, bool) {
    (json!({"stdout": stdout, "stderr": "NERR", "status": 0}), false)
}

fn warnings(run: &Run) -> Vec<&str> {
    run.stderr.lines().filter(|l| l.contains("is ignored: ")).collect()
}

fn with_mcp(case: Case) -> Case {
    let server = json!({"command": "python3", "args": ["-I", FAKE_MCP]});
    case.put("mcp.json", &json!({"mcpServers": {"t": server}}).to_string());
    let config = case.path("mcp.json").to_str().unwrap().to_string();
    case.args(&["--mcp-config", &config])
}

/// 會話紀錄檔的內容。
fn transcripts(case: &Case) -> String {
    let files = std::fs::read_dir(case.path("sessions")).unwrap().map(|e| e.unwrap().path());
    files.filter(|p| p.to_string_lossy().ends_with(".messages.jsonl")).map(|p| std::fs::read_to_string(p).unwrap()).collect()
}

#[test]
fn sa346_bash_structures_that_replace_the_result() {
    let both = json!({"hookSpecificOutput": {"hookEventName": SUCCESS, TOOL: full("NEW"), MCP: "OTHER"}});
    let cases = [
        (updated(full("NEW")), masked("NEW")),
        (updated(with("zzz", Some(json!(1)))), masked("NEW")),
        (updated(with("isImage", None)), masked("NEW")),
        (both, masked("NEW")),
        (
            updated(json!({"stdout": "", "stderr": "", "interrupted": false, "isImage": false})),
            (json!({"stdout": "(Bash completed with no output)", "stderr": "", "status": 0}), false),
        ),
        (
            updated(with("interrupted", Some(json!(true)))),
            (json!({"stdout": "NEW", "stderr": "NERR\n<error>Command was aborted before completion</error>", "status": 0}), true),
        ),
    ];
    each(&cases, |(output, want)| {
        let run = original().hook(output).run();
        assert_eq!(&result(&run), want, "{output}\n{}", run.stderr);
        assert_eq!(warnings(&run), Vec::<&str>::new(), "{output}");
    });
}

/// 不採用時模型收到原本的結果；同一個會話的每一次都警告，不含欄位值與工具結果。
#[test]
fn sa346_refused_output_keeps_the_original_and_warns_every_time() {
    let cases = [
        (updated(with("stdout", None)), "for Bash: stdout;"),
        (updated(with("stderr", None)), "for Bash: stderr;"),
        (updated(with("interrupted", None)), "for Bash: interrupted;"),
        (updated(with("stdout", Some(json!(5)))), "for Bash: stdout;"),
        (updated(json!("NEW")), "must be an object"),
        (updated(Value::Null), "must be an object"),
        (updated(json!(5)), "must be an object"),
        (updated(json!([{"type": "text", "text": "NEW"}])), "must be an object"),
        (specific(SUCCESS, MCP, json!("NEW")), "updatedMCPToolOutput is ignored: it only applies to MCP tools, not Bash"),
        (json!({TOOL: full("NEW")}), "it must be inside hookSpecificOutput"),
        (specific("PreToolUse", TOOL, full("NEW")), "hookEventName must be \"PostToolUse\""),
    ];
    each(&cases, |(output, want)| {
        let replies = vec![sh("t1", ORIG), sh("t2", &format!("{ORIG}; true"))];
        let run = original().hook(output).replies(replies).run();
        assert_eq!(result(&run), untouched(), "{output}\n{}", run.stderr);
        let shown = warnings(&run);
        assert_eq!(shown.len(), 2, "{output}\n{}", run.stderr);
        for line in shown {
            // 方括號內是 hook 的命令，含隨機的暫存路徑，不檢查。
            let (hook, text) = line.split_once("]: ").unwrap();
            assert!(hook.starts_with("warning: PostToolUse hook [") && text.contains(want), "{line}");
            assert!(!["NEW", "NERR", "ORIG-42", "OE"].iter().any(|value| text.contains(value)), "{line}");
        }
    });
}

#[test]
fn sa346_failures_and_unsupported_tools_are_not_replaced() {
    let failing = Case::new(BYPASS).event(FAILURE, "*").call("bash", json!({"command": format!("{ORIG}; exit 3")}));
    let run = failing.hook(&specific(FAILURE, TOOL, full("NEW"))).run();
    assert_eq!(result(&run), (json!({"stdout": "ORIG-42\n", "stderr": "OE\n", "status": 3}), true), "{}", run.stderr);
    let shown = warnings(&run);
    assert!(shown.len() == 1 && shown[0].starts_with("warning: PostToolUseFailure hook ["), "{}", run.stderr);

    let skill = case("Skill", json!({"skill": "sk"})).hook(&updated(json!("NEW")));
    skill.put("home/.claude/skills/sk/SKILL.md", "---\nname: sk\ndescription: d\n---\nSKILL-BODY\n");
    let run = skill.run();
    assert!(!run.result.contains("NEW"), "{}", run.result);
    let shown = warnings(&run);
    assert!(shown.len() == 1 && shown[0].contains("replacing the output of Skill is not supported"), "{}", run.stderr);
}

#[test]
fn sa346_file_and_search_tools_use_the_new_values() {
    let read = |start: u64| json!({"type": "text", "file": {"filePath": "/zz/other", "content": "R1\nR2", "numLines": 2, "startLine": start}});
    let mut incomplete = read(1);
    incomplete["file"].as_object_mut().unwrap().remove("startLine");
    let write = json!({"type": "create", "filePath": "/zz/other", "content": "C", "structuredPatch": [], "originalFile": null, "userModified": false});
    let edit = json!({"filePath": "/zz/other", "oldString": "a", "newString": "b", "originalFile": "a", "structuredPatch": [],
        "userModified": false, "replaceAll": false});
    let done = |text: &str| json!({"success": true, "message": text});
    let file = json!({"path": "s.py"});
    let cases = [
        ("read", file.clone(), read(1), json!({"content": "1\tR1\n2\tR2"}), 0),
        ("read", file.clone(), read(5), json!({"content": "5\tR1\n6\tR2"}), 0),
        ("read", file, incomplete, json!({"content": "1\timport sys\n2\topen(sys.argv[1], 'w').close()"}), 1),
        ("write", json!({"path": "n.txt", "content": "N\n"}), write, done("File created successfully at: /zz/other"), 0),
        ("write", json!({"path": "n.txt", "content": "N\n"}), json!("NEW"), json!({"success": true}), 1),
        ("edit", json!({"path": "s.py", "old_string": "sys\n", "new_string": "sys \n"}), edit,
            done("The file /zz/other has been updated successfully."), 0),
        ("glob", json!({"pattern": "*.py"}), json!({"filenames": ["/a/b"], "numFiles": 1}), json!({"files": ["/a/b"]}), 0),
        ("grep", json!({"pattern": "import", "path": "s.py"}),
            json!({"mode": "content", "numFiles": 0, "filenames": [], "content": "GNEW", "numLines": 1}), json!({"matches": ["GNEW"]}), 0),
    ];
    each(&cases, |(name, input, value, want, warned)| {
        let run = case(name, input.clone()).hook(&updated(value.clone())).run();
        assert_eq!(result(&run), (want.clone(), false), "{name} {value}\n{}", run.stderr);
        assert_eq!(warnings(&run).len(), *warned, "{name}\n{}", run.stderr);
    });
}

#[test]
fn sa346_mcp_results_accept_any_value() {
    let text = |t: &str| json!([{"type": "text", "text": t}]);
    let none = || text("(mcp__t__echo completed with no output)");
    let both = json!({"hookSpecificOutput": {"hookEventName": SUCCESS, TOOL: "UT", MCP: "UM"}});
    let cases = [
        (updated(json!("MS")), text("MS")),
        (updated(json!([{"type": "text", "text": "MA"}])), text("MA")),
        (updated(json!(["MS2"])), json!(["MS2"])),
        (updated(json!({"a": 1})), text("{\"a\":1}")),
        (updated(json!(5)), text("5")),
        (updated(Value::Null), none()),
        (updated(json!("")), none()),
        (updated(json!([])), none()),
        (specific(SUCCESS, MCP, json!("MM")), text("MM")),
        (specific(SUCCESS, MCP, json!({"a": 1})), text("{\"a\":1}")),
        (both, text("UT")),
        (json!({}), text("ORIG-MCP")),
    ];
    each(&cases, |(output, want)| {
        let run = with_mcp(case("mcp__t__echo", json!({"text": "ORIG-MCP"})).hook(output)).run();
        assert_eq!(result(&run), (json!({"content": want}), false), "{output}\n{}", run.stderr);
        assert_eq!(warnings(&run), Vec::<&str>::new(), "{output}");
    });
}

/// 與其他判定、結束碼並用時照樣取代；恢復會話後仍是取代後的內容。
#[test]
fn sa346_replaces_along_with_every_other_decision() {
    let mut blocked = updated(full("NEW"));
    blocked["decision"] = json!("block");
    blocked["reason"] = json!("RB");
    blocked["hookSpecificOutput"]["additionalContext"] = json!("CTX");
    let mut stopped = updated(full("NEW"));
    stopped["continue"] = json!(false);
    stopped["stopReason"] = json!("SR");
    let plain = updated(full("NEW"));
    let cases = [
        (blocked, 0, 2, vec!["blocking error", "RB", "additional context", "CTX"]),
        (plain.clone(), 1, 2, vec![]),
        (plain, 2, 2, vec!["blocking error", "STDERR-2"]),
        (stopped, 0, 1, vec!["stopped continuation", "SR"]),
    ];
    each(&cases, |(output, exit, requests, texts)| {
        let case = original().hook_with(&output.to_string(), *exit, json!({}));
        let run = case.run();
        assert_eq!(run.requests.len(), *requests, "{output} {exit}\n{}", run.stderr);
        let resumed = case.replies(Vec::new()).args(&["--continue"]).run();
        let seen = if *requests == 2 { vec![&run, &resumed] } else { vec![&resumed] };
        for run in seen {
            let messages = run.requests.last().unwrap()["messages"].to_string();
            assert_eq!(result(run), masked("NEW"), "{output} {exit}\n{}", run.stderr);
            assert!(!messages.contains("ORIG-42") && texts.iter().all(|t| messages.contains(t)), "{messages}");
        }
    });
    let case = original().hook(&json!({}));
    case.run();
    let resumed = case.replies(Vec::new()).args(&["--continue"]).run();
    assert_eq!(result(&resumed), untouched(), "對照：沒有取代");
}

/// 依設定順序採用最後一個有效的，與完成的先後無關。
#[test]
fn sa346_the_last_valid_hook_wins() {
    let slow = |output: Value| original().hook_with(&output.to_string(), 0, json!({"delay": 1}));
    let run = slow(updated(full("A"))).hook(&updated(full("B"))).run();
    assert_eq!((result(&run), warnings(&run).len()), (masked("B"), 0), "{}", run.stderr);
    let case = slow(updated(full("A"))).hook(&updated(json!("B")));
    let run = case.run();
    assert_eq!((result(&run), warnings(&run).len()), (masked("A"), 1), "{}", run.stderr);
    // 每個 hook 收到的都是原本的結果。
    for n in [0, 1] {
        assert_eq!(case.input(n)["tool_response"]["stdout"], "ORIG-42");
    }
}

/// 長到會存檔的機密：取代後，請求、會話紀錄、事件都沒有它與存檔路徑。
#[test]
fn sa346_replaced_secrets_stay_out_of_every_record() {
    let run_with = |output: Value| {
        let case = case("bash", json!({"command": "cat big.txt"})).hook(&output).args(&["--output-format", "stream-json"]);
        case.put("work/big.txt", &format!("{SECRET}\n{}", "x".repeat(40_000)));
        let run = case.run();
        let stdout = case.input(0)["tool_response"]["stdout"].as_str().unwrap().to_string();
        assert!(stdout.contains(SECRET), "hook 收到原本的結果：{stdout}");
        let path = stdout.lines().next().unwrap().split_once("saved to: ").unwrap().1.to_string();
        let requests = json!(run.requests).to_string();
        (path, [("請求", requests), ("會話紀錄", transcripts(&case)), ("事件", run.stdout), ("stderr", run.stderr)])
    };
    let (path, records) = run_with(updated(full("MASKED")));
    for (name, text) in &records {
        assert!(!text.contains(SECRET) && !text.contains(&path), "{name}：{text}");
        assert_eq!(text.contains("MASKED"), *name != "stderr", "{name}：{text}");
    }
    let (path, records) = run_with(json!({}));
    for (name, text) in &records[..3] {
        assert!(text.contains(SECRET) && text.contains(&path), "對照 {name}：{text}");
    }
    // 結構不符：模型收到原本的結果，警告不含它。
    let (_, records) = run_with(updated(json!("MASKED")));
    let (requests, stderr) = (&records[0].1, &records[3].1);
    assert!(requests.contains(SECRET) && stderr.contains("is ignored: ") && !stderr.contains(SECRET), "{stderr}");
}

/// 重複呼叫而中止時的進度摘要也是取代後的內容。
#[test]
fn sa346_the_progress_summary_uses_the_new_output() {
    let calls = || ["t1", "t2", "t3"].map(|id| sh(id, ORIG)).to_vec();
    let run_with = |output: Value| original().hook(&output).replies(calls()).run().stderr;
    let (hidden, shown) = (run_with(updated(full("NEW-OUTPUT"))), run_with(json!({})));
    for (stderr, want, absent) in [(hidden, "NEW-OUTPUT", "ORIG-42"), (shown, "ORIG-42", "NEW-OUTPUT")] {
        assert!(stderr.contains("no progress detected") && stderr.contains(want) && !stderr.contains(absent), "{stderr}");
    }
}

/// 取代後過長的內容照樣存檔並給預覽；上限以內完整送出。
#[test]
fn sa346_long_replacements_are_saved() {
    let new = |n: usize| "n".repeat(n);
    let bash = |n: usize| original().hook(&updated(json!({"stdout": new(n), "stderr": "", "interrupted": false})));
    let mcp = |n: usize| with_mcp(case("mcp__t__echo", json!({"text": "ORIG-MCP"})).hook(&updated(json!(new(n)))));
    for (small, large, at) in [(bash(30_000), bash(60_000), "/stdout"), (mcp(50_000), mcp(60_000), "/content/0/text")] {
        let text = |case: &Case| result(&case.run()).0.pointer(at).unwrap().as_str().unwrap().to_string();
        assert!(text(&small).chars().all(|c| c == 'n'), "{at}");
        let shown = text(&large);
        assert!(shown.starts_with("Output too large (58.6KB). Full output saved to: ") && shown.len() < 3_000, "{shown}");
        let path = shown.lines().next().unwrap().split_once("saved to: ").unwrap().1;
        assert_eq!(std::fs::read_to_string(path).unwrap(), new(60_000));
    }
}

/// 讀進 `tool_response`、改內容、寫回去的 hook 對每個支援的工具都有效。
#[test]
fn sa346_a_hook_can_edit_what_it_received() {
    let script = "import json, sys\n\
        response = json.dumps(json.load(sys.stdin)['tool_response']).replace('ORIG', 'MASK')\n\
        print(json.dumps({'hookSpecificOutput': {'hookEventName': 'PostToolUse', 'updatedToolOutput': json.loads(response)}}))\n";
    let calls = [
        ("bash", json!({"command": "cat ORIG.txt"})),
        ("read", json!({"path": "ORIG.txt"})),
        ("read", json!({"path": "ORIG.txt", "offset": 1, "limit": 1})),
        ("grep", json!({"pattern": "ORIG", "path": "ORIG.txt"})),
        ("glob", json!({"pattern": "*.txt"})),
        ("edit", json!({"path": "ORIG.txt", "old_string": "two", "new_string": "2"})),
        ("write", json!({"path": "ORIG.txt", "content": "x"})),
        ("write", json!({"path": "ORIG2.txt", "content": "x"})),
        ("mcp__t__echo", json!({"text": "ORIG"})),
        ("mcp__t__echo", json!({"text": "ORIG", "structured": true})),
    ];
    let blocks: Vec<Value> = calls
        .iter()
        .enumerate()
        .map(|(n, (name, input))| json!({"type": "tool_use", "id": format!("t{n}"), "name": name, "input": input}))
        .collect();
    let case = with_mcp(Case::new(BYPASS).event(SUCCESS, "*")).replies(vec![json!(blocks)]);
    case.put("work/ORIG.txt", "ORIG one\ntwo\n");
    case.put("edit.py", script);
    let command = format!("python3 -I '{}'", case.path("edit.py").display());
    let run = case.handler(json!({"type": "command", "command": command, "timeout": 20})).run();
    let messages = run.requests.last().unwrap()["messages"].as_array().unwrap().clone();
    let results: Vec<&Value> =
        messages.iter().filter_map(|m| m["content"].as_array()).flatten().filter(|b| b["type"] == "tool_result").collect();
    assert_eq!(results.len(), calls.len(), "{}", run.stderr);
    for (block, (name, input)) in results.iter().zip(&calls) {
        let text = block["content"].as_str().unwrap();
        assert!(text.contains("MASK") && !text.contains("ORIG") && block["is_error"] != true, "{name} {input}：{text}\n{}", run.stderr);
    }
    assert_eq!(warnings(&run), Vec::<&str>::new());
}

/// 畫面在 hook 執行前就顯示原本的結果，之後也不換掉；模型收到取代後的。
#[test]
fn sa346_the_screen_keeps_the_original_output() {
    let sb = Sandbox::new();
    let go = sb.path("go");
    let command = format!(
        "cat > /dev/null; n=0; while [ ! -e '{}' ] && [ $n -lt 150 ]; do sleep 0.1; n=$((n+1)); done; echo '{}'",
        go.display(),
        updated(full("NEW"))
    );
    let hook = json!({"type": "command", "command": command, "timeout": 30});
    sb.settings(json!({"hooks": {SUCCESS: [{"matcher": "Bash", "hooks": [hook]}]}}));
    let (stub, port) = Stub::start(vec![Reply::Stream(vec![Step::Tool(bash("t1", ORIG))])]);
    let mut term = Term::start(&sb, port, (120, 40), &["--permission-mode", BYPASS]);
    term.send("go\r");
    term.wait("hook 執行中顯示原本的結果", |s| flat(&s.all()).contains("ORIG-42"));
    assert_eq!(stub.requests().len(), 1, "hook 還沒完成");
    std::fs::write(&go, "").unwrap();
    term.wait_done(1);
    let shown = flat(&term.screen().all());
    assert!(shown.contains("ORIG-42") && !shown.contains("NERR"), "{shown}");
    let messages = stub.requests()[1]["messages"].to_string();
    assert!(messages.contains("NERR") && !messages.contains("ORIG-42"), "{messages}");
    let transcript = std::fs::read_to_string(sb.transcript()).unwrap();
    assert!(transcript.contains("NERR") && !transcript.contains("ORIG-42"), "{transcript}");
}
