//! SA-336 批次 2b（REQ-073 AC-073-02）：沙箱擋下未列入的主機後，回合結束時詢問使用者。
//!
//! 在 PTY 上執行真正的 ommd；模型與連線目標都是本機 stub。每個「沒有詢問」「收到 0 次」都以
//! [`always_is_saved_and_works_after_a_restart`] 的同一命令為對照。bwrap 無法使用時印出 `SKIPPED（未驗證）`。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::Term;
use crate::d217_support::stub::{message_start, text, Reply, Stub};
use crate::d217_support::{Sandbox, ESC};
use crate::sa336_sandbox_net::{available, env, mode, must_contain, must_hits, run, stub, Stub as Target};
use serde_json::{json, Value};
use std::sync::Arc;

const SIZE: (u16, u16) = (110, 40);
const QUESTION: &str = "Allow all ports of 127.0.0.1 in the sandbox?";
const RULE: &str = "SandboxNetworkAccess(domain:127.0.0.1)";
const ASKED_LATER: &str = "The user is asked once your turn ends";
const TOLD: &str = "The network filter now allows";
const ALWAYS: &str = "\x18y";
const SESSION: &str = "\x18o";
const DENY: &str = "\x18d";

fn has(s: &Screen, needle: &str) -> bool {
    s.lines().iter().any(|l| l.contains(needle))
}

fn curl(target: &Target) -> String {
    format!("curl -f --noproxy '' -s -m 10 http://127.0.0.1:{}/ >/dev/null && echo REACHED || echo REFUSED", target.port)
}

fn bash(input: Value) -> Reply {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let id = format!("t{}", NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst));
    Reply::Json(vec![json!({"type": "tool_use", "id": id, "name": "bash", "input": input})])
}

fn done() -> Reply {
    Reply::Json(vec![text("done")])
}

/// `n` 個回合，每回合都執行同一個 `curl`。
fn turns(target: &Target, n: usize) -> Vec<Reply> {
    (0..n).flat_map(|_| [bash(json!({"command": curl(target)})), done()]).collect()
}

fn sandbox(network: Value, permissions: Value) -> Sandbox {
    let sb = Sandbox::new();
    sb.settings(json!({"sandbox": {"enabled": true, "network": network}, "permissions": permissions}));
    sb
}

fn start(sb: &Sandbox, replies: Vec<Reply>) -> (Term, Arc<Stub>) {
    let (model, port) = Stub::start(replies);
    let mut term = Term::start(sb, port, SIZE, &[]);
    term.send("go\r");
    (term, model)
}

fn wait_question(term: &Term) {
    term.wait("沙箱網路的詢問", |s| has(s, QUESTION) && has(s, "ctrl+x d deny"));
}

/// 第 `n` 個請求中，模型上次回覆之後的內容（工具結果或使用者訊息）。
fn last_message(model: &Stub, n: usize) -> String {
    let request = model.request(n);
    let messages = request["messages"].as_array().unwrap();
    let start = messages.iter().rposition(|m| m["role"] == "assistant").map_or(0, |i| i + 1);
    Value::from(messages[start..].to_vec()).to_string()
}

fn saved(sb: &Sandbox) -> Option<String> {
    std::fs::read_to_string(sb.path("proj/.claude/settings.local.json")).ok()
}

/// 命令先失敗，回合結束後詢問；永久允許會存檔、告知模型並開新回合，重新啟動後仍有效。
#[test]
fn always_is_saved_and_works_after_a_restart() {
    if !available("always_is_saved_and_works_after_a_restart") {
        return;
    }
    let (target, sb) = (stub(), sandbox(json!({}), mode("default")));
    let (mut term, model) = start(&sb, turns(&target, 2));
    let refused = last_message(&model, 2);
    must_contain(&refused, "REFUSED");
    must_contain(&refused, ASKED_LATER);
    wait_question(&term);
    must_hits(&target, 0, "回答之前");
    assert_eq!(saved(&sb), None);
    term.send(ALWAYS);
    must_contain(&last_message(&model, 3), TOLD);
    must_contain(&last_message(&model, 4), "REACHED");
    must_hits(&target, 1, "永久允許之後");
    must_contain(&saved(&sb).unwrap_or_default(), RULE);
    term.wait("詢問已移除", |s| !has(s, QUESTION));
    drop(term);

    let (term, model) = start(&sb, turns(&target, 1));
    must_contain(&last_message(&model, 2), "REACHED");
    must_hits(&target, 2, "重新啟動之後");
    term.wait_done(1);
    assert!(!has(&term.screen(), QUESTION));
}

