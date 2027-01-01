//! SA-318（REQ-296）：`-p` 不可用的斜線指令印出說明、結束碼 0，不執行也不送給模型。
//!
//! 「沒有送出」以 stub 收到的請求數判斷；隔離 HOME、假金鑰。

use crate::d114_support;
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
    // 用量指令等不讀 stdin 的情況會先結束，寫入失敗不影響判斷。
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    child.wait_with_output().unwrap()
}

/// 執行後的 stdout 與送出的請求；結束碼必須是 0。
#[track_caller]
fn run(sb: &Sandbox, args: &[&str], stdin: &str) -> (String, Vec<Value>) {
    let (stub, port) = Stub::start(vec![]);
    let out = output(sb.command(port, args), stdin);
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(0), "{args:?}: {stdout}{}", String::from_utf8_lossy(&out.stderr));
    (stdout, (1..=stub.received()).map(|n| stub.request(n)).collect())
}

/// 不可用：只印說明，沒有請求。
#[track_caller]
fn assert_unavailable(sb: &Sandbox, args: &[&str], stdin: &str, name: &str) {
    let (stdout, requests) = run(sb, args, stdin);
    assert_eq!(stdout, format!("{}\n", unavailable(name)), "{args:?} {stdin:?}");
    assert!(requests.is_empty(), "{args:?} {stdin:?}");
}

/// 原文送給模型一次。
#[track_caller]
fn assert_sent(sb: &Sandbox, args: &[&str], stdin: &str, text: &str) {
    let (stdout, requests) = run(sb, args, stdin);
    assert_eq!((stdout.trim(), requests.len()), ("END", 1), "{args:?} {stdin:?}");
    let sent: Vec<String> = blocks(&requests[0]).iter().filter(|(role, _)| role == "user").filter_map(|(_, b)| b["text"].as_str().map(str::to_string)).collect();
    assert!(sent.iter().any(|t| t.trim_end() == text), "{text:?}: {sent:?}");
}

#[test]
fn unavailable_commands_print_the_same_text_in_every_format() {
    let sb = Sandbox::new();
    for name in [
        "/agent", "/copy", "/exit", "/help", "/keybindings", "/login", "/logout", "/permission-mode", "/permissions",
        "/plan", "/quit", "/resume", "/run", "/skill", "/skill-doctor", "/statusline", "/tasks", "/teleport",
        "/usage-credits",
    ] {
        assert_unavailable(&sb, &["-p", name], "", name);
    }
    for name in ["/help", "/exit", "/run"] {
        for format in ["json", "stream-json"] {
            let (stdout, requests) = run(&sb, &["-p", name, "--output-format", format], "");
            assert!(requests.is_empty(), "{name} {format}");
            let events: Vec<Value> = stdout.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
            let result = events.last().unwrap();
            assert_eq!((&result["type"], &result["subtype"]), (&json!("result"), &json!("success")), "{name} {format}");
            assert_eq!((&result["result"], &result["is_error"]), (&json!(unavailable(name)), &json!(false)), "{name} {format}");
            assert!(result.get("local_command").is_none(), "{name} {format}");
            let inits = events.iter().filter(|e| e["subtype"] == "init").count();
            assert_eq!(inits, usize::from(format == "stream-json"), "{name} {format}");
        }
    }
}

/// 參數與後面的行都不影響判斷，`/run` 的命令也不執行。
#[test]
fn arguments_are_ignored() {
    let sb = Sandbox::new();
    assert_unavailable(&sb, &["-p", "/help extra"], "", "/help");
    assert_unavailable(&sb, &["-p", "/help\nmore"], "", "/help");
    assert_unavailable(&sb, &["-p", "/run touch m1"], "", "/run");
    assert!(!sb.ran("m1"));
}

#[test]
fn other_text_is_sent_unchanged() {
    let sb = Sandbox::new();
    for prompt in ["/tmp/foo.txt is a file", "/ hello", "/HELP", "  /help", "please run /help"] {
        assert_sent(&sb, &["-p", prompt], "", prompt);
    }
    // `/nosuch hello`、`/pr-comments` 是 SA-448 新增行為：純不存在斜線命令會附 system-reminder，
    // 不再原文送出，故移出本測試的「原文送出」清單。
}

#[test]
fn stdin_follows_the_same_rules() {
    let sb = Sandbox::new();
    assert_unavailable(&sb, &["-p"], "/help\n", "/help");
    assert_sent(&sb, &["-p"], "  /help\n", "  /help");
}

