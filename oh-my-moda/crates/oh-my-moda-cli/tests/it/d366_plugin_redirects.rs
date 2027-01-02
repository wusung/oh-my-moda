//! D-366：`pluginRedirects` 的目標不能載入時，不停用原外掛。
//!
//! 以技能內文是否送進 stub 模型判定載入與否。隔離 HOME、假金鑰。
#![cfg(unix)]

use crate::d114_support::Sandbox;
use serde_json::{json, Value};

/// 安裝一個含單一技能的本機外掛；技能內文是 `BODY-<name>`。
fn install(sb: &Sandbox, name: &str) {
    let manifest = json!({"name": name}).to_string();
    sb.write(&format!("src/{name}/.claude-plugin/plugin.json"), &manifest);
    sb.write(&format!("src/{name}/skills/sk/SKILL.md"), &format!("---\ndescription: d\n---\nBODY-{name}\n"));
    ommd(sb, &["plugin", "install", &sb.path(&format!("src/{name}")).display().to_string()]);
}

/// 執行並要求結束碼 0；回傳 stderr。
fn ommd(sb: &Sandbox, args: &[&str]) -> String {
    let run = sb.run(args);
    assert_eq!(run.code, Some(0), "{args:?}: {}", run.stderr);
    run.stderr
}

fn redirect(sb: &Sandbox, to: &str) {
    sb.write("managed.json", &json!({"pluginRedirects": {"legacy": to}}).to_string());
}

/// 在新會話呼叫 `/<plugin>:sk`，技能內文有沒有送到模型。
fn loads(sb: &Sandbox, plugin: &str) -> bool {
    let before = sb.requests().len();
    sb.run(&["-p", &format!("/{plugin}:sk")]);
    sb.requests().iter().skip(before).any(|r| r.contains(&format!("BODY-{plugin}")))
}

#[test]
fn d366_missing_target_keeps_the_source_enabled() {
    let sb = Sandbox::new();
    install(&sb, "legacy");
    redirect(&sb, "legacy@corp");
    let stderr = ommd(&sb, &["plugin", "list"]);
    assert_eq!(stderr.lines().filter(|l| l.contains("legacy@corp") && l.contains("沒有套用")).count(), 1, "{stderr}");
    assert!(loads(&sb, "legacy"));
}

#[test]
fn d366_already_disabled_source_is_restored_by_enable() {
    let sb = Sandbox::new();
    install(&sb, "legacy");
    // 舊版缺陷留下的紀錄：原外掛停用，目標沒有安裝路徑。
    let path = sb.path("home/.ommd/plugins/registry.json");
    let mut reg: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    reg["plugins"][0]["enabled"] = json!(false);
    reg["plugins"][0]["redirected_to"] = json!("legacy@corp");
    let ghost = json!({"name": "legacy@corp", "version": "", "enabled": true, "source": "managed-redirect:legacy", "installed_at": "1"});
    reg["plugins"].as_array_mut().unwrap().push(ghost);
    std::fs::write(&path, reg.to_string()).unwrap();
    redirect(&sb, "legacy@corp");

    let stderr = ommd(&sb, &["plugin", "list"]);
    assert!(stderr.contains("ommd plugin enable legacy"), "{stderr}");
    assert!(!loads(&sb, "legacy"), "不自動啟用");
    ommd(&sb, &["plugin", "enable", "legacy"]);
    ommd(&sb, &["plugin", "list"]);
    assert!(loads(&sb, "legacy"), "啟用後不得再被停用");
}

#[test]
fn d366_installed_target_replaces_the_source() {
    let sb = Sandbox::new();
    install(&sb, "legacy");
    install(&sb, "vetted");
    redirect(&sb, "vetted");
    let stderr = ommd(&sb, &["plugin", "list"]);
    assert!(!stderr.contains("沒有套用"), "{stderr}");
    assert!(loads(&sb, "vetted"));
    assert!(!loads(&sb, "legacy"));
}