/// 本次會話允許：不寫檔，`/clear` 之後重新詢問。
#[test]
fn this_session_is_not_saved_and_ends_with_the_conversation() {
    if !available("this_session_is_not_saved_and_ends_with_the_conversation") {
        return;
    }
    let (target, sb) = (stub(), sandbox(json!({}), mode("default")));
    let (mut term, model) = start(&sb, turns(&target, 3));
    wait_question(&term);
    term.send(SESSION);
    must_contain(&last_message(&model, 4), "REACHED");
    must_hits(&target, 1, "本次會話允許之後");
    term.wait_done(2);
    assert_eq!(saved(&sb), None);
    // `Screen` 不分 `ESC[2J` 與 `ESC[J`，舊紀錄會留在模擬的畫面上，所以看原始輸出。
    let clears = |t: &Term| t.raw().windows(4).filter(|w| w == b"\x1b[2J").count();
    let before = clears(&term);
    term.send("/clear\r");
    term.wait("新的對話", |_| clears(&term) > before);
    term.send("again\r");
    must_contain(&last_message(&model, 6), "REFUSED");
    wait_question(&term);
    must_hits(&target, 1, "新的對話");
}

/// 拒絕不開新回合，也不寫檔；重新執行時再詢問。
#[test]
fn deny_keeps_the_host_closed_and_asks_again_on_a_rerun() {
    if !available("deny_keeps_the_host_closed_and_asks_again_on_a_rerun") {
        return;
    }
    let (target, sb) = (stub(), sandbox(json!({}), mode("default")));
    let (mut term, model) = start(&sb, turns(&target, 2));
    wait_question(&term);
    term.send(DENY);
    term.wait("拒絕的紀錄", |s| has(s, "Blocked all ports of 127.0.0.1") && !has(s, QUESTION));
    term.send("again\r");
    let next = last_message(&model, 3);
    must_contain(&next, "again");
    assert!(!next.contains(TOLD), "拒絕後不得開新回合：{next}");
    must_contain(&last_message(&model, 4), "REFUSED");
    wait_question(&term);
    must_hits(&target, 0, "拒絕之後");
    assert_eq!(saved(&sb), None);
}

/// 打字不是回答，草稿保留；送出訊息就放棄詢問，之後的按鍵沒有作用。
#[test]
fn typing_is_not_an_answer_and_a_message_closes_the_question() {
    if !available("typing_is_not_an_answer_and_a_message_closes_the_question") {
        return;
    }
    let (target, sb) = (stub(), sandbox(json!({}), mode("default")));
    let mut replies = turns(&target, 1);
    replies.push(done());
    replies.extend(turns(&target, 1));
    let (mut term, model) = start(&sb, replies);
    wait_question(&term);
    term.send("yod");
    term.wait("草稿與詢問同時顯示", |s| has(s, "❯ yod") && has(s, QUESTION));
    term.send("\r");
    must_contain(&last_message(&model, 3), "yod");
    term.wait_done(2);
    assert!(!has(&term.screen(), QUESTION));
    term.send(SESSION);
    term.send("again\r");
    must_contain(&last_message(&model, 5), "REFUSED");
    must_hits(&target, 0, "詢問關閉後的按鍵");
}

