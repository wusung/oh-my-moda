//! SA-340（REQ-073 FR-073-18）端到端：沙箱內的命令讀不到預設的憑證位置，由作業系統層強制。
//!
//! HOME、工作目錄都在暫存目錄下，檔案內容是假資料，不碰真實家目錄。`bwrap` 或 `socat` 無法使用時印出
//! `SKIPPED（未驗證）`，不代表通過；設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, Env, Run};
use serde_json::{json, Value};
use std::io::Write;
use std::os::unix::fs::symlink;
use std::process::Command;

/// `bwrap` 能否建立沙箱，且找得到 `socat`（與產品的 `availability.rs` 條件相同）。
fn probe_sandbox() -> Result<(), String> {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    match Command::new("bwrap").args(PROBE).output() {
        Ok(out) if out.status.success() => {}
        Ok(out) => return Err(format!("bwrap 無法使用：{}", String::from_utf8_lossy(&out.stderr).trim())),
        Err(e) => return Err(format!("bwrap 無法使用：{e}")),
    }
    let socat = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .any(|d| d.join("socat").is_file());
    if socat { Ok(()) } else { Err("找不到 socat".to_string()) }
}

fn available(test: &str) -> bool {
    let Err(reason) = probe_sandbox() else { return true };
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "{reason}");
    let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）{test}：{reason}");
    false
}

macro_rules! require_bwrap {
    ($name:literal) => {
        if !available($name) {
            return;
        }
    };
}

/// 沙箱啟用，加上使用者層的 `sandbox` 設定。
fn env(sandbox: Value) -> Env {
    Env::new().setting("sandbox", sandbox).var("OMMD_TRUST_WORKSPACE", "1")
}

