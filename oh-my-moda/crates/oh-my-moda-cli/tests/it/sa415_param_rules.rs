//! SA-415（REQ-401）端到端：`deny`、`ask` 的 `Tool(param:value)` 規則。
//!
//! 「沒有執行」以命令的副作用（檔案不存在）或 MCP server 沒收到呼叫證明，
//! 每一項都附拿掉規則後會執行的對照。
#![cfg(unix)]

use crate::d214_support::Term;
use crate::d217_support::stub::{result, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};

const BACKGROUND: &str = "Bash(run_in_background:true)";
const OPUS: &str = "Agent(model:opus)";
const APPROVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/d183_approver.py");

fn tool(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

fn background(id: &str, marker: &str) -> Value {
    tool(id, "bash", json!({"command": format!("touch {marker}"), "run_in_background": true}))
}

fn foreground(id: &str, command: &str) -> Value {
    tool(id, "bash", json!({"command": command}))
}

/// 讓前一步的背景命令在 `-p` 結束前跑完。
fn settle() -> Value {
    foreground("settle", "sleep 1")
}

fn agent(input: Value) -> Value {
    let mut full = json!({"description": "d", "prompt": "p", "subagent_type": "general-purpose"});
    for (key, value) in input.as_object().unwrap() {
        full[key] = value.clone();
    }
    tool("agent", "Agent", full)
}

fn bypass(deny: &[&str]) -> Value {
    json!({"permissions": {"defaultMode": "bypassPermissions", "deny": deny}})
}

struct Printed {
    stub: Arc<Stub>,
    stderr: String,
}

/// `ommd -p go`，模型依序回覆 `steps`（每則一個區塊），之後回 `END`。
fn print(sb: &Sandbox, args: &[&str], steps: &[Value]) -> Printed {
    let (stub, port) = Stub::start(steps.iter().map(|s| Reply::Json(vec![s.clone()])).collect());
    let args: Vec<&str> = args.iter().copied().chain(["-p", "go"]).collect();
    let out = sb.command(port, &args).stdin(Stdio::null()).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{stderr}");
    Printed { stub, stderr }
}

/// 背景命令是非同步的：等標記檔出現。
fn appears(sb: &Sandbox, marker: &str) -> bool {
    let start = Instant::now();
    while !sb.ran(marker) && start.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(20));
    }
    sb.ran(marker)
}

fn sandbox(settings: Value) -> Sandbox {
    let sb = Sandbox::new();
    sb.settings(settings);
    sb
}

/// AC-401-01：只擋 `model` 為 `opus` 的呼叫；被擋時沒有子代理請求。
#[test]
fn agent_model_rule_blocks_only_that_value() {
    let requests = |deny: &[&str], input: Value| {
        let sb = sandbox(bypass(deny));
        print(&sb, &[], &[agent(input), text("sub done")]).stub.received()
    };
    assert_eq!(requests(&[OPUS], json!({"model": "opus"})), 2, "只有主會話的兩個請求");
    assert_eq!(requests(&[], json!({"model": "opus"})), 3, "對照");
    assert_eq!(requests(&[OPUS], json!({"model": "sonnet"})), 3);
    assert_eq!(requests(&[OPUS], json!({})), 3);
}

/// AC-401-06：`ask` 在 `bypassPermissions` 下仍要詢問，`-p` 沒有回答者即拒絕。
#[test]
fn ask_rule_is_refused_without_an_approver() {
    let requests = |ask: &[&str]| {
        let sb = sandbox(json!({"permissions": {"defaultMode": "bypassPermissions", "ask": ask}}));
        print(&sb, &[], &[agent(json!({"model": "opus"})), text("sub done")]).stub.received()
    };
    assert_eq!((requests(&[OPUS]), requests(&[])), (2, 3));
}

/// AC-401-02（`-p`）：背景呼叫被拒，前景執行成功。
#[test]
fn background_rule_in_print_mode() {
    for (deny, runs) in [(&[BACKGROUND][..], false), (&[][..], true)] {
        let sb = sandbox(bypass(deny));
        print(&sb, &[], &[background("b", "bg"), foreground("f", "touch fg"), settle()]);
        assert!(sb.ran("fg"), "{deny:?}");
        assert_eq!(appears_or_not(&sb, "bg", runs), runs, "{deny:?}");
    }
}

