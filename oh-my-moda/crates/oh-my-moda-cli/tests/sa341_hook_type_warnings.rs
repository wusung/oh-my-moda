//! SA-341（REQ-305 FR-305-16、17）端到端驗收：載入時警告不支援與不明的 hook 類型。
#![cfg(unix)]

#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;

use harness::Env;
use serde_json::{Value, json};

const BYPASS: &[&str] = &["--permission-mode", "bypassPermissions"];
const BLOCKED: &str = " Matching actions are blocked because onFailure is \"block\".";

fn hooks(event: &str, handlers: Value) -> Value {
    json!({"hooks": {event: [{"matcher": "Bash", "hooks": handlers}]}})
}

fn unsupported(path: &str, event: &str, kind: &str, n: usize) -> String {
    format!("warning: {path}: hooks.{event}: \"{kind}\" hooks are not supported by ommd and will not run ({n} hook(s)).")
}

fn two_prompts() -> Value {
    hooks("PreToolUse", json!([
        {"type": "prompt", "prompt": "SA341-MARK one"},
        {"type": "prompt", "prompt": "SA341-MARK two"}
    ]))
}

fn mcp_tool() -> Value {
    hooks("Stop", json!([{"type": "mcp_tool", "server": "SA341-MARK", "tool": "SA341-MARK"}]))
}

/// AC-305-11：每個設定檔、事件、類型一行；只在 stderr，不含 hook 內容；工具照常執行。
#[test]
fn print_mode_warns_once_per_file_event_and_type() {
    for format in ["text", "json", "stream-json"] {
        let env = Env::new();
        let (user, project) = (env.user(&two_prompts()), env.project(&mcp_tool()));
        let run = env.print(&[BYPASS, &["--output-format", format, "--verbose"]].concat());
        let mut got = run.warnings();
        got.sort();
        let mut want = [unsupported(&user, "PreToolUse", "prompt", 2), unsupported(&project, "Stop", "mcp_tool", 1)];
        want.sort();
        assert_eq!(got, want, "{format}: {}", run.stderr);
        assert!(!run.stdout.contains("not supported by ommd"), "{format}: {}", run.stdout);
        assert!(!run.stderr.contains("SA341-MARK"), "{format}: {}", run.stderr);
        assert!(run.ran, "{format}: {}", run.stderr);
    }
}

/// AC-305-11（互動模式）：畫面顯示同樣內容，多個回合後仍只有一次。
#[test]
fn interactive_mode_shows_each_warning_once() {
    let env = Env::new();
    let (user, project) = (env.user(&two_prompts()), env.project(&mcp_tool()));
    let screen = env.interactive(BYPASS, &[("go", "reply-2"), ("again", "reply-3"), ("more", "reply-4")]);
    for line in [unsupported(&user, "PreToolUse", "prompt", 2), unsupported(&project, "Stop", "mcp_tool", 1)] {
        assert_eq!(screen.matches(&line).count(), 1, "{line}\n{screen}");
    }
    assert_eq!(screen.matches("not supported by ommd").count(), 2, "{screen}");
    assert!(env.path("marker").exists(), "{screen}");
}

/// AC-305-11：`onFailure: "block"` 時說明會擋下，工具也確實不執行。
#[test]
fn block_is_announced_and_enforced() {
    let env = Env::new();
    let mut settings = two_prompts();
    settings["hooks"]["PreToolUse"][0]["hooks"][1]["onFailure"] = json!("block");
    let user = env.user(&settings);
    let run = env.print(BYPASS);
    assert_eq!(run.warnings(), [unsupported(&user, "PreToolUse", "prompt", 2) + BLOCKED]);
    assert!(!run.ran, "{}", run.stderr);
}

/// AC-305-11：同檔的 command hook 與 `permissions.deny` 照常生效。
#[test]
fn same_file_command_hook_and_deny_still_apply() {
    let env = Env::new();
    let touch = format!("touch {}", env.path("hook-ran").display());
    env.user(&hooks("PreToolUse", json!([{"type": "agent", "prompt": "x"}, {"type": "command", "command": touch}])));
    let run = env.print(BYPASS);
    assert_eq!(run.warnings().len(), 1, "{}", run.stderr);
    assert!(run.ran && env.path("hook-ran").exists(), "{}", run.stderr);

    let env = Env::new();
    let mut settings = two_prompts();
    settings["permissions"] = json!({"deny": ["Bash(touch *)"]});
    env.user(&settings);
    let run = env.print(BYPASS);
    assert_eq!(run.warnings().len(), 1, "{}", run.stderr);
    assert!(!run.ran, "deny 要生效：{}", run.stderr);
}

