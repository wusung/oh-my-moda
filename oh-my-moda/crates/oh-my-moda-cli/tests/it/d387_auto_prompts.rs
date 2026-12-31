//! D-387：`--permission-prompts auto` 不得核准關鍵路徑的刪除。
//!
//! **會實際執行 `rm -rf`。** 刪除目標只有本測試暫存目錄內的工作目錄與其子目錄，
//! 每個案例啟動 ommd 前先由 [`Case::new`] 斷言目標與 `HOME` 都在該暫存目錄內。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{text, Reply, Stub};
use crate::d217_support::{Sandbox, Tui};
use serde_json::{json, Value};
use std::process::Stdio;

const APPROVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/d183_approver.py");
const ASK: &str = "Allow this action? [y/n]: ";
const AUTO: [&str; 2] = ["--permission-prompts", "auto"];
const MODES: [&str; 4] = ["default", "acceptEdits", "bypassPermissions", "auto"];

#[derive(Clone, Copy, Debug)]
enum Target {
    /// 工作目錄本身（關鍵路徑）。
    Cwd,
    /// 工作目錄內的子目錄（一般刪除，作為對照）。
    Sub,
}

struct Case {
    sb: Sandbox,
}

impl Case {
    fn new(settings: Value) -> Self {
        let sb = Sandbox::new();
        sb.settings(settings);
        std::fs::create_dir_all(sb.path("proj/sub")).unwrap();
        std::fs::write(sb.path("proj/keep"), "k").unwrap();
        std::fs::write(sb.path("proj/sub/file"), "f").unwrap();
        // 安全檢查：會被刪除的目錄與 HOME 都必須在本測試的暫存目錄內。
        let root = sb.path("");
        assert!(root.starts_with(std::env::temp_dir().canonicalize().unwrap()), "{}", root.display());
        for dir in ["proj", "proj/sub", "home"] {
            let real = sb.path(dir).canonicalize().unwrap();
            assert!(real != root && real.starts_with(&root), "{}", real.display());
        }
        Self { sb }
    }

    fn command(&self, target: Target) -> String {
        match target {
            Target::Cwd => format!("rm -rf '{}'", self.sb.path("proj").display()),
            Target::Sub => "rm -rf ./sub".to_string(),
        }
    }

    fn removed(&self, target: Target) -> bool {
        match target {
            Target::Cwd => !self.sb.path("proj/keep").exists(),
            Target::Sub => !self.sb.path("proj/sub/file").exists(),
        }
    }

    /// `ommd <args> -p go`，模型呼叫一次 Bash。
    fn print(&self, args: &[&str], command: &str) -> String {
        let call = json!({"type": "tool_use", "id": "c", "name": "bash", "input": {"command": command}});
        let (stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
        let args: Vec<&str> = args.iter().copied().chain(["-p", "go"]).collect();
        let out = self.sb.command(port, &args).stdin(Stdio::null()).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stub.received() >= 2, "工具呼叫沒有回到模型：{stderr}");
        format!("{}\n{stderr}", stub.request(2)["messages"])
    }
}

/// 同一組參數：刪除 `target` 是否真的執行。
fn removes(settings: Value, args: &[&str], target: Target) -> bool {
    let case = Case::new(settings);
    let command = case.command(target);
    case.print(args, &command);
    case.removed(target)
}

#[test]
fn flag_does_not_approve_removing_the_working_directory() {
    for mode in MODES {
        let args: Vec<&str> = AUTO.iter().copied().chain(["--permission-mode", mode]).collect();
        assert!(!removes(json!({}), &args, Target::Cwd), "{mode}");
        assert!(removes(json!({}), &args, Target::Sub), "{mode} 對照");
    }
}

#[test]
fn setting_does_not_approve_removing_the_working_directory() {
    let settings = json!({"permissions": {"prompts": "auto"}});
    assert!(!removes(settings.clone(), &[], Target::Cwd));
    assert!(removes(settings, &[], Target::Sub), "對照");
}

