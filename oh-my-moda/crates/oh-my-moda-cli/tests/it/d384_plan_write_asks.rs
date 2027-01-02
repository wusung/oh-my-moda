//! D-384（REQ-203 FR-203-01、AC-203-01）：互動 plan 模式的 `write`／`edit` 詢問使用者；`-p` 與遠端拒絕。
//! 以檔案副作用判定；模型是 127.0.0.1 stub，HOME 與專案是暫存目錄。
#![cfg(target_os = "linux")]

use crate::d184_support::*;
use crate::sa395_tools_support::{call, Server};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const DONE: &str = "main-done";
const PLAN: &[&str] = &["--permission-mode", "plan"];
const SESSION: &str = "d3840000-0000-4000-8000-000000000384";
const YES: &str = "y\r";
/// 參照 d314：在確認提示下 Ctrl+D（EOF）表示拒絕，按 `n` 會被 ommd 視為中斷而非正常拒絕。
const NO: &str = "\x04";

fn say(text: &str) -> Value {
    json!({"type": "text", "text": text})
}

fn write_call(sb: &Sandbox, rel: &str) -> Value {
    tool("write", json!({"path": sb.path(rel).to_str().unwrap(), "content": "new"}))
}

fn settings(sb: &Sandbox, value: Value) {
    std::fs::create_dir_all(sb.path("home/.ommd")).unwrap();
    std::fs::write(sb.path("home/.ommd/settings.json"), value.to_string()).unwrap();
}

fn read(sb: &Sandbox, rel: &str) -> String {
    std::fs::read_to_string(sb.path(rel)).unwrap_or_default()
}

/// 回答第 `n` 次詢問。
fn answer(tui: &mut Tui, n: usize, key: &str) {
    let start = Instant::now();
    while tui.raw().matches(ASK).count() < n {
        assert!(start.elapsed() < Duration::from_secs(30), "等不到第 {n} 次詢問：{:?}", tui.raw());
        std::thread::sleep(Duration::from_millis(5));
    }
    tui.send(key);
}

fn asked(tui: &Tui) -> usize {
    tui.raw().matches(ASK).count()
}

#[test]
fn d384_write_and_edit_ask_with_or_without_an_allow_rule() {
    for allow in [json!([]), json!(["Write", "Edit"])] {
        for edit in [false, true] {
            for (key, want) in [(NO, "old"), (YES, "new")] {
                let sb = Sandbox::new();
                settings(&sb, json!({"permissions": {"allow": allow}}));
                std::fs::write(sb.path("proj/a.txt"), "old").unwrap();
                let path = sb.path("proj/a.txt");
                let call = if edit {
                    tool("edit", json!({"path": path.to_str().unwrap(), "old_string": "old", "new_string": "new"}))
                } else {
                    write_call(&sb, "proj/a.txt")
                };
                let replies = vec![tool("read", json!({"path": path.to_str().unwrap()})), call, say(DONE)];
                let (mut tui, _stub) = sb.turn(PLAN, replies);
                tui.prompt();
                assert_eq!(read(&sb, "proj/a.txt"), "old", "回答前不得寫入");
                answer(&mut tui, 1, key);
                tui.wait_for(DONE);
                assert_eq!(read(&sb, "proj/a.txt"), want, "allow={allow} edit={edit} {key:?}");
            }
        }
    }
}

#[test]
fn d384_a_second_write_asks_again() {
    let sb = Sandbox::new();
    let replies = vec![write_call(&sb, "proj/a.txt"), write_call(&sb, "proj/b.txt"), say(DONE)];
    let (mut tui, _stub) = sb.turn(PLAN, replies);
    answer(&mut tui, 1, YES);
    answer(&mut tui, 2, NO);
    tui.wait_for(DONE);
    assert_eq!((read(&sb, "proj/a.txt"), read(&sb, "proj/b.txt")), ("new".into(), String::new()));
}

#[test]
fn d384_deny_rules_refuse_without_asking() {
    let sb = Sandbox::new();
    settings(&sb, json!({"permissions": {"deny": ["Write"]}}));
    let (tui, _stub) = sb.turn(PLAN, vec![write_call(&sb, "proj/a.txt"), say(DONE)]);
    tui.wait_for(DONE);
    assert_eq!(asked(&tui), 0, "{}", tui.raw());
    assert!(!sb.path("proj/a.txt").exists());
}