/// 尚未支援的名稱：沒有同名自訂時不可用；有的話以使用者的為準，safe mode 不看使用者的。
#[test]
fn unsupported_names_yield_to_user_definitions() {
    let sb = Sandbox::new();
    for (prompt, name) in [("/memory", "/memory"), ("/hooks", "/hooks"), ("/effort high", "/effort"), ("/init", "/init")] {
        assert_unavailable(&sb, &["-p", prompt], "", name);
    }
    define(&sb, "commands/memory.md", "---\ndescription: d\n---\nCMDBODY");
    define(&sb, "skills/init/SKILL.md", "---\ndescription: d\n---\nSKILLBODY");
    for (prompt, name, body) in [("/memory a", "/memory", "CMDBODY"), ("/init", "/init", "SKILLBODY")] {
        let (stdout, requests) = run(&sb, &["-p", prompt], "");
        assert_eq!((stdout.trim(), requests.len()), ("END", 1), "{prompt}");
        let sent: Vec<String> = blocks(&requests[0]).iter().filter(|(role, _)| role == "user").filter_map(|(_, b)| b["text"].as_str().map(str::to_string)).collect();
        assert!(sent.iter().any(|t| t.contains(body)), "{prompt}: {sent:?}");
        assert_unavailable(&sb, &["-p", prompt, "--safe-mode"], "", name);
    }
}

/// ommd 已有的指令一律以內建為準。
#[test]
fn built_in_names_win_over_user_definitions() {
    let sb = Sandbox::new();
    define(&sb, "commands/help.md", "---\ndescription: d\n---\nHELPBODY");
    define(&sb, "commands/other.md", "---\ndescription: d\n---\nOTHERBODY");
    assert_unavailable(&sb, &["-p", "/help"], "", "/help");
    // 對照：同一個目錄的命令有被讀到。
    let (_, requests) = run(&sb, &["-p", "go"], "");
    assert!(requests[0].to_string().contains("other"), "{}", requests[0]);
}

#[test]
fn no_key_or_model_is_needed() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![]);
    let run = |prompt: &str| {
        let mut command = sb.command(port, &["-p", prompt]);
        command.env_remove("OMMD_AUTH_TOKEN").env_remove("OMMD_MODEL");
        output(command, "")
    };
    let out = run("/help");
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stdout), format!("{}\n", unavailable("/help")));
    assert_ne!(run("go").status.code(), Some(0), "對照：一般訊息需要設定");
    assert_eq!(stub.received(), 0);
}

/// 專案指定的端點未受信任：一定不送出的指令可以完成，可能送出的照樣拒絕。
#[test]
fn untrusted_endpoint_only_allows_commands_that_never_reach_the_model() {
    let sb = d114_support::Sandbox::new();
    sb.write("proj/ommd.json", r#"{"model":{"name":"moda","endpoint":"http://endpoint.test","api_key":""}}"#);
    let r = sb.run(&["-p", "/help"]);
    assert_eq!((r.code, r.stdout.trim()), (Some(0), unavailable("/help").as_str()), "{}", r.stderr);
    for args in [&["-p", "/memory"][..], &["-p", "  /help"], &["-p", "/help", "--output-format", "stream-json"]] {
        let r = sb.run(args);
        assert_eq!(r.code, Some(1), "{args:?}: {}", r.stdout);
        assert!(r.stderr.contains("not sending your API key"), "{args:?}: {}", r.stderr);
    }
}

/// `--disable-slash-commands`：內建指令不可用，內建技能的名稱原文送出。
#[test]
fn disable_slash_commands_covers_unsupported_commands() {
    let sb = Sandbox::new();
    assert_unavailable(&sb, &["-p", "/memory", "--disable-slash-commands"], "", "/memory");
    assert_sent(&sb, &["-p", "/init", "--disable-slash-commands"], "", "/init");
}

#[test]
fn stream_json_input_answers_and_continues() {
    let host = Host::new(vec![]);
    let done = host.run(&[], &format!("{}{}", sa031_support::user("/help"), sa031_support::user("hello again")));
    assert_eq!(done.code, Some(0), "{}", done.stderr);
    assert_eq!(done.answers(), [unavailable("/help"), "END".to_string()]);
    let requests = host.requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].to_string().contains("hello again"));
}
