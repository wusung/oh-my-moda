//! SA-318（REQ-296 第 1 批）：`-p` 下不可用的斜線指令（FR-296-03、06；AC-296-02、03、04 部分、07、09、10）。
//! 沙盒寫法照 `sa027_disable_slash_commands.rs`（`d217_support::{Sandbox, stub::Stub}`）。
//! 每個「沒有送出請求」都用 `stub.received() == 0`。

use crate::d217_support::stub::Stub;
use crate::d217_support::Sandbox;
use crate::sa031_support::{Host, STREAM};
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Output, Stdio};
use std::thread;

/// 專案有自訂命令 `help`、技能目錄 `proj/.claude/skills/init`（需開啟 skills.paths）。
fn sandbox() -> Sandbox {
    let sb = Sandbox::new();
    for (file, body) in [
        ("proj/.claude/commands/help.md", "---\ndescription: HELP-CMD\n---\nHELPBODY"),
        ("proj/.claude/skills/init/SKILL.md", "---\ndescription: INIT-SKILL\n---\nINITBODY"),
    ] {
        let path = sb.path("").join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    // 開啟 skills.paths，讓 `is_user_defined` 能解析專案內的技能。
    sb.settings(json!({"skills": {"paths": ["proj/.claude/skills"]}}));
    sb
}

fn print(sb: &Sandbox, port: u16, args: &[&str]) -> Output {
    sb.command(port, args).stdin(Stdio::null()).output().unwrap()
}

/// 無金鑰／無模型設定的環境（覆蓋 d217 預設的 `OMMD_MODEL`／`OMMD_AUTH_TOKEN`）。
fn print_no_model(sb: &Sandbox, port: u16, args: &[&str]) -> Output {
    sb.command(port, args)
        .env("OMMD_MODEL", "")
        .env("OMMD_AUTH_TOKEN", "")
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// 以 stdin 傳入純文字（`-p` 文字模式，非 stream-json 的 JSONL）；寫完 stdin 後關閉，等 ommd 結束。
fn print_stdin(sb: &Sandbox, port: u16, args: &[&str], stdin: &str) -> Output {
    let mut child = sb
        .command(port, args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stdin = child.stdin.take().unwrap();
    thread::spawn(move || {
        let _ = stdin.write_all(stdin.as_bytes());
    });
    child.wait_with_output().unwrap()
}

fn last_user(request: &Value) -> String {
    let messages = request["messages"].as_array().unwrap();
    messages.iter().rev().find(|m| m["role"] == "user").unwrap()["content"].to_string()
}

/// 17 個不可用的指令，text／json／stream-json → 文字完全相同、結束碼 0、0 個請求；json 沒有 local_command。
#[test]
fn unavailable_instructions_return_same_text_and_zero_requests() {
    let three_formats = ["/help", "/exit", "/run"];
    let text_only = [
        "/agent", "/copy", "/keybindings", "/login", "/logout", "/permission-mode", "/plan",
        "/quit", "/resume", "/skill", "/skill-doctor", "/statusline", "/tasks", "/teleport",
    ];
    let cases: Vec<(&str, &[&str])] = three_formats
        .iter()
        .map(|n| (*n, &["text", "json", "stream-json"][..]))
        .chain(text_only.iter().map(|n| (*n, &["text"][..])))
        .collect();
    for (name, formats) in cases {
        let expected = format!("/{name} isn't available in this environment.");
        for format in formats {
            let sb = sandbox();
            let (stub, port) = Stub::start(vec![]);
            let out = print(&sb, port, &["-p", name, "--output-format", format]);
            assert!(out.status.success(), "{name} {format}: {}", String::from_utf8_lossy(&out.stderr));
            assert_eq!(out.status.code(), Some(0), "{name} {format}");
            assert_eq!(stub.received(), 0, "{name} {format}");
            let stdout = String::from_utf8(out.stdout).unwrap();
            if format == "text" {
                assert_eq!(stdout, format!("{expected}\n"), "{name} {format}");
            } else {
                let lines: Vec<Value> = stdout.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
                let result = lines.last().unwrap();
                assert_eq!(
                    (&result["result"], &result["is_error"]),
                    (&json!(expected), &json!(false)),
                    "{name} {format}"
                );
                assert_eq!(result["subtype"], "success", "{name} {format}");
                assert!(result.get("local_command").is_none(), "{name} {format} 應無 local_command");
            }
        }
    }
}

/// `/run touch m1` 不建立檔案，0 個請求（AC-296-03）。
#[test]
fn run_does_not_create_file() {
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let m1 = sb.path("proj/m1");
    let out = print(&sb, port, &["-p", "/run touch m1"]);
    assert!(out.status.success());
    assert_eq!(stub.received(), 0);
    assert!(!m1.exists());
}

/// 帶參數、第二行有文字：與 `/help` 相同（不可用，0 個請求）。
#[test]
fn extra_argument_and_second_line_treated_as_help() {
    for prompt in ["/help extra", "/help\nmore"] {
        let sb = sandbox();
        let (stub, port) = Stub::start(vec![]);
        let out = print(&sb, port, &["-p", prompt]);
        assert_eq!(out.status.code(), Some(0), "{prompt:?}");
        assert_eq!(stub.received(), 0, "{prompt:?}");
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            "/help isn't available in this environment.\n",
            "{prompt:?}"
        );
    }
}

/// 各 1 個請求，使用者訊息是原文（含前面的空白）（AC-296-04）。
#[test]
fn unknown_names_sent_as_is() {
    for prompt in [
        "/nosuch hello",
        "/pr-comments",
        "/tmp/foo.txt is a file",
        "/ hello",
        "/HELP",
        "  /help",
        "please run /help",
    ] {
        let sb = sandbox();
        let (stub, port) = Stub::start(vec![]);
        let out = print(&sb, port, &["-p", prompt]);
        assert_eq!(out.status.code(), Some(0), "{prompt:?}");
        assert_eq!(stub.received(), 1, "{prompt:?}");
        let request = stub.request(1);
        assert!(
            last_user(&request).contains(prompt),
            "{prompt:?}: {}",
            last_user(&request)
        );
    }
}

/// stdin：`/help\n` → 不可用，0 個請求；`"  /help\n"` → 1 個請求，原文不變（AC-296-07）。
#[test]
fn stdin_help_and_indented_help() {
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let out = print_stdin(&sb, port, &["-p"], "/help\n");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stub.received(), 0);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "/help isn't available in this environment.\n"
    );

    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let out = print_stdin(&sb, port, &["-p"], "  /help\n");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stub.received(), 1);
    let request = stub.request(1);
    assert!(last_user(&request).contains("  /help"), "{}", last_user(&request));
}

