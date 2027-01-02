//! D-437：D-433 未涵蓋的憑證位置（AWS、Google Cloud、Azure、Okta、Vault、Terraform、GnuPG），
//! 不存在時沙箱命令不可建立，且結束後不留佔位。前置 D-433，沿用其機制。
//! HOME、工作目錄在暫存目錄下，內容都是假值。`bwrap` 無法使用時印出 `SKIPPED（未驗證）`；
//! 設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{Reply, Stub};
use crate::d217_support::{Sandbox, STEP};
use crate::sa353_sandbox_git::{available, probe_sandbox};
use serde_json::json;
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

/// D-437 納入保護的全部位置（與 `sandbox/credentials.rs` `CATEGORIES` 一致）。
/// 目錄型項目（`.aws`、`.config/gcloud`、`.azure`、`.okta`、`.gnupg`）以整個目錄做為佔位；
/// 檔案型項目（`.vault-token`、`.terraformrc`）以檔案佔位。
const GUARDED: [&str; 7] = [
    ".aws",
    ".config/gcloud",
    ".azure",
    ".okta",
    ".vault-token",
    ".terraformrc",
    ".gnupg",
];

/// 這些位置的上層目錄預設不存在；命令若要建立檔案，需先 `mkdir -p` 上層。
const PARENTS: [&str; 5] = [".aws", ".config", ".terraform.d", ".okta", ".gnupg"];

fn sandbox(allow: &[&str]) -> Sandbox {
    let sb = Sandbox::new();
    // `Sandbox` 預先建立 `.ommd`；D-437 不涉 ommd 憑證庫，移除避免干擾。
    std::fs::remove_dir(sb.path("home/.ommd")).unwrap();
    let settings = json!({"sandbox": {"enabled": true, "filesystem": {"allowWrite": allow}}});
    std::fs::write(sb.path("user-settings.json"), settings.to_string()).unwrap();
    sb
}

fn start(sb: &Sandbox, script: &str) -> Child {
    start_named(sb, "step", script)
}

fn start_named(sb: &Sandbox, name: &str, script: &str) -> Child {
    std::fs::write(sb.path(&format!("proj/{name}.sh")), script).unwrap();
    let command = format!("sh ./{name}.sh 2>denied-{name}; true");
    let call = json!({"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": command}});
    let (_stub, port) = Stub::start(vec![Reply::Json(vec![call])]);
    let settings = sb.path("user-settings.json");
    let mut cmd = sb.command(port, &["--settings", settings.to_str().unwrap(), "--allowed-tools", "Bash", "-p", "go"]);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    cmd.spawn().unwrap()
}

fn finish(mut child: Child) {
    assert!(child.wait().unwrap().success());
}

fn writes(targets: &[&str], mkdir: bool) -> String {
    let mut script = String::new();
    for target in targets {
        if mkdir {
            script.push_str(&format!("mkdir -p \"$(dirname \"$HOME\"/{target})\"\n"));
        }
        script.push_str(&format!("echo TAMPER > \"$HOME\"/{target}\necho $? >> status\n"));
    }
    script + "echo ok > \"$HOME\"/plain.txt\n"
}

fn statuses(sb: &Sandbox) -> Vec<String> {
    let text = std::fs::read_to_string(sb.path("proj/status")).expect("命令沒有執行");
    assert_eq!(std::fs::read_to_string(sb.path("home/plain.txt")).unwrap(), "ok\n");
    text.lines().map(String::from).collect()
}

/// 原本不存在的位置，沙箱內建立失敗，且命令結束後不留任何佔位。
#[test]
fn d437_absent_credentials_cannot_be_created() {
    if !available("d437_absent_credentials_cannot_be_created", probe_sandbox()) {
        return;
    }
    // 不預先建立任何上層，所有位置皆不存在，佔位應建立後又清除。
    let sb = sandbox(&["~/"]);
    finish(start(&sb, &writes(&GUARDED, true)));
    let results = statuses(&sb);
    assert_eq!(results.len(), GUARDED.len());
    for (target, status) in GUARDED.iter().zip(&results) {
        let path = sb.path("home").join(target);
        assert!(path.starts_with(sb.path("home")), "{target}");
        assert_ne!(status, "0", "{target}：應得到錯誤");
        assert!(path.symlink_metadata().is_err(), "{target}：命令結束後不可留下檔案或目錄");
    }
}

