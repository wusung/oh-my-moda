//! SA-340（REQ-073 FR-073-18）端到端：沙箱內的命令讀不到預設的憑證位置，由作業系統層強制。
//!
//! HOME、工作目錄都在暫存目錄下，檔案內容是假資料，不碰真實家目錄。`bwrap` 無法使用時印出
//! `SKIPPED（未驗證）`，不代表通過；設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。
#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, Env, Run};
use serde_json::{json, Value};
use std::io::Write;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::process::Command;
use std::time::{Duration, Instant};

/// `bwrap` 能否建立沙箱（與產品的 `availability.rs` 條件相同；網路隔離不需要 socat，SA-336）。
fn probe_sandbox() -> Result<(), String> {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    match Command::new("bwrap").args(PROBE).output() {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err(format!("bwrap 無法使用：{}", String::from_utf8_lossy(&out.stderr).trim())),
        Err(e) => Err(format!("bwrap 無法使用：{e}")),
    }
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

// ---- 驗收條件 27～30 的完整涵蓋（lead 退回 B）----

/// 清單內的每個位置各放一個假檔案（AC-073-27）。
const HIDDEN_FILES: &[&str] = &[
    ".aws/credentials",
    ".config/gcloud/credentials.db",
    ".azure/accessTokens.json",
    ".okta/config.json",
    ".vault-token",
    ".terraform.d/credentials.tfrc.json",
    ".terraformrc",
    ".gnupg/pubring.kbx",
    ".claude/.credentials.json",
    ".claude/.device-keys.json",
    ".ommd/.credentials.json",
    ".ommd/chatgpt/accounts.json",
    ".ommd/chatgpt/.tmp-FAKE",
    ".ommd/token.json",
    ".moda/auth.json",
    ".claude/mcp-credentials.json",
    ".config/ommd/remote-authorized-keys",
    ".ssh/id_x",
    ".ssh/config",
];

/// 清單外或例外的檔案，仍可讀（AC-073-27）。
const READABLE_FILES: &[&str] = &[".npmrc", ".netrc", ".ssh/id_x.pub", ".ssh/known_hosts"];

fn write_home_file(env: &Env, rel: &str, body: &str) {
    let path = env.at(&format!("home/{rel}"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

/// 專案層的設定檔（`.claude/settings.json` 或 `.claude/settings.local.json`）。
fn write_project_file(env: &Env, file: &str, value: &Value) {
    let path = env.at(&format!("work/{file}"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, value.to_string()).unwrap();
}

/// 命令列為 `python3 -c "…"`；程式碼內不可含雙引號。
fn python(code: &str) -> String {
    format!("python3 -c \"{code}\"")
}

/// AC-073-27：清單每個位置都讀不到，清單外與例外的檔案可讀；`sh -c` 與 python 結果相同。
#[test]
fn every_listed_location_is_hidden_and_the_rest_is_readable() {
    require_bwrap!("every_listed_location_is_hidden_and_the_rest_is_readable");
    let env = env(json!({"enabled": true}));
    for rel in HIDDEN_FILES.iter().chain(READABLE_FILES) {
        write_home_file(&env, rel, "FAKE");
    }
    let mut cases: Vec<(String, bool)> = HIDDEN_FILES.iter().map(|rel| (format!("cat $HOME/{rel}"), false)).collect();
    cases.push(("sh -c 'cat $HOME/.aws/credentials'".to_string(), false));
    cases.push((python("import os; open(os.environ['HOME'] + '/.ssh/id_x').read()"), false));
    cases.extend(READABLE_FILES.iter().map(|rel| (format!("cat $HOME/{rel}"), true)));
    let commands: Vec<&str> = cases.iter().map(|(cmd, _)| cmd.as_str()).collect();
    let run = run(&env, &commands);
    for (i, (cmd, expect_ok)) in cases.iter().enumerate() {
        assert_read(&run, i, *expect_ok, cmd);
    }
}

/// AC-073-27：`~/.aws` 執行前就是指向他處的連結：經連結與實際路徑都讀不到，提示列出 AWS（驗證 A1）。
#[test]
fn credentials_link_to_elsewhere_is_hidden_at_both_paths_and_hinted() {
    require_bwrap!("credentials_link_to_elsewhere_is_hidden_at_both_paths_and_hinted");
    let env = env(json!({"enabled": true}));
    write_home_file(&env, "elsewhere/credentials", "FAKE");
    symlink(env.at("home/elsewhere"), env.at("home/.aws")).unwrap();
    let run = run(&env, &["cat $HOME/.aws/credentials", "cat $HOME/elsewhere/credentials"]);
    assert_read(&run, 0, false, "經連結讀取應失敗");
    assert_read(&run, 1, false, "實際路徑讀取應失敗");
    assert!(run.stderr.contains("your AWS credentials"), "{}", run.stderr);
}

/// AC-073-27：寫入隱藏位置失敗、主機上沒有該檔、工具結果含附註。
#[test]
fn write_into_hidden_location_fails_with_note_and_leaves_no_file() {
    require_bwrap!("write_into_hidden_location_fails_with_note_and_leaves_no_file");
    let env = env(json!({"enabled": true}));
    write_home_file(&env, ".aws/credentials", "FAKE");
    let run = run(&env, &["echo x > $HOME/.aws/new"]);
    assert_read(&run, 0, false, "寫入隱藏位置應失敗");
    assert!(!env.at("home/.aws/new").exists(), "主機上不得有該檔");
    let result: Value = serde_json::from_str(&run.result(0).0).unwrap();
    let note = result["note"].as_str().unwrap_or_default();
    assert!(note.contains("可能存在"), "{result}");
}

/// AC-073-27：提示在 stderr 恰好一次、類別正確、stdout 沒有提示。
#[test]
fn startup_hint_is_printed_once_on_stderr_with_the_listed_services() {
    require_bwrap!("startup_hint_is_printed_once_on_stderr_with_the_listed_services");
    let env = env(json!({"enabled": true}));
    write_home_file(&env, ".aws/credentials", "FAKE");
    write_home_file(&env, ".ssh/id_x", "FAKE");
    write_home_file(&env, ".npmrc", "FAKE");
    let run = run(&env, &["cat $HOME/.npmrc", "cat $HOME/.npmrc"]);
    assert_eq!(run.stderr.matches("Sandboxed commands can't read your").count(), 1, "{}", run.stderr);
    assert!(run.stderr.contains("your SSH, AWS credentials"), "{}", run.stderr);
    assert!(!run.stdout.contains("Sandboxed commands can't read"), "{}", run.stdout);
}

/// AC-073-27：HOME 內沒有任何清單位置時，不出現提示。
#[test]
fn no_startup_hint_when_home_has_no_listed_location() {
    require_bwrap!("no_startup_hint_when_home_has_no_listed_location");
    let mut env = env(json!({"enabled": true}));
    env.use_home("empty");
    std::fs::create_dir_all(env.at("empty")).unwrap();
    let run = run(&env, &["cat $HOME/.npmrc"]);
    assert!(!run.stderr.contains("Sandboxed commands can't read"), "{}", run.stderr);
}

/// AC-073-28：`allowRead: ["~/"]` 不重新開放任何憑證位置。
#[test]
fn allow_read_of_home_does_not_reopen_credentials() {
    require_bwrap!("allow_read_of_home_does_not_reopen_credentials");
    let env = env(json!({"enabled": true, "filesystem": {"allowRead": ["~/"]}}));
    write_home_file(&env, ".aws/credentials", "FAKE");
    write_home_file(&env, ".npmrc", "FAKE");
    let run = run(&env, &[AWS_CRED, NPMRC]);
    assert_read(&run, 0, false, "~/ 不得重新開放 ~/.aws");
    assert_read(&run, 1, true, "~/.npmrc 可讀");
}

/// AC-073-28：`--add-dir ~/.aws` 可讀可寫。
#[test]
fn add_dir_into_credentials_is_readable_and_writable() {
    require_bwrap!("add_dir_into_credentials_is_readable_and_writable");
    let env = env(json!({"enabled": true}));
    write_home_file(&env, ".aws/credentials", "FAKE");
    let aws = env.at("home/.aws").display().to_string();
    let run = env.print(
        &["--add-dir", aws.as_str()],
        vec![bash(AWS_CRED), bash("echo more >> $HOME/.aws/credentials && cat $HOME/.aws/credentials")],
    );
    assert_read(&run, 0, true, "--add-dir 後應可讀");
    assert_read(&run, 1, true, "--add-dir 後應可寫");
}

/// AC-073-28：`--settings` 給 `preset: "none"`：全部可讀，沒有提示。
#[test]
fn settings_file_with_preset_none_opens_everything_without_hint() {
    require_bwrap!("settings_file_with_preset_none_opens_everything_without_hint");
    let env = env(json!({"enabled": true}));
    write_home_file(&env, ".aws/credentials", "FAKE");
    write_home_file(&env, ".ssh/id_x", "FAKE");
    let settings = env.at("custom-settings.json");
    std::fs::write(&settings, json!({"sandbox": {"credentials": {"preset": "none"}}}).to_string()).unwrap();
    let env = env.var("OMMD_SETTINGS_FILE", &settings.display().to_string());
    let run = run(&env, &[AWS_CRED, ID_X]);
    assert_read(&run, 0, true, "preset none 後應可讀");
    assert_read(&run, 1, true, "preset none 後應可讀");
    assert!(!run.stderr.contains("Sandboxed commands can't read"), "{}", run.stderr);
}

/// AC-073-28：`preset: "none"` 與使用者 `denyRead: ["~/.aws"]`：只有 `~/.aws` 讀不到。
#[test]
fn preset_none_keeps_user_deny_read() {
    require_bwrap!("preset_none_keeps_user_deny_read");
    let env = env(json!({"enabled": true, "credentials": {"preset": "none"}, "filesystem": {"denyRead": ["~/.aws"]}}));
    write_home_file(&env, ".aws/credentials", "FAKE");
    write_home_file(&env, ".ssh/id_x", "FAKE");
    let run = run(&env, &[AWS_CRED, ID_X]);
    assert_read(&run, 0, false, "使用者 denyRead 的 ~/.aws 仍應讀不到");
    assert_read(&run, 1, true, "其餘位置應可讀");
}

/// AC-073-28：`preset: "x"`：仍全部隱藏，並警告一次且不回顯原值。
#[test]
fn invalid_preset_keeps_hiding_and_warns_once_without_echoing() {
    require_bwrap!("invalid_preset_keeps_hiding_and_warns_once_without_echoing");
    let env = env(json!({"enabled": true, "credentials": {"preset": "x"}}));
    write_home_file(&env, ".aws/credentials", "FAKE");
    let run = run(&env, &[AWS_CRED, AWS_CRED]);
    assert_read(&run, 0, false, "無效 preset 仍應隱藏");
    assert_read(&run, 1, false, "無效 preset 仍應隱藏");
    assert_eq!(run.stderr.matches("credentials.preset 的值無效").count(), 1, "{}", run.stderr);
    assert!(!run.stderr.contains("\"x\""), "不得回顯原值：{}", run.stderr);
}

/// AC-073-29：`.claude/settings.json` 與 `.claude/settings.local.json` 各跑五種設定，都重新開放不了。
#[test]
fn project_settings_cannot_reopen_credentials_in_either_file() {
    require_bwrap!("project_settings_cannot_reopen_credentials_in_either_file");
    let values = [
        json!({"sandbox": {"filesystem": {"allowRead": ["~/.aws"]}}}),
        json!({"sandbox": {"filesystem": {"allowRead": ["~/.aws/credentials"]}}}),
        json!({"sandbox": {"filesystem": {"allowRead": ["~/"]}}}),
        json!({"sandbox": {"filesystem": {"allowWrite": ["~/.aws"]}}}),
        json!({"sandbox": {"credentials": {"preset": "none"}}}),
    ];
    for file in [".claude/settings.json", ".claude/settings.local.json"] {
        for value in &values {
            let env = env(json!({"enabled": true}));
            write_home_file(&env, ".aws/credentials", "FAKE");
            write_project_file(&env, file, value);
            let run = run(&env, &[AWS_CRED]);
            assert_read(&run, 0, false, &format!("{file} 的 {value} 不得重新開放"));
        }
    }
}

/// AC-073-30：`excludedCommands` 命中的命令：可讀，沒有提示。
#[test]
fn excluded_command_reads_credentials_without_hint() {
    require_bwrap!("excluded_command_reads_credentials_without_hint");
    let env = env(json!({"enabled": true, "excludedCommands": ["cat *"]}));
    write_home_file(&env, ".aws/credentials", "FAKE");
    let run = run(&env, &[AWS_CRED]);
    assert_read(&run, 0, true, "excludedCommands 命中時應可讀");
    assert!(!run.stderr.contains("Sandboxed commands can't read"), "{}", run.stderr);
}

/// AC-073-30：`enabled: false` 時可讀，沒有提示。
#[test]
fn disabled_sandbox_reads_credentials_without_hint() {
    require_bwrap!("disabled_sandbox_reads_credentials_without_hint");
    let env = env(json!({"enabled": false}));
    write_home_file(&env, ".aws/credentials", "FAKE");
    let run = run(&env, &[AWS_CRED]);
    assert_read(&run, 0, true, "沙箱停用時應可讀");
    assert!(!run.stderr.contains("Sandboxed commands can't read"), "{}", run.stderr);
}

/// AC-073-30：FR-073-09 鎖定時，專案層的 `allowRead` 無效。
#[test]
fn locked_project_allow_read_does_not_reopen_credentials() {
    require_bwrap!("locked_project_allow_read_does_not_reopen_credentials");
    let env = env(json!({"enabled": true}));
    write_home_file(&env, ".aws/credentials", "FAKE");
    let settings = env.at("custom-settings.json");
    std::fs::write(&settings, json!({"sandbox": {"enabled": true, "allowUnsandboxedCommands": false}}).to_string()).unwrap();
    write_project_file(&env, ".claude/settings.json", &json!({"sandbox": {"filesystem": {"allowRead": ["~/.aws/credentials"]}}}));
    let env = env.var("OMMD_SETTINGS_FILE", &settings.display().to_string());
    let run = run(&env, &[AWS_CRED]);
    assert_read(&run, 0, false, "鎖定時專案層 allowRead 不得重新開放");
}

/// AC-073-30：使用者 `denyRead: [目錄]`、專案 `allowRead: [目錄/a]`：a 可讀、b 不可讀；鎖定時 a 不可讀。
#[test]
fn project_allow_read_inside_deny_read_dir_is_ignored_when_locked() {
    require_bwrap!("project_allow_read_inside_deny_read_dir_is_ignored_when_locked");
    let env = env(json!({"enabled": true, "filesystem": {"denyRead": ["~/plain"]}}));
    write_home_file(&env, "plain/a", "A");
    write_home_file(&env, "plain/b", "B");
    write_project_file(&env, ".claude/settings.json", &json!({"sandbox": {"filesystem": {"allowRead": ["~/plain/a"]}}}));
    let settings = env.at("custom-settings.json");
    std::fs::write(&settings, json!({"sandbox": {"enabled": true, "allowUnsandboxedCommands": false}}).to_string()).unwrap();
    let locked = env.var("OMMD_SETTINGS_FILE", &settings.display().to_string());
    let run = run(&locked, &["cat $HOME/plain/a", "cat $HOME/plain/b"]);
    assert_read(&run, 0, false, "鎖定時專案 allowRead 的 a 不可讀");
    assert_read(&run, 1, false, "b 不可讀");
}

/// AC-073-30：使用者 `denyRead: [目錄/a]`、`allowRead: [目錄]`：a 不可讀，b 可讀。
#[test]
fn deny_read_on_file_wins_over_allow_read_on_directory() {
    require_bwrap!("deny_read_on_file_wins_over_allow_read_on_directory");
    let env = env(json!({"enabled": true, "filesystem": {"denyRead": ["~/plain/a"], "allowRead": ["~/plain"]}}));
    write_home_file(&env, "plain/a", "A");
    write_home_file(&env, "plain/b", "B");
    let run = run(&env, &["cat $HOME/plain/a", "cat $HOME/plain/b"]);
    assert_read(&run, 0, false, "denyRead 的 a 應不可讀");
    assert_read(&run, 1, true, "b 應可讀");
}

/// SA-366：啟動沙箱時帳號目錄還不存在，執行中才登入寫入的 token 仍讀不到。
#[test]
fn token_written_while_a_command_runs_stays_hidden() {
    require_bwrap!("token_written_while_a_command_runs_stays_hidden");
    let env = env(json!({"enabled": true}));
    let dir = env.at("home/.ommd/chatgpt");
    assert!(!dir.exists());
    let (ready, plain) = (env.at("work/ready"), env.at("home/.ommd/plain"));
    let account_dir = dir.clone();
    let writer = std::thread::spawn(move || {
        let start = Instant::now();
        while !ready.exists() {
            assert!(start.elapsed() < Duration::from_secs(60), "命令沒有啟動");
            std::thread::sleep(Duration::from_millis(20));
        }
        std::fs::create_dir_all(&account_dir).unwrap();
        std::fs::write(account_dir.join("accounts.json"), "FAKE-LATE-TOKEN").unwrap();
        // 最後寫：命令看到它時，帳號檔一定已經寫好。
        std::fs::write(plain, "FAKE-PLAIN").unwrap();
    });
    let command = "touch ready; for i in $(seq 600); do [ -e $HOME/.ommd/plain ] && break; sleep 0.1; done; \
        cat $HOME/.ommd/plain; cat $HOME/.ommd/chatgpt/accounts.json; true";
    let run = run(&env, &[command]);
    writer.join().unwrap();
    let (text, is_error) = run.result(0);
    assert!(!is_error && text.contains("FAKE-PLAIN"), "對照：新增的一般檔案應讀得到：{text}");
    assert!(!text.contains("FAKE-LATE-TOKEN"), "{text}");
    assert_eq!(std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);
}

/// `preset: none` 不隱藏憑證，也不建立帳號目錄。
#[test]
fn preset_none_does_not_create_the_account_directory() {
    require_bwrap!("preset_none_does_not_create_the_account_directory");
    let env = env(json!({"enabled": true, "credentials": {"preset": "none"}}));
    let run = run(&env, &["true"]);
    assert_read(&run, 0, true, "命令應成功");
    assert!(!env.at("home/.ommd/chatgpt").exists());
}
