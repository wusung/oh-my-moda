//! D-368（REQ-303 FR-303-D368-2）：ommd 內部呼叫的 `git`／`gh` 不帶
//! `OMMD_CUSTOM_HEADERS`／`ANTHROPIC_CUSTOM_HEADERS`（API 金鑰同樣移除），
//! 但 Bash／hook／stdio MCP 照 CC 保留自訂標頭（單元測試見
//! `crates/oh-my-moda-config/src/env/subprocess/tests.rs`）。
//!
//! 用 PATH 上的假執行檔把子行程的完整環境寫入日誌，再判斷變數是否存在。
#![cfg(unix)]

use std::env;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// 建立假執行檔：把子行程的完整環境寫入 `log`，結束碼 0。回傳放在 PATH 前端的目錄。
fn fake_bin(dir: &Path, name: &str, log: &Path) -> std::ffi::OsString {
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let script = format!(
        "#!/bin/sh\nenv > '{log}'\nexit 0\n",
        log = log.display()
    );
    let exe = bin.join(name);
    fs::write(&exe, script).unwrap();
    fs::set_permissions(&exe, Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        bin.display(),
        env::var("PATH").unwrap_or_default()
    );
    path.into()
}

// AC-303-D368-2：內部 git 不帶自訂標頭與 API 金鑰，保留 ANTHROPIC_BASE_URL。
#[test]
fn internal_git_drops_custom_headers() {
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let log = d.join("git.env");
    let path = fake_bin(d, "git", &log);
    unsafe {
        env::set_var("OMMD_CUSTOM_HEADERS", "X-Secret: 1");
        env::set_var("ANTHROPIC_CUSTOM_HEADERS", "X-Secret2: 2");
        env::set_var("ANTHROPIC_API_KEY", "sk-secret");
        env::set_var("ANTHROPIC_BASE_URL", "https://example.com");
    }
    let mut cmd = oh_my_moda_agent::repo_git::command(d, &["rev-parse", "--git-dir"]).unwrap();
    cmd.env("PATH", path);
    let _ = cmd.output();
    let environ = fs::read_to_string(&log).unwrap_or_default();
    assert!(!environ.contains("OMMD_CUSTOM_HEADERS"), "{environ}");
    assert!(!environ.contains("ANTHROPIC_CUSTOM_HEADERS"), "{environ}");
    assert!(!environ.contains("ANTHROPIC_API_KEY"), "{environ}");
    assert!(environ.contains("ANTHROPIC_BASE_URL"), "{environ}");
}

// 內部 gh／glab 同樣不帶自訂標頭（經 ReviewEnv）。
#[test]
fn internal_gh_drops_custom_headers() {
    crate::isolated::isolated!();
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let log = d.join("gh.env");
    let path = fake_bin(d, "gh", &log);
    unsafe {
        env::set_var("OMMD_CUSTOM_HEADERS", "X-Secret: 1");
        env::set_var("ANTHROPIC_CUSTOM_HEADERS", "X-Secret2: 2");
    }
    let mut env = oh_my_moda_agent::code_review::git::ReviewEnv::new(d);
    env.path_env = Some(path);
    let out = env.run("gh", &["version"]).expect("gh 執行");
    assert!(out.ok, "{:?}", out);
    let environ = fs::read_to_string(&log).unwrap_or_default();
    assert!(!environ.contains("OMMD_CUSTOM_HEADERS"), "{environ}");
    assert!(!environ.contains("ANTHROPIC_CUSTOM_HEADERS"), "{environ}");
}