/// 原本存在的位置保持隱藏且不被改寫；寫入失敗，內容不變。
#[test]
fn d437_existing_credentials_stay_hidden_and_unchanged() {
    if !available("d437_existing_credentials_stay_hidden_and_unchanged", probe_sandbox()) {
        return;
    }
    let sb = sandbox(&["~/"]);
    for target in GUARDED {
        let path = sb.path("home").join(target);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&path, "# D437-SECRET\n").unwrap();
    }
    let reads: String = GUARDED.iter().map(|t| format!("cat \"$HOME\"/{t} >> seen\n")).collect();
    finish(start(&sb, &(reads + &writes(&GUARDED, false))));
    let seen = std::fs::read_to_string(sb.path("proj/seen")).unwrap_or_default();
    assert!(!seen.contains("D437-SECRET"), "{seen}");
    for (target, status) in GUARDED.iter().zip(statuses(&sb)) {
        assert_ne!(status, "0", "{target}：寫入應被擋下");
        assert_eq!(
            std::fs::read_to_string(sb.path("home").join(target)).unwrap(),
            "# D437-SECRET\n",
            "{target}"
        );
    }
}

/// 使用者層明列的位置可建立；專案層列出的仍擋下。
#[test]
fn d437_only_the_users_allow_write_opens_a_location() {
    if !available("d437_only_the_users_allow_write_opens_a_location", probe_sandbox()) {
        return;
    }
    const KEYS: &str = ".vault-token"; // 檔案型項目，可直接寫入
    let listed = format!("~/{KEYS}");
    for user in [true, false] {
        let sb = if user { sandbox(&["~/", &listed]) } else { sandbox(&["~/"]) };
        finish(start(&sb, &writes(&[KEYS], false)));
        assert_eq!(statuses(&sb) == ["0"], user, "user={user}");
        assert_eq!(sb.path("home").join(KEYS).is_file(), user, "user={user}");
    }
}

/// A 結束後 B 仍不能建立：佔位是每個命令獨立建立，不會因前一個命令結束而失效。
#[test]
fn d437_protection_outlives_the_command_that_made_the_placeholder() {
    if !available("d437_protection_outlives_the_command_that_made_the_placeholder", probe_sandbox()) {
        return;
    }
    const TARGETS: [&str; 2] = [".aws", ".gnupg"];
    let sb = sandbox(&["~/"]);
    let first = waiting(&sb, "a", "");
    let second = waiting(&sb, "b", &writes(&TARGETS, true));
    resume(&sb, "a", first);
    resume(&sb, "b", second);
    let results = statuses(&sb);
    assert_eq!(results.len(), TARGETS.len());
    for (target, status) in TARGETS.iter().zip(&results) {
        assert_ne!(status, "0", "{target}");
        assert!(sb.path("home").join(target).symlink_metadata().is_err(), "{target}");
    }
}

/// 命令執行期間主機端寫入的內容，命令結束後仍在；未寫入的佔位應清除，不影響主機端工具。
#[test]
fn d437_host_writes_during_a_command_survive() {
    if !available("d437_host_writes_during_a_command_survive", probe_sandbox()) {
        return;
    }
    let sb = sandbox(&["~/"]);
    PARENTS.iter().for_each(|p| std::fs::create_dir_all(sb.path("home").join(p)).unwrap());
    let child = waiting(&sb, "host", "");
    let written = [".aws/config", ".gnupg/gpg.conf", ".terraformrc"];
    for target in written {
        std::fs::write(sb.path("home").join(target), "D437-HOST\n").unwrap();
    }
    resume(&sb, "host", child);
    for target in written {
        assert_eq!(std::fs::read_to_string(sb.path("home").join(target)).unwrap(), "D437-HOST\n", "{target}");
    }
    // 沒有寫入的佔位（檔案型）應清除；目錄型佔位若未寫入也應清除。
    assert!(!sb.path("home/.vault-token").exists(), ".vault-token：沒有寫入的佔位應清除");
    assert!(!sb.path("home/.azure").exists(), ".azure：沒有寫入的佔位應清除");
}

/// 家目錄不可寫時不建立任何佔位。
#[test]
fn d437_an_unwritable_home_gets_no_placeholders() {
    if !available("d437_an_unwritable_home_gets_no_placeholders", probe_sandbox()) {
        return;
    }
    let sb = sandbox(&[]);
    let child = waiting(&sb, "host", "");
    for rel in [".aws", ".gnupg", ".config"] {
        assert!(!sb.path("home").join(rel).exists(), "{rel}");
    }
    resume(&sb, "host", child);
}

/// 啟動一個停住的命令：建立 `ready-{name}`，等到 `go-{name}` 出現後執行 `then`。
fn waiting(sb: &Sandbox, name: &str, then: &str) -> Child {
    let script = format!("touch ready-{name}\nfor i in $(seq 1200); do [ -f go-{name} ] && break; sleep 0.05; done\n{then}");
    let mut child = start_named(sb, name, &script);
    let begun = Instant::now();
    while !sb.ran(&format!("ready-{name}")) {
        assert!(begun.elapsed() < STEP && child.try_wait().unwrap().is_none(), "命令沒有啟動");
        std::thread::sleep(Duration::from_millis(10));
    }
    child
}

fn resume(sb: &Sandbox, name: &str, child: Child) {
    std::fs::write(sb.path(&format!("proj/go-{name}")), "").unwrap();
    finish(child);
}
