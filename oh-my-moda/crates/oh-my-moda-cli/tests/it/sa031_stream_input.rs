//! SA-031 第 2 批（REQ-031 FR-031-04、05）：`--input-format stream-json` 的多輪對話。
//! 以送給模型的請求與 stdout 的事件判定。
#![cfg(unix)]

use crate::sa031_support::{said, user, Host, Reply, STREAM};
use serde_json::{json, Value};
use std::time::Duration;

const SESSION: &str = "31313131-3131-4131-8131-313131313131";

/// AC-031-05、AC-012-12：每則一個 `init` 與 `result`；第二個請求帶有第一輪的歷史。
/// 用量只計該回合，花費累計，會話相同。
#[test]
fn two_messages_are_two_turns_of_one_session() {
    let host = Host::new(vec![Reply::Say("R1"), Reply::Say("R2")]);
    let done = host.run(&["--session-id", SESSION], &(user("SJ-MSG-1") + &user("SJ-MSG-2")));
    assert_eq!((done.code, done.answers(), done.inits()), (Some(0), vec!["R1".into(), "R2".into()], 2), "{}", done.stderr);
    assert_eq!(host.conversations(), [vec!["SJ-MSG-1"], vec!["SJ-MSG-1", "R1", "SJ-MSG-2"]]);
    let results = done.of("result");
    for r in &results {
        assert_eq!((&r["subtype"], &r["is_error"], &r["num_turns"]), (&json!("success"), &json!(false), &json!(1)), "{r}");
        assert_eq!((&r["usage"]["input_tokens"], &r["session_id"]), (&json!(1000), &json!(SESSION)), "{r}");
    }
    let cost = |i: usize| results[i]["total_cost_usd"].as_f64().unwrap();
    assert!(cost(0) > 0.0 && (cost(1) - 2.0 * cost(0)).abs() < 1e-9, "{} {}", cost(0), cost(1));
    let kinds: Vec<_> = done.events.iter().map(|e| e["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["system", "assistant", "result", "system", "assistant", "result"]);
}

/// AC-031-06、07、10：文字區塊各自送出，不認得的種類略過，不使用位置參數。
#[test]
fn content_blocks_unknown_types_and_the_argument() {
    let host = Host::new(vec![]);
    let blocks = json!([{"type": "text", "text": "ARR-1"}, {"type": "text", "text": "ARR-2"}]);
    let done = host.run(&["go"], &format!("{{\"type\":\"foo\"}}\n\n{}", user(blocks)));
    assert_eq!((done.code, done.answers().len()), (Some(0), 1), "{}", done.stderr);
    assert_eq!(host.conversations(), [["ARR-1", "ARR-2"]]);
}

/// AC-031-13、20：不關閉 stdin 也會處理；超過 3 秒才送出訊息時沒有警告。不帶 `-p` 也相同。
#[test]
fn a_host_can_keep_stdin_open() {
    let host = Host::new(vec![Reply::Say("R1"), Reply::Say("R2")]);
    let mut session = host.spawn(&STREAM[1..]);
    std::thread::sleep(Duration::from_millis(3500));
    assert!(host.requests().is_empty());
    for (n, message) in ["M1", "M2"].into_iter().enumerate() {
        session.write(&user(message));
        session.wait_results(n + 1);
    }
    let done = session.finish();
    assert_eq!((done.code, done.answers()), (Some(0), vec!["R1".into(), "R2".into()]), "{}", done.stderr);
    assert!(!done.stderr.contains("Warning: no stdin"), "{}", done.stderr);
}

/// 模型回覆期間排入的一般訊息合併成下一個回合；`/` 開頭的自成一個回合。
#[test]
fn messages_queued_during_a_turn_are_merged() {
    for (queued, turns) in [(&["M2", "M3"][..], &[&["M2", "M3"][..]][..]), (&["M2", "/nope", "M3"], &[&["M2"], &["/nope"], &["M3"]])] {
        let host = Host::new(vec![Reply::Held("R1")]);
        let mut session = host.start(&[]);
        session.write(&user("M1"));
        session.wait("第一個請求", |_| host.requests().len() == 1);
        session.write(&queued.iter().map(|m| user(*m)).collect::<String>());
        session.sync();
        assert!(session.events("result").is_empty(), "第一輪還沒有結束");
        host.release();
        let done = session.finish();
        let sent = host.conversations();
        assert_eq!((done.code, sent.len(), done.answers().len()), (Some(0), turns.len() + 1, turns.len() + 1), "{sent:?}");
        for (texts, expected) in sent[1..].iter().zip(turns) {
            assert!(texts.ends_with(&expected.iter().map(|t| t.to_string()).collect::<Vec<_>>()), "{texts:?}");
        }
    }
}

/// 工具執行期間排入的一般訊息併入同一個回合。
#[test]
fn a_message_during_a_tool_call_joins_the_turn() {
    let wait = json!({"command": "until [ -e go ]; do sleep 0.05; done; echo TOOL-DONE"});
    let host = Host::new(vec![Reply::Call("bash", wait), Reply::Say("R1")]);
    let mut session = host.start(&["--permission-mode", "bypassPermissions", "--replay-user-messages"]);
    session.write(&user("M1"));
    session.wait("工具呼叫", |s| !s.events("assistant").is_empty());
    session.write(&user("M2"));
    session.sync();
    std::fs::write(host.sandbox.path("proj/go"), "").unwrap();
    let done = session.finish();
    let requests = host.requests();
    assert_eq!((done.code, requests.len(), done.answers()), (Some(0), 2, vec!["R1".to_string()]), "{}", done.stderr);
    assert!(requests[1].to_string().contains("TOOL-DONE"));
    assert!(said(&requests[1]).last().unwrap().ends_with("M2"), "{:?}", said(&requests[1]));
    assert_eq!(done.of("result")[0]["num_turns"], 2);
    let replayed = done.of("user").iter().filter(|e| e["isReplay"] == true).map(|e| e["message"]["content"].clone()).collect::<Vec<_>>();
    assert_eq!(replayed, [json!("M1"), json!("M2")]);
}

/// 接回先前的會話；不保存會話時，歷史仍留在同一個行程內。
#[test]
fn history_continues_across_runs_and_without_persistence() {
    let host = Host::new(vec![Reply::Say("R1"), Reply::Say("R2")]);
    host.run(&["--session-id", SESSION], &user("M1"));
    let done = host.run(&["--resume", SESSION], &user("M2"));
    assert_eq!((done.code, &done.of("result")[0]["session_id"]), (Some(0), &json!(SESSION)), "{}", done.stderr);
    assert_eq!(host.conversations()[1], ["M1", "R1", "M2"]);

    let host = Host::new(vec![Reply::Say("R1"), Reply::Say("R2")]);
    let done = host.run(&["--no-session-persistence"], &(user("M1") + &user("M2")));
    let ids: Vec<Value> = done.of("result").iter().map(|r| r["session_id"].clone()).collect();
    assert!(done.code == Some(0) && ids.len() == 2 && ids[0] == ids[1], "{ids:?} {}", done.stderr);
    assert_eq!(host.conversations()[1], ["M1", "R1", "M2"]);
}

/// 本機指令以 `result` 回覆，不送模型，也不結束執行。
#[test]
fn local_commands_answer_and_the_run_goes_on() {
    let commands = [("/usage", "Session 區塊"), ("/debug", "Debug mode"), ("/output-style", "Output styles"), ("/output-style nope", "Unknown output style")];
    let host = Host::new(vec![Reply::Say("R1")]);
    let input: String = commands.iter().map(|(c, _)| user(*c)).collect();
    let done = host.run(&[], &(input + &user("M1")));
    let answers = done.answers();
    assert_eq!((done.code, answers.len(), host.conversations()), (Some(0), 5, vec![vec!["M1".to_string()]]), "{}", done.stderr);
    for ((command, expected), answer) in commands.iter().zip(&answers) {
        assert!(answer.contains(expected), "{command}：{answer}");
    }
    let errors: Vec<_> = done.of("result").iter().map(|r| r["is_error"] == true).collect();
    assert_eq!(errors, [false, false, false, true, false]);

    let done = host.run(&["--disable-slash-commands"], &user("/usage"));
    assert_eq!((done.code, done.answers()), (Some(0), vec!["/usage isn't available in this environment.".to_string()]));
}

/// `/compact` 之後的回合帶摘要，不帶原本的對話。
#[test]
fn compact_works_between_turns() {
    let long: &'static str = Box::leak("LONG-ANSWER ".repeat(2000).into_boxed_str());
    let host = Host::new(vec![Reply::Say(long), Reply::Say("<summary>SA031-SUMMARY</summary>"), Reply::Say("R2")]);
    let done = host.run(&[], &(user("M1") + &user("/compact") + &user("M2")));
    let requests = host.requests();
    assert_eq!((done.code, requests.len(), done.answers().len()), (Some(0), 3, 3), "{}{:?}", done.stderr, done.answers());
    assert!(done.of("system").iter().any(|e| e["subtype"] == "compact_boundary"));
    assert!(requests[1].to_string().contains("LONG-ANSWER"));
    let last = requests[2].to_string();
    assert!(last.contains("SA031-SUMMARY") && last.contains("M2") && !last.contains("LONG-ANSWER"));
}

/// `--replay-user-messages`：保留 `uuid`，在該輪 `init` 之後；沒有旗標時不輸出。
#[test]
fn replayed_messages_keep_their_uuid() {
    let line = json!({"type": "user", "uuid": "11111111-1111-4111-8111-111111111111", "message": {"role": "user", "content": "M1"}});
    let host = Host::new(vec![]);
    let done = host.run(&["--replay-user-messages"], &format!("{line}\n"));
    let kinds: Vec<_> = done.events.iter().map(|e| e["type"].as_str().unwrap()).collect();
    assert_eq!((done.code, kinds), (Some(0), vec!["system", "user", "assistant", "result"]), "{}", done.stderr);
    assert_eq!((&done.events[1]["uuid"], &done.events[1]["message"]), (&line["uuid"], &line["message"]));
    assert!(host.run(&[], &format!("{line}\n")).of("user").is_empty());
}

/// `--json-schema`：每個回合各自要求一份結果，不沿用上一個回合的。
#[test]
fn each_turn_needs_its_own_structured_output() {
    let schema = r#"{"type":"object","properties":{"n":{"type":"integer"}},"required":["n"]}"#;
    let output = |n: u32| Reply::Call("StructuredOutput", json!({"n": n}));
    let host = Host::new(vec![output(1), Reply::Say("T1"), Reply::Say("T2"), output(2), Reply::Say("T3")]);
    let mut session = host.start(&["--json-schema", schema]);
    session.write(&user("M1"));
    session.wait_results(1); // 工具執行期間送達的訊息會併入第一個回合
    session.write(&user("M2"));
    let done = session.finish();
    let outputs: Vec<Value> = done.of("result").iter().map(|r| r["structured_output"].clone()).collect();
    assert_eq!((done.code, outputs), (Some(0), vec![json!({"n": 1}), json!({"n": 2})]), "{}", done.stderr);
    let reminded: Vec<bool> = host.requests().iter().map(|r| said(r).last().unwrap().starts_with("[structured-output-enforce]")).collect();
    assert_eq!(reminded, [false, false, false, true, true], "第一輪已交出結果，只有第二輪需要提醒");
}
