//! SA-346 批次 1b（REQ-309）：`PostToolUse` 與 `PostToolUseFailure` hook。
//! 模型是 127.0.0.1 stub；hook 收到的輸入與下一次請求的內容都由測試核對。
#![cfg(target_os = "linux")]

use crate::d196_support::{Case, Run, each, rewrite};
use crate::d214_support::Term;
use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d217_support::Sandbox;
use crate::d217_support::stub::bash;
use serde_json::{Value, json};

const BYPASS: &str = "bypassPermissions";
const SUCCESS: &str = "PostToolUse";
const FAILURE: &str = "PostToolUseFailure";

fn call(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

fn sh(id: &str, command: &str) -> Value {
    call(id, "bash", json!({"command": command}))
}

fn context(event: &str, text: &str) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": event, "additionalContext": text}})
}

fn block(reason: &str) -> Value {
    json!({"decision": "block", "reason": reason})
}

fn stop(reason: &str) -> Value {
    json!({"continue": false, "stopReason": reason})
}

/// 第 0 個 hook 在成功時、第 1 個在失敗時執行，都沒有輸出。
fn recorder(mode: &str) -> Case {
    Case::new(mode).event(SUCCESS, "*").hook(&json!({})).event(FAILURE, "*").hook(&json!({}))
}

fn ids(inputs: &[Value]) -> Vec<&str> {
    inputs.iter().map(|i| i["tool_use_id"].as_str().unwrap()).collect()
}

/// 最後一次請求中，最後一則訊息在工具結果之後的文字；工具結果必須相連且排在最前面。
fn after_results(run: &Run) -> Vec<String> {
    let last = run.requests.last().unwrap()["messages"].as_array().unwrap().last().unwrap().clone();
    let blocks = last["content"].as_array().unwrap();
    let results = blocks.iter().take_while(|b| b["type"] == "tool_result").count();
    assert!(results > 0, "{last}");
    let texts = blocks[results..].iter().map(|b| {
        assert_eq!(b["type"], "text", "{last}");
        b["text"].as_str().unwrap().to_string()
    });
    texts.collect()
}

fn reminder(text: &str) -> String {
    format!("<system-reminder>\n{text}\n</system-reminder>")
}

/// 成功與失敗各觸發自己的事件；沒有執行過的呼叫不觸發。
#[test]
fn sa346_only_executed_tools_trigger_their_event() {
    let case = recorder(BYPASS).replies(vec![json!([
        sh("ok", "echo A"),
        sh("fail", "echo A; echo B >&2; exit 3"),
        sh("no_match", "grep zz s.py"),
        call("missing_file", "read", json!({"path": "none.txt"})),
        call("no_tool", "NoSuchTool", json!({})),
        call("bad_args", "read", json!({})),
        call("no_string", "edit", json!({"path": "s.py", "old_string": "zz", "new_string": "q"})),
        call("no_skill", "Skill", json!({"skill": "no-such-skill"})),
    ])]);
    let run = case.run();
    let (done, failed) = (case.inputs(0), case.inputs(1));
    assert_eq!(ids(&done), ["ok", "no_match"], "{}", run.stderr);
    assert_eq!(ids(&failed), ["fail", "missing_file"], "{}", run.stderr);
    assert_eq!(failed[0]["error"], "Exit code 3\nA\nB");
    assert_eq!(failed[0]["is_interrupt"], false);
    assert!(failed[1]["error"].as_str().unwrap().contains("File does not exist"), "{}", failed[1]);
    // 沒有輸出的 hook 不送任何內容；給模型的錯誤標記不變。
    assert_eq!(after_results(&run), Vec::<String>::new());
    let messages = run.requests.last().unwrap()["messages"].to_string();
    assert_eq!(messages.matches("\"is_error\":true").count(), 7, "{messages}");
}

