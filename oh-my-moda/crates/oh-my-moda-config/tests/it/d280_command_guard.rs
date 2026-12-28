//! D-280 CI 防護測試：確保產品程式碼不直接呼叫 `Command::new` /
//! `tokio::process::Command::new`。所有對外部程式的啟動都必須走
//! `env::subprocess::sensitive_command` / `sensitive_tokio_command`，例外
//! 僅逐檔列出。
//!
//! 掃描 `crates/*/src`（排除 `build.rs` 與 `tests/`），找到非例外者則測試失敗。
//! 另外斷言 `ommd_self_command(` 僅可出現在 daemon.rs、respawn.rs、attach.rs
//! 與定義處 subprocess.rs。

use std::path::{Path, PathBuf};
use std::fs;

/// 三個再啟動 ommd 自己的入口，需保留金鑰（Scope 2），使用 ommd_self_command。
/// 每個檔逐筆列出，不整個檔案放行。
const OMD_SELF_EXCEPTIONS: &[&str] = &[
    "crates/oh-my-moda-cli/src/commands/background/daemon.rs",
    "crates/oh-my-moda-cli/src/commands/background/respawn.rs",
    "crates/oh-my-moda-cli/src/commands/background/attach.rs",
];

fn skip_tests_dir(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    name == "tests.rs" || name.ends_with("_tests.rs")
}

fn is_exception_file(path: &Path) -> bool {
    path.ends_with("crates/oh-my-moda-config/src/env/subprocess.rs")
}

fn scan_file(path: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(path) else { return Vec::new() };
    let mut hits = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        if trimmed.contains("Command::new(") || trimmed.contains("tokio::process::Command::new(") {
            hits.push(format!("{}:{}", path.display(), i + 1));
        }
    }
    hits
}

fn scan_ommd_self_usage(path: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(path) else { return Vec::new() };
    let mut hits = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        if trimmed.contains("ommd_self_command(") {
            hits.push(format!("{}:{}", path.display(), i + 1));
        }
    }
    hits
}

fn collect_violations(dir: &Path, violations: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) == Some("tests") {
                continue;
            }
            collect_violations(&path, violations);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            if path.file_name().and_then(|n| n.to_str()) == Some("build.rs") {
                continue;
            }
            if skip_tests_dir(&path) {
                continue;
            }
            violations.extend(scan_file(&path));
        }
    }
}

#[test]
fn no_direct_command_new_outside_exceptions() {
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf();
    let crates_dir = workspace_root.join("crates");

    let mut violations = Vec::new();
    let mut file_count = 0;
    for entry in fs::read_dir(&crates_dir).unwrap() {
        let Ok(entry) = entry else { continue };
        let crate_dir = entry.path();
        if !crate_dir.is_dir() { continue; }
        let src_dir = crate_dir.join("src");
        if !src_dir.is_dir() { continue; }
        collect_violations(&src_dir, &mut violations);
        file_count += 1;
    }

    assert!(
        file_count > 0,
        "D-280: 掃描不到任何 crate src 目錄，路徑可能錯誤",
    );

    // 例外：subprocess.rs 本身定義了三個函式，會出現在掃描中但允許。
    violations.retain(|v| !is_exception_file(Path::new(v.split(':').next().unwrap())));

    violations.sort();
    violations.dedup();

    assert!(
        violations.is_empty(),
        "D-280: 以下檔案直接呼叫 Command::new / tokio::process::Command::new，必須改用 sensitive_command / sensitive_tokio_command / ommd_self_command：\n{}",
        violations.join("\n")
    );
}

#[test]
fn ommd_self_command_only_in_exceptions() {
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf();
    let crates_dir = workspace_root.join("crates");

    let mut violations = Vec::new();
    for entry in fs::read_dir(&crates_dir).unwrap() {
        let Ok(entry) = entry else { continue };
        let crate_dir = entry.path();
        if !crate_dir.is_dir() { continue; }
        let src_dir = crate_dir.join("src");
        if !src_dir.is_dir() { continue; }
        collect_ommd_self(&src_dir, &mut violations);
    }

    // 允許的檔：subprocess.rs（定義處）+ 三個例外檔
    let allowed: Vec<&str> = OMD_SELF_EXCEPTIONS
        .iter()
        .chain(std::iter::once(&"crates/oh-my-moda-config/src/env/subprocess.rs"))
        .copied()
        .collect();

    violations.retain(|v| {
        let file = v.split(':').next().unwrap();
        !allowed.iter().any(|a| file.ends_with(*a))
    });

    violations.sort();
    violations.dedup();

    assert!(
        violations.is_empty(),
        "D-280: ommd_self_command 只能出現在 daemon.rs/respawn.rs/attach.rs 與 subprocess.rs 定義處：\n{}",
        violations.join("\n")
    );
}

fn collect_ommd_self(dir: &Path, violations: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) == Some("tests") {
                continue;
            }
            collect_ommd_self(&path, violations);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            if path.file_name().and_then(|n| n.to_str()) == Some("build.rs") {
                continue;
            }
            if skip_tests_dir(&path) {
                continue;
            }
            violations.extend(scan_ommd_self_usage(&path));
        }
    }
}
