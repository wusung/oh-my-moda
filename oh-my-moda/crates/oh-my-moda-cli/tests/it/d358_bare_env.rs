//! D-358（REQ-021 FR-021-01）：環境變數啟用的裸模式與 `--bare` 效果相同。
//! 每個「沒有載入」都有只差 bare 的對照。
#![cfg(target_os = "linux")]

use crate::d114_support as d114;
use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, Tui, BAR};
use crate::sa381_agent_files::{agent_file, tool_names, write_file};
use crate::sa393_agent_mcp::say;
use serde_json::{json, Value};
use std::process::Stdio;
use std::time::Duration;

const VARS: [&str; 2] = ["OMMD_SIMPLE", "CLAUDE_CODE_SIMPLE"];
const MARK: &str = "D358-INSTRUCTION-MARK";
const SKILL: &str = "D358-SKILL-DESCRIPTION";
const AGENT: &str = "D358-AGENT-DESCRIPTION";

/// 指示檔、代理檔、已安裝外掛的技能，以及使用者層的 hook。
fn fixture() -> Sandbox {
    let sb = Sandbox::new();
    write_file(&sb.path("proj/AGENTS.md"), MARK);
    write_file(&sb.path("proj/.claude/agents/zt.md"), &agent_file("zt", AGENT, ""));
    let plugin = sb.path("demo");
    write_file(&plugin.join(".claude-plugin/plugin.json"), r#"{"name":"demo"}"#);
    write_file(&plugin.join("skills/s/SKILL.md"), &format!("---\nname: d358-skill\ndescription: {SKILL}\n---\nbody\n"));
    let out = sb.command(1, &["plugin", "install", plugin.to_str().unwrap()]).stdin(Stdio::null()).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    sb.settings(user_hooks());
    sb
}

/// hook 把自己看到的環境寫進 `hooked`。
fn user_hooks() -> Value {
    json!({"hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command", "command": "env > hooked"}]}]}})
}

struct Seen {
    tools: Vec<String>,
    loaded: [bool; 3],
    hooked: bool,
}

fn print(sb: &Sandbox, args: &[&str], envs: &[(&str, &str)]) -> Seen {
    let _ = std::fs::remove_file(sb.path("proj/hooked"));
    let (stub, port) = Stub::start(vec![say("ok")]);
    let mut cmd = sb.command(port, &["-p", "go"]);
    cmd.args(args).envs(envs.iter().copied()).stdin(Stdio::null());
    let out = cmd.output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let request = stub.request(1);
    let text = request.to_string();
    Seen { tools: tool_names(&request), loaded: [MARK, SKILL, AGENT].map(|m| text.contains(m)), hooked: sb.ran("hooked") }
}

#[test]
fn environment_variables_behave_like_the_flag() {
    let sb = fixture();
    let normal = print(&sb, &[], &[]);
    assert_eq!((normal.loaded, normal.hooked), ([true; 3], true), "{:?}", normal.tools);
    let flag = print(&sb, &["--bare"], &[]);
    assert_eq!((flag.loaded, flag.hooked), ([false; 3], false), "{:?}", flag.tools);
    assert!(flag.tools.len() < normal.tools.len(), "{:?}", flag.tools);
    for var in VARS {
        let env = print(&sb, &[], &[(var, "1")]);
        assert_eq!((env.tools, env.loaded, env.hooked), (flag.tools.clone(), flag.loaded, false), "{var}");
    }
}

/// AC-021-13：專案與 local 層不能啟用；使用者層、`--settings`、managed 可以。
#[test]
fn only_trusted_settings_layers_enable_bare() {
    for var in VARS {
        let env = json!({"env": {var: "1"}});
        for (layer, file, bare) in [
            ("專案", "proj/.claude/settings.json", false),
            ("local", "proj/.claude/settings.local.json", false),
            ("使用者", "home/.ommd/settings.json", true),
            ("--settings", "extra.json", true),
            ("managed", "managed.json", true),
        ] {
            let sb = fixture();
            let mut value = env.clone();
            if file == "home/.ommd/settings.json" {
                value["hooks"] = user_hooks()["hooks"].clone();
            }
            write_file(&sb.path(file), &value.to_string());
            let extra = sb.path(file).display().to_string();
            let args: &[&str] = if file == "extra.json" { &["--settings", &extra] } else { &[] };
            let seen = print(&sb, args, &[]);
            assert_eq!((seen.loaded, seen.hooked), ([!bare; 3], !bare), "{var} 在{layer}層");
            if !bare {
                let child = std::fs::read_to_string(sb.path("proj/hooked")).unwrap();
                assert!(!child.lines().any(|l| l.starts_with(&format!("{var}="))), "{var} 在{layer}層");
            }
        }
    }
}

/// 壓縮後不載回指示檔。
#[test]
fn compaction_does_not_bring_instruction_files_back() {
    for bare in [true, false] {
        let sb = Sandbox::new();
        write_file(&sb.path("proj/AGENTS.md"), MARK);
        if bare {
            sb.settings(json!({"env": {"OMMD_SIMPLE": "1"}}));
        }
        let (stub, port) = Stub::start(vec![say("FIRST-ANSWER"), say("SUMMARY"), say("end")]);
        let mut tui = Tui::start(&sb, port, BAR, &[]);
        std::thread::sleep(Duration::from_secs(2));
        tui.send("go\r");
        tui.wait_count("FIRST-ANSWER", 1);
        tui.send("/compact\r");
        stub.request(2);
        std::thread::sleep(Duration::from_secs(3));
        tui.send("next\r");
        let after: Value = stub.request(3);
        assert_eq!(after.to_string().contains(MARK), !bare, "bare={bare}：{}", tui.screen());
    }
}

/// 子命令接受 `--bare` 與環境變數。
#[test]
fn the_context_subcommand_honours_bare() {
    let sb = Sandbox::new();
    write_file(&sb.path("proj/AGENTS.md"), MARK);
    // 分類標題固定含「AGENTS.md」，要看明細裡有沒有這個檔的路徑；長路徑會在框線內換行。
    let file = sb.path("proj/AGENTS.md").display().to_string();
    let context = |args: &[&str], envs: &[(&str, &str)]| {
        let out = sb.command(1, args).envs(envs.iter().copied()).stdin(Stdio::null()).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let shown: String = String::from_utf8_lossy(&out.stdout).chars().filter(|c| !c.is_whitespace() && *c != '║').collect();
        shown.contains(&file)
    };
    assert!(context(&["context", "all"], &[]));
    assert!(!context(&["--bare", "context", "all"], &[]));
    assert!(!context(&["context", "all"], &[("OMMD_SIMPLE", "1")]));
}

/// 背景工作階段的紀錄保留 `--bare`。
#[test]
fn background_records_keep_bare() {
    for bare in [true, false] {
        let sb = d114::Sandbox::new();
        sb.trust(&["proj"]);
        if bare {
            sb.write("home/.ommd/settings.json", r#"{"env":{"OMMD_SIMPLE":"1"}}"#);
        }
        sb.background(&["hi"]);
        let record = &sb.records()[0];
        let kept = record["argv"].as_array().unwrap().contains(&json!("--bare"));
        assert_eq!(kept, bare, "{record}");
    }
}
