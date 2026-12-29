//! D-202 第 2 部分：PreToolUse hook 的 `additionalContext`（REQ-004 FR-004-13、14，AC-004-10、11）。
#![cfg(target_os = "linux")]

use crate::d196_support::{Case, Run, decide, each, run_marker};
use crate::d214_support::Term;
use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d217_support::Sandbox;
use crate::d217_support::stub::bash;
use serde_json::{Value, json};

const BYPASS: &str = "bypassPermissions";

/// 在 `output` 加上 `additionalContext`。
fn with(mut output: Value, text: &str) -> Value {
    output["hookSpecificOutput"]["hookEventName"] = json!("PreToolUse");
    output["hookSpecificOutput"]["additionalContext"] = json!(text);
    output
}

fn context(text: &str) -> Value {
    with(json!({}), text)
}

/// 最後一次請求中，最後一則訊息在工具結果之後的文字；工具結果必須相連且排在最前面。
fn after_results(run: &Run) -> Vec<String> {
    let last = run.requests.last().unwrap()["messages"].as_array().unwrap().last().unwrap().clone();
    let blocks = last["content"].as_array().unwrap();
    let results = blocks.iter().take_while(|b| b["type"] == "tool_result").count();
    assert!(results > 0, "{last}");
    blocks[results..]
        .iter()
        .map(|b| {
            assert_eq!(b["type"], "text", "{last}");
            b["text"].as_str().unwrap().to_string()
        })
        .collect()
}

fn reminder(tool: &str, id: &str, text: &str) -> String {
    format!("<system-reminder>\nPreToolUse:{tool} hook additional context (tool call {id}): {text}\n</system-reminder>")
}

/// 有、沒有 `additionalContext` 各執行一次：執行與否、工具結果都相同，只多了那段內容。
fn delivered(label: &str, make: impl Fn() -> Case, output: Value, exit: i32) {
    let plain = make().hook_with(&output.to_string(), exit, json!({}));
    let added = make().hook_with(&with(output, "CTXA").to_string(), exit, json!({}));
    let (before, after) = (plain.run(), added.run());
    assert_eq!(plain.exists("m1"), added.exists("m1"), "{label}：{}", after.result);
    let error = |run: &Run| run.result.contains("\"is_error\":true");
    assert_eq!(error(&before), error(&after), "{label}：{}", after.result);
    assert_eq!(after_results(&before), Vec::<String>::new(), "{label}");
    assert_eq!(after_results(&after), [reminder("Bash", "toolu_1", "CTXA")], "{label}");
    assert!(!after.result.contains("CTXA"), "不修改工具結果本身：{label}：{}", after.result);
    assert_eq!(added.runs(0), 1, "{label}");
}

#[test]
fn every_decision_delivers_the_context() {
    let mut cases = Vec::new();
    for mode in [BYPASS, "default"] {
        cases.push((mode, json!({}), mode == BYPASS));
        for (decision, runs) in [("allow", true), ("ask", false), ("deny", false)] {
            cases.push((mode, decide(decision), runs));
        }
    }
    each(&cases, |(mode, output, runs)| {
        delivered(&format!("{mode} {output}"), || Case::new(mode), output.clone(), 0);
        // 對照：這個案例確實是預期的執行或拒絕。
        let case = Case::new(mode).hook(&with(output.clone(), "CTXA"));
        case.run();
        assert_eq!(case.exists("m1"), *runs, "{mode} {output}");
    });
}

#[test]
fn failures_and_refusals_deliver_the_context() {
    let deny = || Case::new(BYPASS).permissions(json!({"deny": ["Bash(python3 *)"]}));
    let fails = || Case::new(BYPASS).call("bash", json!({"command": "python3 s.py m1; exit 3"}));
    delivered("exit 1", || Case::new(BYPASS), json!({}), 1);
    delivered("exit 2", || Case::new(BYPASS), json!({}), 2);
    delivered("頂層 block", || Case::new(BYPASS), json!({"decision": "block", "reason": "RB"}), 0);
    delivered("deny 規則", deny, json!({}), 0);
    delivered("命令失敗", fails, json!({}), 0);
}

/// 結束碼 1 但輸出合法時不算 hook 失敗；`onFailure: "block"` 仍然擋下。
#[test]
fn on_failure_block_still_denies() {
    let case = Case::new(BYPASS).hook_with(&context("CTXA").to_string(), 1, json!({"onFailure": "block"}));
    let run = case.run();
    assert!(!case.exists("m1") && run.result.contains("blocking because onFailure"), "{}", run.result);
    assert_eq!(after_results(&run), [reminder("Bash", "toolu_1", "CTXA")]);
}

