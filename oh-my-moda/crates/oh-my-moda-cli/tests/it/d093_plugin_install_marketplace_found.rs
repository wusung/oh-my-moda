//! D-093 / REQ-125 AC-125-05(a)：已登錄的本機 marketplace 含該名稱 → 純名稱安裝不報找不到。
//!
//! 全程沙盒：假 HOME、不連外網。marketplace 以 `extraKnownMarketplaces`（directory 來源）登錄。

use assert_cmd::Command;
use std::path::Path;

fn run_ommd(home: &Path, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(args)
        .env("HOME", home)
        .env_remove("OMMD_SETTINGS_FILE")
        .timeout(std::time::Duration::from_secs(60))
        .output()
        .expect("run ommd")
}

#[test]
fn pure_name_found_in_registered_marketplace_is_not_reported_missing() {
    let home = tempfile::tempdir().unwrap();
    let mk = home.path().join("mk");
    std::fs::create_dir_all(mk.join(".claude-plugin")).unwrap();
    std::fs::write(
        mk.join(".claude-plugin/marketplace.json"),
        r#"{"name": "d093mk", "plugins": [{"name": "d093pl"}]}"#,
    )
    .unwrap();
    std::fs::create_dir_all(home.path().join(".ommd")).unwrap();
    let settings = serde_json::json!({
        "extraKnownMarketplaces": {
            "d093mk": {"source": {"source": "directory", "path": mk.to_string_lossy()}}
        }
    });
    std::fs::write(home.path().join(".ommd/settings.json"), settings.to_string()).unwrap();

    let out = run_ommd(home.path(), &["plugin", "install", "d093pl"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !stderr.contains("not found in any configured marketplace"),
        "已登錄 marketplace 含該名稱，不應報找不到，實際 stderr：{stderr}"
    );
    assert!(out.status.success(), "應成功註冊，stderr：{stderr}");
}