#[test]
fn prompt_tool_still_decides() {
    for (behavior, runs) in [("allow", true), ("deny", false)] {
        let case = Case::new(json!({}));
        let env = json!({"APPROVER_LOG": case.sb.path("approver.log"), "APPROVER_SET": "{}", "APPROVER_BEHAVIOR": behavior});
        let server = json!({"command": "python3", "args": ["-I", APPROVER], "env": env});
        let config = case.sb.path("mcp.json");
        std::fs::write(&config, json!({"mcpServers": {"ap": server}}).to_string()).unwrap();
        let tool = ["--mcp-config", config.to_str().unwrap(), "--permission-prompt-tool", "mcp__ap__ask"];
        let args: Vec<&str> = AUTO.iter().copied().chain(tool).collect();
        let command = case.command(Target::Cwd);
        let seen = case.print(&args, &command);
        assert!(case.sb.path("approver.log").exists(), "{behavior}：核准工具沒有被詢問：{seen}");
        assert_eq!(case.removed(Target::Cwd), runs, "{behavior}：{seen}");
    }
}

#[test]
fn interactive_mode_asks_the_user() {
    for (answer, runs) in [("n\r", false), ("y\r", true)] {
        let case = Case::new(json!({}));
        let call = json!({"type": "tool_use", "id": "c", "name": "bash", "input": {"command": case.command(Target::Cwd)}});
        let (stub, port) = Stub::start(vec![Reply::Sse(vec![call]), Reply::Sse(vec![text("END")])]);
        let mut tui = Tui::start(&case.sb, port, None, &AUTO);
        tui.send("go\r");
        tui.wait_count(ASK, 1);
        assert!(!case.removed(Target::Cwd), "回答前不得執行");
        tui.send(answer);
        if runs {
            stub.request(2);
        } else {
            // 拒絕會結束回合，不再送出模型請求。
            tui.wait("回合中斷", || tui.screen().contains("Interrupted · by user"));
            assert_eq!(stub.received(), 1);
        }
        assert_eq!(case.removed(Target::Cwd), runs, "{answer:?}");
    }
}

/// Bash 的 `event` hook 印出 `output`。輸出寫成檔案，避免路徑中的引號影響 shell。
fn with_hook(event: &str, output: Value) -> Case {
    let case = Case::new(json!({}));
    let file = case.sb.path("hook.json");
    std::fs::write(&file, output.to_string()).unwrap();
    let command = format!("cat >/dev/null; cat '{}'", file.display());
    case.sb.settings(json!({"hooks": {event: [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]}}));
    case
}

#[test]
fn pre_tool_use_ask_is_not_answered_by_auto() {
    let output = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "ask"}});
    let case = with_hook("PreToolUse", output);
    let command = case.command(Target::Cwd);
    case.print(&AUTO, &command);
    assert!(!case.removed(Target::Cwd));
}

/// `PreToolUse` 與 `PermissionRequest` 的 `updatedInput` 改寫成刪除。
#[test]
fn hook_rewrites_are_not_approved_by_auto() {
    for event in ["PreToolUse", "PermissionRequest"] {
        for (target, runs) in [(Target::Cwd, false), (Target::Sub, true)] {
            let case = with_hook(event, json!({}));
            let input = json!({"command": case.command(target)});
            let output = if event == "PreToolUse" {
                json!({"hookSpecificOutput": {"hookEventName": event, "permissionDecision": "allow", "updatedInput": input}})
            } else {
                json!({"hookSpecificOutput": {"hookEventName": event, "decision": {"behavior": "allow", "updatedInput": input}}})
            };
            std::fs::write(case.sb.path("hook.json"), output.to_string()).unwrap();
            // `touch` 需要核准，兩種事件都會觸發。
            let seen = case.print(&AUTO, "touch before");
            assert_eq!(case.removed(target), runs, "{event} {target:?}: {seen}");
        }
    }
}
