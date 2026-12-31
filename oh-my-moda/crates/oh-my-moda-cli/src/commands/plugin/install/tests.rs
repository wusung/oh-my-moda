use super::*;
use oh_my_moda_agent::skills::SkillDefinition;
use std::path::PathBuf;
use std::time::Duration;

fn test_skill(install: Option<String>) -> SkillDefinition {
    SkillDefinition {
        name: "test-plugin".to_string(),
        description: String::new(),
        dir: PathBuf::from("/tmp/test-plugin"),
        script_path: None,
        timeout: Duration::from_secs(30),
        install,
        body: String::new(),
    }
}

/// 彙整成 `--json` 的 (commandPrinted, commandFailed)。
async fn run_install_commands(skills: &[SkillDefinition]) -> (bool, bool) {
    let (printed, failed) = run_each_install_command(skills).await;
    (printed, !failed.is_empty())
}

/// 會啟動 `sh` 的測試須持有此鎖：mcp 測試切換並刪除行程的目前目錄時，
/// `sh` 會在 stderr 印出 getcwd 錯誤，使 commandPrinted 誤為 true（D-129）。
fn lock_cwd() -> std::sync::MutexGuard<'static, ()> {
    crate::commands::mcp::TEST_CWD_MUTEX.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn no_install_command_yields_both_false() {
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let (printed, failed) = rt.block_on(run_install_commands(&[test_skill(None)]));
    assert!(!printed, "commandPrinted 應為 false");
    assert!(!failed, "commandFailed 應為 false");
}

#[test]
fn multiple_skills_without_install_command_yields_both_false() {
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let (printed, failed) = rt.block_on(run_install_commands(&[
        test_skill(None),
        test_skill(None),
    ]));
    assert!(!printed);
    assert!(!failed);
}

#[test]
fn install_command_writing_stderr_sets_command_printed() {
    let _cwd = lock_cwd();
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let (printed, failed) = rt.block_on(run_install_command(
        "echo install-message >&2",
        Duration::from_secs(30),
    ));
    assert!(printed, "stderr 有寫入時 commandPrinted 應為 true");
    assert!(!failed, "正常退出時 commandFailed 應為 false");
}

/// D-225（FR-320-06）：安裝命令維持 `sh`，不用 Bash 工具選用的 bash。
#[cfg(target_os = "linux")]
#[test]
fn install_command_keeps_using_sh() {
    const EXE: &str = "readlink /proc/$$/exe; :";
    let _cwd = lock_cwd();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("shell");
    let command = format!("{{ {EXE}; }} > '{}'", file.display());
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    assert_eq!(rt.block_on(run_install_command(&command, Duration::from_secs(30))), (false, false));
    let sh = std::process::Command::new("sh").args(["-c", EXE]).output().unwrap();
    assert_eq!(std::fs::read(file).unwrap(), sh.stdout);
}

#[test]
fn install_command_exit_one_sets_command_failed() {
    let _cwd = lock_cwd();
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let (printed, failed) = rt.block_on(run_install_command("exit 1", Duration::from_secs(30)));
    assert!(!printed, "無 stderr 寫入時 commandPrinted 應為 false");
    assert!(failed, "exit 1 時 commandFailed 應為 true");
}

#[test]
fn install_command_stderr_and_exit_one_sets_both() {
    let _cwd = lock_cwd();
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let (printed, failed) = rt.block_on(run_install_command(
        "echo install-message >&2; exit 1",
        Duration::from_secs(30),
    ));
    assert!(printed);
    assert!(failed);
}

#[test]
fn install_command_timed_out_sets_command_failed() {
    let _cwd = lock_cwd();
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let start = std::time::Instant::now();
    let (printed, failed) = rt.block_on(run_install_command("sleep 10", Duration::from_millis(200)));
    let elapsed = start.elapsed();
    assert!(!printed, "逾時 kill 且無 stderr 寫入時 commandPrinted 應為 false");
    assert!(failed, "逾時 kill 時 commandFailed 應為 true");
    assert!(
        elapsed < Duration::from_secs(5),
        "應在逾時後不久即返回，實際花費 {elapsed:?}"
    );
}

#[test]
fn install_command_exit_zero_no_stderr_both_false() {
    let _cwd = lock_cwd();
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let (printed, failed) = rt.block_on(run_install_command("exit 0", Duration::from_secs(30)));
    assert!(!printed);
    assert!(!failed);
}

#[test]
fn run_install_commands_aggregates_any_failure() {
    let _cwd = lock_cwd();
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let (printed, failed) = rt.block_on(run_install_commands(&[
        test_skill(Some("exit 0".to_string())),
        test_skill(Some("exit 1".to_string())),
    ]));
    assert!(!printed);
    assert!(failed, "任一命令失敗即 commandFailed 為 true");
}

#[test]
fn run_install_commands_aggregates_any_printed() {
    let _cwd = lock_cwd();
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let (printed, failed) = rt.block_on(run_install_commands(&[
        test_skill(Some("echo noise >&2".to_string())),
        test_skill(None),
    ]));
    assert!(printed, "任一命令寫入 stderr 即 commandPrinted 為 true");
    assert!(!failed);
}