/// 被規則或 PreToolUse hook 拒絕的呼叫不觸發；對照：放行時觸發。
#[test]
fn sa346_denied_calls_do_not_trigger() {
    let denied = recorder(BYPASS).permissions(json!({"deny": ["Bash(python3 *)"]}));
    denied.expect("規則拒絕", &[]);
    let hooked = recorder(BYPASS).event("PreToolUse", "*").hook_with("", 2, json!({}));
    hooked.expect("hook 拒絕", &[]);
    for case in [denied, hooked] {
        assert_eq!((case.runs(0), case.runs(1)), (0, 0));
    }
    let allowed = recorder(BYPASS);
    allowed.expect("放行", &["m1"]);
    assert_eq!((allowed.runs(0), allowed.runs(1)), (1, 0));
}

/// 輸入的欄位；`tool_input` 是 PreToolUse 改寫後實際執行的參數，時間不含 hook。
#[test]
fn sa346_input_describes_the_executed_call() {
    let slow = json!({"command": "sleep 0.3; python3 s.py m2"});
    let case = Case::new(BYPASS)
        .event("PreToolUse", "*")
        .hook_with(&rewrite(json!({}), slow.clone()).to_string(), 0, json!({"delay": 5}))
        .event(SUCCESS, "Bash")
        .hook(&json!({}));
    case.expect("改寫", &["m2"]);
    let input = case.input(1);
    let fixed = json!({"hook_event_name": SUCCESS, "tool_name": "Bash", "tool_use_id": "toolu_1", "tool_input": slow,
        "permission_mode": BYPASS, "cwd": case.path("work"),
        "tool_response": {"stdout": "", "stderr": "", "interrupted": false, "isImage": false}});
    for (key, value) in fixed.as_object().unwrap() {
        assert_eq!(&input[key], value, "{key}");
    }
    let took = input["duration_ms"].as_u64().unwrap();
    assert!((300..5_000).contains(&took), "{took}");
    let transcript = std::fs::read_to_string(input["transcript_path"].as_str().unwrap()).unwrap();
    assert!(transcript.contains("toolu_1") && input["session_id"].is_string(), "{input}");
    for absent in ["agent_id", "agent_type", "error", "is_interrupt"] {
        assert!(input.get(absent).is_none(), "{absent}");
    }
}

/// 檔案工具的 `tool_response` 與 Claude Code 相同；相對路徑換成絕對路徑。
#[test]
fn sa346_file_tools_report_what_changed() {
    let case = Case::new(BYPASS).event(SUCCESS, "Read|Write|Edit").hook(&json!({})).replies(vec![json!([
        call("create", "write", json!({"path": "f.txt", "content": "a\nb\n"})),
        call("edit", "edit", json!({"path": "f.txt", "old_string": "b", "new_string": "c"})),
        call("update", "write", json!({"path": "f.txt", "content": "a\nd\n"})),
        call("read", "read", json!({"path": "f.txt"})),
        sh("other", "true"),
    ])]);
    case.run();
    let inputs = case.inputs(0);
    assert_eq!(ids(&inputs), ["create", "edit", "update", "read"]);
    let path = case.work("f.txt");
    let changed = |from: &str, to: &str| {
        json!([{"oldStart": 1, "oldLines": 2, "newStart": 1, "newLines": 2, "lines": [" a", format!("-{from}"), format!("+{to}")]}])
    };
    let want = [
        json!({"type": "create", "filePath": path, "content": "a\nb\n", "structuredPatch": [], "originalFile": null, "userModified": false}),
        json!({"filePath": path, "oldString": "b", "newString": "c", "originalFile": "a\nb\n", "structuredPatch": changed("b", "c"),
            "userModified": false, "replaceAll": false}),
        json!({"type": "update", "filePath": path, "content": "a\nd\n", "structuredPatch": changed("c", "d"), "originalFile": "a\nc\n",
            "userModified": false}),
        json!({"type": "text", "file": {"filePath": path, "content": "a\nd", "numLines": 2, "startLine": 1, "totalLines": 2}}),
    ];
    for (input, want) in inputs.iter().zip(want) {
        assert_eq!(input["tool_response"], want);
        assert_eq!(input["tool_input"]["file_path"], json!(path));
    }
}

