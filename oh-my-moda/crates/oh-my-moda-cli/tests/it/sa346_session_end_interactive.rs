//! SA-346 批次 4 第 2 段（REQ-309 FR-309-18；AC-309-13）：互動模式的 `SessionEnd` hook，在 PTY 上執行真正的 ommd。
//! 執行與否以 hook 收到的輸入判定；每個「沒有發生」都有只差一個條件的對照。
#![cfg(target_os = "linux")]

use crate::d187_support::d114_support::{alive, wait_for};
use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, Tui, BAR, CTRL_C, ESC, STEP};
use crate::sa346_prompt_interactive::{start, wait_text};
use crate::sa346_prompt_support::{hook, inputs, run, user_texts};
use serde_json::{json, Value};
use std::time::Instant;

/// 同一個 hook 記錄兩種事件，`inputs` 的順序就是執行順序。
fn record_both(sb: &Sandbox) {
    let hooks = [hook(sb, "one", "", 0)];
    sb.settings(json!({"hooks": {"SessionStart": [{"hooks": hooks}], "SessionEnd": [{"hooks": hooks}]}}));
}

/// hook 收到的（事件, reason 或 source, 會話 ID），依序。
fn ran(sb: &Sandbox) -> Vec<(String, String, String)> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let why = |i: &Value| text(if i["reason"].is_null() { &i["source"] } else { &i["reason"] });
    inputs(sb).iter().map(|i| (text(&i["hook_event_name"]), why(i), text(&i["session_id"]))).collect()
}

fn ends(sb: &Sandbox) -> Vec<(String, String)> {
    ran(sb).into_iter().filter(|r| r.0 == "SessionEnd").map(|r| (r.1, r.2)).collect()
}

/// `/clear`：舊會話的 `SessionEnd` 在新會話的 `SessionStart` 之前；之後 `/exit` 以新會話再執行一次。
#[test]
fn clear_ends_the_old_session_before_starting_the_new_one() {
    let sb = Sandbox::new();
    record_both(&sb);
    let (_stub, port) = Stub::start(Vec::new());
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    wait_for("SessionStart", || ran(&sb).len() == 1);
    tui.send("/clear\r");
    wait_for("切換完成", || ran(&sb).len() == 3);
    let got = ran(&sb);
    let kinds: Vec<_> = got.iter().map(|r| (r.0.as_str(), r.1.as_str())).collect();
    assert_eq!(kinds, [("SessionStart", "startup"), ("SessionEnd", "clear"), ("SessionStart", "clear")]);
    assert_eq!(got[1].2, got[0].2, "結束的是舊會話");
    assert_ne!(got[2].2, got[1].2);
    tui.send("/exit\r");
    tui.wait_exit();
    assert_eq!(ends(&sb), [("clear".to_string(), got[0].2.clone()), ("prompt_input_exit".to_string(), got[2].2.clone())]);
}

/// `/exit`、兩次 Ctrl+C 都執行一次，結束碼 0。
#[test]
fn leaving_runs_it_once() {
    for keys in [&["/exit\r"][..], &[CTRL_C, CTRL_C]] {
        let sb = Sandbox::new();
        record_both(&sb);
        let (_stub, port) = Stub::start(Vec::new());
        let mut tui = Tui::start(&sb, port, BAR, &[]);
        wait_for("SessionStart", || ran(&sb).len() == 1);
        for (n, key) in keys.iter().enumerate() {
            if n > 0 {
                tui.wait_count("again to exit", 1);
            }
            tui.send(key);
        }
        tui.wait_exit();
        assert_eq!(tui.child.try_wait().unwrap().unwrap().code(), Some(0), "{keys:?}");
        let got = ends(&sb);
        assert_eq!(got.len(), 1, "{keys:?}：{got:?}");
        assert_eq!((got[0].0.as_str(), &got[0].1), ("prompt_input_exit", &ran(&sb)[0].2), "{keys:?}");
    }
}

/// `/resume` 換到另一個會話時執行；找不到會話、`/teleport` 指到目前的會話時不執行。
#[test]
fn resume_runs_it_only_when_the_session_changes() {
    let sb = Sandbox::new();
    record_both(&sb);
    let (_stub, port) = Stub::start(Vec::new());
    assert_eq!(run(&sb, port, &["-p", "earlier"]).code, Some(0));
    let other = ran(&sb)[0].2.clone();
    std::fs::remove_file(sb.path("").join("inputs")).unwrap();

    let mut tui = Tui::start(&sb, port, BAR, &[]);
    wait_for("SessionStart", || ran(&sb).len() == 1);
    let current = ran(&sb)[0].2.clone();
    tui.send(&format!("/teleport {current}\r"));
    tui.wait_count("已傳送至會話", 1);
    tui.send("/resume 00000000-0000-0000-0000-000000000000\r");
    tui.wait_count("找不到會話", 1);
    assert!(ends(&sb).is_empty(), "{:?}", ran(&sb));

    tui.send(&format!("/resume {other}\r"));
    tui.wait_count("(loaded)", 1);
    wait_for("新會話的 SessionStart", || ran(&sb).last().is_some_and(|r| r.2 == other));
    assert_eq!(ends(&sb), [("resume".to_string(), current)]);
}

/// 切換時的 hook 執行中按 Esc：終止 hook，仍切換到新會話，之後可以送出訊息。
#[test]
fn esc_stops_the_hook_and_still_switches() {
    let sb = Sandbox::new();
    let pid_file = sb.path("hook-pid");
    let slow = format!("echo $$ > '{0}.new'; mv '{0}.new' '{0}'; exec sleep 300", pid_file.display());
    sb.settings(json!({"hooks": {
        "SessionStart": [{"hooks": [hook(&sb, "one", "", 0)]}],
        "SessionEnd": [{"matcher": "clear", "hooks": [{"type": "command", "command": slow, "timeout": 60}]}],
    }}));
    let (stub, mut term) = start(&sb);
    wait_for("SessionStart", || inputs(&sb).len() == 1);
    term.send("/clear\r");
    wait_for("hook 開始", || pid_file.exists());
    let pid: i64 = std::fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    assert!(alive(pid), "對照：hook 執行中");
    assert_eq!(inputs(&sb).len(), 1, "對照：還沒切換");
    term.send(ESC);
    let begun = Instant::now();
    wait_for("hook 結束", || !alive(pid));
    assert!(begun.elapsed() < STEP);
    wait_for("新會話的 SessionStart", || inputs(&sb).len() == 2);
    assert_ne!(inputs(&sb)[0]["session_id"], inputs(&sb)[1]["session_id"]);
    term.send("after\r");
    wait_text(&term, "END");
    assert!(user_texts(&stub.request(1)).iter().any(|t| t == "after"));
}
