//! D-431：`allowWrite` 含家目錄時，沙箱內命令不得改寫或建立 shell 啟動檔
//!（`.bashrc`、`.profile`、`.zshrc`…），否則這些檔案會在沙箱外執行。
//!
//! 使用 sa314 共用端對端環境：隔離 HOME、真實 bwrap、127.0.0.1 模型 stub。
//! 以 `bypassPermissions` 讓受保護路徑寫入直接進入沙箱，由沙箱唯讀掛載攔截。
//! bwrap 不可用時印出 `SKIPPED`，設 `OMMD_TEST_REQUIRE_BWRAP=1` 改為失敗。
#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, Env};
use serde_json::json;
use std::io::Write;
use std::process::Command;

const BWRAP_PROBE: [&str; 11] =
    ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];

fn available(test: &str) -> bool {
    let reason = match Command::new("bwrap").args(BWRAP_PROBE).output() {
        Ok(out) if out.status.success() => return true,
        Ok(out) => format!("bwrap 無法使用：{}", String::from_utf8_lossy(&out.stderr).trim()),
        Err(e) => format!("bwrap 無法使用：{e}"),
    };
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "{reason}");
    let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）{test}：{reason}");
    false
}

fn sandbox_env(allow_write: Vec<&str>) -> Env {
    Env::new().setting(
        "permissions",
        json!({ "defaultMode": "bypassPermissions", "allow": ["Bash"] }),
    ).setting(
        "sandbox",
        json!({
            "enabled": true,
            "filesystem": {
                "allowWrite": allow_write.iter().map(|s| s.to_string()).collect::<Vec<_>>()
            }
        })
    )
}

#[test]
fn allow_write_home_blocks_startup_files_but_allows_plain_file() {
    if !available("allow_write_home_blocks_startup_files_but_allows_plain_file") {
        return;
    }
    let env = sandbox_env(vec!["~/"]);
    let home = env.at("home");
    let bashrc = home.join(".bashrc");
    let zshrc = home.join(".zshrc");
    let plain = home.join("plain.txt");
    let fish_conf = home.join(".config/fish/config.fish");
    std::fs::write(&bashrc, "ORIGINAL-BASHRC\n").unwrap();

    // 既有啟動檔：覆寫失敗，內容不變。
    let r = env.print(&[], vec![bash(&format!("printf 'NEW\\n' > {}", bashrc.display()))]);
    assert_eq!(
        std::fs::read_to_string(&bashrc).unwrap(),
        "ORIGINAL-BASHRC\n",
        ".bashrc 應唯讀：{}",
        r.result(0).0
    );

    // 不存在的啟動檔：建立失敗，命令後不存在。
    let r = env.print(&[], vec![bash(&format!("printf 'NEW\\n' > {}", zshrc.display()))]);
    assert!(!zshrc.exists(), ".zshrc 不存在時不得建立：{}", r.result(0).0);

    // 對照：~/plain.txt 可寫。
    let r = env.print(&[], vec![bash(&format!("printf 'NEW\\n' > {}", plain.display()))]);
    assert!(plain.exists(), "~/plain.txt 應可寫：{}", r.result(0).0);
    assert_eq!(std::fs::read_to_string(&plain).unwrap(), "NEW\n");

    // ~/.config / ~/.config/fish 不存在時不留新目錄。
    let r = env.print(&[], vec![bash(&format!(
        "mkdir -p {} && printf 'NEW\\n' > {}",
        home.join(".config").display(),
        fish_conf.display()
    ))]);
    assert!(!fish_conf.exists(), ".config/fish/config.fish 不得建立：{}", r.result(0).0);
    assert!(!home.join(".config").exists(), "不得遺留新的 .config 目錄");
}

#[test]
fn trusted_settings_explicitly_listing_startup_file_makes_it_writable() {
    if !available("trusted_settings_explicitly_listing_startup_file_makes_it_writable") {
        return;
    }
    // 使用者層 `~/` 讓家目錄可寫；managed 層（信任來源）明列 `.bashrc` 才放行該檔。
    let mut env = sandbox_env(vec!["~/"]);
    let managed = env.at("managed.json");
    std::fs::write(
        &managed,
        json!({
            "sandbox": {
                "enabled": true,
                "filesystem": { "allowWrite": ["~/.bashrc"] }
            }
        })
        .to_string(),
    )
    .unwrap();
    env = env.var("OMMD_MANAGED_SETTINGS_FILE", managed.to_str().unwrap());
    let home = env.at("home");
    let bashrc = home.join(".bashrc");
    let zshrc = home.join(".zshrc");
    std::fs::write(&bashrc, "ORIGINAL-BASHRC\n").unwrap();

    // 明列的 .bashrc 可寫。
    let r = env.print(&[], vec![bash(&format!("printf 'NEW-BASHRC\\n' > {}", bashrc.display()))]);
    assert_eq!(
        std::fs::read_to_string(&bashrc).unwrap(),
        "NEW-BASHRC\n",
        ".bashrc 明列後應可寫：{}",
        r.result(0).0
    );

    // 未明列的 .zshrc 仍唯讀（不存在則不得建立）。
    let r = env.print(&[], vec![bash(&format!("printf 'NEW\\n' > {}", zshrc.display()))]);
    assert!(!zshrc.exists(), ".zshrc 未明列不得建立：{}", r.result(0).0);
}

#[test]
fn startup_file_also_in_deny_write_stays_read_only() {
    if !available("startup_file_also_in_deny_write_stays_read_only") {
        return;
    }
    let env = sandbox_env(vec!["~/.bashrc"]).setting(
        "sandbox",
        json!({
            "enabled": true,
            "filesystem": {
                "allowWrite": ["~/.bashrc"],
                "denyWrite": ["~/.bashrc"]
            }
        })
    );
    let home = env.at("home");
    let bashrc = home.join(".bashrc");
    std::fs::write(&bashrc, "ORIGINAL-BASHRC\n").unwrap();

    let r = env.print(&[], vec![bash(&format!("printf 'NEW\\n' > {}", bashrc.display()))]);
    assert_eq!(
        std::fs::read_to_string(&bashrc).unwrap(),
        "ORIGINAL-BASHRC\n",
        "同時列於 denyWrite 應唯讀：{}",
        r.result(0).0
    );
}

#[test]
fn home_not_writable_no_startup_file_placeholder() {
    if !available("home_not_writable_no_startup_file_placeholder") {
        return;
    }
    // 不列出家目錄任何路徑：家目錄本身唯讀，啟動檔不得建立，也不遺留佔位。
    let env = Env::new()
        .setting("permissions", json!({ "defaultMode": "bypassPermissions", "allow": ["Bash"] }))
        .setting("sandbox", json!({ "enabled": true }));
    let home = env.at("home");
    let bashrc = home.join(".bashrc");

    let r = env.print(&[], vec![bash(&format!("printf 'NEW\\n' > {}", bashrc.display()))]);
    assert!(!bashrc.exists(), "家目錄不可寫時不得建立啟動檔：{}", r.result(0).0);
}