/// `/memory`、`/hooks`、`/effort high`、`/init` → 不可用，0 個請求（AC-296-10 前半：沒有同名自訂時）。
#[test]
fn unsupported_names_unavailable_without_user_defined() {
    for name in ["/memory", "/hooks", "/effort high", "/init"] {
        let sb = sandbox();
        let (stub, port) = Stub::start(vec![]);
        let out = print(&sb, port, &["-p", name]);
        assert_eq!(out.status.code(), Some(0), "{name}");
        assert_eq!(stub.received(), 0, "{name}");
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("{name} isn't available in this environment.\n"),
            "{name}"
        );
    }
}

/// 有同名自訂技能 `init` 時，`/init` → 1 個請求（自訂蓋過「尚未支援」）；
/// `--safe-mode` 時不看自訂 → `/init` 不可用（AC-296-10 後半）。
#[test]
fn user_defined_skill_overrides_unsupported_name() {
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let out = print(&sb, port, &["-p", "/init"]);
    assert_eq!(out.status.code(), Some(0), "/init");
    assert_eq!(stub.received(), 1, "/init");
    let request = stub.request(1);
    assert!(last_user(&request).contains("INITBODY"), "{}", last_user(&request));

    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let out = print(&sb, port, &["-p", "/init", "--safe-mode"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stub.received(), 0);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "/init isn't available in this environment.\n"
    );
}

/// 自訂命令 `help` 存在時，`/help` 仍是不可用（`registry::COMMANDS` 內建指令一律以內建為準）。
#[test]
fn built_in_command_takes_precedence_over_user_command() {
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let out = print(&sb, port, &["-p", "/help"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stub.received(), 0);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "/help isn't available in this environment.\n"
    );
}

/// 移除金鑰與模型設定後，`/help` → 結束碼 0；對照 `-p go` → 結束碼不是 0（AC-296-09）。
#[test]
fn help_works_without_key_and_model() {
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    // 無金鑰／無模型：`/help` 不送模型，結束碼 0。
    let out = print_no_model(&sb, port, &["-p", "/help"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stub.received(), 0);
    // 對照：`-p go` 在無模型環境下結束碼不是 0，證明環境真的沒有設定。
    let out = print_no_model(&sb, port, &["-p", "go"]);
    assert_ne!(out.status.code(), Some(0));
}

/// `--disable-slash-commands`：`/memory` → 不可用；`/init` → 1 個請求，原文。
#[test]
fn disable_slash_commands_behavior() {
    // `/memory` 在 unsupported::COMMANDS，disabled 時不可用。
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let out = print(&sb, port, &["-p", "/memory", "--disable-slash-commands"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stub.received(), 0);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "/memory isn't available in this environment.\n"
    );

    // `/init` 在 unsupported::SKILLS，disabled 時「其他」→ 原文送模型，1 個請求。
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let out = print(&sb, port, &["-p", "/init", "--disable-slash-commands"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stub.received(), 1);
    let request = stub.request(1);
    assert!(last_user(&request).contains("/init"), "{}", last_user(&request));
}

/// `--input-format stream-json`：第一則 `/help` 得到不可用的 `result`，第二則一般訊息照常送出 1 個請求。
#[test]
fn stream_json_first_help_then_normal_message() {
    let host = Host::new(vec![]);
    let input = format!("{}\n{}", user_msg("/help"), user_msg("hello again"));
    let done = host.run(&STREAM, &input);
    assert_eq!(done.code, Some(0), "{}", done.stderr);
    let results: Vec<_> = done.of("result").collect();
    assert_eq!(results.len(), 2, "{:?}", done.events);
    // 第一則：不可用，success，無 local_command，0 個請求。
    assert_eq!((&results[0]["subtype"], &results[0]["is_error"]), (&json!("success"), &json!(false)));
    assert_eq!(
        results[0]["result"].as_str(),
        Some("/help isn't available in this environment.")
    );
    assert!(results[0].get("local_command").is_none());
    assert_eq!(host.requests().len(), 0);
    // 第二則：一般訊息照常送出 1 個請求。
    assert_eq!(host.requests().len(), 1);
    assert!(last_user(&host.requests()[0]).contains("hello again"));
}

fn user_msg(text: &str) -> String {
    format!("{}\n", json!({"type":"user","message":{"role":"user","content":text}}))
}