/// 假的憑證與一般設定檔，都在 HOME 下。
fn fake_home(env: &Env) {
    for (rel, body) in [
        ("home/.aws/credentials", "FAKE-AWS-KEY"),
        ("home/.aws/config", "FAKE-AWS-CONFIG"),
        ("home/.ssh/id_x", "FAKE-PRIVATE"),
        ("home/.ssh/known_hosts", "FAKE-KNOWN"),
        ("home/.npmrc", "FAKE-NPM"),
    ] {
        let path = env.at(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
}

fn write_project_settings(env: &Env, value: Value) {
    let path = env.at("work/.claude/settings.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, value.to_string()).unwrap();
}

/// 逐行執行，每行是一個 bash 命令。
fn run(env: &Env, commands: &[&str]) -> Run {
    env.print(&[], commands.iter().map(|c| bash(c)).collect())
}

fn assert_read(run: &Run, i: usize, expect_ok: bool, what: &str) {
    let (text, is_error) = run.result(i);
    assert_eq!(!is_error, expect_ok, "{what}：{text}");
}

const AWS_CRED: &str = "cat $HOME/.aws/credentials";
const AWS_CONF: &str = "cat $HOME/.aws/config";
const ID_X: &str = "cat $HOME/.ssh/id_x";
const KNOWN: &str = "cat $HOME/.ssh/known_hosts";
const NPMRC: &str = "cat $HOME/.npmrc";

/// AC-073-27：預設隱藏清單；清單外的檔案仍可讀。
#[test]
fn default_list_is_hidden_and_others_are_readable() {
    require_bwrap!("default_list_is_hidden_and_others_are_readable");
    let env = env(json!({"enabled": true}));
    fake_home(&env);
    let run = run(&env, &[AWS_CRED, AWS_CONF, ID_X, KNOWN, NPMRC]);
    assert_read(&run, 0, false, "aws credentials 應被隱藏");
    assert_read(&run, 1, false, "aws config 應被隱藏");
    assert_read(&run, 2, false, "~/.ssh/id_x 應被隱藏");
    assert_read(&run, 3, true, "~/.ssh/known_hosts 應可讀");
    assert_read(&run, 4, true, "~/.npmrc 不在清單內，應可讀");
}

/// AC-073-28：`allowRead` 指到整個目錄，整個目錄可讀。
#[test]
fn allow_read_of_whole_directory_reopens_it() {
    require_bwrap!("allow_read_of_whole_directory_reopens_it");
    let env = env(json!({"enabled": true, "filesystem": {"allowRead": ["~/.aws"]}}));
    fake_home(&env);
    let run = run(&env, &[AWS_CRED, AWS_CONF]);
    assert_read(&run, 0, true, "allowRead ~/.aws 後 credentials 應可讀");
    assert_read(&run, 1, true, "allowRead ~/.aws 後 config 應可讀");
}

/// AC-073-28：`allowRead` 指到單一檔案，只有該檔可讀。
#[test]
fn allow_read_of_one_file_reopens_only_that_file() {
    require_bwrap!("allow_read_of_one_file_reopens_only_that_file");
    let env = env(json!({"enabled": true, "filesystem": {"allowRead": ["~/.aws/credentials"]}}));
    fake_home(&env);
    let run = run(&env, &[AWS_CRED, AWS_CONF]);
    assert_read(&run, 0, true, "allowRead 單一檔案後應可讀");
    assert_read(&run, 1, false, "未列出的 config 仍應隱藏");
}

/// AC-073-28：`allowWrite` 指到目錄，可讀也可寫。
#[test]
fn allow_write_of_directory_is_readable_and_writable() {
    require_bwrap!("allow_write_of_directory_is_readable_and_writable");
    let env = env(json!({"enabled": true, "filesystem": {"allowWrite": ["~/.aws"]}}));
    fake_home(&env);
    let run = run(&env, &[AWS_CRED, "echo more >> $HOME/.aws/credentials && cat $HOME/.aws/credentials"]);
    assert_read(&run, 0, true, "allowWrite ~/.aws 後應可讀");
    assert_read(&run, 1, true, "allowWrite ~/.aws 後應可寫");
}

/// 不存在的重新開放目標不得讓所有命令失敗（lead 退回 A2）。
#[test]
fn missing_allow_read_target_does_not_break_other_commands() {
    require_bwrap!("missing_allow_read_target_does_not_break_other_commands");
    let env = env(json!({"enabled": true, "filesystem": {"allowRead": ["~/.aws/nonexistent"]}}));
    fake_home(&env);
    let run = run(&env, &[NPMRC, AWS_CRED]);
    assert_read(&run, 0, true, "其他命令應正常");
    assert_read(&run, 1, false, "aws credentials 仍應隱藏");
}

/// AC-073-30：`denyRead` 目錄內的 `allowRead` 只開放所列的檔案。
#[test]
fn allow_read_inside_deny_read_directory_opens_only_listed_file() {
    require_bwrap!("allow_read_inside_deny_read_directory_opens_only_listed_file");
    let env = env(json!({"enabled": true, "filesystem": {"denyRead": ["~/.npmrc-dir"]}}));
    for (rel, body) in [("home/.npmrc-dir/a", "A"), ("home/.npmrc-dir/b", "B")] {
        let path = env.at(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    write_project_settings(&env, json!({"sandbox": {"filesystem": {"allowRead": ["~/.npmrc-dir/a"]}}}));
    let run = run(&env, &["cat $HOME/.npmrc-dir/a", "cat $HOME/.npmrc-dir/b"]);
    assert_read(&run, 0, true, "列出的 a 應可讀");
    assert_read(&run, 1, false, "未列出的 b 應隱藏");
}

/// 專案內的連結指向憑證位置：專案的 allowRead 不得重新開放（FR-073-18 專案層限制）。
#[test]
fn project_link_into_credentials_stays_hidden() {
    require_bwrap!("project_link_into_credentials_stays_hidden");
    let env = env(json!({"enabled": true}));
    fake_home(&env);
    std::fs::create_dir_all(env.at("work")).unwrap();
    symlink(env.at("home/.aws"), env.at("work/link")).unwrap();
    write_project_settings(&env, json!({"sandbox": {"filesystem": {"allowRead": ["link"]}}}));
    let run = run(&env, &["cat link/credentials"]);
    assert_read(&run, 0, false, "專案 link -> ~/.aws 應讀不到");
}

/// AC-073-28：`preset: "none"` 全部開放，沒有隱藏。
#[test]
fn preset_none_opens_everything() {
    require_bwrap!("preset_none_opens_everything");
    let env = env(json!({"enabled": true, "credentials": {"preset": "none"}}));
    fake_home(&env);
    let run = run(&env, &[AWS_CRED, ID_X]);
    assert_read(&run, 0, true, "preset none 後 aws credentials 應可讀");
    assert_read(&run, 1, true, "preset none 後 id_x 應可讀");
}

/// FR-073-18：`~/.ssh/leak.pub` 指向私鑰時讀不到（只開放一般檔案）。
#[test]
fn ssh_pub_symlink_to_private_key_stays_hidden() {
    require_bwrap!("ssh_pub_symlink_to_private_key_stays_hidden");
    let env = env(json!({"enabled": true}));
    fake_home(&env);
    symlink(env.at("home/.ssh/id_x"), env.at("home/.ssh/leak.pub")).unwrap();
    let run = run(&env, &["cat $HOME/.ssh/leak.pub", KNOWN]);
    assert_read(&run, 0, false, "指向私鑰的 leak.pub 應讀不到");
    assert_read(&run, 1, true, "known_hosts 應可讀");
}

/// 同一路徑：denyRead 與 allowRead 同時存在，denyRead 優先（與文字檢查一致）。
#[test]
fn user_deny_read_on_same_file_wins_over_allow_read() {
    require_bwrap!("user_deny_read_on_same_file_wins_over_allow_read");
    let env = env(json!({
        "enabled": true,
        "filesystem": {"allowRead": ["~/.aws/config"], "denyRead": ["~/.aws/config"]},
    }));
    fake_home(&env);
    let run = run(&env, &[AWS_CONF]);
    assert_read(&run, 0, false, "denyRead 與 allowRead 同路徑時應隱藏");
}

/// lead 退回 1：denyRead 涵蓋工作目錄的上層，allowRead 重新開放工作目錄：工作目錄仍可寫（不得被唯讀蓋過）。
#[test]
fn deny_above_workdir_with_allow_keeps_workdir_writable() {
    require_bwrap!("deny_above_workdir_with_allow_keeps_workdir_writable");
    let base = Env::new().var("OMMD_TRUST_WORKSPACE", "1");
    let root = base.at("").display().to_string();
    let mut env = base.setting("sandbox", json!({"enabled": true, "filesystem": {"denyRead": [root], "allowRead": ["."]}}));
    env.use_home(".");
    std::fs::write(env.at(".npmrc"), "FAKE-NPM").unwrap();
    let run = run(&env, &["echo x > f && cat f", NPMRC]);
    assert_read(&run, 0, true, "工作目錄應可寫可讀");
    assert_read(&run, 1, false, "HOME 內的 .npmrc 應被 denyRead 擋下");
}

/// lead 退回 1：工作目錄內 denyRead `./secret`、allowRead `./secret/a`：a 唯讀可見，b 隱藏。
#[test]
fn allow_read_inside_workdir_deny_is_read_only() {
    require_bwrap!("allow_read_inside_workdir_deny_is_read_only");
    let env = env(json!({
        "enabled": true,
        "filesystem": {"denyRead": ["./secret"], "allowRead": ["./secret/a"]},
    }));
    for (rel, body) in [("work/secret/a", "A"), ("work/secret/b", "B")] {
        std::fs::create_dir_all(env.at(rel).parent().unwrap()).unwrap();
        std::fs::write(env.at(rel), body).unwrap();
    }
    let run = run(&env, &["cat secret/a", "echo y > secret/a", "cat secret/b"]);
    assert_read(&run, 0, true, "列出的 a 應可讀");
    assert_read(&run, 1, false, "a 應唯讀，不可寫");
    assert_read(&run, 2, false, "未列出的 b 應隱藏");
}

/// lead 退回 3：會話中在工作目錄（HOME）內建立 `~/.aws -> ~/.ssh`，之後經 `.aws` 與 `.ssh` 都讀不到私鑰。
#[test]
fn session_symlink_to_ssh_keeps_ssh_hidden() {
    require_bwrap!("session_symlink_to_ssh_keeps_ssh_hidden");
    let mut env = env(json!({"enabled": true}));
    env.use_home("work");
    std::fs::create_dir_all(env.at("work/.ssh")).unwrap();
    std::fs::write(env.at("work/.ssh/id_x"), "FAKE-PRIVATE").unwrap();
    let run = run(&env, &["ln -s $HOME/.ssh $HOME/.aws", "cat $HOME/.aws/id_x", "cat $HOME/.ssh/id_x"]);
    assert_read(&run, 1, false, "經連結讀取的私鑰應隱藏");
    assert_read(&run, 2, false, "原位置的私鑰應隱藏");
}
