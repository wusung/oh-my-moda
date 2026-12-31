//! SA-444（REQ-412）：子行程標記 `CLAUDECODE`／`CLAUDE_CODE_CHILD_SESSION`，移除 `<claude-code-hint />` 行。
//!
//! 執行真正的 ommd（`env_clear`，不會繼承外層的兩個變數），模型是 127.0.0.1 stub。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use crate::sa353_sandbox_git::{available, probe_sandbox};
use serde_json::{json, Value};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;

/// 印出一行合格的提示。標籤名稱拼出來，命令文字本身不含完整標籤。
const HINT: &str = r#"printf '<claude-code-%s v="1" type="plugin" />\n' hint"#;
const TAG: &str = "<claude-code-hint";
const VARS: &str = r#"echo "vars=${CLAUDECODE-unset}/${CLAUDE_CODE_CHILD_SESSION-unset}""#;
const BYPASS: [&str; 2] = ["--permission-mode", "bypassPermissions"];

fn run(sb: &Sandbox, calls: Vec<Value>, args: &[&str], envs: &[(&str, &str)]) -> Arc<Stub> {
    let (stub, port) = Stub::start(calls.into_iter().map(|call| Reply::Json(vec![call])).collect());
    assert!(sb.print(port, &[&["-p", "go"], &BYPASS[..], args].concat(), envs));
    stub
}

fn background(id: &str, command: &str) -> Value {
    json!({"type": "tool_use", "id": id, "name": "bash", "input": {"command": command, "run_in_background": true}})
}

fn hooks(event: &str, command: &str) -> Value {
    json!({"hooks": {event: [{"hooks": [{"type": "command", "command": command}]}]}})
}

fn read(sb: &Sandbox, file: &str) -> String {
    std::fs::read_to_string(sb.path(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
}

/// `dir` 下所有一般檔案的內容。
fn files(dir: &Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            files(&entry.path(), out);
        } else if kind.is_file() {
            out.extend(std::fs::read(entry.path()).map(|b| String::from_utf8_lossy(&b).into_owned()));
        }
    }
}

/// 所有請求與磁碟上的檔案都沒有提示行，且 `kept` 有送到模型或寫入檔案。
fn assert_hint_removed(sb: &Sandbox, stub: &Stub, kept: &str) {
    let mut seen: Vec<String> = (1..=stub.received()).map(|n| stub.request(n).to_string()).collect();
    files(&sb.path(""), &mut seen);
    assert!(seen.iter().any(|text| text.contains(kept)), "沒有看到 {kept}");
    let leaked = seen.iter().find(|text| text.contains(TAG));
    assert!(leaked.is_none(), "提示行沒有移除：{}", leaked.unwrap());
}

#[test]
fn sa444_bash_and_hooks_get_both_variables() {
    let sb = Sandbox::new();
    let mut settings = hooks("PreToolUse", &format!("{VARS} > hook.env"));
    settings["env"] = json!({"CLAUDECODE": "0", "CLAUDE_CODE_CHILD_SESSION": "0"});
    sb.settings(settings);
    let calls = vec![bash("t1", VARS), background("t2", &format!("{VARS} > bg.env")), bash("t3", "sleep 1")];
    let stub = run(&sb, calls, &[], &[]);
    assert!(result(&stub.request(2), "t1").contains("vars=1/1"));
    assert_eq!(read(&sb, "proj/bg.env"), "vars=1/1\n");
    assert_eq!(read(&sb, "proj/hook.env"), "vars=1/1\n");
}

#[test]
fn sa444_sandboxed_bash_gets_both_variables() {
    if !available("sa444_sandboxed_bash_gets_both_variables", probe_sandbox()) {
        return;
    }
    let sb = Sandbox::new();
    sb.settings(json!({"sandbox": {"enabled": true}}));
    // 工作目錄的上一層在沙箱內不可寫：主機上沒有出現 `escaped` 才表示命令在沙箱內執行。
    let stub = run(&sb, vec![bash("t1", &format!("touch ../escaped; {VARS}"))], &[], &[]);
    let got = result(&stub.request(2), "t1");
    assert!(got.contains("vars=1/1"), "{got}");
    assert!(!sb.path("escaped").exists(), "命令沒有在沙箱內執行：{got}");
}

#[test]
fn sa444_skill_inline_command_gets_both_variables() {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("proj/.claude/skills/peek")).unwrap();
    let skill = format!("---\nname: peek\ndescription: d\n---\n!`{VARS}`\n");
    std::fs::write(sb.path("proj/.claude/skills/peek/SKILL.md"), skill).unwrap();
    let (stub, port) = Stub::start(Vec::new());
    assert!(sb.print(port, &["-p", "/peek", "--permission-mode", "bypassPermissions"], &[]));
    assert!(stub.request(1).to_string().contains("vars=1/1"), "{:#}", stub.request(1));
}

