//! SA-127（REQ-118）端到端驗收：無法載入的 hook 在啟動時警告，不影響其他 hook。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[allow(dead_code)]
#[path = "d201_hook_events/run.rs"]
mod run;

use harness::Env;
use run::{Out, print};
use serde_json::{Value, json};

/// `command` 是數字的 hook。
fn broken() -> Value {
    json!({"type": "command", "command": 5})
}

/// 建立 `mark` 檔的正常 hook。
fn touch(env: &Env, mark: &str) -> Value {
    json!({"type": "command", "command": format!("touch {}", env.path(mark).display())})
}

/// 以 `settings` 作為 managed 設定執行 `-p`；回傳設定檔路徑與結果。
fn managed(env: &Env, settings: &Value) -> (String, Out) {
    let path = env.put("managed.json", settings);
    let out = print(env, &[("OMMD_MANAGED_SETTINGS_FILE", &path)], &[]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    (path, out)
}

/// stderr 中含 `needle` 的唯一一行。
fn only_line<'a>(out: &'a Out, needle: &str) -> &'a str {
    let lines: Vec<&str> = out.stderr.lines().filter(|l| l.contains(needle)).collect();
    assert_eq!(lines.len(), 1, "{needle} 應恰有一行：{}", out.stderr);
    lines[0]
}

#[test]
fn a_broken_managed_hook_does_not_stop_the_others() {
    let env = Env::new();
    let hooks = json!([{"hooks": [touch(&env, "hook-ran"), broken()]}]);
    let (path, out) = managed(&env, &json!({"hooks": {"UserPromptSubmit": hooks}}));
    assert!(env.path("hook-ran").exists(), "同群組的正常 hook 要執行：{}", out.stderr);
    let line = only_line(&out, "managed settings");
    assert!(line.contains(&path), "{line}");
    assert!(line.contains("hooks.UserPromptSubmit.0.hooks.1.command：必須是字串"), "{line}");
}

#[test]
fn each_kind_of_error_is_reported_with_its_place() {
    let env = Env::new();
    let path = env.user(&json!({"hooks": {
        "PreToolUse": [{"hooks": [{"type": "command"}]}],
        "UserPromptSubmit": "TEXT-127",
        "PostToolUse": [5],
        "Stop": [{"hooks": [touch(&env, "hook-ran")]}],
    }}));
    let out = print(&env, &[], &[]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    assert!(env.path("hook-ran").exists(), "其他事件的 hook 要執行：{}", out.stderr);
    for want in [
        "hooks.PreToolUse.0.hooks.0.command：缺少這個欄位",
        "hooks.UserPromptSubmit：必須是陣列",
        "hooks.PostToolUse.0：必須是物件",
    ] {
        let line = only_line(&out, want);
        assert!(line.contains(&path), "{line}");
    }
    assert!(!out.stderr.contains("TEXT-127"), "不回顯設定值：{}", out.stderr);
}

/// 只檢查啟動時的警告行：hook 執行失敗時的訊息由 shell 產生，會含命令。
#[test]
fn a_missing_program_is_reported_at_startup() {
    let stop = |command: &str| json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": command}]}]}});
    let env = Env::new();
    let (path, out) = managed(&env, &stop("/no/such/SENTINEL-127 ARG-127"));
    let line = only_line(&out, "找不到執行檔");
    assert!(line.contains(&format!("{path}：hooks.Stop.0.hooks.0.command：")), "{line}");
    assert!(!line.contains("SENTINEL-127") && !line.contains("ARG-127"), "{line}");

    // 對照：執行檔存在時不警告。
    let (_, out) = managed(&Env::new(), &stop("/bin/sh -c true"));
    assert!(!out.stderr.contains("hooks.Stop.0.hooks.0.command"), "{}", out.stderr);
}

#[test]
fn the_user_layer_is_not_called_managed() {
    let env = Env::new();
    let path = env.user(&json!({"hooks": {"Stop": [{"hooks": [broken()]}]}}));
    let out = print(&env, &[], &[]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    let line = only_line(&out, "hooks.Stop.0.hooks.0.command：必須是字串");
    assert!(line.contains(&path), "{line}");
    assert!(!out.stderr.contains("managed settings"), "{}", out.stderr);
}

/// 專案層與 local 層的警告印完整路徑，包含 `timeout` 型別錯誤。
#[test]
fn project_and_local_warnings_show_the_full_path() {
    let env = Env::new();
    let hooks = |event: &str| json!({"hooks": {event: [{"hooks": [broken(), {"type": "command", "command": "true", "timeout": "x"}]}]}});
    let project = env.project(&hooks("Stop"));
    let local = env.put("work/.claude/settings.local.json", &hooks("UserPromptSubmit"));
    let out = print(&env, &[], &[]);
    assert_eq!(out.code, Some(0), "{}", out.stderr);
    for (path, event) in [(project, "Stop"), (local, "UserPromptSubmit")] {
        let line = only_line(&out, &format!("hooks.{event}.0.hooks.0.command：必須是字串"));
        assert!(line.contains(&format!("：{path}：")), "{line}");
        let line = only_line(&out, &format!("hooks.{event}：timeout"));
        assert!(line.contains(&format!("{path}：hooks.{event}：timeout")), "{line}");
    }
}

#[test]
fn the_interactive_mode_shows_it_once() {
    let env = Env::new();
    env.user(&json!({"hooks": {"Stop": [{"hooks": [broken()]}]}}));
    let args = ["--permission-mode", "bypassPermissions"];
    let screen = env.interactive(&args, &[("go", "reply-2"), ("again", "reply-3"), ("more", "reply-4")]);
    let count = screen.matches("hooks.Stop.0.hooks.0.command").count();
    assert_eq!(count, 1, "{screen}");
}

/// `PreToolUse` 的 hook 無法載入時，同檔的 `permissions` 不套用；其他事件不影響。
#[test]
fn a_lost_pre_tool_use_hook_drops_the_permissions_of_that_file() {
    for (event, ran) in [("PreToolUse", false), ("Stop", true)] {
        let env = Env::new();
        let hooks = json!({event: [{"hooks": [broken()]}]});
        let path = env.put("managed.json", &json!({"permissions": {"allow": ["Bash"]}, "hooks": hooks}));
        let mut cmd = env.command();
        cmd.env("OMMD_MANAGED_SETTINGS_FILE", &path).env("OMMD_TRUST_WORKSPACE", "1");
        let out = env.print_with(cmd, &[]);
        assert_eq!(out.ran, ran, "{event}: {}", out.stderr);
        assert_eq!(out.stderr.contains("fail-closed: 是"), !ran, "{event}: {}", out.stderr);
    }
}
