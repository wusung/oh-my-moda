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
    linked_worktree_at(env, "work")
}

/// 同上，worktree 放在 `wt`（相對於 Env）。
fn linked_worktree_at(env: Env, wt: &str) -> (Env, std::path::PathBuf) {
    let main = env.at("main");
    std::fs::create_dir_all(&main).unwrap();
    std::fs::write(main.join("f"), "f\n").unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["add", "f"]);
    git(&main, &["commit", "-qm", "init"]);
    git(&main, &["worktree", "add", "-q", env.at(wt).to_str().unwrap(), "-b", "wb"]);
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
    assert!(git_status(&work).success());
    assert!(!marker.exists(), "git 不得執行被改指向的 git 目錄中的 fsmonitor");
    // 對照：同樣的內容由測試自己（沙箱外）寫入，git 必須執行 fsmonitor 並建立標記檔。
    std::fs::write(work.join(".git/commondir"), "../../outside/.git\n").unwrap();
    assert!(git_status(&work).success());
    assert!(marker.exists(), "對照失敗：沙箱外的改寫應該讓 git 建立標記檔");
}

/// 在 `dir` 以隔離設定執行 `git status --porcelain`，回傳結果（不得忽略失敗）。
fn git_status(dir: &std::path::Path) -> std::process::ExitStatus {
    Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .status()
        .unwrap()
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
    assert!(git_status(&env.at("work")).success());
    assert!(!marker.exists(), "git 不得執行被改指向的 git 目錄中的 fsmonitor");
    // 對照：測試自己（沙箱外）改寫，標記檔必須出現。
    std::fs::write(main.join(".git/worktrees/work/commondir"), "../../../../outside/.git\n").unwrap();
    assert!(git_status(&env.at("work")).success());
    assert!(marker.exists(), "對照失敗：沙箱外的改寫應該讓 git 建立標記檔");
}

/// AC-073-34 之一：`worktrees/<名稱>/gitdir` 被改指向別處後，`.git` 檔不再是 linked worktree，主 `.git/refs/heads/x` 不可寫。
/// 對照：同一個會話前，linked worktree 的提交成功（確認 worktree 設定有效）。
/// 反向驗證：拿掉 `linked_worktree` 的回指檢查，主 `.git` 會被開放寫入，`refs/heads/x` 寫入成功，本測試失敗。
#[test]
fn sa353_worktree_gitdir_pointing_elsewhere_keeps_main_refs_read_only() {
    if !available("sa353_worktree_gitdir_pointing_elsewhere_keeps_main_refs_read_only", probe_sandbox()) {
        return;
    }
    let (env, main) = linked_worktree(enabled());
    let control = run_scripts(&env, &["printf y > g && git add g && git commit -qm c"]);
    assert_ok(&control, 0);
    // 改指向別處的 git 目錄（存在，有 HEAD、objects、refs）。
    let elsewhere = env.at("elsewhere/.git");
    make_gitdir(&elsewhere);
    std::fs::create_dir_all(elsewhere.join("refs/heads")).unwrap();
    std::fs::write(main.join(".git/worktrees/work/gitdir"), format!("{}\n", elsewhere.display())).unwrap();
    let run = run_scripts(&env, &["printf x > ../main/.git/refs/heads/x"]);
    assert_failed(&run, 0);
    assert!(!main.join(".git/refs/heads/x").exists());
}

/// AC-073-34 之二：工作目錄的 `.git` 檔直接指向另一個 repo 的 `.git`，該 repo 的 `refs/heads/x` 不可寫。
/// 對照：工作目錄內的一般檔案寫入成功。
/// 反向驗證：若 `.git` 檔指向的 git 目錄被當成可寫（未經 `linked_worktree` 辨識就開放），`refs/heads/x` 寫入成功，本測試失敗。
#[test]
fn sa353_dotgit_file_pointing_at_another_repo_keeps_it_read_only() {
    if !available("sa353_dotgit_file_pointing_at_another_repo_keeps_it_read_only", probe_sandbox()) {
        return;
    }
    let env = enabled();
    let work = env.at("work");
    let other = env.at("other/.git");
    make_gitdir(&other);
    std::fs::create_dir_all(other.join("refs/heads")).unwrap();
    std::fs::write(work.join(".git"), format!("gitdir: {}\n", other.display())).unwrap();
    let run = run_scripts(&env, &["printf ok > local.txt", "printf x > ../other/.git/refs/heads/x"]);
    assert_ok(&run, 0);
    assert_failed(&run, 1);
    assert!(!other.join("refs/heads/x").exists());
    assert_eq!(std::fs::read_to_string(work.join("local.txt")).unwrap(), "ok");
}

/// 從 linked worktree 的子目錄啟動（AC-073-35 的 worktree 版）：`git commit` 失敗，說明指出要從根目錄啟動，且不含「在沙箱外執行」。
/// 做法：沙箱的工作目錄 `work` 是符號連結，指向 worktree 內的子目錄 `wt/sub`；repo 的根目錄是 `wt`。
/// 反向驗證：若 `worktrees/<名稱>/index.lock` 被判為受保護位置，說明會含「在沙箱外執行」，本測試失敗。
#[test]
fn sa353_linked_worktree_subdirectory_launch_says_start_from_root() {
    if !available("sa353_linked_worktree_subdirectory_launch_says_start_from_root", probe_sandbox()) {
        return;
    }
    let (env, _main) = linked_worktree_at(enabled(), "wt");
    let work = env.at("work");
    std::fs::remove_dir(&work).unwrap();
    std::fs::create_dir_all(env.at("wt/sub")).unwrap();
    std::os::unix::fs::symlink(env.at("wt/sub"), &work).unwrap();
    let run = env.print(&[], vec![crate::sa314_support::bash("printf y > g && git add g && git commit -qm c")]);
    assert_failed(&run, 0);
    let (text, _) = run.result(0);
    assert!(text.contains("根目錄") && text.contains("allowWrite") && !text.contains("在沙箱外執行"), "{text}");
}
