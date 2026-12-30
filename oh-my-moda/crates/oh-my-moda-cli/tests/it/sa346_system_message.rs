//! SA-346 批次 1c（REQ-309 FR-309-12）：hook 的 `systemMessage` 只給使用者看。
//! stream-json 讀 stdout 的事件，互動模式讀 PTY 畫面，並核對送給模型的請求與會話紀錄都沒有。
#![cfg(target_os = "linux")]

use crate::d196_support::{Case, Run, each};
use crate::d214_support::Term;
use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d217_support::Sandbox;
use crate::d217_support::stub::bash;
use serde_json::{Value, json};

const BYPASS: &str = "bypassPermissions";
const MARK: &str = "SYSMSG";
/// （事件, matcher, 模型呼叫的命令, 顯示的來源）
const EVENTS: [(&str, &str, &str, &str); 4] = [
    ("PreToolUse", "*", "echo hi", "PreToolUse:Bash"),
    ("PostToolUse", "*", "echo hi", "PostToolUse:Bash"),
    ("PostToolUseFailure", "*", "exit 3", "PostToolUseFailure:Bash"),
    ("Stop", "", "echo hi", "Stop"),
];

fn message(text: &str) -> Value {
    json!({"systemMessage": text})
}

fn case(event: &str, matcher: &str, command: &str) -> Case {
    Case::new(BYPASS).event(event, matcher).call("bash", json!({"command": command}))
}

fn output_format(case: Case, format: &str) -> Case {
    case.args(&["--output-format", format])
}

fn stdout_events(run: &Run) -> Vec<Value> {
    run.stdout.lines().map(|line| serde_json::from_str(line).unwrap_or_else(|e| panic!("{e}：{line}"))).collect()
}

/// stdout 的 `informational` 事件。
fn informational(run: &Run) -> Vec<Value> {
    stdout_events(run).into_iter().filter(|e| e["type"] == "system" && e["subtype"] == "informational").collect()
}

fn contents(run: &Run) -> Vec<String> {
    informational(run).iter().map(|e| e["content"].as_str().unwrap().to_string()).collect()
}

/// 會話目錄內所有檔案的內容。
fn session_files(case: &Case) -> String {
    let files = std::fs::read_dir(case.path("sessions")).unwrap().map(|e| e.unwrap().path());
    files.filter(|p| p.is_file()).map(|p| String::from_utf8_lossy(&std::fs::read(p).unwrap()).into_owned()).collect()
}

#[test]
fn sa346_system_message_is_a_stream_json_event_only() {
    each(&EVENTS, |(event, matcher, command, source)| {
        let stream = output_format(case(event, matcher, command).hook(&message(MARK)), "stream-json");
        let run = stream.run();
        let events = informational(&run);
        assert_eq!(events.len(), 1, "{event}：{}", run.stdout);
        assert_eq!(events[0]["content"], format!("{source} says: {MARK}"));
        assert_eq!(events[0]["level"], "notice");
        assert!(events[0]["uuid"].as_str().is_some_and(|id| !id.is_empty()), "{}", events[0]);
        let all = stdout_events(&run);
        let init = all.iter().find(|e| e["subtype"] == "init").unwrap();
        assert_eq!(events[0]["session_id"], init["session_id"], "{event}");
        // 模型與會話紀錄都沒有；對照：會話紀錄有模型的回答。
        assert!(!json!(run.requests).to_string().contains(MARK), "{event}");
        let saved = session_files(&stream);
        assert!(saved.contains("END") && !saved.contains(MARK), "{event}：{saved}");

        // 同一設定的其他輸出格式都沒有。
        for format in ["text", "json"] {
            let run = output_format(case(event, matcher, command).hook(&message(MARK)), format).run();
            assert!(run.stdout.contains("END"), "{event} {format}：{}", run.stdout);
            assert!(!run.stdout.contains(MARK) && !run.stderr.contains(MARK), "{event} {format}：{}{}", run.stdout, run.stderr);
        }
    });
}

