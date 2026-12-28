//! SA-348（REQ-311 批次 1a）：外掛 hook 的載入驗收。hook 只解析與保存，不執行（L6）。
//! 技能是否載入只能由外部觀察：本檔以載入警告（「skill … is already loaded」、「skipped plugin skill」）與結束碼判斷。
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
use std::path::Path;

const SECRET: &str = "SA348-SECRET-COMMAND";

/// 建立外掛目錄（`env` 下的 `name`）：`skills` 各一個技能，`hooks_json` 寫入 hooks/hooks.json，`manifest` 為 plugin.json 內容。
fn plugin(env: &Env, name: &str, skills: &[&str], hooks_json: Option<&str>, mut manifest: Value) -> String {
    let root = env.path(name);
    for skill in skills {
        let dir = root.join("skills").join(skill);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("SKILL.md"), format!("---\nname: {skill}\ndescription: d\n---\nbody\n")).unwrap();
    }
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    manifest["name"] = json!(name);
    std::fs::write(root.join(".claude-plugin/plugin.json"), manifest.to_string()).unwrap();
    if let Some(text) = hooks_json {
        std::fs::create_dir_all(root.join("hooks")).unwrap();
        std::fs::write(root.join("hooks/hooks.json"), text).unwrap();
    }
    root.to_str().unwrap().to_string()
}

/// `event` 下一個 command hook。
fn hooks_file(event: &str, command: &str) -> String {
    json!({"hooks": {event: [{"hooks": [{"type": "command", "command": command}]}]}}).to_string()
}

fn run_dir(env: &Env, dir: &str) -> Out {
    print(env, &[], &["--plugin-dir", dir])
}

/// 與 D-201 相同的外掛 hook 數量警告（完整一行）。
fn d201_warning(name: &str, n: usize) -> String {
    format!("Warning: plugin \"{name}\": ommd does not run plugin hooks; its hooks will not run ({n} hook(s)).")
}

/// L1：只有 `hooks/hooks.json`、沒有技能的外掛，`--plugin-dir` 與 `plugin install` 都成功。
#[test]
fn hooks_only_plugin_loads_with_plugin_dir_and_install() {
    let env = Env::new();
    let dir = plugin(&env, "sa348-hooks-only", &[], Some(&hooks_file("Stop", "true")), json!({}));
    let got = run_dir(&env, &dir);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(!got.stderr.contains("no plugins found"), "{}", got.stderr);
    assert!(got.stderr.contains(&d201_warning("sa348-hooks-only", 1)), "{}", got.stderr);

    let out = env
        .command()
        .env("OMMD_TRUST_WORKSPACE", "1")
        .args(["plugin", "install", &dir])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert!(!stderr.contains("載入失敗"), "{stderr}");
}

/// L2：裁決 4 每一列各一例，檢查結束碼與警告。
#[test]
fn each_failure_row_matches_the_spec_table() {
    let env = Env::new();
    std::fs::write(env.path("escape.json"), hooks_file("Stop", "true")).unwrap();
    // (外掛名稱後綴, hooks/hooks.json, manifest 的 hooks, 結束碼, 警告片段)
    let rows: Vec<(&str, Option<String>, Value, i32, &str)> = vec![
        ("broken-json", Some("{".into()), json!({}), 0, "JSON 語法錯誤"),
        ("unknown-event", Some(hooks_file("NoSuchEvent", "true")), json!({}), 0, "不是 Claude Code 的事件名稱"),
        (
            "stop-bad-type",
            Some(json!({"hooks": {"Stop": [{"hooks": [{"type": "bogus"}]}]}}).to_string()),
            json!({}),
            0,
            "Unknown hook type",
        ),
        (
            "pretooluse-bad-type",
            Some(json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "bogus"}]}]}}).to_string()),
            json!({}),
            1,
            "整個外掛不載入",
        ),
        ("pretooluse-outside-hooks", Some(json!({"PreToolUse": []}).to_string()), json!({}), 1, "整個外掛不載入"),
        ("manifest-no-dot-slash", None, json!({"hooks": "hooks/x.json"}), 1, "必須以 ./ 開頭"),
        ("manifest-missing", None, json!({"hooks": "./nope.json"}), 0, "路徑不存在"),
        ("manifest-outside", None, json!({"hooks": "./../escape.json"}), 0, "外掛目錄外"),
        ("hooks-type-error", None, json!({"hooks": 1}), 1, "整個外掛不載入"),
    ];
    for (suffix, hooks_json, manifest, code, fragment) in rows {
        let name = format!("sa348-row-{suffix}");
        let dir = plugin(&env, &name, &[], hooks_json.as_deref(), manifest);
        let got = run_dir(&env, &dir);
        assert_eq!(got.code, Some(code), "{suffix}: {}", got.stderr);
        assert!(got.stderr.contains(fragment), "{suffix}: {}", got.stderr);
        if code == 0 {
            assert!(got.stderr.contains("它的 hook 沒有執行"), "{suffix}: {}", got.stderr);
        }
    }
}