#[test]
fn d384_subagent_writes_ask() {
    for (key, want) in [(NO, ""), (YES, "new")] {
        let sb = Sandbox::new();
        let agent = tool("Agent", json!({"description": "d", "prompt": "write the file"}));
        let replies = vec![agent, write_call(&sb, "proj/a.txt"), say("sub-done"), say(DONE)];
        let (mut tui, _stub) = sb.turn(PLAN, replies);
        answer(&mut tui, 1, key);
        tui.wait_for(DONE);
        assert_eq!(read(&sb, "proj/a.txt"), want, "{key:?}");
    }
}

/// 主會話寫自己的計畫檔不詢問；子代理寫同一個檔要詢問。
#[test]
fn d384_only_the_main_session_writes_its_plan_file_unasked() {
    for subagent in [false, true] {
        let sb = Sandbox::new();
        let plans = sb.path("plans");
        std::fs::create_dir_all(&plans).unwrap();
        settings(&sb, json!({"permissions": {"plansDirectory": plans.to_str().unwrap(), "allow": ["Write"]}}));
        let rel = format!("plans/{SESSION}-1.md");
        let agent = tool("Agent", json!({"description": "d", "prompt": "write the plan"}));
        let replies = if subagent {
            vec![agent, write_call(&sb, &rel), say("sub-done"), say(DONE)]
        } else {
            vec![write_call(&sb, &rel), say(DONE)]
        };
        let (mut tui, _stub) = sb.turn(&[PLAN, &["--session-id", SESSION]].concat(), replies);
        if subagent {
            tui.prompt();
            assert_eq!(read(&sb, &rel), "", "回答前不得寫入");
            answer(&mut tui, 1, NO);
        }
        tui.wait_for(DONE);
        assert_eq!(asked(&tui), usize::from(subagent), "{}", tui.raw());
        assert_eq!(read(&sb, &rel), if subagent { "" } else { "new" });
    }
}

#[test]
fn d384_protected_paths_ask_in_an_interactive_session() {
    for (key, want) in [(NO, ""), (YES, "new")] {
        let sb = Sandbox::new();
        std::fs::create_dir_all(sb.path("proj/.git/hooks")).unwrap();
        let (mut tui, _stub) = sb.turn(PLAN, vec![write_call(&sb, "proj/.git/hooks/x"), say(DONE)]);
        answer(&mut tui, 1, key);
        tui.wait_for(DONE);
        assert_eq!(read(&sb, "proj/.git/hooks/x"), want, "{key:?}");
    }
}

/// `none` 直接拒絕；`auto` 不代替使用者。
#[test]
fn d384_permission_prompts_flag() {
    for (args, settings_value, key, want) in [
        (&["--permission-mode", "plan", "--permission-prompts", "none"][..], json!({}), None, ""),
        (&["--permission-mode", "plan"][..], json!({}), Some(YES), "new"),
        (&["--permission-mode", "plan", "--permission-prompts", "auto"][..], json!({}), Some(NO), ""),
        (&["--permission-mode", "default"][..], json!({"permissions": {"allow": ["Write"]}}), None, "new"),
    ] {
        let sb = Sandbox::new();
        settings(&sb, settings_value);
        let (mut tui, _stub) = sb.turn(args, vec![write_call(&sb, "proj/a.txt"), say(DONE)]);
        if let Some(key) = key {
            answer(&mut tui, 1, key);
        }
        tui.wait_for(DONE);
        assert_eq!(asked(&tui), usize::from(key.is_some()), "{args:?}");
        assert_eq!(read(&sb, "proj/a.txt"), want, "{args:?}");
    }
}

/// `auto` 啟動後 `/plan`：受保護路徑詢問使用者，不送分類器；對照：不下 `/plan` 有分類器。
#[test]
fn d384_protected_write_after_slash_plan_skips_the_classifier() {
    for plan in [true, false] {
        let sb = Sandbox::new();
        std::fs::create_dir_all(sb.path("proj/.git/hooks")).unwrap();
        let _stub = sb.serve(vec![write_call(&sb, "proj/.git/hooks/x"), say(DONE)]);
        let mut tui = Tui::spawn(sb.ommd(&["--interactive", "--permission-mode", "auto"]));
        tui.wait_for("❯ ");
        if plan {
            tui.send("/plan\r");
            tui.wait_for("Enabled plan mode");
        }
        tui.send("go\r");
        answer(&mut tui, 1, NO);
        tui.wait_for(DONE);
        assert_eq!(read(&sb, "proj/.git/hooks/x"), "");
        assert_eq!(tui.raw().contains("Classifier could not"), !plan, "plan={plan}：{}", tui.raw());
    }
}

