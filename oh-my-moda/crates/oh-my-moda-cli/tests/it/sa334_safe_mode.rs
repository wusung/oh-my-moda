//! SA-334（REQ-051 FR-051-01、02、09；AC-051-01～03、11、14）：safe mode 停用自訂項目，背景重啟後仍有效。
//!
//! 每個「沒有出現」的斷言都有一般模式的對照。MCP 的設定檔各層另見 `d179_broken_settings_mcp`。
#![cfg(unix)]

use crate::d114_support::pty::{Pty, ENTER};
use crate::d114_support::{wait_for, Sandbox};
use serde_json::json;

const USER_MD: &str = "SA334-USER-MD";
const PROJECT_MD: &str = "SA334-PROJECT-MD";
const LOCAL_MD: &str = "SA334-LOCAL-MD";
const NOTICE: &str = "Safe mode: custom configuration is disabled";

/// （命令列旗標, 執行後的標記檔）。
type Case = (&'static [&'static str], &'static [&'static str]);

/// 已信任的 `proj`，只有三層 `AGENTS.md`。
fn with_agents_md() -> Sandbox {
    let sb = Sandbox::new();
    sb.trust(&["proj"]);
    sb.write("home/.claude/AGENTS.md", USER_MD);
    sb.write("proj/AGENTS.md", PROJECT_MD);
    sb.write("proj/AGENTS.local.md", LOCAL_MD);
    sb
}

/// 送給模型的所有請求。
fn sent(sb: &Sandbox) -> String {
    sb.requests().into_iter().filter(|r| r.starts_with("POST ")).collect::<Vec<_>>().join("\n")
}

/// 執行 `ommd -p`，回傳送給模型的請求與 stderr。
#[track_caller]
fn print(sb: &Sandbox, args: &[&str], prompt: &str) -> (String, String) {
    let run = sb.run(&[&["-p", prompt], args].concat());
    assert_eq!(run.code, Some(0), "{args:?}：{}", run.stderr);
    let sent = sent(sb);
    assert!(sent.contains("SA334-PROMPT"), "{args:?}：請求應含提示\n{sent}");
    (sent, run.stderr)
}

/// `markers` 在一般模式都出現，safe mode 都不出現。
#[track_caller]
fn check_markers(make: impl Fn() -> Sandbox, markers: &[&str], prompt: &str) {
    for safe in [false, true] {
        let args = if safe { &["--safe-mode"][..] } else { &[] };
        let (sent, _) = print(&make(), args, prompt);
        for marker in markers {
            assert_eq!(sent.contains(marker), !safe, "safe={safe} {marker}");
        }
    }
}

fn described(name: &str, marker: &str) -> String {
    format!("---\nname: {name}\ndescription: {marker}\n---\nbody\n")
}

// ---- AC-051-01 ----

#[test]
fn ac01_agents_md_of_every_layer_is_not_sent() {
    check_markers(with_agents_md, &[USER_MD, PROJECT_MD, LOCAL_MD], "SA334-PROMPT");
}

