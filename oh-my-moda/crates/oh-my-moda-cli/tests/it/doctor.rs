//! Integration tests for `ommd doctor` (REQ-065).
//!
//! Runs the real `ommd doctor` binary. `cargo run` is blocked locally by
//! cargo-gate (builds are done by GitHub Actions); `cargo test` is the
//! permitted local path, which is what these tests use.

use assert_cmd::Command;
use std::path::Path;

/// Commit embedded by `build.rs` (rustc-env applies to every target of the crate).
const BUILD_COMMIT: &str = env!("OMMD_BUILD_COMMIT");

fn doctor(cwd: &Path, envs: &[(&str, &str)]) -> String {
    // 每次呼叫用獨立的 tempdir 做 HOME，並拿掉 XDG_* 與 CLAUDE_CONFIG_DIR，
    // 讓 doctor 讀到的是隔離的本機設定，而非執行者的真實 HOME。
    // `home` 變數須活到 `cmd.assert()` 之後（命令結束前目錄不可被刪除）。
    let home = tempfile::tempdir().unwrap();
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.arg("doctor")
        .current_dir(cwd)
        .env("HOME", home.path())
        .env_remove("OMMD_COMMIT")
        .env_remove("DISABLE_AUTOUPDATER")
        .env_remove("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC")
        .env_remove("CLAUDE_CONFIG_DIR")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_STATE_HOME")
        .env_remove("XDG_DATA_HOME")
        .env_remove("XDG_CACHE_HOME");
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let out = cmd.assert().success().get_output().stdout.clone();
    String::from_utf8(out).unwrap()
}

fn line<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find(|l| l.starts_with(key))
        .unwrap_or_else(|| panic!("missing line {key:?} in:\n{text}"))
}

fn git(dir: &Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?} failed");
}

#[test]
fn doctor_commit_is_build_commit_regardless_of_cwd() {
    // AC-065-01: Commit is the build commit, not the HEAD of the cwd repo.
    assert!(BUILD_COMMIT.len() >= 12, "build commit not embedded");
    let expected = format!("Commit: {}", &BUILD_COMMIT[..12]);

    let plain = tempfile::tempdir().unwrap();
    assert_eq!(line(&doctor(plain.path(), &[]), "Commit:"), expected);

    let repo = tempfile::tempdir().unwrap();
    git(repo.path(), &["init", "-q"]);
    git(
        repo.path(),
        &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "--allow-empty", "-m", "fixture"],
    );
    assert_eq!(line(&doctor(repo.path(), &[]), "Commit:"), expected);
}

#[test]
fn doctor_prints_identity_and_checks() {
    // AC-065-01 / AC-065-02.
    let cwd = tempfile::tempdir().unwrap();
    let text = doctor(cwd.path(), &[("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")]);
    for key in [
        "Running: ", "Commit: ", "Platform: ", "Path: ", "Config install method: ",
        "Search: ", "Auto-updates: ", "Auto-update channel: ", "Last update attempt: ",
        "Managed settings (remote): ", "Organization policy: ",
        "- Listener: ", "- Authorized keys: ", "- Subscription verification: ", "- Feature flags: ",
    ] {
        line(&text, key);
    }
    for section in ["API connectivity", "Remote Control", "This machine"] {
        assert!(text.lines().any(|l| l == section), "missing section {section}:\n{text}");
    }
}

#[test]
fn doctor_disables_traffic_tests_when_env_set() {
    // AC-065-03: Auto-updates: disabled and no API connectivity test.
    let cwd = tempfile::tempdir().unwrap();
    let text = doctor(cwd.path(), &[("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")]);
    assert!(line(&text, "Auto-updates:").starts_with("Auto-updates: disabled"));
    assert!(text.lines().any(|l| l == "- Not tested: CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC is set"));
}

#[test]
fn doctor_auto_updates_and_search_follow_conditions() {
    // AC-065-02: Auto-updates reads DISABLE_AUTOUPDATER; Search runs a real probe.
    let cwd = tempfile::tempdir().unwrap();
    let text = doctor(cwd.path(), &[("DISABLE_AUTOUPDATER", "1"), ("OMMD_BASE_URL", "http://127.0.0.1:9")]);
    assert_eq!(line(&text, "Auto-updates:"), "Auto-updates: disabled (set by env: DISABLE_AUTOUPDATER)");
    assert_eq!(line(&text, "Search:"), "Search: OK (bundled)");

    let missing = cwd.path().join("no-such-tmp");
    let text = doctor(cwd.path(), &[("TMPDIR", missing.to_str().unwrap()), ("OMMD_BASE_URL", "http://127.0.0.1:9")]);
    assert!(line(&text, "Search:").starts_with("Search: failed ("), "{text}");
    assert!(text.contains("1 installation issue found.") || text.contains("2 installation issues found."));
}

#[test]
fn doctor_output_follows_format_rules() {
    // AC-065-04: REQ-065「格式規則」table.
    let cwd = tempfile::tempdir().unwrap();
    let text = doctor(cwd.path(), &[("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")]);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "ommd doctor");
    assert_eq!(lines[1], "");
    assert!(!text.contains("===") && !text.contains("---"));
    assert!(!text.contains('└') && !text.contains('├') && !text.contains('•'));
    assert!(!text.contains("\n\n\n"), "sections separated by exactly one blank line");
    for l in &lines {
        assert_eq!(*l, l.trim_end(), "trailing whitespace: {l:?}");
        assert!(!l.starts_with(' '), "indented line: {l:?}");
        assert!(!l.contains(" - ") && !l.contains(" -- "), "use em dash: {l:?}");
        if let Some((_, value)) = l.split_once(": ") {
            for word in ["yes", "no", "true", "false"] {
                assert_ne!(value, word, "boolean word in {l:?}");
            }
            assert!(!l.ends_with('.'), "Key: value line ends with period: {l:?}");
        }
    }
    let n = lines.len();
    assert_eq!(lines[n - 3], "No installation issues found.");
    assert_eq!(lines[n - 2], "");
    assert!(lines[n - 1].ends_with('.'));
}

/// `doctor` 讀取 `HOME` 的設定；測試預設使用空的暫存 `HOME`，不受執行者的真實設定影響。
#[test]
fn doctor_ignores_the_real_home() {
    const BROKEN: &str = "settings 檔無法解析";
    let cwd = tempfile::tempdir().unwrap();
    let isolated = doctor(cwd.path(), &[]);
    assert!(!isolated.contains(BROKEN), "{isolated}");

    // 對照組：指定含無效設定檔的 HOME，警告會列出該檔。
    let home = tempfile::tempdir().unwrap();
    let settings = home.path().join(".claude/settings.json");
    std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
    std::fs::write(&settings, "{").unwrap();
    let text = doctor(cwd.path(), &[("HOME", home.path().to_str().unwrap())]);
    let line = text.lines().find(|l| l.contains(BROKEN)).unwrap_or_else(|| panic!("沒有警告：{text}"));
    assert!(line.contains(settings.to_str().unwrap()), "{line}");
}