/// L2 補充：`hooks/hooks.json` 指向外部的符號連結照常載入。
#[test]
fn symlinked_hooks_file_outside_the_plugin_loads() {
    let env = Env::new();
    let target = env.path("linked.json");
    std::fs::write(&target, hooks_file("Stop", "true")).unwrap();
    let dir = plugin(&env, "sa348-link", &[], None, json!({}));
    std::fs::create_dir_all(Path::new(&dir).join("hooks")).unwrap();
    std::os::unix::fs::symlink(&target, Path::new(&dir).join("hooks/hooks.json")).unwrap();
    let got = run_dir(&env, &dir);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(got.stderr.contains(&d201_warning("sa348-link", 1)), "{}", got.stderr);
}

/// L2 補充：安裝遇到整個外掛不載入的錯誤即失敗，不寫入登錄檔。
#[test]
fn install_refuses_a_plugin_that_cannot_load() {
    let env = Env::new();
    let block = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "bogus"}]}]}}).to_string();
    let dir = plugin(&env, "sa348-install-bad", &[], Some(&block), json!({}));
    let out = env
        .command()
        .env("OMMD_TRUST_WORKSPACE", "1")
        .args(["plugin", "install", &dir])
        .output()
        .unwrap();
    assert!(!out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!env.path("home/.ommd/plugins/registry.json").exists(), "登錄檔不可寫入");
}

/// L3：警告不含 hook 內容（command、args 的值）。
#[test]
fn warnings_never_echo_hook_content() {
    let env = Env::new();
    let bad_args = json!({"hooks": {"Stop": [{"hooks": [{"command": SECRET, "args": "x"}]}]}}).to_string();
    let skipped = plugin(&env, "sa348-secret-skip", &[], Some(&bad_args), json!({}));
    let got = run_dir(&env, &skipped);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(got.stderr.contains("它的 hook 沒有執行"), "{}", got.stderr);
    assert!(!got.stderr.contains(SECRET), "{}", got.stderr);

    let fatal = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "bogus", "command": SECRET}]}]}}).to_string();
    let dir = plugin(&env, "sa348-secret-fatal", &[], Some(&fatal), json!({}));
    let got = run_dir(&env, &dir);
    assert_eq!(got.code, Some(1), "{}", got.stderr);
    assert!(!got.stderr.contains(SECRET), "{}", got.stderr);
}

/// L4：已安裝的外掛與 `--plugin-dir` 的外掛有同名技能 → 只略過已安裝的那個技能，警告一次。
#[test]
fn same_named_skill_is_skipped_once_and_the_explicit_plugin_wins() {
    let env = Env::new();
    let explicit = plugin(&env, "sa348-explicit", &["dup"], None, json!({}));
    let installed = plugin(&env, "sa348-installed", &["dup", "other"], None, json!({}));
    std::fs::create_dir_all(env.path("home/.ommd/plugins")).unwrap();
    let entry = json!({"name": "sa348-installed", "version": "", "enabled": true, "source": "default", "installed_at": "0", "path": installed});
    env.put("home/.ommd/plugins/registry.json", &json!({"plugins": [entry]}));

    let got = print(&env, &[], &["--plugin-dir", &explicit]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    let warned: Vec<&str> = got.stderr.lines().filter(|l| l.contains("skill 'dup' is already loaded")).collect();
    assert_eq!(warned.len(), 1, "{}", got.stderr);
    assert!(warned[0].contains("sa348-installed"), "{}", warned[0]);
}

/// L6：外掛的 `PreToolUse` hook 沒有被執行（它會建立標記檔），且 D-201 警告只出現一次。
#[test]
fn plugin_pretooluse_hook_never_runs_and_warns_once() {
    let env = Env::new();
    let flag = env.path("hook-ran");
    let block = hooks_file("PreToolUse", &format!("touch {}; exit 2", flag.display()));
    let dir = plugin(&env, "sa348-guard", &[], Some(&block), json!({}));
    let got = run_dir(&env, &dir);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert!(got.ran, "Bash 應照常執行（外掛 hook 未執行）：{}", got.stderr);
    assert!(!flag.exists(), "外掛的 PreToolUse 不可執行");
    let count = got.stderr.lines().filter(|l| l.contains("ommd does not run plugin hooks")).count();
    assert_eq!(count, 1, "{}", got.stderr);
    assert!(got.stderr.contains(&d201_warning("sa348-guard", 1)), "{}", got.stderr);
}
