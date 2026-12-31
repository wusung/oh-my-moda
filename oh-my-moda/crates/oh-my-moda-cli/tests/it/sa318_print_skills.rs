//! SA-318 第 3 批（REQ-296 FR-296-04）：`-p` 展開技能與自訂命令後送模型。
//! 「沒有送出」以 stub 收到的請求數判斷；隔離 HOME、假金鑰。
#![cfg(unix)]

use crate::d217_support::stub::{blocks, Stub};
use crate::d217_support::Sandbox;
use crate::sa031_support::{self, Host};
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn unavailable(name: &str) -> String {
    format!("{name} isn't available in this environment.")
}

/// 在 `proj/.claude/` 寫入檔案。
fn define(sb: &Sandbox, file: &str, text: &str) {
    let path = sb.path("proj/.claude").join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn output(mut command: Command, stdin: &str) -> Output {
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    child.wait_with_output().unwrap()
}

#[track_caller]
fn run(sb: &Sandbox, args: &[&str], stdin: &str) -> (String, Vec<Value>) {
    let (stub, port) = Stub::start(vec![]);
    let out = output(sb.command(port, args), stdin);
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(0), "{args:?}: {stdout}{}", String::from_utf8_lossy(&out.stderr));
    (stdout, (1..=stub.received()).map(|n| stub.request(n)).collect())
}

/// 請求中最後一則使用者訊息的文字。
fn last_user(request: &Value) -> String {
    let mut texts: Vec<String> = blocks(request)
        .iter()
        .filter(|(role, _)| role == "user")
        .filter_map(|(_, b)| b["text"].as_str().map(str::to_string))
        .collect();
    texts.pop().unwrap_or_default()
}

/// 1 次請求，最後使用者訊息包含 `body`，且不等於原文。
fn assert_expanded(sb: &Sandbox, args: &[&str], stdin: &str, original: &str, body: &str) {
    let (_, requests) = run(sb, args, stdin);
    assert_eq!(requests.len(), 1, "{args:?}");
    let last = last_user(&requests[0]);
    assert!(last.contains(body), "{args:?}: {last}");
    assert_ne!(last, original, "{args:?}: 原文未展開");
}

/// 1 次請求，使用者訊息等於原文，不含 `body`。
fn assert_unchanged(sb: &Sandbox, args: &[&str], stdin: &str, original: &str, body: &str) {
    let (_, requests) = run(sb, args, stdin);
    assert_eq!(requests.len(), 1, "{args:?}");
    let last = last_user(&requests[0]);
    assert_eq!(last, original, "{args:?}: {last}");
    assert!(!last.contains(body), "{args:?}: {last}");
}

/// 不可用：只印說明，沒有請求，結束碼 0。
#[track_caller]
fn assert_unavailable(sb: &Sandbox, args: &[&str], stdin: &str, name: &str) {
    let (stdout, requests) = run(sb, args, stdin);
    assert_eq!(stdout, format!("{}\n", unavailable(name)), "{args:?} {stdin:?}");
    assert!(requests.is_empty(), "{args:?} {stdin:?}");
}

#[test]
fn skills_and_commands_are_expanded_in_every_format() {
    let sb = Sandbox::new();
    define(&sb, "commands/mycmd.md", "---\ndescription: d\n---\nCMD-BODY $ARGUMENTS");
    define(&sb, "skills/myskill/SKILL.md", "---\ndescription: d\n---\nSKILL-BODY $ARGUMENTS");
    for (prompt, body) in [("/mycmd a b", "CMD-BODY a b"), ("/myskill x", "SKILL-BODY x")] {
        for format in ["text", "json", "stream-json"] {
            let mut args = vec!["-p", prompt];
            if format != "text" {
                args.push("--output-format");
                args.push(format);
            }
            assert_expanded(&sb, &args, "", prompt, body);
        }
    }
}

#[test]
fn other_text_stays_unchanged() {
    let sb = Sandbox::new();
    define(&sb, "commands/mycmd.md", "---\ndescription: d\n---\nCMD-BODY $ARGUMENTS");
    define(&sb, "skills/myskill/SKILL.md", "---\ndescription: d\n---\nSKILL-BODY $ARGUMENTS");
    for prompt in ["  /mycmd a", "/MYCMD a", "/nosuch a", "please /mycmd a"] {
        assert_unchanged(&sb, &["-p", prompt], "", prompt, "CMD-BODY");
    }
}

#[test]
fn a_skill_reserved_for_the_model_is_explained() {
    let sb = Sandbox::new();
    define(
        &sb,
        "skills/reserved/SKILL.md",
        "---\ndescription: d\nuser-invocable: false\n---\nRESERVED-BODY $ARGUMENTS",
    );
    let refusal = "This skill can only be invoked by Claude, not directly by users. Ask Claude to use the \"reserved\" skill for you.";
    // user-invocable: false → 0 請求、結束碼 0、stdout 是說明
    let (stdout, requests) = run(&sb, &["-p", "/reserved x"], "");
    assert_eq!(requests.len(), 0);
    assert_eq!(stdout, format!("{refusal}\n"));
    // json 格式：is_error false、無 local_command
    let (stdout, requests) = run(&sb, &["-p", "/reserved x", "--output-format", "json"], "");
    assert_eq!(requests.len(), 0);
    let events: Vec<Value> = stdout.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let result = events.last().unwrap();
    assert_eq!(result["is_error"], json!(false));
    assert!(result.get("local_command").is_none());
    // 對照：拿掉 user-invocable: false → 1 次請求
    define(&sb, "skills/reserved/SKILL.md", "---\ndescription: d\n---\nRESERVED-BODY $ARGUMENTS");
    let (_, requests) = run(&sb, &["-p", "/reserved x"], "");
    assert_eq!(requests.len(), 1);
}

