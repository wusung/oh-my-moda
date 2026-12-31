//! SA-346 批次 4 第 1 段（REQ-309 FR-309-01～08、17、21；AC-309-12、16、17）：`-p` 的 `SessionStart` hook。
//! 是否送出以模型 stub 收到的請求數判定；每個「沒有送出」都有只差一個條件的對照。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::Stub;
use crate::d217_support::Sandbox;
use crate::d235_support::read_request;
use crate::sa346_prompt_support::*;
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};

const GO: &[&str] = &["-p", PROMPT];

/// 執行一次 `-p`，安裝單一 SessionStart hook，回傳輸出與所有請求。
fn once(stdout: &str, code: i32, args: &[&str]) -> (Out, Vec<Value>) {
    let sb = Sandbox::new();
    install_session_start(&sb, &[session_start_hook(&sb, stdout, code)], None);
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, args);
    assert_eq!(inputs(&sb).len(), 1, "hook 執行一次：{}", out.stderr);
    (out, (1..=stub.received()).map(|n| stub.request(n)).collect())
}

/// SessionStart 內容在第一則請求中，且排在使用者訊息之前。
fn assert_session_start_before_prompt(requests: &[Value], source: &str, kind: &str, text: &str) {
    let body = &requests[0];
    let texts = user_texts(body);
    let prompt = texts.iter().position(|t| *t == PROMPT).expect("使用者訊息");
    let expected = format!("<system-reminder>\nSessionStart:{source} hook {kind}: {text}\n</system-reminder>");
    assert_eq!(texts.get(prompt - 1), Some(&expected), "{texts:#?}");
}

/// 沒有 SessionStart 內容送給模型。
fn assert_no_session_start(requests: &[Value]) {
    for body in requests {
        let texts = user_texts(body);
        assert!(!texts.iter().any(|t| t.contains("SessionStart")), "不應有 SessionStart 內容：{texts:#?}");
    }
}

/// 第 1 列：純文字與 additionalContext（exit 0、exit 1）→ 第一個請求含內容，排在使用者訊息之前。
#[test]
fn content_is_delivered_before_prompt() {
    for (stdout, kind, text, code) in [
        ("CTX", "success", "CTX", 0),
        (&session_start_context("CTX"), "additional context", "CTX", 0),
        (&session_start_context("CTX"), "additional context", "CTX", 1),
    ] {
        let (out, requests) = once(stdout, code, GO);
        assert_eq!((out.code, requests.len()), (Some(0), 1), "{}", out.stderr);
        assert_session_start_before_prompt(&requests, "startup", kind, text);
    }
}

/// 第 2 列：exit 2、decision: "block"、continue: false、timeout + sleep → 回合照常完成，請求數為 1，不含 hook 文字。
#[test]
fn cannot_block_session() {
    // exit 2：理由來自 stderr，不擋下。
    let (out, requests) = once("", 2, GO);
    assert_eq!((out.code, requests.len()), (Some(0), 1), "{}", out.stderr);
    assert_no_session_start(&requests);

    // decision: "block"：SessionStart 不擋下會話。
    let (out, requests) = once(&json!({"decision": "block", "reason": "WHY"}).to_string(), 0, GO);
    assert_eq!((out.code, requests.len()), (Some(0), 1), "{}", out.stderr);
    assert_no_session_start(&requests);

    // continue: false：SessionStart 不擋下會話。
    let (out, requests) = once(&json!({"continue": false}).to_string(), 0, GO);
    assert_eq!((out.code, requests.len()), (Some(0), 1), "{}", out.stderr);
    assert_no_session_start(&requests);

    // timeout: 1 秒 + sleep 5：逾時不擋下，回合照常完成。
    let sb = Sandbox::new();
    let hook = json!({"type": "command", "command": "sleep 5; echo CTX"});
    install_session_start(&sb, &[hook], None);
    let (stub, port) = Stub::start(vec![]);
    let mut cmd = sb.command(port, &["-p", PROMPT]);
    cmd.env("OMMD_TURN_TIMEOUT_SECS", "1");
    let out = assert_cmd::Command::from_std(cmd).timeout(std::time::Duration::from_secs(30)).output().unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let out = Out { code: out.status.code(), stdout: text(&out.stdout), stderr: text(&out.stderr) };
    let requests = (1..=stub.received()).map(|n| stub.request(n)).collect::<Vec<_>>();
    assert_eq!((out.code, requests.len()), (Some(0), 1), "{}", out.stderr);
    assert_no_session_start(&requests);
}