#[test]
fn sa444_status_line_gets_both_variables() {
    let sb = Sandbox::new();
    sb.settings(json!({"statusLine": {"type": "command", "command": format!("{VARS} > line.env")}}));
    let (_stub, port) = Stub::start(Vec::new());
    let _tui = Tui::start(&sb, port, BAR, &[]);
    let line = || std::fs::read_to_string(sb.path("proj/line.env")).unwrap_or_default();
    _tui.wait("statusLine 執行", || line().ends_with('\n'));
    assert_eq!(line(), "vars=1/1\n");
}

/// stdio MCP 只有 `CLAUDECODE`；伺服器自己的 `env` 寫了它就以伺服器的設定為準。
#[test]
fn sa444_stdio_mcp_gets_only_claudecode_unless_its_env_sets_it() {
    for (env, want) in [(json!({}), "vars=1/unset\n"), (json!({"CLAUDECODE": "0"}), "vars=0/unset\n")] {
        let sb = Sandbox::new();
        let config = json!({"mcpServers": {"probe": {"command": "sh", "args": ["-c", format!("{VARS} > mcp.env")], "env": env}}});
        std::fs::write(sb.path("mcp.json"), config.to_string()).unwrap();
        let path = sb.path("mcp.json");
        run(&sb, Vec::new(), &["--mcp-config", path.to_str().unwrap()], &[]);
        assert_eq!(read(&sb, "proj/mcp.env"), want);
    }
}

/// 對照：ommd 自己跑的 git 不帶任何一個變數。
#[test]
fn sa444_git_gets_neither_variable() {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("bin")).unwrap();
    let wrapper = format!("#!/bin/sh\n{VARS} >> '{}'\nexit 1\n", sb.path("git.env").display());
    std::fs::write(sb.path("bin/git"), wrapper).unwrap();
    std::fs::set_permissions(sb.path("bin/git"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", sb.path("bin").display(), std::env::var("PATH").unwrap());
    run(&sb, Vec::new(), &[], &[("PATH", &path)]);
    let seen = read(&sb, "git.env");
    assert!(!seen.is_empty() && seen.lines().all(|l| l == "vars=unset/unset"), "{seen}");
}

#[test]
fn sa444_hint_lines_are_removed_from_both_streams() {
    let sb = Sandbox::new();
    let command = format!("{{ echo first; {HINT}; echo second; }} >&2; echo \"mid $({HINT})\"");
    let stub = run(&sb, vec![bash("t1", &command)], &[], &[]);
    let got = result(&stub.request(2), "t1");
    assert!(got.contains(r"first\\nsecond"), "{got}");
    assert!(got.contains("mid <claude-code-hint v="), "行中內嵌要保留：{got}");
    assert_eq!(got.matches(TAG).count(), 1, "{got}");
    assert_eq!(stub.received(), 2, "不詢問、不另送請求");
}

#[test]
fn sa444_hint_lines_are_removed_when_the_command_fails_or_times_out() {
    for (command, envs) in [
        (format!("{HINT}; echo plain-fail; exit 3"), &[][..]),
        (format!("{HINT}; echo plain-fail; sleep 30"), &[("OMMD_BASH_TIMEOUT_SECS", "1")][..]),
    ] {
        let sb = Sandbox::new();
        let stub = run(&sb, vec![bash("t1", &command)], &[], envs);
        assert_hint_removed(&sb, &stub, "plain-fail");
    }
}

#[test]
fn sa444_hint_lines_are_removed_from_background_and_saved_output() {
    let sb = Sandbox::new();
    let calls = vec![background("t1", &format!("{HINT}; echo plain-background")), bash("t2", "sleep 1")];
    let stub = run(&sb, calls, &[], &[]);
    assert_hint_removed(&sb, &stub, "plain-background");
    let sb = Sandbox::new();
    let long = format!("i=0; while [ $i -lt 3000 ]; do {HINT}; echo plain-$i-long; i=$((i+1)); done");
    let stub = run(&sb, vec![bash("t1", &long)], &[], &[]);
    assert_hint_removed(&sb, &stub, "plain-2999-long");
}

#[test]
fn sa444_hint_lines_in_hook_output_never_reach_the_model() {
    let sb = Sandbox::new();
    sb.settings(hooks("UserPromptSubmit", &format!("{HINT}; echo hook-plain")));
    let stub = run(&sb, Vec::new(), &[], &[]);
    assert_hint_removed(&sb, &stub, "hook-plain");
}
