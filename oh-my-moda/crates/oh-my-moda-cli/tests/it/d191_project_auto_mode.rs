//! D-191：專案設定檔的 `autoMode` 規則一律不採用。
//! 驗證 `auto-mode config` / `auto-mode defaults` / `auto-mode critique` 與除錯紀錄。
//! 改變環境變數與目前目錄，故開頭使用 `crate::isolated::isolated!();`。

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::json;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const MARK_PROJECT: &str = "MARK-PROJECT";
const MARK_LOCAL: &str = "MARK-LOCAL";
const MARK_OMMD: &str = "MARK-OMMD";
const MARK_OK: &str = "MARK-OK";

/// 保存 TempDir，內含 home/.ommd、home/.claude、proj/.claude、managed.json（`{}`）。
struct ProjectSandbox {
    _dir: tempfile::TempDir,
    root: PathBuf,
    proj: PathBuf,
    home: PathBuf,
}

impl ProjectSandbox {
    fn new() -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-d191-").tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let home = root.join("home");
        let proj = root.join("proj");
        fs::create_dir_all(home.join(".ommd")).unwrap();
        fs::create_dir_all(proj.join(".claude")).unwrap();
        fs::create_dir_all(home.join(".claude")).unwrap();
        fs::write(root.join("managed.json"), "{}").unwrap();
        Self { _dir: dir, root, proj, home }
    }

    fn proj_join(&self, p: &str) -> PathBuf {
        self.proj.join(p)
    }

    fn home_join(&self, p: &str) -> PathBuf {
        self.home.join(p)
    }
}

/// 執行 ommd：env_clear() 後只設 PATH、HOME、OMMD_MANAGED_SETTINGS_FILE、
/// OMMD_BASE_URL=http://127.0.0.1:1、OMMD_AUTH_TOKEN=test-fake-token、
/// OMMD_MODEL=m、CLAUDE_CODE_MAX_RETRIES=1；stdin 用 Stdio::null()。
fn run(sandbox: &ProjectSandbox, args: &[&str]) -> (String, String, std::process::ExitStatus) {
    let mut cmd = Command::new(BIN);
    cmd.env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", sandbox.home_join(""))
        .env("OMMD_MANAGED_SETTINGS_FILE", sandbox.root.join("managed.json"))
        .env("OMMD_BASE_URL", "http://127.0.0.1:1")
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "m")
        .env("CLAUDE_CODE_MAX_RETRIES", "1")
        .stdin(Stdio::null())
        .current_dir(&sandbox.proj)
        .args(args);
    let out = cmd.output().expect("spawn ommd");
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
        out.status,
    )
}

/// 同 `run`，但多設定一個額外環境變數。
fn run_with_env(sandbox: &ProjectSandbox, args: &[&str], key: &str, val: &str) -> (String, String, std::process::ExitStatus) {
    let mut cmd = Command::new(BIN);
    cmd.env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", sandbox.home_join(""))
        .env("OMMD_MANAGED_SETTINGS_FILE", sandbox.root.join("managed.json"))
        .env("OMMD_BASE_URL", "http://127.0.0.1:1")
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "m")
        .env("CLAUDE_CODE_MAX_RETRIES", "1")
        .env(key, val)
        .stdin(Stdio::null())
        .current_dir(&sandbox.proj)
        .args(args);
    let out = cmd.output().expect("spawn ommd");
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
        out.status,
    )
}

/// 寫三個專案檔，各放四類規則（在 `autoMode` 層下），標記依序為 MARK-PROJECT / MARK-LOCAL / MARK-OMMD。
fn write_project_files(sandbox: &ProjectSandbox) {
    let rule = |mark: &str| {
        json!({
            "autoMode": {
                "environment": [format!("{mark} env")],
                "allow": [format!("{mark} allow")],
                "soft_deny": [format!("{mark} soft")],
                "hard_deny": [format!("{mark} hard")],
            }
        })
    };
    fs::write(
        sandbox.proj_join(".claude/settings.json"),
        serde_json::to_string(&rule(MARK_PROJECT)).unwrap(),
    )
    .unwrap();
    fs::write(
        sandbox.proj_join(".claude/settings.local.json"),
        serde_json::to_string(&rule(MARK_LOCAL)).unwrap(),
    )
    .unwrap();
    fs::write(
        sandbox.proj_join("ommd.json"),
        serde_json::to_string(&rule(MARK_OMMD)).unwrap(),
    )
    .unwrap();
}

