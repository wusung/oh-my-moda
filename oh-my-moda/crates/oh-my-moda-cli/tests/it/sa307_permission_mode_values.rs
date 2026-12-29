//! SA-307（REQ-289）：`--permission-mode` 與設定檔的權限模式值；舊寫法照常生效並警告一次。
#![cfg(unix)]

use std::path::Path;
use std::process::{Command, Output, Stdio};

const VALUES: [&str; 7] = ["default", "manual", "acceptEdits", "plan", "auto", "dontAsk", "bypassPermissions"];

/// 以隔離的 HOME 執行；`settings` 寫入使用者層設定檔。
fn ommd(args: &[&str], settings: Option<&str>) -> Output {
    let home = tempfile::tempdir().unwrap();
    if let Some(text) = settings {
        write(&home.path().join(".ommd/settings.json"), text);
    }
    Command::new(env!("CARGO_BIN_EXE_ommd"))
        .current_dir(home.path())
        .env("HOME", home.path())
        .env("LC_ALL", "C.UTF-8")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_MANAGED_SETTINGS_FILE")
        .stdin(Stdio::null())
        .args(args)
        .output()
        .unwrap()
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// AC-289-01：正式的值沒有警告。
#[test]
fn current_values_are_accepted_silently() {
    for value in VALUES {
        let out = ommd(&["--permission-mode", value, "--version"], None);
        assert!(out.status.success(), "{value}：{}", stderr(&out));
        assert!(!stderr(&out).contains("deprecated"), "{value}：{}", stderr(&out));
    }
}

/// AC-289-01：無法對應的值以 exit 1 結束，訊息與 Claude Code 相同。
#[test]
fn unknown_values_exit_1_and_list_the_choices() {
    for value in ["bogus", "", "accept-edits"] {
        let out = ommd(&["--permission-mode", value, "--version"], None);
        assert_eq!(out.status.code(), Some(1), "{value:?}：{}", stderr(&out));
        let expected = format!(
            "error: option '--permission-mode <mode>' argument '{value}' is invalid. \
             Allowed choices are acceptEdits, auto, bypassPermissions, manual, dontAsk, plan."
        );
        assert!(stderr(&out).contains(&expected), "{value:?}：{}", stderr(&out));
        assert!(stdout(&out).is_empty(), "{value:?}：{}", stdout(&out));
    }
}

/// AC-289-08：舊寫法照常生效，stderr 只有一行警告並附正式寫法，stdout 不含警告。
#[test]
fn old_spellings_work_with_one_warning() {
    for (value, current) in [("accept", "acceptEdits"), ("Manual", "manual"), ("ACCEPTEDITS", "acceptEdits"), ("Plan", "plan")] {
        let out = ommd(&["--permission-mode", value, "--version"], None);
        let err = stderr(&out);
        assert!(out.status.success(), "{value}：{err}");
        assert_eq!(err.matches("deprecated").count(), 1, "{value}：{err}");
        assert!(err.contains(&format!("`--permission-mode {value}`")), "{value}：{err}");
        assert!(err.contains(&format!("use `--permission-mode {current}`")), "{value}：{err}");
        assert!(!stdout(&out).contains("deprecated"), "{value}：{}", stdout(&out));
    }
}