/// 三種送給模型的方式，兩個事件相同；接在相連的工具結果之後，依設定順序排列。
#[test]
fn sa346_feedback_reaches_the_model() {
    for (event, end) in [(SUCCESS, 0), (FAILURE, 3)] {
        let both = json!({"decision": "block", "reason": "RB", "hookSpecificOutput": context(event, "CTXB")["hookSpecificOutput"]});
        let case = Case::new(BYPASS)
            .event(event, "Bash")
            .hook(&context(event, "CTXA"))
            .hook(&both)
            .hook_with("", 2, json!({}))
            .hook(&context("PreToolUse", "WRONG"))
            .replies(vec![json!([sh("t1", &format!("python3 s.py m1; exit {end}")), call("t2", "read", json!({"path": "s.py"}))])]);
        let run = case.run();
        let texts = after_results(&run);
        assert_eq!(texts.len(), 4, "{event}：{texts:?}");
        for (text, reason) in texts.iter().zip(["RB", "STDERR-2"]) {
            let start = format!("<system-reminder>\n{event}:Bash hook blocking error (tool call t1) from command: \"cat > ");
            assert!(text.starts_with(&start) && text.ends_with(&format!("\": {reason}\n</system-reminder>")), "{text}");
        }
        for (text, want) in texts[2..].iter().zip(["CTXA", "CTXB"]) {
            assert_eq!(text, &reminder(&format!("{event}:Bash hook additional context (tool call t1): {want}")));
        }
        assert_eq!(run.stdout, "END\n");
        assert_eq!(case.runs(3), 1, "WRONG 的 hook 執行過，只是內容不採用");
    }
}

/// hook 失敗不送給模型；設了 `onFailure: "block"` 時送出失敗說明。工具都已執行。
#[test]
fn sa346_failures_are_silent_unless_on_failure_is_block() {
    let cases = [("", 1, 0, "failed"), ("{\"continue\": 1}", 0, 0, "failed"), ("", 0, 3, "timed out")];
    each(&cases, |(output, exit, delay, what)| {
        let case = |mode: &str| {
            let extra = json!({"onFailure": mode, "delay": delay, "timeout": if *delay > 0 { 1 } else { 20 }});
            Case::new(BYPASS).event(SUCCESS, "*").hook_with(output, *exit, extra)
        };
        let run = case("continue").expect(what, &["m1"]);
        assert_eq!(after_results(&run), Vec::<String>::new(), "{output} {exit}");
        let run = case("block").expect(what, &["m1"]);
        let texts = after_results(&run);
        assert!(texts.len() == 1 && texts[0].contains(&format!("]: {what}; blocking because onFailure is \"block\"")), "{texts:?}");
    });
}

/// `continue: false`：同一批的其餘工具照常執行，之後不再請求模型，也不執行 Stop hook。
#[test]
fn sa346_continue_false_ends_the_turn() {
    let make = |output: Value| {
        Case::new(BYPASS)
            .event(SUCCESS, "Bash")
            .hook(&output)
            .event("Stop", "")
            .hook(&json!({}))
            .replies(vec![json!([{"type": "text", "text": "BEFORE"}, sh("t1", "python3 s.py m1"), sh("t2", "python3 s.py m2")])])
    };
    let mut output = block("RB");
    output["continue"] = json!(false);
    output["stopReason"] = json!("SR");
    let case = make(output);
    let run = case.run();
    assert_eq!((run.requests.len(), run.stdout.trim(), run.code), (1, "", Some(0)), "{}", run.stderr);
    assert!(run.stderr.contains("a PostToolUse:Bash hook ended the turn: SR"), "{}", run.stderr);
    assert_eq!((case.exists("m1"), case.exists("m2"), case.runs(0), case.runs(1)), (true, true, 2, 0));

    // 恢復會話：工具結果與原因都在，被取代的 block 不送；hook 不重新執行。
    let names = std::fs::read_dir(case.path("sessions")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap());
    let sessions: Vec<_> = names.filter_map(|n| n.strip_suffix(".messages.jsonl").map(str::to_string)).collect();
    assert_eq!(sessions.len(), 1, "{sessions:?}");
    let case = case.replies(Vec::new()).args(&["--resume", &sessions[0]]);
    let messages = case.run().requests.last().unwrap()["messages"].to_string();
    for id in ["t1", "t2"] {
        let want = format!("PostToolUse:Bash hook stopped continuation (tool call {id}): SR");
        assert_eq!(messages.matches(&want).count(), 1, "{messages}");
    }
    assert!(!messages.contains("blocking error"), "{messages}");
    assert_eq!(case.runs(0), 2);

    // 對照：繼續時有第二次請求，並執行 Stop hook。
    let case = make(json!({"continue": true}));
    let run = case.run();
    assert_eq!((run.requests.len(), run.stdout.as_str(), case.runs(1)), (2, "END\n", 1), "{}", run.stderr);
}

