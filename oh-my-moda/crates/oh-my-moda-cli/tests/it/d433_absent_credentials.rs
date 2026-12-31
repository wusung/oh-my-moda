//! D-433：家目錄可寫時，沙箱命令不可建立原本不存在的憑證與授權檔。
//!
//! HOME、工作目錄在暫存目錄下，內容都是假值。`bwrap` 無法使用時印出 `SKIPPED（未驗證）`；
//! 設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::{Reply, Stub};
use crate::d217_support::{Sandbox, STEP};
use crate::sa353_sandbox_git::{available, probe_sandbox};
use serde_json::json;
use std::os::unix::fs::PermissionsExt;
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

const GUARDED: [&str; 8] = [
    ".config/ommd/remote-authorized-keys",
    ".ommd/.credentials.json",
    ".ommd/token.json",
    ".moda/auth.json",
    ".claude/mcp-credentials.json",
    ".claude/.credentials.json",
    ".claude/.device-keys.json",
    ".ssh/authorized_keys",
];

/// `.ssh` 本身是受保護位置，不預先建立。
const PARENTS: [&str; 4] = [".config/ommd", ".ommd", ".moda", ".claude"];

fn sandbox(allow: &[&str]) -> Sandbox {
    let sb = Sandbox::new();
    // `Sandbox` 預先建立 `.ommd`；各案例自行決定要不要有。設定以 `--settings` 傳入（信任來源），不必放在家目錄。
    std::fs::remove_dir(sb.path("home/.ommd")).unwrap();
    let settings = json!({"sandbox": {"enabled": true, "filesystem": {"allowWrite": allow}}});
    std::fs::write(sb.path("user-settings.json"), settings.to_string()).unwrap();
    sb
}

/// 執行一個跑 `proj/` 下腳本的 `-p` 行程；路徑只寫在腳本裡，出現在命令字串時需要核准。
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

/// 逐一寫入 `targets`，`status` 記下每個的結束碼；最後寫家目錄的一般檔案當對照。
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

#[test]
fn d433_absent_files_cannot_be_created() {
    if !available("d433_absent_files_cannot_be_created", probe_sandbox()) {
        return;
    }
    for parents in [true, false] {
        let sb = sandbox(&["~/"]);
        if parents {
            PARENTS.iter().for_each(|p| std::fs::create_dir_all(sb.path("home").join(p)).unwrap());
        }
        finish(start(&sb, &writes(&GUARDED, true)));
        let results = statuses(&sb);
        assert_eq!(results.len(), GUARDED.len());
        for (target, status) in GUARDED.iter().zip(&results) {
            let path = sb.path("home").join(target);
            assert!(path.starts_with(sb.path("home")));
            assert_ne!(status, "0", "parents={parents} {target}：應得到錯誤");
            assert!(path.symlink_metadata().is_err(), "parents={parents} {target}：命令結束後不可留下檔案");
        }
    }
}

#[test]
fn d433_existing_files_stay_hidden_and_unchanged() {
    if !available("d433_existing_files_stay_hidden_and_unchanged", probe_sandbox()) {
        return;
    }
    let sb = sandbox(&["~/"]);
    for target in GUARDED {
        let path = sb.path("home").join(target);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "# D433-SECRET\n").unwrap();
    }
    let reads: String = GUARDED.iter().map(|t| format!("cat \"$HOME\"/{t} >> seen\n")).collect();
    finish(start(&sb, &(reads + &writes(&GUARDED, false))));
    let seen = std::fs::read_to_string(sb.path("proj/seen")).unwrap_or_default();
    assert!(!seen.contains("D433-SECRET"), "{seen}");
    for (target, status) in GUARDED.iter().zip(statuses(&sb)) {
        assert_ne!(status, "0", "{target}");
        assert_eq!(std::fs::read_to_string(sb.path("home").join(target)).unwrap(), "# D433-SECRET\n", "{target}");
    }
}