/// 其他結束碼照樣顯示；結束碼 1 不因訊息而變成成功，`onFailure: "block"` 仍擋下。
#[test]
fn sa346_system_message_with_other_exit_codes() {
    let cases = [("PreToolUse", 1, "continue", true), ("PreToolUse", 1, "block", false), ("PreToolUse", 2, "continue", false),
        ("PostToolUse", 1, "continue", true), ("PostToolUse", 1, "block", true), ("PostToolUse", 2, "continue", true)];
    each(&cases, |(event, exit, on_failure, ran)| {
        let case = case(event, "*", "touch m1").hook_with(&message(MARK).to_string(), *exit, json!({"onFailure": on_failure}));
        let case = output_format(case, "stream-json");
        let run = case.run();
        assert_eq!(contents(&run), [format!("{event}:Bash says: {MARK}")], "{event} {exit} {on_failure}：{}", run.stderr);
        assert_eq!(case.exists("m1"), *ran, "{event} {exit} {on_failure}");
    });
}

/// 每個 hook 各一則，依設定順序，包含決定結果的那個；結束回合時也顯示。
#[test]
fn sa346_every_hook_shows_its_message() {
    let deny = json!({"decision": "block", "reason": "R", "systemMessage": "B"});
    for (first, second, want) in [(message("A"), deny.clone(), ["A", "B"]), (deny, message("A"), ["B", "A"])] {
        let case = output_format(case("PreToolUse", "*", "touch m1").hook(&first).hook(&second), "stream-json");
        let run = case.run();
        assert_eq!(contents(&run), want.map(|text| format!("PreToolUse:Bash says: {text}")));
        assert!(!case.exists("m1"));
    }
    let end = json!({"continue": false, "stopReason": "SR", "systemMessage": MARK});
    for event in ["PreToolUse", "PostToolUse"] {
        let run = output_format(case(event, "*", "echo hi").hook(&end), "stream-json").run();
        assert_eq!(contents(&run), [format!("{event}:Bash says: {MARK}")]);
        assert_eq!(run.requests.len(), 1, "{event}");
    }
}

#[test]
fn sa346_invalid_or_blank_system_message() {
    let cases = [
        (json!({"systemMessage": 42}), true),
        (json!({"systemMessage": "  "}), true),
        // 有效的 deny 不因訊息的型別錯誤而變成放行。
        (json!({"systemMessage": 42, "decision": "block", "reason": "R"}), false),
    ];
    each(&cases, |(output, ran)| {
        let case = output_format(case("PreToolUse", "*", "touch m1").hook(output), "stream-json");
        let run = case.run();
        assert_eq!(contents(&run), Vec::<String>::new(), "{output}");
        assert_eq!(case.exists("m1"), *ran, "{output}：{}", run.stderr);
    });
}

/// 互動模式走另一條迴圈：放行與拒絕都恰好顯示一次，而且沒有訊息裡的控制碼。
#[test]
fn sa346_interactive_system_message() {
    let text = format!("{MARK}\u{1b}[31mRED");
    let deny = json!({"decision": "block", "reason": "R", "systemMessage": text});
    for (output, denied) in [(message(&text), false), (deny, true)] {
        let sb = Sandbox::new();
        let group = |matcher: &str, output: &Value| {
            let command = format!("cat > /dev/null; printf '%s' '{output}'");
            json!([{"matcher": matcher, "hooks": [{"type": "command", "command": command, "timeout": 20}]}])
        };
        sb.settings(json!({"hooks": {
            "PreToolUse": group("Bash", &output), "PostToolUse": group("Bash", &message(&text)), "Stop": group("", &message(&text)),
        }}));
        let (stub, port) = Stub::start(vec![Reply::Stream(vec![Step::Tool(bash("t1", "echo one"))])]);
        let mut term = Term::start(&sb, port, (120, 40), &["--permission-mode", BYPASS]);
        term.send("go\r");
        term.wait_done(1);
        let shown = term.screen().all().join("\n");
        for (source, times) in [("PreToolUse:Bash", 1), ("PostToolUse:Bash", usize::from(!denied)), ("Stop", 1)] {
            assert_eq!(shown.matches(&format!("{source} says: {MARK}RED")).count(), times, "{source}：{shown}");
        }
        let raw = String::from_utf8_lossy(&term.raw()).into_owned();
        assert!(!raw.contains("\u{1b}[31mRED"), "{raw}");
        assert!(!json!(stub.requests()).to_string().contains(MARK));
    }
}
