//! SA-346 批次 4 第 2 段（REQ-309 FR-309-08、FR-309-18、FR-309-21；AC-309-13）：`-p` 的 `SessionEnd` hook。
//! 會話結束時執行，每個會話恰好一次；不能擋下結束，也不改變結束碼；輸出全捨棄。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::Stub;
use crate::d217_support::Sandbox;
use crate::sa031_support::{user, Host, Reply};
use crate::sa346_prompt_support::*;
use serde_json::{json, Value};
use std::process::Stdio;

const GO: &[&str] = &["-p", PROMPT];

/// `SessionEnd` 的設定；`matcher` 比對 `reason`。
fn on_end(matcher: &str, hooks: &[Value]) -> Value {
    json!({"hooks": {"SessionEnd": [{"matcher": matcher, "hooks": hooks}]}})
}

/// 一個 command hook：記一次執行、保存輸入、印出 `stdout`，以 `code` 結束。
fn end_hook(sb: &Sandbox, stdout: &str, code: i32) -> Value {
    std::fs::write(sb.path("").join("out-end"), stdout).unwrap();
    let (root, stderr) = (sb.path(""), if code == 0 { "" } else { "echo WHY-STDERR >&2; " });
    let root = root.display();
    json!({"type": "command", "command": format!("cat >> '{root}/inputs'; echo >> '{root}/inputs'; cat '{root}/out-end'; {stderr}exit {code}")})
}

/// 帶環境變數的執行（sa346_prompt_support::run 不支援 env）。
fn run_with_env(sb: &Sandbox, port: u16, args: &[&str], env: &[(&str, &str)]) -> Out {
    let mut cmd = sb.command(port, args);
    cmd.env("CLAUDE_CODE_MAX_RETRIES", "1").stdin(Stdio::null());
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = assert_cmd::Command::from_std(cmd).timeout(std::time::Duration::from_secs(60)).output().unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    Out { code: out.status.code(), stdout: text(&out.stdout), stderr: text(&out.stderr) }
}

/// 讀取 hook 收到的輸入（每行一個 JSON）。
fn end_inputs(sb: &Sandbox) -> Vec<Value> {
    inputs(sb)
}

/// `-p` 成功：執行一次，reason 是 `other`，session_id 與請求相同，結束碼 0。
#[test]
fn runs_once_with_reason_other() {
    let sb = Sandbox::new();
    sb.settings(on_end("*", &[end_hook(&sb, "", 0)]));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(stub.received(), 1);
    let session_id = stub.request(1)["session_id"].as_str().unwrap();
    let inputs = end_inputs(&sb);
    assert_eq!(inputs.len(), 1, "{inputs:?}");
    assert_eq!(inputs[0]["hook_event_name"], "SessionEnd");
    assert_eq!(inputs[0]["reason"], "other");
    assert_eq!(inputs[0]["session_id"], session_id);
}

/// API 錯誤：SessionEnd 仍執行一次，但不改變結束碼。對照：沒有 hook 時結束碼相同。
#[test]
fn api_error_code_unchanged() {
    let host = Host::new(vec![Reply::Fail]);
    host.sandbox.settings(on_end("*", &[end_hook(&host.sandbox, "", 0)]));
    let done = host.run(&[], &user(PROMPT));
    let code_with_hook = done.code.expect("應有結束碼");
    assert_ne!(code_with_hook, Some(0), "{}", done.stderr);
    assert_eq!(end_inputs(&host.sandbox).len(), 1, "SessionEnd 應執行一次：{}", done.stderr);

    let host = Host::new(vec![Reply::Fail]);
    let done = host.run(&[], &user(PROMPT));
    assert_eq!(done.code, Some(code_with_hook), "沒有 hook 時結束碼應相同：{}", done.stderr);
    assert!(end_inputs(&host.sandbox).is_empty());
}

/// stream-json 送兩則訊息：只執行一次，且在兩個 result 之後。
#[test]
fn stream_json_two_messages_run_once() {
    let host = Host::new(vec![]);
    host.sandbox.settings(on_end("*", &[end_hook(&host.sandbox, "", 0)]));
    let done = host.run(&[], &(user("M1") + &user("M2")));
    assert_eq!(done.code, Some(0), "{}", done.stderr);
    let requests = host.requests();
    assert_eq!(requests.len(), 2, "{requests:?}");
    assert_eq!(done.answers(), ["END", "END"]);
    let inputs = end_inputs(&host.sandbox);
    assert_eq!(inputs.len(), 1, "{inputs:?}");
    let session_id = requests[0]["session_id"].as_str().unwrap();
    for r in &requests {
        assert_eq!(r["session_id"], session_id);
    }
    assert_eq!(inputs[0]["session_id"], session_id);
    assert_eq!(inputs[0]["reason"], "other");
}

