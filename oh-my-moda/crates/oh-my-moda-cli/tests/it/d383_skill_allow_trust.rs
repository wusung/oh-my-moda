//! D-383（FR-410-03）：專案技能的 `allowed-tools` 只在資料夾本身受信任時放行內嵌命令。
//!
//! 以內嵌命令建立的標記檔為證據。隔離 HOME、127.0.0.1 stub、假金鑰。
#![cfg(unix)]

use crate::d114_support::pty::Pty;
use crate::d114_support::Sandbox;

#[derive(Clone, Copy, PartialEq)]
enum Trust {
    None,
    /// 只有上層資料夾列在清單。
    Parent,
    Exact,
}

const SKILL: &str = "outer/proj/.claude/skills/s/SKILL.md";

/// 工作目錄 `outer/proj`；`file` 是技能或命令檔的位置。內嵌命令建立標記檔 `ran`。
fn sandbox(trust: Trust, file: &str) -> Sandbox {
    let mut sb = Sandbox::new();
    sb.cwd("outer/proj");
    let body = format!("---\nname: s\ndescription: probe\nallowed-tools: Bash(touch *)\n---\nbody !`{}`\n", sb.touch("ran"));
    sb.write(file, &body);
    match trust {
        Trust::None => {}
        Trust::Parent => sb.trust(&["outer"]),
        Trust::Exact => sb.trust(&["outer/proj"]),
    }
    sb
}

/// `-p /s`；回傳（結束碼, 標記檔是否建立, 模型請求數）。啟動時的 `GET`（模型清單）不是模型請求。
fn print(sb: &Sandbox) -> (Option<i32>, bool, usize) {
    let run = sb.run(&["-p", "/s"]);
    let asked = sb.requests().iter().filter(|r| r.starts_with("POST ")).count();
    (run.code, sb.mark("ran").exists(), asked)
}

fn assert_refused(sb: &Sandbox) {
    assert_eq!(print(sb), (Some(1), false, 0));
}

fn assert_ran(sb: &Sandbox) {
    let (code, ran, _) = print(sb);
    assert_eq!((code, ran), (Some(0), true));
}

#[test]
fn d383_project_skill_needs_the_folder_itself_to_be_trusted() {
    assert_refused(&sandbox(Trust::None, SKILL));
    assert_refused(&sandbox(Trust::Parent, SKILL));
    assert_ran(&sandbox(Trust::Exact, SKILL));
}

#[test]
fn d383_project_command_file_is_treated_the_same() {
    let command = "outer/proj/.claude/commands/s.md";
    assert_refused(&sandbox(Trust::None, command));
    assert_ran(&sandbox(Trust::Exact, command));
}

#[test]
fn d383_user_skill_is_not_affected() {
    assert_ran(&sandbox(Trust::None, "home/.claude/skills/s/SKILL.md"));
}

#[test]
fn d383_user_allow_rule_still_permits_the_command() {
    let sb = sandbox(Trust::None, SKILL);
    sb.write("home/.ommd/settings.json", r#"{"permissions":{"allow":["Bash(touch *)"]}}"#);
    assert_ran(&sb);
}

#[test]
fn d383_interactive_parent_trust_does_not_permit() {
    for (trust, ran) in [(Trust::Parent, false), (Trust::Exact, true)] {
        let sb = sandbox(trust, SKILL);
        let mut pty = Pty::start(&sb, &["/s"]);
        pty.wait_until("判定結果", |text| sb.mark("ran").exists() || text.contains("permission check failed"));
        assert_eq!(sb.mark("ran").exists(), ran, "{}", pty.text());
    }
}