#[test]
fn d191_project_auto_mode_not_adopted() {
    crate::isolated::isolated!();
    let sandbox = ProjectSandbox::new();
    write_project_files(&sandbox);

    // auto-mode config 與 auto-mode defaults 相同；加 OMMD_TRUST_WORKSPACE=1 結果相同。
    let (out, _, status) = run(&sandbox, &["auto-mode", "config"]);
    assert!(status.success(), "stderr: {}", out); // stdout 為 config 輸出
    let defaults = run(&sandbox, &["auto-mode", "defaults"]).0;
    assert_eq!(out.trim(), defaults.trim());

    // 加 OMMD_TRUST_WORKSPACE=1，結果應相同。
    let (out_trust, _, status_trust) = run_with_env(&sandbox, &["auto-mode", "config"], "OMMD_TRUST_WORKSPACE", "1");
    assert!(status_trust.success(), "stderr: {}", out_trust);
    assert_eq!(out_trust.trim(), defaults.trim());

    // auto-mode critique 結束成功，stdout 含「無需評估」（端點連不到，若送出請求就會失敗）。
    let (out, _, status) = run(&sandbox, &["auto-mode", "critique"]);
    assert!(status.success(), "stderr: {}", out);
    assert!(out.contains("無需評估"), "stdout: {}", out);
}

#[test]
fn d191_other_sources_adopted() {
    crate::isolated::isolated!();
    // 使用者層、managed.json、--settings custom.json、OMMD_SETTINGS_FILE 各放 MARK-OK。
    // 每次用新的沙盒：config stdout 含 MARK-OK，不含三個專案標記。

    // 使用者層：home/.ommd/settings.json（實際為 ~/.ommd/settings.json）
    {
        let sandbox = ProjectSandbox::new();
        write_project_files(&sandbox);
        fs::write(
            sandbox.home_join(".ommd/settings.json"),
            json!({"autoMode": {"allow": [MARK_OK]}}).to_string(),
        )
        .unwrap();
        let (out, _, status) = run(&sandbox, &["auto-mode", "config"]);
        assert!(status.success(), "stderr: {}", out);
        assert!(out.contains(MARK_OK), "stdout: {}", out);
        assert!(!out.contains(MARK_PROJECT), "stdout: {}", out);
        assert!(!out.contains(MARK_LOCAL), "stdout: {}", out);
        assert!(!out.contains(MARK_OMMD), "stdout: {}", out);
    }

    // managed.json
    {
        let sandbox = ProjectSandbox::new();
        write_project_files(&sandbox);
        fs::write(
            sandbox.root.join("managed.json"),
            json!({"autoMode": {"allow": [MARK_OK]}}).to_string(),
        )
        .unwrap();
        let (out, _, status) = run(&sandbox, &["auto-mode", "config"]);
        assert!(status.success(), "stderr: {}", out);
        assert!(out.contains(MARK_OK), "stdout: {}", out);
        assert!(!out.contains(MARK_PROJECT), "stdout: {}", out);
        assert!(!out.contains(MARK_LOCAL), "stdout: {}", out);
        assert!(!out.contains(MARK_OMMD), "stdout: {}", out);
    }

    // --settings custom.json（全域旗標，要放在 auto-mode 前面；檔案放 proj/）
    {
        let sandbox = ProjectSandbox::new();
        write_project_files(&sandbox);
        fs::write(
            sandbox.proj_join("custom.json"),
            json!({"autoMode": {"allow": [MARK_OK]}}).to_string(),
        )
        .unwrap();
        let (out, _, status) = run(&sandbox, &["--settings", "custom.json", "auto-mode", "config"]);
        assert!(status.success(), "stderr: {}", out);
        assert!(out.contains(MARK_OK), "stdout: {}", out);
        assert!(!out.contains(MARK_PROJECT), "stdout: {}", out);
        assert!(!out.contains(MARK_LOCAL), "stdout: {}", out);
        assert!(!out.contains(MARK_OMMD), "stdout: {}", out);
    }

    // 環境變數 OMMD_SETTINGS_FILE
    {
        let sandbox = ProjectSandbox::new();
        write_project_files(&sandbox);
        fs::write(
            sandbox.root.join("env_settings.json"),
            json!({"autoMode": {"allow": [MARK_OK]}}).to_string(),
        )
        .unwrap();
        let mut cmd = Command::new(BIN);
        cmd.env_clear()
            .env("PATH", std::env::var("PATH").unwrap_or_default())
            .env("HOME", sandbox.home_join(""))
            .env("OMMD_MANAGED_SETTINGS_FILE", sandbox.root.join("managed.json"))
            .env("OMMD_BASE_URL", "http://127.0.0.1:1")
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "m")
            .env("CLAUDE_CODE_MAX_RETRIES", "1")
            .env("OMMD_SETTINGS_FILE", sandbox.root.join("env_settings.json"))
            .stdin(Stdio::null())
            .current_dir(&sandbox.proj)
            .args(["auto-mode", "config"]);
        let out = cmd.output().expect("spawn ommd");
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(out.status.success(), "stderr: {}", stdout);
        assert!(stdout.contains(MARK_OK), "stdout: {}", stdout);
        assert!(!stdout.contains(MARK_PROJECT), "stdout: {}", stdout);
        assert!(!stdout.contains(MARK_LOCAL), "stdout: {}", stdout);
        assert!(!stdout.contains(MARK_OMMD), "stdout: {}", stdout);
    }
}

