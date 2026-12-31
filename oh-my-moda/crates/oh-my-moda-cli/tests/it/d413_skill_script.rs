//! D-413（REQ-007「附腳本的技能不直接執行」）：使用者叫用技能只載入內文，腳本要經 Bash 或內嵌命令，
//! 兩者都受權限、沙箱與 managed 限制。模型是本機 stub，以 `run.sh` 建立的標記檔判定。
#![cfg(unix)]

use crate::d217_support::stub::{blocks, Reply, Stub};
use crate::d217_support::{Sandbox, Tui, BAR};
use serde_json::{json, Value};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::process::Stdio;

/// `skills.paths` 中的技能目錄。
const CONFIGURED: &str = "home/more/sc";
const INLINE: &str = "D !`bash ${CLAUDE_SKILL_DIR}/run.sh` D";

fn write(sb: &Sandbox, rel: &str, text: &str) {
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// `dir` 是技能目錄；`run.sh` 可直接執行，建立 `proj/ran`。
fn skill(sb: &Sandbox, dir: &str, body: &str) {
    write(sb, &format!("{dir}/SKILL.md"), &format!("---\ndescription: d\n---\n{body}"));
    let script = format!("{dir}/run.sh");
    write(sb, &script, &format!("#!/bin/sh\ntouch '{}'\n", sb.path("proj/ran").display()));
    std::fs::set_permissions(sb.path(&script), std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// 使用者設定：`skills.paths` 指向 `home/more`，加上 `permissions` 與 `auto_load`。
fn settings(sb: &Sandbox, permissions: Value, auto_load: bool) {
    let skills = json!({"paths": [sb.path("home/more")], "auto_load": auto_load});
    sb.settings(json!({"skills": skills, "permissions": permissions}));
}

fn allow() -> Value {
    json!({"allow": ["Bash"]})
}

struct Ran {
    ran: bool,
    /// 第一個請求中最後一則使用者訊息。
    sent: String,
    stderr: String,
}

fn last_user(request: &Value) -> String {
    let texts = blocks(request).into_iter().filter(|(role, b)| role == "user" && b["type"] == "text");
    texts.last().map(|(_, b)| b["text"].as_str().unwrap_or_default().to_string()).unwrap_or_default()
}

/// `ommd <args> -p`，輸入 `input`；`call` 是模型要求執行的命令。
fn print(sb: &Sandbox, args: &[&str], input: &str, call: Option<&str>) -> Ran {
    let replies = call.map(|command| {
        let input = json!({"command": command});
        Reply::Json(vec![json!({"type": "tool_use", "id": "c", "name": "bash", "input": input})])
    });
    let (stub, port) = Stub::start(replies.into_iter().collect());
    let args: Vec<&str> = args.iter().copied().chain(["-p", input]).collect();
    let mut cmd = sb.command(port, &args);
    let path = format!("{}:{}", sb.path("bin").display(), std::env::var("PATH").unwrap_or_default());
    let out = cmd.env("PATH", path).stdin(Stdio::null()).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let sent = if stub.received() > 0 { last_user(&stub.request(1)) } else { String::new() };
    Ran { ran: sb.ran("ran"), sent, stderr }
}

/// 模型要求以 Bash 執行技能腳本。
fn run_script(sb: &Sandbox, dir: &str) -> String {
    format!("bash {}", sb.path(dir).join("run.sh").display())
}

#[test]
fn a_slash_command_does_not_run_the_script() {
    for (permissions, expected) in [(json!({}), false), (allow(), true)] {
        let sb = Sandbox::new();
        skill(&sb, CONFIGURED, "BODY [$ARGUMENTS]");
        settings(&sb, permissions, true);
        let got = print(&sb, &[], "/sc a b", Some(&run_script(&sb, CONFIGURED)));
        assert_eq!(got.ran, expected, "{}", got.stderr);
        assert!(got.sent.starts_with("Base directory for this skill: "), "{}", got.sent);
        assert!(got.sent.ends_with("BODY [a b]"), "{}", got.sent);
        assert_eq!(got.stderr.matches("run.sh 不再自動執行").count(), 1, "{}", got.stderr);
    }
}

/// `.claude/skills` 的 `run.sh` 本來就不會自動執行，不提示；`skills.paths` 的以前會執行。
#[test]
fn only_scripts_that_used_to_run_are_mentioned() {
    for (dir, body, warned) in [
        ("proj/.claude/skills/sc", "BODY", false),
        (CONFIGURED, "BODY", true),
        (CONFIGURED, "請執行 run.sh", false),
    ] {
        let sb = Sandbox::new();
        skill(&sb, dir, body);
        settings(&sb, json!({}), true);
        let got = print(&sb, &[], "/sc", None);
        assert_eq!(got.stderr.contains("不再自動執行"), warned, "{dir} {body}：{}", got.stderr);
    }
}

/// `script` 明確寫出的，任何來源都提示，建議寫法用實際檔名。
#[test]
fn a_declared_script_is_named_in_the_warning() {
    let sb = Sandbox::new();
    write(&sb, "proj/.claude/skills/sc/SKILL.md", "---\ndescription: d\nscript: x.py\n---\nBODY");
    let got = print(&sb, &[], "/sc", None);
    assert!(got.stderr.contains("${CLAUDE_SKILL_DIR}/x.py"), "{}", got.stderr);
    assert!(!got.stderr.contains("run.sh"), "{}", got.stderr);
}

#[test]
fn a_skill_with_only_a_script_sends_the_header_and_arguments() {
    let sb = Sandbox::new();
    skill(&sb, CONFIGURED, "");
    settings(&sb, json!({}), true);
    let got = print(&sb, &[], "/sc one two", None);
    assert!(!got.ran, "{}", got.stderr);
    assert!(got.sent.contains("Base directory for this skill: ") && got.sent.contains("one two"), "{}", got.sent);
    assert!(got.stderr.contains("sc") && got.stderr.contains("${CLAUDE_SKILL_DIR}/run.sh"), "{}", got.stderr);
}

/// 停用技能功能的模式：直接叫用不執行腳本，內嵌命令即使有 allow 也不執行。
#[test]
fn restricted_modes_run_neither_the_script_nor_inline_commands() {
    for (args, auto_load) in [(vec!["--safe-mode"], true), (vec!["--bare"], true), (vec![], false)] {
        for body in ["BODY", INLINE] {
            let sb = Sandbox::new();
            skill(&sb, CONFIGURED, body);
            settings(&sb, allow(), auto_load);
            let got = print(&sb, &args, "/sc", None);
            assert!(!got.ran, "{args:?} {auto_load} {body}：{}", got.stderr);
            // 對照：模型以 Bash 執行時照權限放行
            assert!(print(&sb, &args, "/sc", Some(&run_script(&sb, CONFIGURED))).ran, "{args:?} {auto_load}");
        }
    }
}

#[test]
fn inline_commands_follow_permissions_sandbox_and_managed_settings() {
    let deny = json!({"allow": ["Bash"], "deny": ["Bash"]});
    let disabled = json!({"disableSkillShellExecution": true});
    let strict = json!({"sandbox": {"enabled": true, "failIfUnavailable": true}});
    for (case, permissions, managed, expected) in [
        ("對照", allow(), json!({}), true),
        ("沒有 allow", json!({}), json!({}), false),
        ("deny Bash", deny, json!({}), false),
        ("managed 停用內嵌命令", allow(), disabled, false),
        ("沙箱不可用", allow(), strict, false),
    ] {
        let sb = Sandbox::new();
        skill(&sb, CONFIGURED, INLINE);
        settings(&sb, permissions, true);
        std::fs::write(sb.path("managed.json"), managed.to_string()).unwrap();
        write(&sb, "bin/bwrap", "#!/bin/sh\necho 'bwrap: No permissions to create new namespace' >&2\nexit 1\n");
        std::fs::set_permissions(sb.path("bin/bwrap"), std::fs::Permissions::from_mode(0o755)).unwrap();
        let got = print(&sb, &[], "/sc", None);
        assert_eq!(got.ran, expected, "{case}：{}", got.stderr);
    }
}

/// 使用說明的遷移寫法：只靠技能的 `allowed-tools` 放行。
#[test]
fn the_documented_replacement_runs_with_allowed_tools() {
    for input in ["/sc", "/sc one two"] {
        let sb = Sandbox::new();
        skill(&sb, CONFIGURED, "");
        let text = "---\ndescription: d\nallowed-tools: Bash(bash ${CLAUDE_SKILL_DIR}/run.sh *)\n---\n!`bash ${CLAUDE_SKILL_DIR}/run.sh $ARGUMENTS`";
        write(&sb, &format!("{CONFIGURED}/SKILL.md"), text);
        settings(&sb, json!({}), true);
        let got = print(&sb, &[], input, None);
        assert!(got.ran, "{input}：{}", got.stderr);
    }
}

#[test]
fn a_plugin_skill_does_not_run_its_script_but_runs_inline_commands() {
    for (body, permissions, expected) in [("BODY", allow(), false), (INLINE, allow(), true), (INLINE, json!({}), false)] {
        let sb = Sandbox::new();
        write(&sb, "plug/.claude-plugin/plugin.json", &json!({"name": "plug"}).to_string());
        skill(&sb, "plug/skills/sc", body);
        sb.settings(json!({"permissions": permissions}));
        let plug = sb.path("plug");
        let got = print(&sb, &["--plugin-dir", plug.to_str().unwrap()], "/sc", None);
        assert_eq!(got.ran, expected, "{body}：{}", got.stderr);
    }
}

#[test]
fn stream_json_input_does_not_run_the_script() {
    let sb = Sandbox::new();
    skill(&sb, CONFIGURED, "BODY");
    settings(&sb, allow(), true);
    let (stub, port) = Stub::start(vec![]);
    let args = ["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"];
    let mut child = sb.command(port, &args).stdin(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
    let line = json!({"type": "user", "message": {"role": "user", "content": "/sc"}});
    writeln!(child.stdin.take().unwrap(), "{line}").unwrap();
    assert!(child.wait().unwrap().success());
    assert!(last_user(&stub.request(1)).ends_with("BODY"));
    assert!(!sb.ran("ran"));
}

#[test]
fn interactive_invocations_do_not_run_the_script() {
    let sb = Sandbox::new();
    skill(&sb, CONFIGURED, "SKILL-BODY");
    settings(&sb, allow(), true);
    let (stub, port) = Stub::start(vec![]);
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.send("/skill sc\r");
    tui.wait_count("SKILL-BODY", 1);
    assert!(!sb.ran("ran"), "/skill 只印出內文");
    tui.send("/sc\r");
    assert!(last_user(&stub.request(1)).ends_with("SKILL-BODY"));
    assert!(!sb.ran("ran"), "/sc");
}

/// `auto_load` 關閉時，以 `/skill load` 明確載入的技能照一般流程執行內嵌命令。
#[test]
fn an_explicitly_loaded_skill_runs_inline_commands() {
    let sb = Sandbox::new();
    skill(&sb, CONFIGURED, INLINE);
    settings(&sb, allow(), false);
    let (stub, port) = Stub::start(vec![]);
    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.send("/skill load sc\r");
    tui.wait_count("loaded successfully", 1);
    tui.send("/sc\r");
    stub.request(1);
    assert!(sb.ran("ran"));
}
