//! AC-292-12、14、16：以真實 git repo 驗證信任清單的判定。

use crate::support::{model_json, Sandbox, ENDPOINT, KEY};
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .output()
        .unwrap();
    assert!(ok.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&ok.stderr));
}

/// 在 `rel` 寫入專案設定並從該處執行。
fn run_in(sb: &mut Sandbox, rel: &str) -> crate::support::Output {
    sb.write(&format!("{rel}/ommd.json"), &model_json(ENDPOINT, ""));
    sb.cwd(rel);
    sb.run(&["-p", "hi"])
}

#[test]
fn ac12_parent_entry_does_not_cover_nested_repo() {
    let mut sb = Sandbox::new();
    sb.store_key();
    for d in ["w/plain", "w/repo/sub"] {
        std::fs::create_dir_all(sb.path(d)).unwrap();
    }
    git(&sb.path("w/repo"), &["init", "-q"]);
    sb.trust(&[&sb.path("w")]);
    for rel in ["w/repo", "w/repo/sub"] {
        let o = run_in(&mut sb, rel);
        sb.assert_blocked(&o, &format!("{rel}/ommd.json"));
    }
    let o = run_in(&mut sb, "w/plain");
    sb.assert_sent(&o, KEY);
    sb.trust(&[&sb.path("w"), &sb.path("w/repo")]);
    for rel in ["w/repo", "w/repo/sub"] {
        let before = sb.hits();
        let o = run_in(&mut sb, rel);
        sb.assert_sent(&o, KEY);
        assert!(sb.hits() > before, "{rel}");
    }
}

#[test]
fn ac14_real_worktree_is_trusted_and_forged_git_file_is_not() {
    let mut sb = Sandbox::new();
    sb.store_key();
    std::fs::create_dir_all(sb.path("main")).unwrap();
    let main = sb.path("main");
    git(&main, &["init", "-q"]);
    git(&main, &["commit", "-q", "--allow-empty", "-m", "base"]);
    git(&main, &["worktree", "add", "-q", "../wt"]);
    sb.trust(&[&main]);

    std::fs::create_dir_all(sb.path("forged")).unwrap();
    std::fs::copy(sb.path("wt/.git"), sb.path("forged/.git")).unwrap();
    let o = run_in(&mut sb, "forged");
    sb.assert_blocked(&o, "forged/ommd.json");

    let o = run_in(&mut sb, "wt");
    sb.assert_sent(&o, KEY);
}

#[test]
fn ac16_untrusted_git_config_is_never_executed() {
    let sb = Sandbox::new();
    sb.store_key();
    let marker = sb.path("marker");
    git(&sb.path("proj"), &["init", "-q"]);
    let config = sb.path("proj/.git/config");
    let mut text = std::fs::read_to_string(&config).unwrap();
    text.push_str(&format!("[core]\n\tfsmonitor = \"touch '{}'; false\"\n", marker.display()));
    std::fs::write(&config, text).unwrap();
    // 確認這個設定真的會被 git 執行，否則下面的檢查沒有意義。
    git(&sb.path("proj"), &["status", "--short"]);
    assert!(marker.exists(), "對照組：git status 應執行 fsmonitor");
    std::fs::remove_file(&marker).unwrap();

    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    sb.assert_blocked(&sb.run(&["-p", "hi"]), "proj/ommd.json");
    assert!(!marker.exists(), "拒絕前不得執行 repo 的 git 設定");
}