#[test]
fn the_hook_sees_the_original_text_before_expansion() {
    // 第一種情況：hook 收到原文，請求含展開後內容
    let sb = Sandbox::new();
    define(&sb, "commands/mycmd.md", "---\ndescription: d\n---\nCMD-BODY $ARGUMENTS");
    let hook = json!({
        "type": "command",
        "command": format!("cat >> '{}'; echo '{{}}'", sb.path("").join("inputs").display()),
    });
    let mut settings = json!({"hooks": {"UserPromptSubmit": [{"hooks": []}]}});
    settings["hooks"]["UserPromptSubmit"][0]["hooks"] = json!([hook]);
    sb.settings(settings);
    let (stub, port) = Stub::start(vec![]);
    let out = output(sb.command(port, &["-p", "/mycmd a b"]), "");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(0), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    let inputs = std::fs::read_to_string(sb.path("").join("inputs")).unwrap();
    let hook_input: Value = serde_json::from_str(inputs.lines().next().unwrap()).unwrap();
    assert_eq!(hook_input["prompt"], "/mycmd a b");
    let requests = (1..=stub.received()).map(|n| stub.request(n)).collect::<Vec<_>>();
    assert_eq!(requests.len(), 1);
    assert!(last_user(&requests[0]).contains("CMD-BODY a b"), "{}", requests[0]);

    // 第二種情況：hook 以結束碼 2 擋下，技能內嵌命令不執行，0 次請求
    let sb = Sandbox::new();
    define(&sb, "skills/myskill/SKILL.md", "---\ndescription: d\n---\n!`touch ran`");
    let hook = json!({"type": "command", "command": "exit 2"});
    let mut settings = json!({"hooks": {"UserPromptSubmit": [{"hooks": []}]}});
    settings["hooks"]["UserPromptSubmit"][0]["hooks"] = json!([hook]);
    sb.settings(settings);
    let (stub, port) = Stub::start(vec![]);
    let out = output(
        sb.command(port, &["-p", "/myskill", "--permission-mode", "bypassPermissions"]),
        "",
    );
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(stub.received(), 0);
    assert!(!sb.ran("ran"));

    // 對照：拿掉 hook → proj/ran 存在、1 次請求
    let sb = Sandbox::new();
    define(&sb, "skills/myskill/SKILL.md", "---\ndescription: d\n---\n!`touch ran`");
    let (stub, port) = Stub::start(vec![]);
    let out = output(
        sb.command(port, &["-p", "/myskill", "--permission-mode", "bypassPermissions"]),
        "",
    );
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(sb.ran("ran"));
    let requests = (1..=stub.received()).map(|n| stub.request(n)).collect::<Vec<_>>();
    assert_eq!(requests.len(), 1);
}

#[test]
fn embedded_commands_follow_the_permission_rules() {
    // allowed-tools 允許時執行並送出
    let sb = Sandbox::new();
    define(
        &sb,
        "skills/echo/SKILL.md",
        "---\ndescription: d\nallowed-tools: Bash(echo *)\n---\nOUT !`echo hi`",
    );
    assert_expanded(&sb, &["-p", "/echo"], "", "/echo", "OUT hi");

    // 沒有 allowed-tools 時中止：0 次請求、結束碼 1、stderr 含拒絕訊息
    let sb = Sandbox::new();
    define(&sb, "skills/echo/SKILL.md", "---\ndescription: d\n---\nOUT !`echo hi`");
    let (stub, port) = Stub::start(vec![]);
    let out = output(sb.command(port, &["-p", "/echo"]), "");
    assert_eq!(out.status.code(), Some(1), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(stub.received(), 0);
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("Shell command permission check failed for pattern "),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn disabled_modes_send_the_original_text() {
    let sb = Sandbox::new();
    define(&sb, "commands/mycmd.md", "---\ndescription: d\n---\nCMD-BODY $ARGUMENTS");
    for flag in ["--disable-slash-commands", "--safe-mode"] {
        assert_unchanged(&sb, &["-p", "/mycmd a", flag], "", "/mycmd a", "CMD-BODY");
    }
}

#[test]
fn stream_json_input_expands_each_message() {
    let sb = Sandbox::new();
    define(&sb, "commands/mycmd.md", "---\ndescription: d\n---\nCMD-BODY $ARGUMENTS");
    define(&sb, "skills/myskill/SKILL.md", "---\ndescription: d\n---\nSKILL-BODY $ARGUMENTS");
    let host = Host::new(vec![]);
    let input = format!(
        "{}{}{}",
        sa031_support::user("/mycmd one"),
        sa031_support::user("plain"),
        sa031_support::user("/myskill two")
    );
    let done = host.run(&[], &input);
    assert_eq!(done.code, Some(0), "{}", done.stderr);
    let requests = host.requests();
    assert_eq!(requests.len(), 3);
    assert!(requests[0].to_string().contains("CMD-BODY one"));
    assert!(requests[1].to_string().contains("plain"));
    assert!(requests[2].to_string().contains("SKILL-BODY two"));
}

#[test]
fn initial_prompt_that_is_a_command_is_expanded() {
    let sb = Sandbox::new();
    define(&sb, "commands/mycmd.md", "---\ndescription: d\n---\nCMD-BODY $ARGUMENTS");
    sb.settings(json!({
        "agents": {
            "test-agent": {"model": "stub", "initialPrompt": "/mycmd first"}
        }
    }));
    let (_, requests) = run(&sb, &["-p", "second", "--agent", "test-agent"], "");
    assert_eq!(requests.len(), 1);
    let request = requests[0].to_string();
    assert!(request.contains("CMD-BODY first"), "{request}");
    assert!(request.contains("second"), "{request}");
}
