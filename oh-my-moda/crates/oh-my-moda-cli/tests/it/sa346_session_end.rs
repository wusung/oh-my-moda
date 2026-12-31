//! SA-346 批次 4 第 2 段（REQ-309 FR-309-08、FR-309-18、FR-309-21；AC-309-13）：`-p` 的 `SessionEnd` hook。
//! 執行與否以 hook 留下的檔案判定；每個「沒有發生」都有只差一個條件的對照。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::Stub;
use crate::d217_support::Sandbox;
use crate::sa031_support::{user, Host, Reply};
use crate::sa346_prompt_support::*;
use serde_json::{json, Value};
use std::process::Stdio;

const GO: &[&str] = &["-p", PROMPT];

fn on_end(hooks: &[Value]) -> Value {
    json!({"hooks": {"SessionEnd": [{"hooks": hooks}]}})
}

fn command(text: String) -> Value {
    json!({"type": "command", "command": text})
}

/// 以 `handler` 為唯一的 hook 執行 `args`；一定結束碼 0、恰好一個模型請求。
fn once(sb: &Sandbox, handlers: &[Value], args: &[&str]) -> Out {
    sb.settings(on_end(handlers));
    let (stub, port) = Stub::start(vec![]);
    let out = run(sb, port, args);
    assert_eq!((out.code, stub.received()), (Some(0), 1), "{}", out.stderr);
    out
}

/// 執行一次，reason 是 `other`，會話 ID 與輸出的相同；stdout 仍是單一 JSON。
#[test]
fn runs_once_when_the_answer_is_complete() {
    let sb = Sandbox::new();
    let out = once(&sb, &[hook(&sb, "end", "HOOK-OUT", 0)], &["-p", "--output-format", "json", PROMPT]);
    let result: Value = serde_json::from_str(&out.stdout).unwrap_or_else(|e| panic!("{e}：{}", out.stdout));
    let inputs = inputs(&sb);
    assert_eq!(inputs.len(), 1, "{inputs:?}");
    assert_eq!((&inputs[0]["hook_event_name"], &inputs[0]["reason"]), (&json!("SessionEnd"), &json!("other")));
    assert_eq!(inputs[0]["session_id"], result["session_id"]);
    assert!(inputs[0]["cwd"].as_str().is_some_and(|cwd| cwd.ends_with("/proj")), "{inputs:?}");
    let transcript = inputs[0]["transcript_path"].as_str().expect("transcript_path");
    assert!(std::fs::read_to_string(transcript).unwrap().contains(PROMPT), "{transcript}");
    assert!(!(out.stdout + &out.stderr).contains("HOOK-OUT"), "輸出全部捨棄");
}

/// API 錯誤時同樣執行一次，結束碼與沒有 hook 時相同。
#[test]
fn runs_once_after_an_api_error() {
    let codes = [true, false].map(|with_hook| {
        let host = Host::new(vec![Reply::Fail]);
        let handlers = [hook(&host.sandbox, "end", "", 2)];
        host.sandbox.settings(if with_hook { on_end(&handlers) } else { json!({}) });
        let done = host.run(&[], &user(PROMPT));
        assert_eq!(inputs(&host.sandbox).len(), usize::from(with_hook), "{}", done.stderr);
        done.code
    });
    assert_eq!(codes[0], codes[1]);
    assert_ne!(codes[0], Some(0));
}

/// stream-json：兩則訊息都回答完、輸入結束之後才執行一次。
#[test]
fn a_stream_runs_it_after_the_last_message() {
    let host = Host::new(vec![]);
    host.sandbox.settings(on_end(&[hook(&host.sandbox, "end", "", 0)]));
    let mut session = host.start(&[]);
    session.write(&(user("M1") + &user("M2")));
    session.wait_results(2);
    assert!(inputs(&host.sandbox).is_empty(), "輸入還沒結束");
    let done = session.finish();
    assert_eq!((done.code, host.requests().len()), (Some(0), 2), "{}", done.stderr);
    let reasons: Vec<_> = inputs(&host.sandbox).iter().map(|i| i["reason"].clone()).collect();
    assert_eq!(reasons, ["other"]);
}

/// 本機指令沒有開始會話，不執行。對照：同一設定的一般訊息會執行。
#[test]
fn local_commands_do_not_run_it() {
    let sb = Sandbox::new();
    let handler = hook(&sb, "end", "", 0);
    sb.settings(on_end(std::slice::from_ref(&handler)));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, &["-p", "/context"]);
    assert_eq!((out.code, stub.received(), inputs(&sb).len()), (Some(0), 0, 0), "{}", out.stderr);
    once(&sb, &[handler], GO);
    assert_eq!(inputs(&sb).len(), 1);
}

/// 沒有 `timeout` 時最多 1.5 秒。對照：同一個命令加上 `timeout`，或以環境變數提高。
#[test]
fn the_default_budget_can_be_raised() {
    for (timeout, env, finishes) in [(None, None, false), (Some(20), None, true), (None, Some("20000"), true)] {
        let sb = Sandbox::new();
        let done = sb.path("done");
        let mut handler = command(format!("sleep 3; touch '{}'", done.display()));
        if let Some(seconds) = timeout {
            handler["timeout"] = json!(seconds);
        }
        sb.settings(on_end(&[handler]));
        let (_stub, port) = Stub::start(vec![]);
        let mut cmd = sb.command(port, GO);
        cmd.stdin(Stdio::null());
        if let Some(ms) = env {
            cmd.env("CLAUDE_CODE_SESSIONEND_HOOKS_TIMEOUT_MS", ms);
        }
        let out = cmd.output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(0), "{stderr}");
        assert_eq!(done.exists(), finishes, "{timeout:?} {env:?}：{stderr}");
        assert_eq!(stderr.contains("hook timed out after 1.5s"), !finishes, "{stderr}");
    }
}

/// 多個 hook 同時執行，各自都有完整的 1.5 秒。
#[test]
fn hooks_run_at_the_same_time() {
    let sb = Sandbox::new();
    let marks = ["a", "b", "c"].map(|name| sb.path(name));
    let handlers = marks.each_ref().map(|mark| command(format!("sleep 0.7; touch '{}'", mark.display())));
    let out = once(&sb, &handlers, GO);
    assert!(marks.iter().all(|mark| mark.exists()), "{}", out.stderr);
}

/// 失敗的理由印在 stderr，結束碼不變；`systemMessage` 不顯示。
#[test]
fn failures_are_shown_without_changing_the_exit_code() {
    for (code, shown) in [(0, false), (1, true), (2, true)] {
        let sb = Sandbox::new();
        let out = once(&sb, &[hook(&sb, "end", &json!({"systemMessage": "SYS-MSG"}).to_string(), code)], GO);
        assert_eq!(out.stdout.trim_end(), "END");
        assert_eq!(out.stderr.contains("SessionEnd hook [") && out.stderr.contains("WHY-STDERR"), shown, "{code}：{}", out.stderr);
        assert!(!out.stderr.contains("SYS-MSG"), "{}", out.stderr);
        assert_eq!(inputs(&sb).len(), 1);
    }
}