/// 只有 command hook（含省略 `type`）→ 沒有警告，hook 照常執行。
#[test]
fn command_hooks_do_not_warn() {
    for kind in [json!({}), json!({"type": "command"})] {
        let env = Env::new();
        let mut hook = kind;
        hook["command"] = json!(format!("touch {}", env.path("hook-ran").display()));
        env.user(&hooks("PreToolUse", json!([hook])));
        let run = env.print(BYPASS);
        assert!(run.warnings().is_empty(), "{}", run.stderr);
        assert!(run.ran && env.path("hook-ran").exists(), "{}", run.stderr);
    }
}

/// 五個來源各一例，路徑正確；被排除的層沒有警告。
#[test]
fn every_loaded_source_warns_and_excluded_layers_do_not() {
    let env = Env::new();
    let http = |event: &str| hooks(event, json!([{"type": "http", "url": "http://127.0.0.1:9/SA341-MARK"}]));
    let want = |path: &str| unsupported(path, "Stop", "http", 1);
    let user = want(&env.user(&http("Stop")));
    let project = want(&env.project(&http("Stop")));
    let local = want(&env.put("work/.claude/settings.local.json", &http("Stop")));
    let custom_path = env.put("custom.json", &http("Stop"));
    let custom = want(&custom_path);
    let managed_path = env.put("managed.json", &http("Stop"));
    let managed = want(&managed_path);
    let check = |args: &[&str], mut want: Vec<&String>| {
        let mut cmd = env.command();
        cmd.env("OMMD_MANAGED_SETTINGS_FILE", &managed_path);
        let run = env.print_with(cmd, &[BYPASS, &["--settings", &custom_path], args].concat());
        let mut got = run.warnings();
        got.sort();
        want.sort();
        assert_eq!(got, want, "{args:?}: {}", run.stderr);
        assert!(!run.stderr.contains("SA341-MARK"), "{}", run.stderr);
    };
    check(&[], vec![&user, &project, &local, &custom, &managed]);
    check(&["--setting-sources", "project,local"], vec![&project, &local, &custom, &managed]);
    check(&["--setting-sources", "user"], vec![&user, &custom, &managed]);
    check(&["--safe-mode"], vec![&managed]);
}

/// AC-305-12：不明的類型 → hook 不載入、警告附欄位路徑、同檔 `permissions.allow` 不套用、不回顯值。
#[test]
fn unknown_type_drops_hook_and_same_file_allow() {
    let settings = |env: &Env, kind: Value| {
        let touch = format!("touch {}", env.path("hook-ran").display());
        let mut s = hooks("PreToolUse", json!([{"type": kind, "command": touch}]));
        s["permissions"] = json!({"allow": ["Bash"]});
        s
    };
    let env = Env::new();
    env.user(&settings(&env, json!("command")));
    let run = env.print(&[]);
    assert!(run.ran && env.path("hook-ran").exists(), "對照組：allow 與 hook 都有效；{}", run.stderr);

    for kind in [json!("SA341-MARK"), json!(1), json!(null)] {
        let env = Env::new();
        let user = env.user(&settings(&env, kind.clone()));
        let run = env.print(&[]);
        let warnings = run.warnings();
        assert_eq!(warnings.len(), 1, "{kind}: {}", run.stderr);
        for part in [user.as_str(), "hooks.PreToolUse.0.hooks.0.type", "Unknown hook type"] {
            assert!(warnings[0].contains(part), "{kind}: {part}: {}", run.stderr);
        }
        assert!(!run.stderr.contains("SA341-MARK"), "{kind}: {}", run.stderr);
        assert!(!run.ran && !env.path("hook-ran").exists(), "{kind}: {}", run.stderr);
    }
}

/// 不明類型時同檔 `deny` 不得變成放行，即使略過權限。
#[test]
fn unknown_type_never_turns_same_file_deny_into_allow() {
    let env = Env::new();
    let mut settings = hooks("PreToolUse", json!([{"type": "foo"}]));
    settings["permissions"] = json!({"deny": ["Bash(touch *)"]});
    env.user(&settings);
    let run = env.print(BYPASS);
    assert!(!run.ran, "{}", run.stderr);
}

/// 只移除不明類型的 hook：同檔其他 hook 仍執行；非 PreToolUse 時同檔 `permissions` 照常套用。
#[test]
fn unknown_type_leaves_other_hooks_alone() {
    let env = Env::new();
    let touch = format!("touch {}", env.path("hook-ran").display());
    let mut settings = hooks("PreToolUse", json!([{"command": touch}]));
    settings["hooks"]["Stop"] = json!([{"hooks": [{"type": "foo"}]}]);
    settings["permissions"] = json!({"allow": ["Bash"]});
    env.user(&settings);
    let run = env.print(&[]);
    assert_eq!(run.warnings().len(), 1, "{}", run.stderr);
    assert!(run.stderr.contains("hooks.Stop.0.hooks.0.type"), "{}", run.stderr);
    assert!(run.ran && env.path("hook-ran").exists(), "{}", run.stderr);
}
