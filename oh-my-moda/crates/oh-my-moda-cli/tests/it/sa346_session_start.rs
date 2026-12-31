//! SA-346 批次 4 第 1 段（REQ-309 FR-309-17、21；AC-309-12、16、17）：`-p` 的 `SessionStart` hook。
//! 內容是否送達以模型 stub 收到的請求判定；每個「沒有發生」都有只差一個條件的對照。
#![cfg(target_os = "linux")]

use crate::d187_support::d114_support::{alive, wait_for};
use crate::d217_support::stub::Stub;
use crate::d217_support::Sandbox;
use crate::sa031_support::{user, Host};
use crate::sa346_prompt_support::*;
use serde_json::{json, Value};
use std::process::Stdio;

const GO: &[&str] = &["-p", PROMPT];
const RESUME: &[&str] = &["-c", "-p", "M2"];

fn start_context(text: &str) -> String {
    json!({"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": text}}).to_string()
}

fn sources(sb: &Sandbox) -> Vec<String> {
    inputs(sb).iter().map(|input| input["source"].as_str().unwrap().to_string()).collect()
}

/// 以一個 hook 執行一次，回傳輸出與唯一的請求。
fn once(handler: impl Fn(&Sandbox) -> Value) -> (Out, Value) {
    let sb = Sandbox::new();
    sb.settings(on_start("*", &[handler(&sb)]));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!((out.code, stub.received()), (Some(0), 1), "{}", out.stderr);
    (out, stub.request(1))
}

/// 內容排在使用者訊息之前。對照：hook 沒有輸出就沒有內容。
#[test]
fn content_comes_before_the_message() {
    for (stdout, code, kind) in [
        ("CTX".to_string(), 0, Some("success")),
        (start_context("CTX"), 0, Some("additional context")),
        (start_context("CTX"), 1, Some("additional context")),
        (String::new(), 0, None),
    ] {
        let (_, request) = once(|sb| hook(sb, "one", &stdout, code));
        let texts = user_texts(&request);
        let prompt = texts.iter().position(|t| t == PROMPT).expect("使用者訊息");
        let expected = kind.map(|kind| format!("<system-reminder>\nSessionStart:startup hook {kind}: CTX\n</system-reminder>"));
        assert_eq!(start_texts(&request).len(), usize::from(kind.is_some()), "{texts:#?}");
        if let Some(expected) = expected {
            assert_eq!(texts[prompt - 1], expected, "{texts:#?}");
        }
    }
}

/// 不能擋下會話：回合照常完成，理由不送給模型；exit 2 的理由顯示給使用者。
#[test]
fn the_session_cannot_be_refused() {
    for (stdout, code) in [(String::new(), 2), (block("WHY-JSON"), 0), (json!({"continue": false, "stopReason": "WHY-JSON"}).to_string(), 0)] {
        let (out, request) = once(|sb| hook(sb, "one", &stdout, code));
        assert_eq!(out.stdout.trim_end(), "END", "{stdout}");
        assert!(!request.to_string().contains("WHY-"), "{stdout}：{request}");
        assert_eq!(out.stderr.contains("WHY-STDERR"), code == 2, "{}", out.stderr);
    }
}

/// 逾時的 hook 沒有內容，回合照常完成。對照：同一個 hook 沒有逾時。
#[test]
fn a_timed_out_hook_adds_nothing() {
    for (delay, delivered) in [(60, false), (0, true)] {
        let handler = json!({"type": "command", "command": format!("sleep {delay}; echo CTX"), "timeout": if delay > 0 { 1 } else { 30 }});
        let (_, request) = once(|_| handler.clone());
        assert_eq!(start_texts(&request).len(), usize::from(delivered), "{delay}");
    }
}

/// matcher 比對 `source`：新會話為 `startup`，`-c` 為 `resume`。
#[test]
fn matcher_selects_the_source() {
    for (matcher, expected) in [("startup", vec!["startup"]), ("resume", vec!["resume"]), ("startup|resume", vec!["startup", "resume"])] {
        let sb = Sandbox::new();
        sb.settings(on_start(matcher, &[hook(&sb, "one", "CTX", 0)]));
        let (stub, port) = Stub::start(vec![]);
        for args in [GO, RESUME] {
            let out = run(&sb, port, args);
            assert_eq!(out.code, Some(0), "{matcher} {args:?}：{}", out.stderr);
        }
        assert_eq!((sources(&sb), stub.received()), (expected.iter().map(|s| s.to_string()).collect(), 2), "{matcher}");
    }
}