/// 預期執行時等檔案出現；預期不執行時（前面已經 `settle`）直接看。
fn appears_or_not(sb: &Sandbox, marker: &str, runs: bool) -> bool {
    if runs { appears(sb, marker) } else { sb.ran(marker) }
}

/// AC-401-02（互動模式）。
#[test]
fn background_rule_in_interactive_mode() {
    for (deny, runs) in [(&[BACKGROUND][..], false), (&[][..], true)] {
        let sb = sandbox(bypass(deny));
        let steps = [background("b", "bg"), settle(), text("END")];
        let (stub, port) = Stub::start(steps.into_iter().map(|s| Reply::Sse(vec![s])).collect());
        let mut term = Term::start(&sb, port, (120, 40), &[]);
        term.send("go\r");
        stub.request(2); // 兩個工具呼叫都處理完
        assert_eq!(appears_or_not(&sb, "bg", runs), runs, "{deny:?}");
    }
}

/// AC-401-03：主要內容欄位的寫法無效並警告；原本的樣式語法照舊。
#[test]
fn primary_field_rule_warns_and_is_ignored() {
    let run = |rule: &str| {
        let sb = sandbox(bypass(&[rule]));
        let printed = print(&sb, &[], &[foreground("f", "touch x")]);
        (sb.ran("x"), printed.stderr)
    };
    let (ran, stderr) = run("Bash(command:touch *)");
    assert!(ran);
    assert!(stderr.lines().any(|l| l.contains("Bash(command:touch *)")), "{stderr}");
    assert!(!run("Bash(touch *)").0, "對照：樣式寫法會拒絕");
}

/// 沙箱啟用、命令在沙箱內且免詢問（allow 規則、`bypassPermissions`）時，參數規則仍先生效。
#[cfg(target_os = "linux")]
#[test]
fn rule_applies_to_auto_allowed_sandboxed_commands() {
    if !crate::sa354_unsandboxed::bwrap_works() {
        return;
    }
    for mode in ["default", "bypassPermissions"] {
        for (deny, runs) in [(&["Bash(timeout:5000)"][..], false), (&[][..], true)] {
            let sb = sandbox(json!({
                "sandbox": {"enabled": true, "failIfUnavailable": true, "autoAllowBashIfSandboxed": true},
                "permissions": {"defaultMode": mode, "allow": ["Bash"], "deny": deny},
            }));
            print(&sb, &[], &[tool("s", "bash", json!({"command": "touch boxed", "timeout": 5000}))]);
            assert_eq!(sb.ran("boxed"), runs, "{mode} {deny:?}");
        }
    }
}

/// 模型送前景呼叫，hook 把它改寫成背景執行。
fn rewriting_hook(event: &str, output: Value) -> Value {
    let command = format!("cat >/dev/null; echo '{output}'");
    json!({event: [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]})
}

#[test]
fn hook_rewrites_are_checked_again() {
    let input = json!({"command": "touch hooked", "run_in_background": true});
    let outputs = [
        ("PreToolUse", json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow", "updatedInput": input}})),
        ("PermissionRequest", json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "allow", "updatedInput": input}}})),
    ];
    for (event, output) in outputs {
        for (deny, runs) in [(&[BACKGROUND][..], false), (&[][..], true)] {
            let sb = sandbox(json!({"hooks": rewriting_hook(event, output.clone()), "permissions": {"deny": deny}}));
            print(&sb, &[], &[foreground("f", "touch hooked"), settle()]);
            assert_eq!(appears_or_not(&sb, "hooked", runs), runs, "{event} {deny:?}");
        }
    }
}

/// `--permission-prompt-tool` 改寫後不重新檢查參數規則（照 Claude Code）。
#[test]
fn prompt_tool_rewrite_is_not_checked_again() {
    let sb = sandbox(json!({"permissions": {"deny": [BACKGROUND]}}));
    let log = sb.path("approver.log");
    let env = json!({"APPROVER_LOG": log, "APPROVER_SET": json!({"run_in_background": true}).to_string()});
    let server = json!({"command": "python3", "args": ["-I", APPROVER], "env": env});
    let config = sb.path("mcp.json");
    std::fs::write(&config, json!({"mcpServers": {"ap": server}}).to_string()).unwrap();
    let args = ["--mcp-config", config.to_str().unwrap(), "--permission-prompt-tool", "mcp__ap__ask"];
    print(&sb, &args, &[foreground("f", "touch approved"), foreground("s", "sleep 1")]);
    assert!(log.exists(), "核准工具沒有被詢問");
    assert!(appears(&sb, "approved"));
}