#[test]
fn ac01_skills_commands_agents_and_output_styles_are_not_sent() {
    let make = || {
        let sb = Sandbox::new();
        sb.trust(&["proj"]);
        sb.write("home/.claude/skills/us/SKILL.md", &described("us", "SA334-USER-SKILL"));
        sb.write("proj/.claude/skills/ps/SKILL.md", &described("ps", "SA334-PROJECT-SKILL"));
        sb.write("proj/.claude/commands/pc.md", "---\ndescription: SA334-COMMAND\n---\nbody\n");
        sb.write("proj/.claude/agents/pa.md", &described("pa", "SA334-AGENT"));
        sb.write("home/.claude/output-styles/st.md", "---\nname: st\n---\nSA334-STYLE\n");
        sb.write("home/.ommd/settings.json", r#"{"outputStyle": "st"}"#);
        sb
    };
    let markers = ["SA334-USER-SKILL", "SA334-PROJECT-SKILL", "SA334-COMMAND", "SA334-AGENT", "SA334-STYLE"];
    check_markers(make, &markers, "SA334-PROMPT");
}

#[test]
fn ac01_user_and_project_hooks_do_not_run() {
    let cases: [Case; 2] = [(&[], &["project-hook", "user-hook"]), (&["--safe-mode"], &[])];
    for (args, expected) in cases {
        let sb = Sandbox::new();
        sb.trust(&["proj"]);
        sb.write("home/.ommd/settings.json", &sb.commands_json("user"));
        sb.write("proj/.claude/settings.json", &sb.commands_json("project"));
        print(&sb, args, "SA334-PROMPT");
        assert_eq!(sb.marks(), expected, "{args:?}");
    }
}

/// 以 `@` 附上檔案時，檔案照樣附上，子目錄的指示檔不載入。
#[test]
fn ac01_subdirectory_agents_md_is_not_attached() {
    for safe in [false, true] {
        let sb = Sandbox::new();
        sb.trust(&["proj"]);
        sb.write("proj/sub/z.txt", "SA334-FILE");
        sb.write("proj/sub/AGENTS.md", "SA334-SUB-MD");
        let args = if safe { &["--safe-mode"][..] } else { &[] };
        let (sent, _) = print(&sb, args, "SA334-PROMPT @sub/z.txt");
        assert_eq!((sent.contains("SA334-FILE"), sent.contains("SA334-SUB-MD")), (true, !safe), "safe={safe}");
    }
}

/// D10：執行結束後不自動寫入記憶。
#[test]
fn ac01_memory_is_not_captured() {
    for safe in [false, true] {
        let sb = Sandbox::new();
        let args = if safe { &["--safe-mode"][..] } else { &[] };
        print(&sb, args, r#"SA334-PROMPT {"summary": "sa334 decision"}"#);
        assert_eq!(sb.path("mem/sa334-decision.md").exists(), !safe, "safe={safe}");
    }
}

// ---- AC-051-02、03 ----

#[test]
fn ac02_mcp_servers_do_not_start() {
    let cases: [Case; 2] = [(&[], &["flag", "project"]), (&["--safe-mode"], &[])];
    for (args, expected) in cases {
        let sb = Sandbox::new();
        sb.trust(&["proj"]);
        let config = |name: &str| json!({"mcpServers": {name: {"command": "sh", "args": ["-c", sb.touch(name)]}}}).to_string();
        sb.write("proj/.mcp.json", &config("project"));
        sb.write("flag.json", &config("flag"));
        sb.write("home/.ommd/settings.json", r#"{"enableAllProjectMcpServers": true}"#);
        let flag = sb.path("flag.json");
        print(&sb, &[&["--mcp-config", flag.to_str().unwrap()], args].concat(), "SA334-PROMPT");
        assert_eq!(sb.marks(), expected, "{args:?}");
    }
}

#[test]
fn ac03_plugin_dir_and_agents_flags_are_ignored() {
    for safe in [false, true] {
        let sb = Sandbox::new();
        sb.write("plug/ps/SKILL.md", &described("ps", "SA334-PLUGIN-SKILL"));
        let plugin = sb.path("plug");
        let mut args = vec!["--plugin-dir", plugin.to_str().unwrap()];
        if safe {
            args.extend(["--safe-mode", "--agents", "{bad"]);
        }
        let (sent, _) = print(&sb, &args, "SA334-PROMPT");
        assert_eq!(sent.contains("SA334-PLUGIN-SKILL"), !safe, "safe={safe}");
    }
    let bad = Sandbox::new().run(&["-p", "SA334-PROMPT", "--agents", "{bad"]);
    assert_ne!(bad.code, Some(0), "對照：一般模式會驗證 --agents");
}

// ---- AC-051-11 ----

#[test]
fn ac11_environment_variable_values() {
    let cases = [
        (Some("1"), true),
        (Some("true"), true),
        (Some("YES"), true),
        (Some("on"), true),
        (Some("0"), false),
        (Some("false"), false),
        (Some(""), false),
        (Some("2"), false),
        (None, false),
    ];
    for (value, safe) in cases {
        let mut sb = with_agents_md();
        if let Some(value) = value {
            sb.env("CLAUDE_CODE_SAFE_MODE", value);
        }
        let (sent, stderr) = print(&sb, &[], "SA334-PROMPT");
        assert_eq!((sent.contains(PROJECT_MD), stderr.contains(NOTICE)), (!safe, safe), "{value:?}：{stderr}");
    }
}

/// 子程序收到 `CLAUDE_CODE_SAFE_MODE=1`；以 managed hook 觀察（safe mode 仍執行）。
#[test]
fn ac11_child_processes_inherit_safe_mode() {
    let cases: [(&[&str], &str); 2] = [(&[], "[]"), (&["--safe-mode"], "[1]")];
    for (args, expected) in cases {
        let sb = Sandbox::new();
        let out = sb.path("seen");
        let command = format!("printf '[%s]' \"$CLAUDE_CODE_SAFE_MODE\" > '{}'", out.display());
        sb.write("managed.json", &json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": command}]}]}}).to_string());
        print(&sb, args, "SA334-PROMPT");
        assert_eq!(std::fs::read_to_string(&out).unwrap_or_default(), expected, "{args:?}");
    }
}

// ---- AC-051-08：提示與實際行為一致 ----

#[test]
fn notice_lists_agents_md_as_disabled() {
    let (_, stderr) = print(&with_agents_md(), &["--safe-mode"], "SA334-PROMPT");
    let (disabled, kept) = stderr.split_once("Still in effect:").expect("有保留項目");
    for part in ["AGENTS.md", "MCP servers", "custom commands and agents", "automatic memory"] {
        assert!(disabled.contains(part) && !kept.contains(part), "{part}：{stderr}");
    }
}

// ---- AC-051-14 ----

/// 等背景工作階段結束。
#[track_caller]
fn finished(sb: &Sandbox, id: &str) {
    wait_for("背景工作階段結束", || sb.record(id)["exit_code"].is_number());
}

/// 建立、重啟與 `attach` 之後都沒有送出 `AGENTS.md`；`env` 時重啟與 `attach` 的環境沒有這個變數。
#[test]
fn ac14_background_session_stays_in_safe_mode() {
    for (how, safe) in [("none", false), ("flag", true), ("env", true)] {
        let mut sb = with_agents_md();
        if how == "env" {
            sb.env("CLAUDE_CODE_SAFE_MODE", "1");
        }
        let args = if how == "flag" { &["--safe-mode", "SA334-PROMPT"][..] } else { &["SA334-PROMPT"] };
        let id = sb.background(args);
        finished(&sb, &id);
        if how == "env" {
            sb.env("CLAUDE_CODE_SAFE_MODE", "");
        }
        let check = |step: &str, from: usize| {
            let posts: Vec<String> = sb.requests().into_iter().skip(from).filter(|r| r.contains("SA334-PROMPT")).collect();
            assert!(!posts.is_empty(), "{how} {step}：應送出請求");
            assert_eq!(posts.iter().any(|r| r.contains(PROJECT_MD)), !safe, "{how} {step}：{posts:#?}");
        };
        check("start", 0);

        let before = sb.requests().len();
        let run = sb.run(&["respawn", &id]);
        assert_eq!(run.code, Some(0), "{how}：{}{}", run.stdout, run.stderr);
        wait_for("重啟後送出請求", || sb.requests().iter().skip(before).any(|r| r.contains("SA334-PROMPT")));
        finished(&sb, &id);
        check("respawn", before);

        let before = sb.requests().len();
        let mut pty = Pty::start(&sb, &["attach", &id]);
        pty.wait_text("Type /help");
        pty.send(b"SA334-ATTACHED");
        pty.wait_text("SA334-ATTACHED");
        pty.send(ENTER);
        wait_for("attach 後送出請求", || sb.requests().iter().skip(before).any(|r| r.contains("SA334-ATTACHED")));
        check("attach", before);
    }
}
