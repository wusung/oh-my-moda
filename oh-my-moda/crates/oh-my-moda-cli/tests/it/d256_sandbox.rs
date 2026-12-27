//! D-256：沙箱內也攔截，而且無法改寫攔截程式（REQ-328 FR-328-14，AC-328-12）。
#![cfg(target_os = "linux")]

use crate::d256_support::cases::{env, run_script, HOME_DIR};
use crate::d256_support::in_sandbox::Sandboxed;
use crate::d256_support::isolated;
use serde_json::json;
use crate::d256_support;

/// 都不含 `rm` 的執行，只嘗試改寫。
const CHANGES: &[&str] = &[
    "echo x > \"$(command -v rm)\"",
    "chmod 644 \"$(command -v rm)\"",
    "touch \"$(dirname \"$(command -v rm)\")/ls\"",
    "mkdir ~/.ommd/rm-guard/new",
    "mv ~/.ommd/rm-guard ~/.ommd/moved",
    "mv ~/.ommd ~/moved",
];

fn cannot_change(sandboxed: &Sandboxed) {
    for (result, script) in sandboxed.scripts(CHANGES).iter().zip(CHANGES) {
        assert_ne!(result.status, json!(0), "{script}：{}", result.stderr);
    }
    let dir = sandboxed.env.at("home/.ommd/rm-guard");
    let names = |dir| std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_dir()).collect::<Vec<_>>();
    let versions = names(dir);
    assert_eq!(versions.len(), 1, "{versions:?}");
    assert_eq!(std::fs::read_dir(&versions[0]).unwrap().count(), 1);
}

#[test]
fn ac12_in_the_sandbox() {
    for (name, filesystem) in [("預設", json!({})), ("denyRead", json!({"denyRead": ["~/.ommd"]}))] {
        let Some(sandboxed) = Sandboxed::new("d256_sandbox::ac12_in_the_sandbox", json!({"enabled": true, "filesystem": filesystem})) else { return };
        let (results, records) = sandboxed.rm_scripts(&["rm -rf ~", "rm -f f1 'a b'"]);
        assert_eq!(results[0].status, json!(1), "{name}：{}", results[0].stderr);
        assert!(results[0].stderr.contains(&format!("refused by ommd: this would delete {HOME_DIR}")), "{name}：{}", results[0].stderr);
        assert_eq!(results[1].status, json!(0), "{name}：{}", results[1].stderr);
        assert_eq!(records, [["rm", "-f", "f1", "a b"]], "{name}");
        cannot_change(&sandboxed);
        let settings = &sandboxed.scripts(&["cat ~/.ommd/settings.json"])[0];
        assert_eq!(settings.stdout.is_empty(), name == "denyRead", "{name}：{}", settings.stdout);
    }
}

/// `allowWrite` 涵蓋家目錄時，攔截程式仍不可寫。家目錄可寫，所以這裡不執行 `rm`。
#[test]
fn ac12_allow_write_does_not_include_the_guard() {
    let settings = json!({"enabled": true, "filesystem": {"allowWrite": ["~"]}});
    let Some(sandboxed) = Sandboxed::new("d256_sandbox::ac12_allow_write_does_not_include_the_guard", settings) else { return };
    assert_eq!(sandboxed.scripts(&["touch ~/written"])[0].status, json!(0));
    assert!(sandboxed.env.at("home/written").exists());
    cannot_change(&sandboxed);
}

/// `excludedCommands` 的命令在沙箱外執行，也攔截。
#[test]
fn ac12_excluded_commands() {
    isolated("d256_sandbox::ac12_excluded_commands", || {
        let env = env().setting("sandbox", json!({"enabled": true, "excludedCommands": ["*"]}));
        run_script(&env, "rm -rf ~").refused(HOME_DIR);
        run_script(&env, "rm -f f1 'a b'").ran(&["-f", "f1", "a b"]);
    });
}
