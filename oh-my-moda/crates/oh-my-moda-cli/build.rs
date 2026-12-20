//! Build script: embeds the source commit of this build as `OMMD_BUILD_COMMIT`
//! (REQ-065 AC-065-01: `ommd doctor` reports the build commit, independent of
//! the cwd it runs in).
//!
//! Source order: `OMMD_BUILD_COMMIT` env (explicit override at build time) →
//! `git rev-parse HEAD` of the source tree → `GITHUB_SHA` (CI without .git) →
//! empty (doctor prints `unknown`).

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=OMMD_BUILD_COMMIT");
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());

    // Rebuild when HEAD moves (new commit, checkout, branch switch).
    for p in git_watch_paths(&manifest_dir) {
        println!("cargo:rerun-if-changed={}", p.display());
    }

    let commit = non_empty_env("OMMD_BUILD_COMMIT")
        .or_else(|| git(&manifest_dir, &["rev-parse", "HEAD"]))
        .or_else(|| non_empty_env("GITHUB_SHA"))
        .unwrap_or_default();
    println!("cargo:rustc-env=OMMD_BUILD_COMMIT={commit}");
}

fn non_empty_env(key: &str) -> Option<String> {
    std::env::var(key).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!s.is_empty()).then_some(s)
}

/// HEAD file, the ref HEAD points at, and packed-refs (worktree-aware via `--git-path`).
fn git_watch_paths(dir: &Path) -> Vec<PathBuf> {
    let mut names = vec!["HEAD".to_string(), "packed-refs".to_string()];
    if let Some(r) = git(dir, &["symbolic-ref", "-q", "HEAD"]) {
        names.push(r);
    }
    names
        .iter()
        .filter_map(|n| git(dir, &["rev-parse", "--git-path", n]))
        .map(|p| {
            let p = PathBuf::from(p);
            if p.is_absolute() { p } else { dir.join(p) }
        })
        .filter(|p| p.exists())
        .collect()
}
