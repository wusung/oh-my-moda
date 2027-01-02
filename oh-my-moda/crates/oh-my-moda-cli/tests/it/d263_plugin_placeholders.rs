//! D-263（REQ-331 FR-331-01、02、20；AC-331-01、14）：沒有實際功能的外掛子命令不得回報成功。
//! D-264（REQ-063 FR-063-06；AC-063-15）在 `validate` 子模組。
#![cfg(target_os = "linux")]

#[path = "d263_plugin_placeholders/harness.rs"]
mod harness;
#[path = "d263_plugin_placeholders/update.rs"]
mod update;
#[path = "d263_plugin_placeholders/update_version.rs"]
mod update_version;
#[path = "d263_plugin_placeholders/validate.rs"]
mod validate;

use harness::{Run, Sandbox};
use serde_json::json;

/// 不宣稱有其他結果，也不提假的步驟。
fn assert_honest(run: &Run, case: &str) {
    let text = run.all();
    for banned in ["full implementation", "not found", "找不到", "does not exist", "completed", "Would prompt"] {
        assert!(!text.contains(banned), "{case}：不得出現 {banned:?}\n{text}");
    }
}

/// exit 1、stdout 為空、stderr 說明尚未支援；`alternative` 為是否建議 `plugin validate`。
fn assert_unsupported(run: Run, alternative: bool, case: &str) {
    let run = run.code(1);
    assert_eq!(run.stdout, "", "{case}");
    assert!(run.stderr.contains("尚未支援"), "{case}：{}", run.stderr);
    assert_eq!(run.stderr.contains("ommd plugin validate"), alternative, "{case}：{}", run.stderr);
    assert_honest(&run, case);
}

/// L1：`eval`、`test`。
#[test]
fn eval_and_test_are_unsupported_for_any_target() {
    let s = Sandbox::new();
    let good = s.plugin("good");
    for command in ["eval", "test"] {
        for target in [good.as_str(), "./nope", "https://plugins.invalid/p.zip"] {
            assert_unsupported(s.ommd(&["plugin", command, target]), true, &format!("{command} {target}"));
        }
    }
    let run = s.ommd(&["plugin", "eval", &good, "--target", "t", "--options", "o"]);
    assert_unsupported(run, true, "eval 全部選項");
    assert_unsupported(s.ommd(&["plugin", "test", &good, "--verbose"]), true, "test --verbose");
}

/// L2：`configure`、`restore-set-aside`、`tag`，已安裝與未安裝。
#[test]
fn configure_restore_and_tag_are_unsupported() {
    let s = Sandbox::new();
    s.ommd(&["plugin", "install", &s.plugin("good")]).code(0);
    for plugin in ["good", "nope"] {
        for args in [&["configure"][..], &["restore-set-aside"], &["tag", "--name", "v1"]] {
            let args = [&["plugin"], args, &[plugin]].concat();
            assert_unsupported(s.ommd(&args), false, &format!("{args:?}"));
        }
    }
}

/// L2：`prune` 有沒有外掛、有沒有 `--yes` 都一樣，而且不改任何檔案。
#[test]
fn prune_reports_nothing_to_remove() {
    let s = Sandbox::new();
    let check = |case: &str| {
        for args in [&["plugin", "prune"][..], &["plugin", "prune", "--yes"]] {
            let run = s.ommd(args).code(0);
            assert!(run.stdout.contains("沒有可移除的項目"), "{case} {args:?}：{}", run.all());
            assert_honest(&run, case);
        }
    };
    check("沒有外掛");
    s.ommd(&["plugin", "install", &s.plugin("good")]).code(0);
    let before = (s.registry(), s.read("proj/good/skills/a/SKILL.md"));
    check("已安裝外掛");
    assert_eq!((s.registry(), s.read("proj/good/skills/a/SKILL.md")), before);
}

/// L3：六個命令不啟動 MCP 伺服器，也不套用 `pluginRedirects` 改寫安裝紀錄。
#[test]
fn placeholders_run_before_anything_is_loaded() {
    let s = Sandbox::new();
    s.add_mcp_server();
    // 導向目標要已安裝，`plugin list` 才會改寫安裝紀錄（D-366）。
    let target = s.plugin("managed-good");
    s.set_registry(json!([
        {"name": "good", "version": "", "enabled": true, "source": "default", "installed_at": "1"},
        {"name": "managed-good", "version": "", "enabled": false, "source": "default", "installed_at": "1", "path": target},
    ]));
    s.put("managed.json", json!({"pluginRedirects": {"good": "managed-good"}}));
    let before = s.registry();
    let commands: [&[&str]; 6] = [
        &["eval", "good"],
        &["test", "good"],
        &["configure", "good"],
        &["restore-set-aside", "good"],
        &["tag", "good", "--name", "v1"],
        &["prune", "--yes"],
    ];
    for args in commands {
        s.ommd(&[&["plugin"], args].concat());
        assert!(!s.mcp_ran(), "{args:?} 不得啟動 MCP 伺服器");
        assert_eq!(s.registry(), before, "{args:?} 不得改寫安裝紀錄");
    }
    // 對照：其他子命令仍會啟動與改寫，證明上面的檢查有效。
    s.ommd(&["plugin", "list"]).code(0);
    assert!(s.mcp_ran() && s.registry() != before, "對照組沒有作用");
}

/// 既有的參數檢查在前。
#[test]
fn empty_project_is_still_rejected_first() {
    let s = Sandbox::new();
    for command in [&["eval", "x"][..], &["prune"]] {
        let run = s.ommd(&[&["plugin"], command, &["--project", ""]].concat()).code(2);
        assert!(run.stderr.contains("--project must not be empty"), "{}", run.stderr);
    }
}

#[test]
fn help_marks_unsupported_commands() {
    let help = Sandbox::new().ommd(&["plugin", "--help"]).code(0).stdout;
    for line in help.lines() {
        let command = line.split_whitespace().next().unwrap_or_default();
        let unsupported = ["eval", "test", "configure", "restore-set-aside", "tag"].contains(&command);
        assert_eq!(line.contains("(not supported yet)"), unsupported, "{line}");
    }
    assert_eq!(help.matches("(not supported yet)").count(), 5, "{help}");
}