/// 遠端 plan（一般與受保護路徑）：不問核准者、不寫入；對照：非 plan 核准後寫入。
#[test]
fn d384_remote_plan_never_asks_the_host() {
    for rel in ["one", ".git/hooks/x"] {
        let write = call("write", json!({"path": rel, "content": "x"}));
        for plan in [true, false] {
            let args: &[&str] = if plan { PLAN } else { &[] };
            let mut server = Server::start(&json!({}), args);
            std::fs::create_dir_all(server.place.file(".git/hooks")).unwrap();
            let mut remote = server.connect_allowed(1);
            let reply = if plan {
                remote.ask(&write)
            } else {
                remote.send(&write);
                server.wait_request(1);
                server.type_line("y 1");
                remote.reply()
            };
            assert_eq!(server.pty.text().contains("Request 1"), !plan, "{rel} plan={plan}：{reply}");
            assert_eq!(server.place.file(rel).exists(), !plan, "{rel} plan={plan}：{reply}");
        }
    }
}

/// PTY 內的 `-p`：一般檔案交給核准工具（D-444）；受保護路徑仍不寫入、不詢問核准工具；
/// 拿掉 plan 模式後詢問一次並寫入。
#[test]
fn d384_print_mode_refuses_even_with_an_approving_prompt_tool() {
    let prompt_tool: &[&str] = &["--permission-prompt-tool", "mcp__srv__send"];
    for rel in ["proj/a.txt", "proj/.git/hooks/x"] {
        for plan in [true, false] {
            let sb = Sandbox::new();
            std::fs::create_dir_all(sb.path("proj/.git/hooks")).unwrap();
            approve_all(&sb);
            let mode: &[&str] = if plan { PLAN } else { &["--permission-mode", "default"] };
            let stub = sb.serve(vec![write_call(&sb, rel), say(DONE)]);
            let tui = Tui::spawn(sb.ommd(&[&["-p", "go"], mode, prompt_tool].concat()));
            tui.wait_for(DONE);
            stub.request(2);
            let want_mcp = if plan && rel == "proj/a.txt" { 1 } else { usize::from(!plan) };
            let want_written = if plan { rel != "proj/.git/hooks/x" } else { true };
            assert_eq!(sb.mcp_calls().len(), want_mcp, "{rel} plan={plan}");
            assert_eq!(read(&sb, rel), if want_written { "new" } else { "" }, "{rel} plan={plan}");
        }
    }
}

/// 讓 MCP 工具 `send` 一律回 allow。
fn approve_all(sb: &Sandbox) {
    let path: PathBuf = sb.path("mcp.json");
    let mut config: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    config["mcpServers"]["srv"]["env"]["STUB_REPLY"] = json!(r#"{"behavior":"allow"}"#);
    std::fs::write(path, config.to_string()).unwrap();
}

/// PTY 內的 `-p`：allow 規則與 PreToolUse `allow` 也不寫入。
#[test]
fn d384_print_mode_refuses_allow_rules_and_hook_allow() {
    let hook = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow", "permissionDecisionReason": "ok"}});
    let hook = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": format!("echo '{hook}'")}]}]}});
    for value in [json!({"permissions": {"allow": ["Write"]}}), hook] {
        for plan in [true, false] {
            let sb = Sandbox::new();
            settings(&sb, value.clone());
            let mode: &[&str] = if plan { PLAN } else { &["--permission-mode", "default"] };
            let stub = sb.serve(vec![write_call(&sb, "proj/a.txt"), say(DONE)]);
            let tui = Tui::spawn(sb.ommd(&[&["-p", "go"], mode].concat()));
            tui.wait_for(DONE);
            stub.request(2);
            assert_eq!(read(&sb, "proj/a.txt"), if plan { "" } else { "new" }, "{value} plan={plan}");
        }
    }
}

/// 互動 session 的 PreToolUse `allow` 也要詢問。
#[test]
fn d384_hook_allow_still_asks() {
    let sb = Sandbox::new();
    let hook = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow", "permissionDecisionReason": "ok"}});
    settings(&sb, json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": format!("echo '{hook}'")}]}]}}));
    let (mut tui, _stub) = sb.turn(PLAN, vec![write_call(&sb, "proj/a.txt"), say(DONE)]);
    answer(&mut tui, 1, NO);
    tui.wait_for(DONE);
    assert!(!sb.path("proj/a.txt").exists());
}