/// 恢復會話時只送最近一次的內容，先前的訊息仍在。
#[test]
fn only_the_latest_content_is_sent() {
    let sb = Sandbox::new();
    let count = sb.path("count");
    let command = format!("echo x >> '{0}'; echo RUN-$(grep -c x '{0}')-END", count.display());
    sb.settings(on_start("*", &[json!({"type": "command", "command": command})]));
    let (stub, port) = Stub::start(vec![]);
    for args in [GO, RESUME, RESUME] {
        let out = run(&sb, port, args);
        assert_eq!(out.code, Some(0), "{args:?}：{}", out.stderr);
    }
    for n in 1..=3 {
        let request = stub.request(n);
        let texts = start_texts(&request);
        assert!(texts.len() == 1 && texts[0].contains(&format!("RUN-{n}-END")), "第 {n} 次：{texts:?}");
        assert!(user_texts(&request).iter().any(|t| t == PROMPT));
    }
}

/// stream-json 送兩則訊息：hook 只執行一次，內容在兩個請求中各出現一次。
#[test]
fn several_messages_run_the_hook_once() {
    let host = Host::new(vec![]);
    host.sandbox.settings(on_start("*", &[hook(&host.sandbox, "one", "CTX", 0)]));
    let done = host.run(&[], &(user("M1") + &user("M2")));
    let requests = host.requests();
    assert_eq!((done.code, requests.len()), (Some(0), 2), "{}", done.stderr);
    assert_eq!(inputs(&host.sandbox).len(), 1);
    assert_eq!(requests.iter().map(|r| start_texts(r).len()).collect::<Vec<_>>(), [1, 1]);
}

/// `--bare`、`--safe-mode` 不執行使用者的 hook；對照：不加旗標、managed 設定都會執行。
#[test]
fn restricted_modes_run_only_managed_hooks() {
    for (flags, managed, runs) in [
        (&[][..], false, 1),
        (&["--bare"], false, 0),
        (&["--safe-mode"], false, 0),
        (&["--bare"], true, 1),
        (&["--safe-mode"], true, 1),
    ] {
        let sb = Sandbox::new();
        let settings = on_start("*", &[hook(&sb, "one", "CTX", 0)]);
        if managed {
            std::fs::write(sb.path("managed.json"), settings.to_string()).unwrap();
        } else {
            sb.settings(settings);
        }
        let (stub, port) = Stub::start(vec![]);
        let out = run(&sb, port, &[GO, flags].concat());
        assert_eq!((out.code, stub.received()), (Some(0), 1), "{flags:?}：{}", out.stderr);
        assert_eq!((inputs(&sb).len(), start_texts(&stub.request(1)).len()), (runs, runs), "{flags:?} managed={managed}：{}", out.stderr);
    }
}

/// HTTP hook 不執行，並印出警告；同一組的 command hook 照常執行。
#[test]
fn http_hooks_are_not_supported() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}/hook", listener.local_addr().unwrap());
    let sb = Sandbox::new();
    sb.settings(on_start("*", &[json!({"type": "http", "url": url, "timeout": 10}), hook(&sb, "one", "CTX", 0)]));
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!((out.code, stub.received(), inputs(&sb).len()), (Some(0), 1, 1), "{}", out.stderr);
    assert!(out.stderr.contains("this event supports only command hooks; it will not run"), "{}", out.stderr);
    assert_eq!(listener.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock, "不應連線到 HTTP hook");
}

/// hook 執行期間收到 SIGINT：不送出請求，hook 的行程不留下。
#[test]
fn an_interrupt_stops_the_hook() {
    let sb = Sandbox::new();
    sb.settings(on_start("*", &[endless(&sb)]));
    let (stub, port) = Stub::start(vec![]);
    let mut child = sb.command(port, GO).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    wait_for("hook 開始", || sb.path("hook-pid").exists());
    let pid: i64 = std::fs::read_to_string(sb.path("hook-pid")).unwrap().trim().parse().unwrap();
    assert!(alive(pid), "對照：hook 執行中");
    // SAFETY: 只對本測試啟動、尚未回收的行程送訊號。
    assert_eq!(unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGINT) }, 0);
    wait_for("ommd 結束", || child.try_wait().unwrap().is_some());
    assert!(!child.wait().unwrap().success());
    wait_for("hook 結束", || !alive(pid));
    assert_eq!(stub.received(), 0);
}

/// hook 收到的欄位；`-p` 沒有 `model`。
#[test]
fn hook_input_fields() {
    let sb = Sandbox::new();
    sb.settings(on_start("*", &[hook(&sb, "one", "", 0)]));
    let (_stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    let (input, transcript) = (inputs(&sb).remove(0), sb.transcript());
    let id = input["session_id"].as_str().unwrap();
    assert_eq!((&input["hook_event_name"], &input["source"]), (&json!("SessionStart"), &json!("startup")));
    assert_eq!((&input["cwd"], &input["transcript_path"]), (&json!(sb.path("proj")), &json!(transcript)));
    assert_eq!(transcript.file_name().unwrap().to_str(), Some(format!("{id}.messages.jsonl").as_str()));
    assert!(input.get("model").is_none() && !input.to_string().contains("test-fake-token"), "{input}");
}
