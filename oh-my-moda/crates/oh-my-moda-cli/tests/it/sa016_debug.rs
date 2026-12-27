//! SA-016 / REQ-016：`--debug [filter]`、`-d`、`--debug-file <path>` 與 `/debug` 狀態。
//! 只用 `-p "/debug"`（本地處理、不送模型）與隔離 HOME／工作目錄；端點指向不存在的 127.0.0.1 埠。

use std::path::Path;
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn run(cwd: &TempDir, home: &TempDir, args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .current_dir(cwd.path())
        .env("HOME", home.path())
        .env("OMMD_BASE_URL", "http://127.0.0.1:9")
        .env("OMMD_API_KEY", "test-dummy")
        .env("OMMD_MODEL", "mock-model")
        .env_remove("OMMD_AUTH_TOKEN")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("ANTHROPIC_BASE_URL")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("OMD_SETTINGS_FILE")
        .env_remove("OMD_MANAGED_SETTINGS_FILE")
        .stdin(Stdio::null())
        .output()
        .expect("run ommd")
}

fn dirs() -> (TempDir, TempDir) {
    (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap())
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

#[test]
fn debug_flag_is_accepted_and_logs_to_stderr() {
    let (cwd, home) = dirs();
    let out = run(&cwd, &home, &["--debug", "-p", "/debug"]);
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    assert!(out.status.success(), "exit {:?}, stderr: {stderr}", out.status);
    assert!(stdout.contains("Debug mode: enabled"), "{stdout}");
    assert!(stdout.contains("Filter: all categories"), "{stdout}");
    assert!(stdout.contains("Output: stderr"), "{stdout}");
    assert!(stderr.contains("[DEBUG] [startup]"), "{stderr}");
}

#[test]
fn short_d_flag_enables_debug() {
    let (cwd, home) = dirs();
    let out = run(&cwd, &home, &["-d", "-p", "/debug"]);
    assert!(out.status.success(), "stderr: {}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Debug mode: enabled"));
}

#[test]
fn include_filter_hides_other_categories() {
    let (cwd, home) = dirs();
    let out = run(&cwd, &home, &["--debug=hooks,mcp", "-p", "/debug"]);
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    assert!(out.status.success(), "stderr: {stderr}");
    assert!(stdout.contains("Filter: only hooks, mcp"), "{stdout}");
    assert!(!stderr.contains("[DEBUG] [startup]"), "startup must be filtered out: {stderr}");
}

#[test]
fn exclude_filter_keeps_other_categories() {
    let (cwd, home) = dirs();
    let out = run(&cwd, &home, &["--debug=!hooks,!mcp", "-p", "/debug"]);
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    assert!(out.status.success(), "stderr: {stderr}");
    assert!(stdout.contains("Filter: all except hooks, mcp"), "{stdout}");
    assert!(stderr.contains("[DEBUG] [startup]"), "{stderr}");
    assert!(!stderr.contains("[DEBUG] [hooks]") && !stderr.contains("[DEBUG] [mcp]"), "{stderr}");
}

#[test]
fn debug_file_writes_log_and_implies_debug() {
    let (cwd, home) = dirs();
    let log = cwd.path().join("logs/debug.log");
    let out = run(&cwd, &home, &["--debug-file", log.to_str().unwrap(), "-p", "/debug"]);
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    assert!(out.status.success(), "stderr: {stderr}");
    assert!(stdout.contains("Debug mode: enabled"), "{stdout}");
    assert!(stdout.contains(&format!("Output: {}", log.display())), "{stdout}");
    let content = read(&log);
    assert!(content.contains("[DEBUG] [startup]"), "log file: {content:?}");
    assert!(!stderr.contains("[DEBUG]"), "debug lines go to the file, not stderr: {stderr}");
}

#[test]
fn without_debug_status_is_disabled_and_quiet() {
    let (cwd, home) = dirs();
    let out = run(&cwd, &home, &["-p", "/debug"]);
    assert!(out.status.success(), "stderr: {}", text(&out.stderr));
    assert!(text(&out.stdout).contains("Debug mode: disabled"));
    assert!(!text(&out.stderr).contains("[DEBUG]"));
}

#[test]
fn mixed_filter_warns_and_shows_all() {
    let (cwd, home) = dirs();
    let out = run(&cwd, &home, &["--debug=hooks,!mcp", "-p", "/debug"]);
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    assert!(out.status.success(), "stderr: {stderr}");
    assert!(stderr.contains("invalid --debug filter"), "{stderr}");
    assert!(stdout.contains("Filter: all categories"), "{stdout}");
}

#[test]
fn unwritable_debug_file_fails() {
    let (cwd, home) = dirs();
    let blocker = cwd.path().join("file");
    std::fs::write(&blocker, "x").unwrap();
    let bad = blocker.join("debug.log");
    let out = run(&cwd, &home, &["--debug-file", bad.to_str().unwrap(), "-p", "/debug"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("--debug-file"), "{}", text(&out.stderr));
}