#[test]
fn d191_same_file_treated_as_user_layer() {
    crate::isolated::isolated!();
    // (a) 工作目錄就是 HOME，規則只寫在 home/.claude/settings.json；config 含該檔標記。
    {
        let sandbox = ProjectSandbox::new();
        fs::write(
            sandbox.home_join(".claude/settings.json"),
            json!({"autoMode": {"allow": [MARK_OK]}}).to_string(),
        )
        .unwrap();
        let mut cmd = Command::new(BIN);
        cmd.env_clear()
            .env("PATH", std::env::var("PATH").unwrap_or_default())
            .env("HOME", sandbox.home_join(""))
            .env("OMMD_MANAGED_SETTINGS_FILE", sandbox.root.join("managed.json"))
            .env("OMMD_BASE_URL", "http://127.0.0.1:1")
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "m")
            .env("CLAUDE_CODE_MAX_RETRIES", "1")
            .stdin(Stdio::null())
            .current_dir(sandbox.home_join(""))
            .args(["auto-mode", "config"]);
        let out = cmd.output().expect("spawn ommd");
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(out.status.success(), "stderr: {}", stdout);
        assert!(stdout.contains(MARK_OK), "stdout: {}", stdout);
    }

    // (b) --settings ommd.json 指定專案檔；config 含該檔標記。
    {
        let sandbox = ProjectSandbox::new();
        write_project_files(&sandbox);
        // 把 ommd.json 改成含 MARK_OK，且 --settings 指向它。
        fs::write(
            sandbox.proj_join("ommd.json"),
            json!({"autoMode": {"allow": [MARK_OK]}}).to_string(),
        )
        .unwrap();
        let (out, _, status) = run(&sandbox, &["--settings", "ommd.json", "auto-mode", "config"]);
        assert!(status.success(), "stderr: {}", out);
        assert!(out.contains(MARK_OK), "stdout: {}", out);
    }
}

#[test]
fn d191_debug_log_ignored_auto_mode_lines() {
    crate::isolated::isolated!();
    let sandbox = ProjectSandbox::new();
    write_project_files(&sandbox);

    let debug_file = sandbox.root.join("debug.log");
    let (out, err, status) = run(
        &sandbox,
        &["--debug-file", debug_file.to_str().unwrap(), "auto-mode", "config"],
    );
    assert!(status.success(), "stdout: {}\nstderr: {}", out, err);

    let log = fs::read_to_string(&debug_file).expect("讀除錯檔");
    let ignored_lines: Vec<&str> = log.lines().filter(|l| l.contains("ignored autoMode")).collect();
    assert_eq!(
        ignored_lines.len(),
        3,
        "ignored autoMode 行應剛好 3 行，實際：{ignored_lines:?}"
    );
    for p in [
        sandbox.proj_join(".claude/settings.json"),
        sandbox.proj_join(".claude/settings.local.json"),
        sandbox.proj_join("ommd.json"),
    ] {
        let canon = p.canonicalize().unwrap();
        assert!(
            log.contains(canon.to_str().unwrap()),
            "log 應含路徑 {canon:?}，log: {log}"
        );
    }
    assert!(!log.contains("MARK-"), "除錯紀錄不得含規則內容：{log}");
    assert!(!out.contains("ignored autoMode"), "stdout 不得提示：{out}");
    assert!(!err.contains("ignored autoMode"), "stderr 不得提示：{err}");

    // 專案檔都沒有 autoMode 時是 0 行。
    let sandbox2 = ProjectSandbox::new();
    let debug_file2 = sandbox2.root.join("debug2.log");
    let (_, _, status2) = run(
        &sandbox2,
        &["--debug-file", debug_file2.to_str().unwrap(), "auto-mode", "config"],
    );
    assert!(status2.success());
    let log2 = fs::read_to_string(&debug_file2).unwrap_or_default();
    assert_eq!(
        log2.lines().filter(|l| l.contains("ignored autoMode")).count(),
        0,
        "無 autoMode 時應為 0 行：{log2}"
    );
}
