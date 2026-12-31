//! SA-050 / REQ-050 第 2 批：`--restricted` 不讀使用者、專案、local 設定（FR-050-06、AC-050-07）。
//!
//! 以檔案是否產生為準；每項「沒有載入」都有只差 `--restricted` 的對照。隔離 HOME、127.0.0.1 stub。
#![cfg(unix)]

use crate::d182_support::*;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;

/// 各來源的 hook 標記檔名。
const SOURCES: [&str; 5] = ["user", "project", "local", "flag", "plugin"];

/// 工具執行前建立 `ran-<name>`。
fn hook(env: &Env, name: &str) -> Value {
    let marker = env.at_work(&format!("ran-{name}"));
    let command = format!("touch '{}'", marker.display());
    json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": command}]}]}})
}

fn put_dir(env: &Env, name: &str, text: &str) {
    std::fs::create_dir_all(env.at_work(name).parent().unwrap()).unwrap();
    env.put(name, text);
}

fn put_plugin(env: &Env, hooks: &Value) -> String {
    put_dir(env, "plugin/.claude-plugin/plugin.json", r#"{"name":"sa050"}"#);
    put_dir(env, "plugin/hooks/hooks.json", &hooks.to_string());
    env.at_work("plugin").display().to_string()
}

/// 五個來源各放一個 hook，讓模型讀一個檔；回傳執行過的來源。
fn hooks_ran(args: &[&str]) -> BTreeSet<&'static str> {
    let env = Env::new();
    env.put("note.txt", "x");
    put_dir(&env, ".claude/settings.json", &hook(&env, "project").to_string());
    put_dir(&env, ".claude/settings.local.json", &hook(&env, "local").to_string());
    env.put("extra.json", &hook(&env, "flag").to_string());
    let plugin = put_plugin(&env, &hook(&env, "plugin"));
    let extra = env.at_work("extra.json").display().to_string();
    let mut full = vec!["--settings", extra.as_str(), "--plugin-dir", plugin.as_str()];
    full.extend_from_slice(args);
    let read = call("read", json!({"path": env.at_work("note.txt").display().to_string()}));
    let run = env.print(&full, hook(&env, "user"), vec![vec![read]]);
    assert!(!run.result(0).1, "read 應成功：{}", run.result(0).0);
    SOURCES.into_iter().filter(|name| env.at_work(&format!("ran-{name}")).exists()).collect()
}

#[test]
fn ac050_07_only_flag_and_plugin_hooks_run() {
    let flagged = BTreeSet::from(["flag", "plugin"]);
    assert_eq!(hooks_ran(&["--restricted"]), flagged);
    assert_eq!(hooks_ran(&["--restricted", "--setting-sources", "user,project"]), flagged);
    assert_eq!(hooks_ran(&[]), BTreeSet::from(SOURCES), "對照：不加旗標時五個來源都執行");
}

#[test]
fn ac050_07_user_allow_rule_does_not_apply() {
    for (args, written) in [(&["--restricted"][..], false), (&[][..], true)] {
        let env = Env::new();
        let target = env.at_work("out.txt");
        let write = call("write", json!({"path": target.display().to_string(), "content": "x"}));
        let run = env.print(args, json!({"permissions": {"allow": ["Write"]}}), vec![vec![write]]);
        assert_eq!(target.exists(), written, "{args:?}: {}", run.result(0).0);
    }
}

#[test]
fn sa050_user_settings_env_does_not_apply() {
    for (args, expected) in [(&["--restricted"][..], ""), (&[][..], "from-user")] {
        let env = Env::new();
        env.put("note.txt", "x");
        let seen = env.at_work("seen");
        let command = format!("printf %s \"$SA050_MARK\" > '{}'", seen.display());
        let plugin = put_plugin(&env, &json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "command", "command": command}]}]}}));
        let full: Vec<&str> = ["--plugin-dir", plugin.as_str()].into_iter().chain(args.iter().copied()).collect();
        let read = call("read", json!({"path": env.at_work("note.txt").display().to_string()}));
        let run = env.print(&full, json!({"env": {"SA050_MARK": "from-user"}}), vec![vec![read]]);
        assert_eq!(env.get("seen").as_deref(), Some(expected), "{args:?}: {}", run.stderr);
    }
}

/// bwrap 可用才回 true；否則印出 SKIPPED（未驗證）。設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#[cfg(target_os = "linux")]
fn bwrap_available() -> bool {
    use std::io::Write;
    let probe = ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    if std::process::Command::new("bwrap").args(probe).output().is_ok_and(|o| o.status.success()) {
        return true;
    }
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "bwrap 無法使用");
    let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）sa050 沙箱：bwrap 無法使用");
    false
}

/// 受限模式不讀專案設定檔，但沙箱仍禁止寫入它們（保護用途不可過濾）。
#[cfg(target_os = "linux")]
#[test]
fn sa050_restricted_sandbox_still_protects_settings_files() {
    if !bwrap_available() {
        return;
    }
    let env = Env::new();
    put_dir(&env, ".claude/settings.json", "{}");
    env.put("extra.json", &json!({"sandbox": {"enabled": true}, "permissions": {"allow": ["Bash"]}}).to_string());
    let extra = env.at_work("extra.json").display().to_string();
    // 寫在腳本裡：命令直接寫設定檔會先被權限層擋下，驗不到沙箱。
    env.put("w.sh", "echo ran > ok.txt\necho changed > .claude/settings.json\n");
    let command = "bash w.sh";
    let args = ["--restricted", "--tools", "bash", "--settings", extra.as_str()];
    let run = env.print(&args, json!({}), vec![vec![call("bash", json!({"command": command}))]]);
    assert!(Path::new(&env.at_work("ok.txt")).exists(), "assertion 命令沒有執行：{}", run.result(0).0.replace('\n', " "));
    assert_eq!(env.get(".claude/settings.json").as_deref(), Some("{}"), "{}", run.result(0).0);
}