/// `PostToolUseFailure` 不能結束回合（同 Claude Code），其他內容照常送出。
#[test]
fn sa346_continue_false_is_ignored_after_a_failure() {
    let mut output = context(FAILURE, "CTXA");
    output["continue"] = json!(false);
    let case = Case::new(BYPASS).event(FAILURE, "*").hook(&output).replies(vec![sh("t1", "exit 3")]);
    let run = case.run();
    assert_eq!((run.requests.len(), run.stdout.as_str()), (2, "END\n"), "{}", run.stderr);
    assert_eq!(after_results(&run), [reminder("PostToolUseFailure:Bash hook additional context (tool call t1): CTXA")]);
}

/// 剛載入的技能內容在回合提早結束時仍寫入會話紀錄。
#[test]
fn sa346_a_loaded_skill_survives_the_early_end() {
    let case = Case::new(BYPASS)
        .event(SUCCESS, "Skill")
        .hook(&stop("SR"))
        .replies(vec![call("t1", "Skill", json!({"skill": "sk"}))]);
    case.put("home/.claude/skills/sk/SKILL.md", "---\nname: sk\ndescription: d\n---\nSKILL-BODY\n");
    let run = case.run();
    assert_eq!(run.requests.len(), 1, "{}", run.stderr);
    assert_eq!(case.input(0)["tool_response"], json!({"success": true, "commandName": "sk"}));
    let session = std::fs::read_to_string(case.input(0)["transcript_path"].as_str().unwrap()).unwrap();
    assert_eq!(session.matches("SKILL-BODY").count(), 1, "{session}");
}

/// 同一事件的 hook 同時執行：第一個等第二個完成後才輸出，結果仍依設定順序。
#[test]
fn sa346_hooks_run_in_parallel_and_keep_their_order() {
    let case = Case::new(BYPASS).event(SUCCESS, "*");
    let mark = case.path("hooks").join("second").display().to_string();
    let wait = format!(
        "n=0; while [ ! -e '{mark}' ] && [ $n -lt 100 ]; do sleep 0.1; n=$((n+1)); done; [ ! -e '{mark}' ] || echo '{}'",
        context(SUCCESS, "FIRST")
    );
    let second = format!("touch '{mark}'; echo '{}'", context(SUCCESS, "SECOND"));
    let case = [wait, second]
        .into_iter()
        .fold(case, |case, command| case.handler(json!({"type": "command", "command": command, "timeout": 30})));
    let texts = after_results(&case.run());
    let want = ["FIRST", "SECOND"].map(|t| reminder(&format!("PostToolUse:Bash hook additional context (tool call toolu_1): {t}")));
    assert_eq!(texts, want);
}

#[test]
fn sa346_http_hooks_use_the_same_rules() {
    let run = Case::new(BYPASS).event(SUCCESS, "*").http_hook(&context(SUCCESS, "CTXA")).run();
    assert_eq!(after_results(&run), [reminder("PostToolUse:Bash hook additional context (tool call toolu_1): CTXA")]);
    let run = Case::new(BYPASS).event(SUCCESS, "*").http_hook(&stop("SR")).run();
    assert_eq!(run.requests.len(), 1, "{}", run.stderr);
}

/// 尚未支援的取代欄位：模型收到原本的結果，每個會話警告一次。
#[test]
fn sa346_replacing_the_output_is_reported_as_unsupported() {
    let output = json!({"hookSpecificOutput": {"hookEventName": SUCCESS, "updatedToolOutput": "MASKED"}});
    let case = Case::new(BYPASS).event(SUCCESS, "*").hook(&output).replies(vec![json!([sh("t1", "echo ONE"), sh("t2", "echo TWO")])]);
    let run = case.run();
    assert_eq!(run.stderr.matches("updatedToolOutput is not supported by ommd yet").count(), 1, "{}", run.stderr);
    let messages = run.requests.last().unwrap()["messages"].to_string();
    assert!(messages.contains("ONE\\\\n") && !messages.contains("MASKED"), "{messages}");
}

