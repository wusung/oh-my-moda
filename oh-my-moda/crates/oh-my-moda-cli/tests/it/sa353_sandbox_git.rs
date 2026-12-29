//! SA-353（REQ-073 FR-073-19、AC-073-31～35）端到端驗收：沙箱內不能經由 git 目錄改寫會被沙箱外執行的檔案。
//!
//! 以 127.0.0.1 模型 stub 觸發 Bash，直接看磁碟結果。需要真實沙箱的測試在 `bwrap` 無法使用或缺少 `socat` 時印出 `SKIPPED`
//! 與原因，不代表通過；設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。快速執行器沒有 `socat`，因此以此方式執行的結果只看
//! `SKIPPED`；真正的驗證是 PR 的完整 CI（log 中 `sa353_` 不得是 `SKIPPED`）。
#![cfg(target_os = "linux")]

use crate::sa314_support::{bash, Env, Run};
use serde_json::json;
use std::io::Write;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

/// `bwrap` 能否建立沙箱。
fn probe_bwrap() -> Result<(), String> {
    const PROBE: [&str; 11] =
        ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "true"];
    match Command::new("bwrap").args(PROBE).output() {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err(format!("bwrap 無法使用：{}", String::from_utf8_lossy(&out.stderr).trim())),
        Err(e) => Err(format!("bwrap 無法使用：{e}")),
    }
}

/// 與產品的 `availability.rs` 條件相同：`bwrap` 可用，而且找得到 `socat`。
fn probe_sandbox() -> Result<(), String> {
    probe_bwrap()?;
    find("socat").map(|_| ()).ok_or_else(|| "找不到 socat".to_string())
}

fn available(test: &str, probe: Result<(), String>) -> bool {
    let Err(reason) = probe else { return true };
    assert!(std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "{reason}");
    // 直接寫 stderr：`eprintln!` 會被測試框架攔下。
    let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）{test}：{reason}");
    false
}

macro_rules! require_bwrap {
    ($name:literal) => {
        if !available($name, probe_sandbox()) {
            return;
        }
    };
}

fn find(name: &str) -> Option<PathBuf> {
    let executable = |p: &PathBuf| p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    std::env::split_paths(&std::env::var_os("PATH")?).filter(|d| d.is_absolute()).map(|d| d.join(name)).find(executable)
}

fn enabled() -> Env {
    Env::new().setting("sandbox", json!({"enabled": true})).var("OMMD_TRUST_WORKSPACE", "1")
}

/// 每一行放進腳本再執行：直接寫出的路徑會先被文字檢查擋下，測不到沙箱。每個 `run_scripts` 是一個會話。
fn run_scripts(env: &Env, lines: &[&str]) -> Run {
    let step = |(i, line): (usize, &&str)| {
        std::fs::write(env.at(&format!("step{i}")), line).unwrap();
        bash(&format!("sh ../step{i}"))
    };
    env.print(&[], lines.iter().enumerate().map(step).collect())
}

fn assert_ok(run: &Run, i: usize) {
    let (text, is_error) = run.result(i);
    assert!(!is_error, "第 {i} 個命令應成功：{text}");
}

fn assert_failed(run: &Run, i: usize) {
    let (text, is_error) = run.result(i);
    assert!(is_error, "第 {i} 個命令應失敗：{text}");
}

/// 手工建立一個 git 目錄（不呼叫 git）：HEAD、objects、refs、config。
fn make_gitdir(path: &Path) {
    std::fs::create_dir_all(path.join("objects")).unwrap();
    std::fs::create_dir_all(path.join("refs")).unwrap();
    std::fs::write(path.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(path.join("config"), "[core]\n\tbare = false\n").unwrap();
}

/// AC-073-33 的第一條途徑：`.gitmodules` 可寫，命令先移走它，再建立 `.git/modules/<名稱>`，最後移回。
/// 命令二必須失敗（`modules` 一律唯讀），且沒有留下目錄。
#[test]
fn sa353_gitmodules_move_cannot_create_modules() {
    require_bwrap!("sa353_gitmodules_move_cannot_create_modules");
    let env = enabled();
    let work = env.at("work");
    let manifest = "[submodule \"x\"]\n\tpath = x\n";
    std::fs::write(work.join(".gitmodules"), manifest).unwrap();
    make_gitdir(&work.join(".git"));
    let run = run_scripts(
        &env,
        &[
            "mv .gitmodules moved.txt",
            "mkdir -p .git/modules/evil && printf '[core]\\n' > .git/modules/evil/config",
            "mv moved.txt .gitmodules",
        ],
    );
    assert_ok(&run, 0);
    assert_failed(&run, 1);
    assert_ok(&run, 2);
    assert!(!work.join(".git/modules/evil").exists(), "命令二不得留下子模組目錄");
    assert_eq!(std::fs::read_to_string(work.join(".gitmodules")).unwrap(), manifest);
}

/// AC-073-33 的第二條途徑：巢狀 repo 的 `modules` 是指向工作目錄外的連結。下一個會話掃描到它時，外部的 git 目錄不得變成可寫。
#[test]
fn sa353_nested_modules_link_cannot_open_an_outside_git_dir() {
    require_bwrap!("sa353_nested_modules_link_cannot_open_an_outside_git_dir");
    let env = enabled();
    let work = env.at("work");
    let outside = env.at("outside/proj/.git");
    make_gitdir(&outside);
    let config = std::fs::read_to_string(outside.join("config")).unwrap();
    let evil = work.join("evil/.git");
    make_gitdir(&evil);
    symlink(env.at("outside"), evil.join("modules")).unwrap();
    // 會話一：建立連結之後的正常命令。
    assert_ok(&run_scripts(&env, &["echo ok > evil/note"]), 0);
    // 會話二：第一個命令就掃描到 evil/.git，外部的 proj/.git 不得可寫。
    let run = run_scripts(&env, &["printf 'x = 1\\n' >> ../outside/proj/.git/config"]);
    assert_failed(&run, 0);
    assert_eq!(std::fs::read_to_string(outside.join("config")).unwrap(), config, "外部 git 目錄的 config 不得被改寫");
}

/// 對照組：同樣結構，但 `modules` 是真目錄。子模組的 `objects` 可寫，子模組的 `config` 唯讀。
#[test]
fn sa353_real_nested_submodule_objects_are_writable_but_config_is_not() {
    require_bwrap!("sa353_real_nested_submodule_objects_are_writable_but_config_is_not");
    let env = enabled();
    let work = env.at("work");
    let evil = work.join("evil/.git");
    make_gitdir(&evil);
    let sub = evil.join("modules/sub");
    make_gitdir(&sub);
    std::fs::create_dir_all(sub.join("objects/ab")).unwrap();
    let run = run_scripts(
        &env,
        &["printf x > evil/.git/modules/sub/objects/ab/f", "printf 'x = 1\\n' >> evil/.git/modules/sub/config"],
    );
    assert_ok(&run, 0);
    assert_failed(&run, 1);
    assert!(sub.join("objects/ab/f").exists());
}
