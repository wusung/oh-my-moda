//! SA-027（REQ-027）：`--disable-slash-commands` 停用所有技能與命令，會話照常啟動。

use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::{json, Value};
use std::process::{Output, Stdio};

const FLAG: &str = "--disable-slash-commands";

/// 專案有技能 `xskill`、命令 `ycmd`，以及回合結束時寫入標記檔的 hook。
fn sandbox() -> Sandbox {
    let sb = Sandbox::new();
    for (file, body) in [
        ("proj/.claude/skills/xskill/SKILL.md", "---\ndescription: XSKILL-DESC\n---\nSKILLBODY"),
        ("proj/.claude/commands/ycmd.md", "---\ndescription: YCMD-DESC\n---\nCMDBODY $ARGUMENTS"),
    ] {
        let path = sb.path("").join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    let command = format!("touch '{}'", sb.path("proj/hook-ran").display());
    sb.settings(json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": command}]}]}}));
    sb
}

fn print(sb: &Sandbox, port: u16, args: &[&str]) -> Output {
    sb.command(port, args).stdin(Stdio::null()).output().unwrap()
}

fn last_user(request: &Value) -> String {
    let messages = request["messages"].as_array().unwrap();
    messages.iter().rev().find(|m| m["role"] == "user").unwrap()["content"].to_string()
}

fn tool_names(request: &Value) -> Vec<String> {
    let mut names: Vec<String> = request["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
    names.sort();
    names
}

/// 送出的請求少了 `Skill` 工具與技能清單，其餘工具與 hook 不變。
#[test]
fn only_the_skill_tool_and_listing_are_removed() {
    let request = |args: &[&str]| {
        let sb = sandbox();
        let (stub, port) = Stub::start(vec![]);
        let out = print(&sb, port, args);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert!(sb.ran("hook-ran"), "{args:?}");
        stub.request(1)
    };
    let (normal, disabled) = (request(&["-p", "go"]), request(&["-p", "go", FLAG]));
    for text in ["XSKILL-DESC", "YCMD-DESC"] {
        assert!(normal.to_string().contains(text), "{text}");
        assert!(!disabled.to_string().contains(text), "{text}");
    }
    let mut expected = tool_names(&normal);
    let before = expected.len();
    expected.retain(|name| name != "Skill");
    assert_eq!(expected.len() + 1, before, "{expected:?}");
    assert_eq!(tool_names(&disabled), expected);
}

/// 內建命令不執行、不送出請求；三種輸出格式的文字相同。
#[test]
fn print_reports_built_in_commands_as_unavailable() {
    for (prompt, name) in [
        ("/compact", "/compact"),
        ("/cost", "/cost"),
        ("/debug", "/debug"),
        ("/output-style Explanatory", "/output-style"),
        ("/permissions", "/permissions"),
        ("/usage-credits", "/usage-credits"),
    ] {
        let expected = format!("{name} isn't available in this environment.");
        for format in ["text", "json", "stream-json"] {
            let sb = sandbox();
            let (stub, port) = Stub::start(vec![]);
            let out = print(&sb, port, &["-p", prompt, FLAG, "--output-format", format]);
            let stdout = String::from_utf8(out.stdout).unwrap();
            assert_eq!(out.status.code(), Some(0), "{prompt} {format}: {stdout}");
            assert_eq!(stub.received(), 0, "{prompt} {format}");
            if format == "text" {
                assert_eq!(stdout, format!("{expected}\n"));
                continue;
            }
            let lines: Vec<Value> = stdout.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
            let result = lines.last().unwrap();
            assert_eq!((&result["result"], &result["is_error"]), (&json!(expected), &json!(false)), "{prompt} {format}");
            assert_eq!(result["subtype"], "success");
        }
        // 沒有寫入設定，表示命令沒有執行。
        let sb = sandbox();
        let (_stub, port) = Stub::start(vec![]);
        let local = sb.path("proj/.claude/settings.local.json");
        print(&sb, port, &["-p", prompt, FLAG]);
        assert!(!local.exists(), "{prompt}");
        let out = print(&sb, port, &["-p", prompt]);
        // SA-318：這兩個指令在 `-p` 一律不能使用，與旗標無關。
        let always = ["/permissions", "/usage-credits"].contains(&name);
        assert_eq!(String::from_utf8_lossy(&out.stdout).contains("isn't available"), always, "{prompt}");
        assert_eq!(local.exists(), name == "/output-style", "{prompt}");
    }
}

#[test]
fn print_sends_other_names_unchanged() {
    for prompt in ["/xskill", "/ycmd hello", "/nosuch", "/code-review", "/review"] {
        let sb = sandbox();
        let (stub, port) = Stub::start(vec![]);
        let out = print(&sb, port, &["-p", prompt, FLAG]);
        assert_eq!(out.status.code(), Some(0), "{prompt}");
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "END", "{prompt}");
        let request = stub.request(1);
        assert!(last_user(&request).contains(&format!("\"{prompt}\"")), "{prompt}: {}", last_user(&request));
        for body in ["SKILLBODY", "CMDBODY"] {
            assert!(!request.to_string().contains(body), "{prompt}");
        }
    }
}

/// 所有名稱都回 `Unknown command`，不送給模型，`/exit` 也不結束；路徑與一般文字照常送出。
#[test]
fn interactive_sessions_start_and_reject_every_command() {
    let sb = sandbox();
    let (stub, port) = Stub::start(vec![]);
    let mut tui = Tui::start(&sb, port, BAR, &[FLAG]);
    for name in ["/xskill", "/help", "/model", "/clear", "/compact", "/goal", "/usage", "/exit"] {
        tui.send(&format!("{name}\r"));
        tui.wait_count(&format!("Unknown command: {name}"), 1);
    }
    assert_eq!(tui.count("Args from unknown skill"), 0);
    tui.send("/ycmd hi\r");
    tui.wait_count("Unknown command: /ycmd", 1);
    tui.wait_count("Args from unknown skill: hi", 1);
    tui.send("hello-question\r");
    assert!(last_user(&stub.request(1)).contains("hello-question"));
    tui.wait_count("END", 1);
    tui.send("/tmp/some-file what is here\r");
    assert!(last_user(&stub.request(2)).contains("/tmp/some-file what is here"));
    tui.wait_count("END", 2);
    tui.send("exit\r");
    tui.wait_exit();
}