/// 子代理內的呼叫附上代理資訊；`continue: false` 只結束子代理，主對話收到它最後的文字。
#[test]
fn sa346_subagents_run_the_hooks() {
    let delegate = call("a1", "Agent", json!({"description": "d", "prompt": "p", "subagent_type": "general-purpose"}));
    let inner = json!([{"type": "text", "text": "SUBTEXT"}, sh("s1", "python3 s.py m1")]);
    let case = Case::new(BYPASS)
        .event(SUCCESS, "Bash")
        .hook(&stop("SR"))
        .event(SUCCESS, "Agent")
        .hook(&json!({}))
        .replies(vec![delegate, inner]);
    let run = case.expect("子代理", &["m1"]);
    assert_eq!((run.requests.len(), run.stdout.as_str()), (3, "END\n"), "{}", run.stderr);
    assert!(run.result.contains("SUBTEXT"), "{}", run.result);
    let (inside, outside) = (case.input(0), case.input(1));
    assert_eq!(inside["agent_type"], "general-purpose", "{inside}");
    assert!(outside.get("agent_id").is_none() && outside.get("agent_type").is_none(), "{outside}");
    let response = &outside["tool_response"];
    assert_eq!(response["agentId"], inside["agent_id"], "{outside}");
    assert_eq!(response["content"], json!([{"type": "text", "text": "SUBTEXT"}]));
}

/// 外掛的 hook 相同。
#[test]
fn sa346_plugin_hooks_run_after_the_tool() {
    let case = Case::new(BYPASS);
    let command = format!("echo '{}'", context(SUCCESS, "CTXA"));
    let hooks = json!({"hooks": {SUCCESS: [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]}});
    case.put("plug/.claude-plugin/plugin.json", r#"{"name": "plug"}"#);
    case.put("plug/hooks/hooks.json", &hooks.to_string());
    let dir = case.path("plug").to_str().unwrap().to_string();
    let run = case.args(&["--plugin-dir", &dir]).run();
    assert_eq!(after_results(&run), [reminder("PostToolUse:Bash hook additional context (tool call toolu_1): CTXA")]);
}

/// 互動模式走另一條迴圈：內容送給模型；`continue: false` 顯示原因並回到輸入列，下一則訊息帶著它。
#[test]
fn sa346_interactive_mode() {
    for (output, ends) in [(context(SUCCESS, "CTXA"), false), (stop("SR"), true)] {
        let sb = Sandbox::new();
        let hook = json!({"type": "command", "command": format!("cat > /dev/null; echo '{output}'"), "timeout": 20});
        sb.settings(json!({"hooks": {SUCCESS: [{"matcher": "Bash", "hooks": [hook]}]}}));
        let calls = vec![Step::Text("BEFORE".into()), Step::Tool(bash("t1", "echo one")), Step::Tool(bash("t2", "echo two"))];
        let (stub, port) = Stub::start(vec![Reply::Stream(calls)]);
        let mut term = Term::start(&sb, port, (120, 40), &["--permission-mode", BYPASS]);
        term.send("go\r");
        term.wait_done(1);
        assert_eq!(stub.requests().len(), if ends { 1 } else { 2 });
        if ends {
            let shown = term.screen().all().join("\n");
            assert_eq!(shown.matches("PostToolUse:Bash hook stopped the turn: SR").count(), 1, "{shown}");
            assert_eq!(shown.matches("BEFORE").count(), 1, "{shown}");
            term.send("next\r");
            term.wait_done(2);
        }
        let messages = stub.requests()[1]["messages"].to_string();
        let text = if ends { "stopped continuation" } else { "additional context" };
        for id in ["t1", "t2"] {
            assert_eq!(messages.matches(&format!("PostToolUse:Bash hook {text} (tool call {id})")).count(), 1, "{messages}");
        }
    }
}
