//! SA-348（REQ-311 批次 1b，裁決 10、11）：升級告知與安裝輸出的整合測試。
//! 登錄檔欄位 `hooks_notified` 缺少時，會話啟動在 stderr 顯示一次並寫回；政策不允許時不顯示也不寫回。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;
#[allow(dead_code)]
#[path = "d201_hook_events/run.rs"]
mod run;

use harness::Env;
use run::print;
use serde_json::{Value, json};
use std::path::PathBuf;

const NOTICE: &str = "附有 hook";

/// 建立含 Stop hook 的外掛目錄 `env/<dir>`，manifest 名稱為 `name`。
fn hook_plugin(env: &Env, dir: &str, name: &str) -> PathBuf {
    let root = env.path(dir);
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    std::fs::create_dir_all(root.join("hooks")).unwrap();
    std::fs::write(root.join(".claude-plugin/plugin.json"), json!({"name": name}).to_string()).unwrap();
    std::fs::write(
        root.join("hooks/hooks.json"),
        json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "true"}]}]}}).to_string(),
    )
    .unwrap();
    root
}

/// 寫入舊版登錄檔（沒有 `hooks_notified`）：第一個外掛帶未知欄位，第二個外掛不含 hook。
fn legacy_registry(env: &Env, hook_dir: &PathBuf, plain_dir: &PathBuf) {
    std::fs::create_dir_all(env.path("home/.ommd/plugins")).unwrap();
    let registry = json!({"plugins": [
        {"name": "n-hook", "version": "1", "enabled": true, "source": "default", "installed_at": "0",
         "path": hook_dir.to_str().unwrap(), "x-future-field": {"keep": true}},
        {"name": "n-plain", "version": "1", "enabled": true, "source": "default", "installed_at": "0",
         "path": plain_dir.to_str().unwrap()},
    ]});
    env.put("home/.ommd/plugins/registry.json", &registry);
}

fn registry(env: &Env) -> Value {
    serde_json::from_str(&std::fs::read_to_string(env.path("home/.ommd/plugins/registry.json")).unwrap()).unwrap()
}

fn entry<'a>(reg: &'a Value, name: &str) -> &'a Value {
    reg["plugins"].as_array().unwrap().iter().find(|p| p["name"] == name).unwrap()
}

/// 第一次啟動顯示一次並寫回；第二次不顯示；未知欄位與其他外掛原樣保留。
#[test]
fn notice_shows_once_and_write_back_keeps_other_fields() {
    let env = Env::new();
    let hook_dir = hook_plugin(&env, "n-hook-dir", "n-hook");
    let plain_dir = env.path("n-plain-dir");
    std::fs::create_dir_all(plain_dir.join(".claude-plugin")).unwrap();
    std::fs::write(plain_dir.join(".claude-plugin/plugin.json"), json!({"name": "n-plain"}).to_string()).unwrap();
    legacy_registry(&env, &hook_dir, &plain_dir);

    let first = print(&env, &[], &[]);
    assert_eq!(first.code, Some(0), "{}", first.stderr);
    assert_eq!(first.stderr.matches(NOTICE).count(), 1, "第一次應顯示一次：{}", first.stderr);
    assert!(first.stderr.contains("ommd plugin disable n-hook"), "{}", first.stderr);
    assert!(!first.stderr.contains("'n-plain'"), "不含 hook 的外掛不顯示：{}", first.stderr);

    let reg = registry(&env);
    assert_eq!(entry(&reg, "n-hook")["hooks_notified"], json!(true));
    assert_eq!(entry(&reg, "n-hook")["x-future-field"], json!({"keep": true}), "未知欄位須保留");
    assert!(entry(&reg, "n-plain").get("hooks_notified").is_none(), "不含 hook 的外掛不寫回");

    let second = print(&env, &[], &[]);
    assert_eq!(second.code, Some(0), "{}", second.stderr);
    assert_eq!(second.stderr.matches(NOTICE).count(), 0, "第二次不應顯示：{}", second.stderr);
}

/// 政策不允許執行 hook（disableAllHooks）時：不顯示、不寫回。
#[test]
fn notice_is_silent_and_not_written_when_hooks_are_disabled() {
    let env = Env::new();
    let hook_dir = hook_plugin(&env, "n-hook-dir", "n-hook");
    let plain_dir = env.path("n-plain-dir");
    std::fs::create_dir_all(&plain_dir).unwrap();
    legacy_registry(&env, &hook_dir, &plain_dir);
    env.user(&json!({"disableAllHooks": true}));

    let got = print(&env, &[], &[]);
    assert_eq!(got.code, Some(0), "{}", got.stderr);
    assert_eq!(got.stderr.matches(NOTICE).count(), 0, "{}", got.stderr);
    assert!(entry(&registry(&env), "n-hook").get("hooks_notified").is_none(), "不可寫回");
}

/// `plugin install --json` 的 stdout 仍是單一 JSON 物件，含 hooks 欄位（事件 → 數量）；告知文字不進 stdout。
#[test]
fn install_json_stdout_is_a_single_object_with_hook_counts() {
    let env = Env::new();
    let dir = hook_plugin(&env, "n-install", "n-install");
    let out = env
        .command()
        .env("OMMD_TRUST_WORKSPACE", "1")
        .args(["plugin", "install", dir.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8(out.stdout).unwrap();
    let value: Value = serde_json::from_str(stdout.trim()).unwrap_or_else(|e| panic!("stdout 必須是單一 JSON：{e}\n{stdout}"));
    assert_eq!(value["hooks"], json!({"Stop": 1}), "{stdout}");
    assert!(!stdout.contains(NOTICE), "{stdout}");
    assert_eq!(entry(&registry(&env), "n-install")["hooks_notified"], json!(true), "安裝時已告知");
}