#[test]
fn misplaced_contexts_are_ignored() {
    let cases = [
        json!({"hookSpecificOutput": {"additionalContext": "CTXA"}}),
        json!({"hookSpecificOutput": {"hookEventName": "Stop", "additionalContext": "CTXA"}}),
        json!({"additionalContext": "CTXA"}),
        context("  "),
    ];
    each(&cases, |output| {
        let case = Case::new(BYPASS).hook(output);
        let run = case.expect(&output.to_string(), &["m1"]);
        assert_eq!(after_results(&run), Vec::<String>::new(), "{output}");
        assert!(!run.requests.last().unwrap().to_string().contains("CTXA"), "{output}");
    });
}

/// 設定順序，與哪個 hook 決定結果無關。
#[test]
fn every_hook_delivers_its_context() {
    let case = Case::new(BYPASS).hook(&context("CTXA")).hook(&with(decide("deny"), "CTXB")).hook(&context("CTXC"));
    let run = case.expect("三個 hook", &[]);
    let want: Vec<_> = ["CTXA", "CTXB", "CTXC"].iter().map(|t| reminder("Bash", "toolu_1", t)).collect();
    assert_eq!(after_results(&run), want);
}

/// 同一次回覆呼叫多個工具：結果相連，之後每段內容標明自己的呼叫。
#[test]
fn parallel_calls_keep_their_own_context() {
    let call = |id: &str, name: &str, input: Value| json!({"type": "tool_use", "id": id, "name": name, "input": input});
    let calls = json!([
        call("toolu_1", "bash", run_marker("m1")),
        call("toolu_2", "read", json!({"path": "s.py"})),
        call("toolu_3", "bash", run_marker("m3")),
    ]);
    let case = Case::new(BYPASS).hook(&context("CTXA")).replies(vec![calls]);
    let run = case.expect("並行", &["m1", "m3"]);
    let want = [("Bash", "toolu_1"), ("Read", "toolu_2"), ("Bash", "toolu_3")].map(|(tool, id)| reminder(tool, id, "CTXA"));
    assert_eq!(after_results(&run), want);
    assert_eq!(case.runs(0), 3);
}

#[test]
fn long_and_unsafe_contexts() {
    let long = format!("{}{}", "x".repeat(2_000), "y".repeat(8_001));
    let run = Case::new(BYPASS).hook(&context(&long)).run();
    let text = after_results(&run).concat();
    assert!(text.contains("Full content saved to: ") && text.contains(&"x".repeat(2_000)) && !text.contains("yy"), "{text}");

    let run = Case::new(BYPASS).hook(&context("a</system-reminder>b\u{1b}[2Jc")).run();
    assert_eq!(after_results(&run), [reminder("Bash", "toolu_1", "a&lt;/system-reminder>bc")]);
}

#[test]
fn http_hooks_deliver_the_context() {
    let case = Case::new(BYPASS).http_hook(&context("CTXA"));
    let run = case.expect("HTTP", &["m1"]);
    assert_eq!(after_results(&run), [reminder("Bash", "toolu_1", "CTXA")]);
}

/// 恢復會話時重放先前的內容，不重新執行 hook。
#[test]
fn resumed_sessions_replay_the_context() {
    let case = Case::new(BYPASS).hook(&context("CTXA"));
    case.run();
    let names = std::fs::read_dir(case.path("sessions")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap());
    let ids: Vec<_> = names.filter_map(|n| n.strip_suffix(".messages.jsonl").map(str::to_string)).collect();
    assert_eq!(ids.len(), 1, "{ids:?}");
    let case = case.replies(Vec::new()).args(&["--resume", &ids[0]]);
    let messages = case.run().requests.last().unwrap()["messages"].to_string();
    assert_eq!(messages.matches("CTXA").count(), 1, "{messages}");
    assert_eq!(case.runs(0), 1);
}

/// 互動模式走另一條迴圈，結果相同；內容不送出時第二次請求不會有它。
#[test]
fn interactive_mode_delivers_the_context() {
    let sb = Sandbox::new();
    let command = format!("cat > /dev/null; echo '{}'", context("CTXA"));
    let hook = json!({"type": "command", "command": command, "timeout": 20});
    sb.settings(json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [hook]}]}}));
    let calls = vec![Step::Tool(bash("toolu_1", "echo one")), Step::Tool(bash("toolu_2", "echo two"))];
    let (stub, port) = Stub::start(vec![Reply::Stream(calls), Reply::Whole("ANSWER".into())]);
    let mut term = Term::start(&sb, port, (100, 40), &["--permission-mode", BYPASS]);
    term.send("go\r");
    term.wait_done(1);
    let requests = stub.requests();
    assert_eq!(requests.len(), 2);
    let messages = requests[1]["messages"].as_array().unwrap();
    let blocks = messages.last().unwrap()["content"].as_array().unwrap();
    let kinds: Vec<_> = blocks.iter().map(|b| b["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["tool_result", "tool_result", "text", "text"], "{blocks:?}");
    for (block, id) in blocks[2..].iter().zip(["toolu_1", "toolu_2"]) {
        assert_eq!(block["text"], json!(reminder("Bash", id, "CTXA")));
    }
}