/// 第 3 列：matcher 限定 source，且 hook 收到的 source 正確。
#[test]
fn source_matcher_and_input() {
    // matcher "startup"：-p 觸發，-c 不觸發。
    {
        let sb = Sandbox::new();
        install_session_start(&sb, &[session_start_hook(&sb, "CTX", 0)], Some("startup"));
        let (_stub, port) = Stub::start(vec![]);
        let out = run(&sb, port, GO);
        assert_eq!(inputs(&sb).len(), 1, "startup matcher：-p 應觸發：{}", out.stderr);
        let input = session_start_inputs(&sb).remove(0);
        assert_eq!(input["source"], json!("startup"), "{input}");
    }
    // matcher "startup"：-c（resume）不觸發。
    {
        let sb = Sandbox::new();
        install_session_start(&sb, &[session_start_hook(&sb, "CTX", 0)], Some("startup"));
        let (_stub, port) = Stub::start(vec![]);
        run(&sb, port, GO); // 建立會話
        let out = run(&sb, port, &["-c", "-p", "M2"]);
        assert_eq!(inputs(&sb).len(), 0, "startup matcher：-c 不應觸發：{}", out.stderr);
    }
    // matcher "resume"：-p 不觸發，-c 觸發。
    {
        let sb = Sandbox::new();
        install_session_start(&sb, &[session_start_hook(&sb, "CTX", 0)], Some("resume"));
        let (_stub, port) = Stub::start(vec![]);
        let out = run(&sb, port, GO);
        assert_eq!(inputs(&sb).len(), 0, "resume matcher：-p 不應觸發：{}", out.stderr);
        run(&sb, port, &["-c", "-p", "M2"]);
        assert_eq!(inputs(&sb).len(), 1, "resume matcher：-c 應觸發：{}", out.stderr);
        let input = session_start_inputs(&sb).remove(0);
        assert_eq!(input["source"], json!("resume"), "{input}");
    }
}

/// 第 4 列：恢復會話時只保留最後一次的內容。
#[test]
fn resume_keeps_only_latest() {
    let sb = Sandbox::new();
    let root = sb.path("");
    // hook 印出計數：第一次 FIRST，之後 SECOND。
    let hook = json!({"type": "command", "command": format!("c='{}/count'; n=$([[ -f \"$c\" ]] && cat \"$c\" || echo 0); n=$((n+1)); echo \"$n\" > \"$c\"; if [ \"$n\" -eq 1 ]; then echo FIRST; else echo SECOND; fi", root.display())});
    install_session_start(&sb, &[hook], None);
    let (_stub, port) = Stub::start(vec![]);
    run(&sb, port, GO); // 第一次：FIRST
    run(&sb, port, &["-c", "-p", "M2"]); // 第二次：SECOND（resume）
    // -c 的請求只含第二次的文字，不含第一次。
    let requests = stub.received();
    let body = &stub.request(requests);
    let texts = user_texts(body);
    assert!(texts.iter().any(|t| t.contains("SECOND")), "應含第二次內容：{texts:#?}");
    assert!(!texts.iter().any(|t| t.contains("FIRST")), "不應含第一次內容：{texts:#?}");
}

/// 第 5 列：stream-json 送兩則訊息，hook 只執行 1 次。
#[test]
fn stream_json_runs_once() {
    let sb = Sandbox::new();
    install_session_start(&sb, &[session_start_hook(&sb, "CTX", 0)], None);
    let (_stub, port) = Stub::start(vec![]);
    let mut cmd = sb.command(port, &["-p", "--input-format", "stream-json", "--output-format", "stream-json"]);
    cmd.stdin(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        writeln!(stdin, "{{\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":\"M1\"}}}}").unwrap();
        writeln!(stdin, "{{\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":\"M2\"}}}}").unwrap();
    }
    let out = child.wait_with_output().unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let out = Out { code: out.status.code(), stdout: text(&out.stdout), stderr: text(&out.stderr) };
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert_eq!(inputs(&sb).len(), 1, "stream-json 兩則訊息，hook 應只執行 1 次：{}", out.stderr);
}

/// 第 6 列：--bare 與 --safe-mode 不執行使用者 hook；不加旗標執行；managed 照常執行。
#[test]
fn policy_flags() {
    // --bare：不執行。
    let sb = Sandbox::new();
    install_session_start(&sb, &[session_start_hook(&sb, "CTX", 0)], None);
    let (_stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, &[GO, &["--bare"]].concat());
    assert_eq!(inputs(&sb).len(), 0, "--bare 不應執行 hook：{}", out.stderr);

    // --safe-mode：不執行。
    let sb = Sandbox::new();
    install_session_start(&sb, &[session_start_hook(&sb, "CTX", 0)], None);
    let (_stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, &[GO, &["--safe-mode"]].concat());
    assert_eq!(inputs(&sb).len(), 0, "--safe-mode 不應執行 hook：{}", out.stderr);

    // 不加旗標：執行。
    let (out, requests) = once(&session_start_context("CTX"), 0, GO);
    assert_eq!((out.code, requests.len()), (Some(0), 1), "{}", out.stderr);
    assert_session_start_before_prompt(&requests, "startup", "additional context", "CTX");

    // managed：照常執行（hook 寫入 managed.json）。
    let sb = Sandbox::new();
    std::fs::write(
        sb.path("managed.json"),
        json!({"hooks": {"SessionStart": [{"hooks": [session_start_hook(&sb, "CTX", 0)]}]}})
        .to_string(),
    )
    .unwrap();
    let (_stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!(inputs(&sb).len(), 1, "managed 應執行 hook：{}", out.stderr);
}

/// 第 7 列：HTTP hook 不送出請求，stderr 有說明。
#[test]
fn http_hook_warns_and_skips() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://127.0.0.1:{}/hook", listener.local_addr().unwrap().port());
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let _input = read_request(&mut stream).unwrap();
        let _ = write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{{}}");
    });
    let sb = Sandbox::new();
    install_session_start(
        &sb,
        &[json!({"type": "http", "url": url, "timeout": 10})],
        None,
    );
    let (_stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, GO);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(out.stderr.contains("supports only command hooks"), "stderr 應有 HTTP hook 警告：{}", out.stderr);
    // 伺服器不應收到任何請求。
    let _ = server.join().unwrap();
}
