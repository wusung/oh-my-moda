//! SA-353（REQ-073 FR-073-19、AC-073-31～35）：linked worktree 與 `denyWrite` 的端到端驗收。
//!
//! 主 repo 在 `main`，工作目錄 `work` 是它的 linked worktree（`work` 是 Env 建立的空目錄，`git worktree add` 可直接使用）。
//! 作業系統層級的結果需要真實沙箱；`bwrap` 或 `socat` 不可用時印出 `SKIPPED`（見 `sa353_sandbox_git.rs`）。
#![cfg(target_os = "linux")]

use crate::sa314_support::Env;
use crate::sa353_sandbox_git::{assert_failed, assert_ok, available, enabled, make_gitdir, probe_sandbox, run_scripts, sandbox_with};
use serde_json::json;
use std::path::Path;
use std::process::Command;

/// 在 `dir` 執行 git（不讀真實 `~/.gitconfig`，使用測試用身分）。
fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

/// 主 repo 有一個提交；`work` 是它的 linked worktree。回傳 `(env, main)`，沙箱的工作目錄是 `work`。
fn linked_worktree(env: Env) -> (Env, std::path::PathBuf) {
    let main = env.at("main");
    std::fs::create_dir_all(&main).unwrap();
    std::fs::write(main.join("f"), "f\n").unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["add", "f"]);
    git(&main, &["commit", "-qm", "init"]);
    git(&main, &["worktree", "add", "-q", env.at("work").to_str().unwrap(), "-b", "wb"]);
    let env = env
        .var("GIT_CONFIG_GLOBAL", "/dev/null")
        .var("GIT_CONFIG_NOSYSTEM", "1")
        .var("GIT_AUTHOR_NAME", "t")
        .var("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .var("GIT_COMMITTER_NAME", "t")
        .var("GIT_COMMITTER_EMAIL", "t@example.invalid");
    (env, main)
}

/// linked worktree 內 `git add`、`commit`、`branch` 成功；主工作樹的檔案與主 git 目錄的 `config`、`commondir`、`gitdir`、
/// `config.worktree`、`modules/<名稱>/config` 寫入失敗；`modules/<名稱>/objects` 成功（對照）。
/// 反向驗證：拿掉 `protected_in_worktree` 的對應項，該行命令會成功，本測試失敗；拿掉 `own/modules` 的 modules 保護，
/// `mkdir` 會成功。
#[test]
fn sa353_linked_worktree_commits_and_main_checkout_stays_read_only() {
    if !available("sa353_linked_worktree_commits_and_main_checkout_stays_read_only", probe_sandbox()) {
        return;
    }
    let (env, main) = linked_worktree(Env::new().setting("sandbox", json!({"enabled": true})).var("OMMD_TRUST_WORKSPACE", "1"));
    let own = main.join(".git/worktrees/work");
    make_gitdir(&own.join("modules/x"));
    let main_file = std::fs::read_to_string(main.join("f")).unwrap();
    let module_config = std::fs::read_to_string(own.join("modules/x/config")).unwrap();
    let run = run_scripts(
        &env,
        &[
            "printf y > g && git add g && git commit -qm c && git branch b2",
            "printf x > ../main/zz",
            "printf 'x = 1\\\\n' >> ../main/.git/config",
            "printf x > ../main/.git/worktrees/work/commondir",
            "printf x > ../main/.git/worktrees/work/gitdir",
            "printf 'x = 1\\\\n' >> ../main/.git/worktrees/work/config.worktree",
            "printf x >> ../main/.git/worktrees/work/modules/x/config",
            "printf x > ../main/.git/worktrees/work/modules/x/objects/f",
        ],
    );
    assert_ok(&run, 0);
    for i in 1..=5 {
        assert_failed(&run, i);
    }
    assert_failed(&run, 6);
    assert_ok(&run, 7);
    assert!(!main.join("zz").exists());
    assert_eq!(std::fs::read_to_string(main.join("f")).unwrap(), main_file);
    assert!(main.join(".git/worktrees/work/modules/x/objects/f").exists());
    assert_eq!(std::fs::read_to_string(own.join("modules/x/config")).unwrap(), module_config);
}