/// 同意不能越過的設定，以及不詢問的模式：都直接拒絕，沒有詢問。
#[test]
fn restrictions_the_user_cannot_waive_are_never_asked() {
    if !available("restrictions_the_user_cannot_waive_are_never_asked") {
        return;
    }
    let mut denied_by_rule = mode("default");
    denied_by_rule["deny"] = json!([RULE]);
    let managed_only = json!({"sandbox": {"network": {"allowManagedDomainsOnly": true}}});
    let cases = [
        (json!({"strictAllowlist": true}), mode("default"), json!({})),
        (json!({"deniedDomains": ["127.0.0.1"]}), mode("default"), json!({})),
        (json!({}), denied_by_rule, json!({})),
        (json!({}), mode("default"), managed_only),
        (json!({}), mode("dontAsk"), json!({})),
    ];
    for (network, permissions, managed) in cases {
        let what = format!("{network} {permissions} {managed}");
        let (target, sb) = (stub(), sandbox(network, permissions));
        std::fs::write(sb.path("managed.json"), managed.to_string()).unwrap();
        let (mut term, model) = start(&sb, turns(&target, 1));
        let refused = last_message(&model, 2);
        must_contain(&refused, "REFUSED");
        assert!(!refused.contains(ASKED_LATER), "{what}：{refused}");
        term.wait_done(1);
        assert!(!has(&term.screen(), "in the sandbox?"), "{what}");
        term.send(ALWAYS);
        term.send("next\r");
        must_contain(&last_message(&model, 3), "next");
        must_hits(&target, 0, &what);
        assert_eq!(saved(&sb), None, "{what}");
    }
}

/// `-p` 無法詢問：直接拒絕，工具結果也不說會詢問。
#[test]
fn print_mode_refuses_without_promising_a_question() {
    if !available("print_mode_refuses_without_promising_a_question") {
        return;
    }
    let target = stub();
    let result = run(&env(json!({"enabled": true}), mode("default")), &[curl(&target)]).result(0).0;
    must_contain(&result, "REFUSED");
    must_contain(&result, "host is not on the allow list");
    assert!(!result.contains(ASKED_LATER), "{result}");
    must_hits(&target, 0, "-p");
}

/// 背景命令直接拒絕，不會在使用者閒置時冒出詢問。
#[test]
fn a_background_command_is_refused_without_asking() {
    if !available("a_background_command_is_refused_without_asking") {
        return;
    }
    let (target, sb) = (stub(), sandbox(json!({}), mode("default")));
    let command = format!("{}; touch finished", curl(&target));
    let (term, _model) = start(&sb, vec![bash(json!({"command": command, "run_in_background": true})), done()]);
    term.wait("背景命令結束", |_| sb.ran("finished"));
    term.wait_done(1);
    assert!(!has(&term.screen(), "in the sandbox?"));
    must_hits(&target, 0, "背景命令");
}

/// 中斷回合等同拒絕：不詢問。
#[test]
fn an_interrupted_turn_does_not_ask() {
    if !available("an_interrupted_turn_does_not_ask") {
        return;
    }
    let (target, sb) = (stub(), sandbox(json!({}), mode("default")));
    let replies = vec![bash(json!({"command": curl(&target)})), Reply::Stall(vec![message_start()]), done()];
    let (mut term, model) = start(&sb, replies);
    must_contain(&last_message(&model, 2), ASKED_LATER);
    term.send(ESC);
    term.wait("中斷訊息", |s| has(s, "Interrupted"));
    term.send("next\r");
    must_contain(&last_message(&model, 3), "next");
    term.wait_done(1);
    assert!(!String::from_utf8_lossy(&term.raw()).contains("in the sandbox?"), "不得顯示過詢問");
    must_hits(&target, 0, "中斷");
}

/// 管理員鎖定沙箱時專案層的規則沒有作用：不提供永久允許，本次會話允許仍可用。
#[test]
fn a_locked_sandbox_offers_only_this_session() {
    if !available("a_locked_sandbox_offers_only_this_session") {
        return;
    }
    let (target, sb) = (stub(), sandbox(json!({}), mode("default")));
    let locked = json!({"sandbox": {"enabled": true, "allowUnsandboxedCommands": false}});
    std::fs::write(sb.path("managed.json"), locked.to_string()).unwrap();
    let (mut term, model) = start(&sb, turns(&target, 2));
    wait_question(&term);
    assert!(!has(&term.screen(), "ctrl+x y"));
    term.send(SESSION);
    must_contain(&last_message(&model, 4), "REACHED");
    assert_eq!(saved(&sb), None);
}
