//! D-093：`ommd plugin install <單段名稱>` 先查 marketplace，查無則回非零、不寫 registry。
//!
//! 全程沙盒：假 HOME、不連外網。查找來源為 `~/.ommd/settings.json` 的
//! `extraKnownMarketplaces`（本機 directory／file 來源）。未登錄或查無名稱 → 非零、不建立 registry；
//! 已登錄且含該名稱 → 不報找不到。

use assert_cmd::Command;
use std::path::Path;

fn run_plugin_install(home: &Path, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(args)
        .env("HOME", home)
        .env_remove("OMMD_SETTINGS_FILE")
        .timeout(std::time::Duration::from_secs(60))
        .output()
        .expect("run ommd plugin install")
}

/// AC：不存在的單段名稱 → rc≠0、stderr 含 not found in any configured marketplace、
/// registry 不變（未建立）。
#[test]
fn pure_name_not_found_in_marketplace_fails_without_writing_registry() {
    let home = tempfile::tempdir().unwrap();
    let registry = home.path().join(".ommd/plugins/registry.json");
    let out = run_plugin_install(
        home.path(),
        &["plugin", "install", "nonexistent-plugin-d093"],
    );
    assert!(
        !out.status.success(),
        "純名稱不在 marketplace 應非零退出\nstderr: {}\nstdout: {}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("not found in any configured marketplace"),
        "stderr 應含 not found in any configured marketplace，實際：{stderr}"
    );
    assert!(
        !registry.is_file(),
        "查無時不得寫入 registry，實際已建立：{registry:?}"
    );
    // plugin list 不得出現 source=default
    let list = run_plugin_install(home.path(), &["plugin", "list"]);
    assert!(
        !String::from_utf8_lossy(&list.stdout).contains("source=default"),
        "plugin list 不得出現 source=default，實際：{}",
        String::from_utf8_lossy(&list.stdout)
    );
}