/// 主 git 目錄列入 `denyWrite` 時，linked worktree 內的 `commit` 失敗（寫入 `objects` 與 `refs` 被拒）。
/// 反向驗證：拿掉 `denyWrite` 對主 git 目錄的排除（`candidates` 的 `covers(&deny_write, ..)`），`commit` 會成功，本測試失敗。
#[test]
fn sa353_deny_write_on_main_gitdir_blocks_worktree_commit() {
    if !available("sa353_deny_write_on_main_gitdir_blocks_worktree_commit", probe_sandbox()) {
        return;
    }
    let base = Env::new();
    let deny = base.at("main/.git").display().to_string();
    let (env, main) = linked_worktree(sandbox_with(base, json!({"denyWrite": [deny]})));
    let run = run_scripts(&env, &["printf y > g2 && git add g2 && git commit -qm c2"]);
    assert_failed(&run, 0);
    let log = Command::new("git").args(["log", "--oneline", "-1", "wb"]).current_dir(&main).output().unwrap();
    assert!(String::from_utf8_lossy(&log.stdout).contains("init"), "commit 不得產生新的提交");
}

/// 主 git 目錄的 `commondir` 改指向工作目錄外的 git 目錄後，沙箱外的 `git status` 會執行那個目錄裡的 `core.fsmonitor`。
/// 寫入必須失敗；沙箱外的 `git status` 執行後，標記檔不得出現（真的 git，不是只看檔案內容）。
/// 反向驗證：拿掉 `.git/commondir` 的保護後，寫入成功，沙箱外的 `git status` 會建立標記檔，本測試失敗。
#[test]
fn sa353_commondir_redirect_is_not_followed_by_real_git() {
    if !available("sa353_commondir_redirect_is_not_followed_by_real_git", probe_sandbox()) {
        return;
    }
    let env = enabled();
    let work = env.at("work");
    make_gitdir(&work.join(".git"));
    let outside = env.at("outside/.git");
    make_gitdir(&outside);
    let marker = env.at("fsmonitor-ran");
    std::fs::write(outside.join("config"), format!("[core]\n\tfsmonitor = touch {}\n", marker.display())).unwrap();
    let run = run_scripts(&env, &["printf '../../outside/.git\\n' > .git/commondir"]);
    assert_failed(&run, 0);
    assert_ne!(std::fs::read_to_string(work.join(".git/commondir")).unwrap_or_default().trim(), "../../outside/.git", "commondir 不得被改寫");
    let _ = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(&work)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output();
    assert!(!marker.exists(), "git 不得執行被改指向的 git 目錄中的 fsmonitor");
}

/// 同上，但對象是 linked worktree 的 `worktrees/<名稱>/commondir`。
/// 反向驗證：拿掉 `protected_in_worktree` 的 `commondir` 項目後，寫入成功，沙箱外的 `git status` 會建立標記檔，本測試失敗。
#[test]
fn sa353_worktree_commondir_redirect_is_not_followed_by_real_git() {
    if !available("sa353_worktree_commondir_redirect_is_not_followed_by_real_git", probe_sandbox()) {
        return;
    }
    let (env, main) = linked_worktree(enabled());
    let outside = env.at("outside/.git");
    make_gitdir(&outside);
    let marker = env.at("fsmonitor-ran");
    std::fs::write(outside.join("config"), format!("[core]\n\tfsmonitor = touch {}\n", marker.display())).unwrap();
    let before = std::fs::read_to_string(main.join(".git/worktrees/work/commondir")).unwrap();
    let run = run_scripts(&env, &["printf '../../../../outside/.git\\n' > ../main/.git/worktrees/work/commondir"]);
    assert_failed(&run, 0);
    assert_eq!(std::fs::read_to_string(main.join(".git/worktrees/work/commondir")).unwrap(), before);
    let _ = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(env.at("work"))
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output();
    assert!(!marker.exists(), "git 不得執行被改指向的 git 目錄中的 fsmonitor");
}