/// `-p /context` 不執行；對照：同一設定的一般訊息會執行。
#[test]
fn context_does_not_run() {
    let sb = Sandbox::new();
    sb.settings(on_end("*", &[end_hook(&sb, "", 0)]));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, &["-p", "/context"]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(stub.received(), 0);
    assert!(end_inputs(&sb).is_empty(), "{:?}", end_inputs(&sb));

    let sb = Sandbox::new();
    sb.settings(on_end("*", &[end_hook(&sb, "", 0)]));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(end_inputs(&sb).len(), 1);
}

/// 沒有 timeout 時（預算 1.5 秒）`sleep 3` 逾時：stderr 有失敗訊息，未寫出完成檔。
/// 對照：`timeout: 5` 與環境變數 `5000` 都會寫出。
#[test]
fn timeout_behavior() {
    let flag = |sb: &Sandbox| sb.path("done");
    let command = |sb: &Sandbox| format!("sleep 3; touch '{}'", flag(sb).display());

    // 無 timeout：逾時。
    let sb = Sandbox::new();
    sb.settings(on_end("*", &[json!({"type": "command", "command": command(&sb)})]));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(!out.stderr.is_empty(), "應有失敗訊息");
    assert!(out.stderr.contains("SessionEnd hook"), "{}", out.stderr);
    assert!(!flag(&sb).exists(), "逾時不得寫出完成檔");

    // 對照：timeout 5。
    let sb = Sandbox::new();
    let command = format!("sleep 1; touch '{}'", flag(&sb).display());
    sb.settings(on_end("*", &[json!({"type": "command", "command": command, "timeout": 5})]));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(flag(&sb).exists(), "timeout 5 應寫出完成檔");
    assert!(out.stderr.is_empty(), "{}", out.stderr);

    // 對照：環境變數 5000（直接取代預算，不受 60 秒上限）。
    let sb = Sandbox::new();
    let command = format!("sleep 1; touch '{}'", flag(&sb).display());
    sb.settings(on_end("*", &[json!({"type": "command", "command": command})]));
    let (stub, port) = Stub::start(vec![]);
    let out = run_with_env(&sb, port, GO, &[("CLAUDE_CODE_SESSIONEND_HOOKS_TIMEOUT_MS", "5000")]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(flag(&sb).exists(), "環境變數 5000 應寫出完成檔");
    assert!(out.stderr.is_empty(), "{}", out.stderr);
}

/// 兩個各 sleep 1.2 的 hook 都完成（並行，各自逾時不超過整體預算）。
#[test]
fn two_hooks_complete() {
    let sb = Sandbox::new();
    let (d1, d2) = (sb.path("d1"), sb.path("d2"));
    let hooks = vec![
        json!({"type": "command", "command": format!("sleep 1.2; touch '{}'", d1.display())}),
        json!({"type": "command", "command": format!("sleep 1.2; touch '{}'", d2.display())}),
    ];
    sb.settings(on_end("*", &hooks));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(d1.exists() && d2.exists(), "兩個 hook 都應完成");
    assert_eq!(end_inputs(&sb).len(), 2);
    assert!(out.stderr.is_empty(), "{}", out.stderr);
}

/// exit 2 的 stderr 出現在 ommd 的 stderr，結束碼不變；systemMessage 不出現在 stdout 與 stderr。
#[test]
fn exit_two_stderr_code_unchanged() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    let plain_code = out.code.expect("plain -p 應成功");

    let sb = Sandbox::new();
    sb.settings(on_end("*", &[json!({"type": "command", "command": "echo boom >&2; exit 2"})]));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!(out.code, Some(plain_code), "hook 失敗不得改變結束碼：{}", out.stderr);
    assert!(out.stderr.contains("SessionEnd hook"), "{}", out.stderr);
    assert!(out.stderr.contains("boom"), "{}", out.stderr);

    // systemMessage 不採用、不顯示。
    let sb = Sandbox::new();
    sb.settings(on_end("*", &[json!({"type": "command", "command": "printf '{\"systemMessage\":\"SYS-MSG\"}'; exit 0"})]));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!(out.code, Some(plain_code), "{}", out.stderr);
    assert!(!out.stdout.contains("SYS-MSG"), "{}", out.stdout);
    assert!(!out.stderr.contains("SYS-MSG"), "{}", out.stderr);
}

/// `--output-format json` 的 stdout 仍是單一 JSON。
#[test]
fn json_output_is_single_json() {
    let sb = Sandbox::new();
    sb.settings(on_end("*", &[end_hook(&sb, "", 0)]));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, &["-p", "--output-format", "json", PROMPT]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    let value: Value = serde_json::from_str(out.stdout.trim()).expect("stdout 應是單一 JSON：{}", out.stdout);
    assert_eq!(value["session_id"], stub.request(1)["session_id"]);
}