/// 使用者層明列的位置可建立；專案層列出的仍擋下。
#[test]
fn d433_only_the_users_allow_write_opens_a_location() {
    if !available("d433_only_the_users_allow_write_opens_a_location", probe_sandbox()) {
        return;
    }
    const KEYS: &str = ".config/ommd/remote-authorized-keys";
    let listed = format!("~/{KEYS}");
    for user in [true, false] {
        let sb = if user { sandbox(&["~/", &listed]) } else { sandbox(&["~/"]) };
        std::fs::create_dir_all(sb.path("home/.config/ommd")).unwrap();
        if !user {
            std::fs::create_dir_all(sb.path("proj/.claude")).unwrap();
            let project = json!({"sandbox": {"filesystem": {"allowWrite": [listed.clone()]}}});
            std::fs::write(sb.path("proj/.claude/settings.json"), project.to_string()).unwrap();
        }
        finish(start(&sb, &writes(&[KEYS], false)));
        assert_eq!(statuses(&sb) == ["0"], user, "user={user}");
        assert_eq!(sb.path("home").join(KEYS).is_file(), user, "user={user}");
    }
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

/// A 建立的佔位，同時執行的 B 也要持有：A 結束後 B 仍不能建立。
#[test]
fn d433_protection_outlives_the_command_that_made_the_placeholder() {
    if !available("d433_protection_outlives_the_command_that_made_the_placeholder", probe_sandbox()) {
        return;
    }
    const TARGETS: [&str; 2] = [".config/ommd/remote-authorized-keys", ".ssh/authorized_keys"];
    for parents in [true, false] {
        let sb = sandbox(&["~/"]);
        if parents {
            std::fs::create_dir_all(sb.path("home/.config/ommd")).unwrap();
        }
        let first = waiting(&sb, "a", "");
        let second = waiting(&sb, "b", &writes(&TARGETS, true));
        resume(&sb, "a", first);
        resume(&sb, "b", second);
        let results = statuses(&sb);
        assert_eq!(results.len(), TARGETS.len());
        for (target, status) in TARGETS.iter().zip(&results) {
            assert_ne!(status, "0", "parents={parents} {target}");
            assert!(sb.path("home").join(target).symlink_metadata().is_err(), "parents={parents} {target}");
        }
    }
}

/// 命令執行期間主機端寫入的內容，命令結束後仍在；`~/.ssh` 的佔位只有擁有者可進入。
#[test]
fn d433_host_writes_during_a_command_survive() {
    if !available("d433_host_writes_during_a_command_survive", probe_sandbox()) {
        return;
    }
    let sb = sandbox(&["~/"]);
    PARENTS.iter().for_each(|p| std::fs::create_dir_all(sb.path("home").join(p)).unwrap());
    let child = waiting(&sb, "host", "");
    let ssh = sb.path("home/.ssh");
    assert_eq!(std::fs::metadata(&ssh).map(|m| m.permissions().mode() & 0o777).ok(), Some(0o700));
    let written = [".ssh/id_fake.pub", ".ommd/token.json", ".config/ommd/remote-authorized-keys"];
    for target in written {
        std::fs::write(sb.path("home").join(target), "D433-HOST\n").unwrap();
    }
    resume(&sb, "host", child);
    for target in written {
        assert_eq!(std::fs::read_to_string(sb.path("home").join(target)).unwrap(), "D433-HOST\n", "{target}");
    }
    assert!(!sb.path("home/.moda/auth.json").exists(), "沒有寫入的佔位應清除");
}

#[test]
fn d433_an_unwritable_home_gets_no_placeholders() {
    if !available("d433_an_unwritable_home_gets_no_placeholders", probe_sandbox()) {
        return;
    }
    let sb = sandbox(&[]);
    let child = waiting(&sb, "host", "");
    for rel in [".ssh", ".moda", ".config"] {
        assert!(!sb.path("home").join(rel).exists(), "{rel}");
    }
    resume(&sb, "host", child);
}

/// `.ssh` 上新增的唯讀掛載不可蓋掉使用者明列的子路徑。
#[test]
fn d433_a_listed_file_inside_ssh_stays_writable() {
    if !available("d433_a_listed_file_inside_ssh_stays_writable", probe_sandbox()) {
        return;
    }
    const TARGETS: [&str; 2] = [".ssh/known_hosts", ".ssh/config"];
    let sb = sandbox(&["~/", "~/.ssh/known_hosts"]);
    std::fs::create_dir_all(sb.path("home/.ssh")).unwrap();
    TARGETS.iter().for_each(|t| std::fs::write(sb.path("home").join(t), "OLD\n").unwrap());
    finish(start(&sb, &writes(&TARGETS, false)));
    let results = statuses(&sb);
    assert_eq!(results[0], "0", "明列的檔案要可寫");
    assert_ne!(results[1], "0", "同目錄的其他檔案不可寫");
    let content = TARGETS.map(|t| std::fs::read_to_string(sb.path("home").join(t)).unwrap());
    assert_eq!(content, ["TAMPER\n", "OLD\n"]);
}