fn definition(disallowed: &[&str]) -> String {
    json!({"zt": {"description": "d", "prompt": "p", "disallowedTools": disallowed}}).to_string()
}

/// `disallowedTools` 的參數項：子代理被擋，主會話同樣的呼叫不受影響。
#[test]
fn definition_rule_applies_to_the_subagent_only() {
    for (disallowed, runs) in [(&[BACKGROUND][..], false), (&[][..], true)] {
        let sb = sandbox(bypass(&[]));
        let steps = [
            agent(json!({"subagent_type": "zt"})),
            background("sb", "from-sub"),
            settle(),
            text("sub done"),
            background("mb", "from-main"),
            settle(),
        ];
        print(&sb, &["--agents", &definition(disallowed)], &steps);
        assert!(appears(&sb, "from-main"), "{disallowed:?}");
        assert_eq!(appears_or_not(&sb, "from-sub", runs), runs, "{disallowed:?}");
    }
}

/// `--agent` 主會話與 `--disallowedTools`。
#[test]
fn session_agent_and_flag_rules_apply() {
    let with_rule = definition(&[BACKGROUND]);
    let without = definition(&[]);
    let cases: [(&[&str], bool); 3] = [
        (&["--agents", &with_rule, "--agent", "zt"], false),
        (&["--agents", &without, "--agent", "zt"], true),
        (&["--disallowedTools", BACKGROUND], false),
    ];
    for (args, runs) in cases {
        let sb = sandbox(bypass(&[]));
        print(&sb, args, &[background("b", "bg"), settle()]);
        assert_eq!(appears_or_not(&sb, "bg", runs), runs, "{args:?}");
    }
}

/// `Skill(args:…)`：在載入技能（與其內嵌命令）之前就拒絕。
#[test]
fn skill_argument_rule() {
    for (deny, runs) in [(&["Skill(args:secret)"][..], false), (&[][..], true)] {
        let sb = sandbox(bypass(deny));
        let dir = sb.path("proj/.claude/skills/zs");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SKILL.md"), "---\nname: zs\ndescription: d\n---\n!`touch skilled`\n").unwrap();
        let printed = print(&sb, &[], &[tool("k", "Skill", json!({"skill": "zs", "args": "secret"}))]);
        assert_eq!(sb.ran("skilled"), runs, "{deny:?}: {}", result(&printed.stub.request(1), "k"));
    }
}

/// AC-401-04、05：MCP 參數規則。
#[test]
fn mcp_parameter_rules() {
    let calls = |rule: Option<&str>, repo: Value| {
        let server = crate::sa305_support::stub(json!({"STUB_PAGES": r#"[["plain"]]"#}));
        let deny: Vec<&str> = rule.into_iter().collect();
        let settings = json!({"permissions": {"deny": deny}});
        let extra = ["--permission-mode", "bypassPermissions"];
        let run = crate::sa305_support::run_with(&[("s", server)], &[("mcp__s__plain", json!({"repo": repo}))], &extra, settings);
        (run.received("s", "tools/call").len(), run.stderr)
    };
    let rule = Some("mcp__s__plain(repo:acme-private*)");
    for repo in [json!("ACME-Private-x"), json!(["zz", "acme-private"]), json!({"a": 1})] {
        assert_eq!(calls(rule, repo.clone()).0, 0, "{repo}");
        assert_eq!(calls(None, repo.clone()).0, 1, "對照 {repo}");
    }
    assert_eq!(calls(rule, json!("other")).0, 1);
    let (count, stderr) = calls(Some("mcp__s(repo:x)"), json!("x"));
    assert_eq!(count, 1);
    assert!(stderr.contains("mcp__s(repo:x)"), "{stderr}");
}

/// `ommd doctor` 列出被略過的規則。
#[test]
fn doctor_lists_rules_not_in_effect() {
    let doctor = |deny: &[&str]| {
        let sb = sandbox(json!({"permissions": {"deny": deny}}));
        let out = sb.command(9, &["doctor"]).stdin(Stdio::null()).output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let out = doctor(&["Bash(command:touch *)", "mcp__s(repo:x)"]);
    for part in ["Permission rules not in effect", "Bash(command:touch *)", "mcp__s(repo:x)"] {
        assert!(out.contains(part), "{out}");
    }
    assert!(!doctor(&[BACKGROUND]).contains("Permission rules not in effect"));
}
