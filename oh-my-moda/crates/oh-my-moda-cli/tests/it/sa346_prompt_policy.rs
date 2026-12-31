//! SA-346（REQ-309）第 27～29 列：停用 hook 的設定、信任資料夾，以及 `sessionTitle`。
#![cfg(target_os = "linux")]

use crate::d214_support::{idle, Term};
use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, ESC, STEP};
use crate::sa346_prompt_support::{hook, inputs, install, run, Out, PROMPT};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const SIZE: (u16, u16) = (120, 40);

/// 以使用者設定 `user` 與 managed 設定 `managed` 送一則訊息；回傳（使用者的 hook 次數, managed 的 hook 是否執行）。
fn hooks_run(user: Value, managed: Value, args: &[&str]) -> (usize, bool) {
    let sb = Sandbox::new();
    let mut settings = json!({"hooks": {"UserPromptSubmit": [{"hooks": [hook(&sb, "a", "{}", 0)]}]}});
    settings.as_object_mut().unwrap().extend(user.as_object().unwrap().clone());
    sb.settings(settings);
    let mark = sb.path("managed-ran");
    let mut policy = json!({"hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command", "command": format!("touch '{}'", mark.display())}]}]}});
    policy.as_object_mut().unwrap().extend(managed.as_object().unwrap().clone());
    std::fs::write(sb.path("managed.json"), policy.to_string()).unwrap();
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, &[args, &["-p", PROMPT]].concat());
    assert_eq!((out.code, stub.received()), (Some(0), 1), "{args:?}：{}", out.stderr);
    (inputs(&sb).len(), mark.exists())
}

/// 第 27 列：每個情況都只比第一列多一個設定。
#[test]
fn settings_that_turn_hooks_off_apply_to_user_prompt_submit() {
    let none = json!({});
    assert_eq!(hooks_run(none.clone(), none.clone(), &[]), (1, true));
    assert_eq!(hooks_run(json!({"disableAllHooks": true}), none.clone(), &[]), (0, true));
    assert_eq!(hooks_run(none.clone(), json!({"allowManagedHooksOnly": true}), &[]), (0, true));
    assert_eq!(hooks_run(none.clone(), json!({"disableAllHooks": true}), &[]), (0, false));
    assert_eq!(hooks_run(none.clone(), none.clone(), &["--safe-mode"]), (0, true));
    assert_eq!(hooks_run(none.clone(), none, &["--bare"]).0, 0);
}

/// 第 28 列：信任對話框開著時不執行 hook；信任後送出才執行。
#[test]
fn hook_waits_until_the_folder_is_trusted() {
    let sb = Sandbox::new();
    install(&sb, &[hook(&sb, "a", "{}", 0)]);
    let (stub, port) = Stub::start(vec![]);
    let mut cmd = sb.command(port, &["--interactive", PROMPT]);
    cmd.env_remove("OMMD_TRUST_WORKSPACE");
    let mut term = Term::spawn(cmd, SIZE); // 對話框的選項也以 `❯` 開頭
    term.wait("信任對話框", |s| s.lines().iter().any(|l| l.contains("Trust this folder?")));
    std::thread::sleep(Duration::from_secs(5));
    assert_eq!((inputs(&sb).len(), stub.received()), (0, 0));

    term.send(&format!("{ESC}[B"));
    term.wait("選到 Yes", |s| s.lines().iter().any(|l| l.starts_with("❯ Yes")));
    term.send("\r");
    term.wait_done(1);
    assert_eq!((inputs(&sb).len(), stub.received()), (1, 1));
}

fn title(value: &str) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "sessionTitle": value}})
}

/// 第一則訊息的 hook 輸出 `first`，再接續同一個會話送一則；回傳第一則的結果與兩次 hook 的 `session_title`。
fn titles(first: &Value) -> (Out, Vec<Value>) {
    let sb = Sandbox::new();
    let (_stub, port) = Stub::start(vec![]);
    install(&sb, &[hook(&sb, "a", &first.to_string(), 0)]);
    let out = run(&sb, port, &["-p", PROMPT]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    install(&sb, &[hook(&sb, "a", "{}", 0)]);
    let next = run(&sb, port, &["-c", "-p", "NEXT"]);
    assert_eq!(next.code, Some(0), "{}", next.stderr);
    let seen = inputs(&sb);
    assert_eq!(seen.len(), 2, "{seen:?}");
    assert_eq!(seen[0]["session_id"], seen[1]["session_id"], "要接續同一個會話");
    (out, seen.into_iter().map(|input| input["session_title"].clone()).collect())
}

/// 第 29 列：命名在下一次 hook 的輸入看得到；沒有設定、被擋下或太長時不改名。
#[test]
fn session_title_names_the_session() {
    let max = "名".repeat(300);
    for (output, expected) in [
        (title("  First  "), json!("First")),
        (title("Two\nlines"), json!("Two lines")),
        (title(&max), json!(max)),
        (json!({}), Value::Null),
        (title(" \n "), Value::Null), // 只有空白等於沒有設定
    ] {
        let (out, seen) = titles(&output);
        assert_eq!(seen, [Value::Null, expected], "{output}");
        assert!(!out.stderr.contains("sessionTitle"), "{}", out.stderr);
    }

    let mut blocked = title("Blocked");
    blocked["decision"] = json!("block");
    blocked["reason"] = json!("WHY");
    let (out, seen) = titles(&blocked);
    assert!(out.stdout.contains("WHY"), "{}", out.stdout);
    assert_eq!(seen, [Value::Null, Value::Null]);

    for (output, reason) in [(title(&"名".repeat(301)), "it is longer than 300 characters"), (title("\u{7}"), "it is empty")] {
        let (out, seen) = titles(&output);
        assert!(out.stderr.contains(&format!("UserPromptSubmit hook sessionTitle ignored: {reason}")), "{}", out.stderr);
        assert_eq!(seen, [Value::Null, Value::Null]);
    }
}

/// 互動模式：上分隔線與終端標題換成新名稱，同一會話的下一次 hook 也收到。
#[test]
fn session_title_shows_in_the_interactive_session() {
    let sb = Sandbox::new();
    let (_stub, port) = Stub::start(vec![]);
    install(&sb, &[hook(&sb, "a", &title("Renamed-346").to_string(), 0)]);
    let mut term = Term::start(&sb, port, SIZE, &[]);
    assert!(idle(&term.screen()));
    let named = |s: &crate::d214_support::screen::Screen| s.lines().iter().any(|l| l.contains("Renamed-346") && l.contains("──"));
    assert!(!named(&term.screen()));
    term.send(&format!("{PROMPT}\r"));
    term.wait("分隔線上的新名稱", named);
    let set = b"\x1b]0;Renamed-346\x1b\\";
    assert!(term.raw().windows(set.len()).any(|w| w == set), "終端標題沒有更新");

    term.send("NEXT\r");
    let start = Instant::now();
    while inputs(&sb).len() < 2 {
        assert!(start.elapsed() < STEP, "第二則訊息沒有執行 hook");
        std::thread::sleep(Duration::from_millis(10));
    }
    let seen: Vec<Value> = inputs(&sb).into_iter().map(|input| input["session_title"].clone()).collect();
    assert_eq!(seen, [Value::Null, json!("Renamed-346")]);
}
