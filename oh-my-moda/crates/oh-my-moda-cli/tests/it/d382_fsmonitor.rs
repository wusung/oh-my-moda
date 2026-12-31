//! D-382：ommd 自行執行的 git 不執行 repo 設定的 `core.fsmonitor`，受信任的資料夾亦同。
//! 探針只建立標記檔，不記錄任何環境變數值。

use crate::d114_support::*;

const PROBE: &str = "fsmonitor";

/// 受信任的 repo，`core.fsmonitor` 指向探針。
fn trusted_repo() -> Sandbox {
    let mut sb = Sandbox::new();
    sb.repo("proj");
    sb.cwd("proj");
    sb.fsmonitor("proj");
    sb.trust(&["proj"]);
    sb
}

/// 對照：同一個 repo 直接執行 `git status`，探針有執行。
fn assert_probe_works(sb: &Sandbox) {
    sb.clear_marks();
    let status = std::process::Command::new("git")
        .current_dir(sb.path("proj"))
        .env("HOME", sb.path("home"))
        .args(["status", "--porcelain"])
        .output()
        .unwrap();
    assert!(status.status.success());
    assert_eq!(sb.marks(), [PROBE], "對照組：探針沒有執行");
}

/// 執行 `ommd` 後探針沒有執行；回傳行程輸出供各測試確認路徑有走到。
fn assert_probe_not_run(sb: &Sandbox, args: &[&str]) -> Run {
    sb.clear_marks();
    let run = sb.run(args);
    assert!(!sb.marks().iter().any(|m| m == PROBE), "{args:?}: {}{}", run.stdout, run.stderr);
    run
}

#[test]
fn d382_trusted_print_does_not_run_fsmonitor() {
    let sb = trusted_repo();
    let run = assert_probe_not_run(&sb, &["-p", "hi"]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    assert_probe_works(&sb);
}

#[test]
fn d382_trusted_worktree_does_not_run_fsmonitor() {
    let sb = trusted_repo();
    let run = assert_probe_not_run(&sb, &["-p", "hi", "--worktree", "one"]);
    assert!(sb.path("proj/.ommd-worktrees/one/a.txt").exists(), "{}{}", run.stdout, run.stderr);
    assert_probe_works(&sb);
}

#[test]
fn d382_trusted_code_review_does_not_run_fsmonitor() {
    let sb = trusted_repo();
    // `/code-review` 比較分支與 `main`，改動要在另一個分支上。
    sb.git("proj", &["checkout", "-q", "-b", "review"]);
    sb.write("proj/a.txt", "D382-REVIEWED\n");
    sb.git("proj", &["commit", "-qam", "review"]);
    assert_probe_not_run(&sb, &["-p", "/code-review"]);
    assert!(sb.requests().iter().any(|r| r.contains("D382-REVIEWED")), "沒有取得差異");
    assert_probe_works(&sb);
}

#[test]
fn d382_untrusted_print_does_not_run_fsmonitor() {
    let mut sb = Sandbox::new();
    sb.repo("proj");
    sb.cwd("proj");
    sb.fsmonitor("proj");
    assert_probe_not_run(&sb, &["-p", "hi"]);
    assert_probe_works(&sb);
}

/// 模型用 Bash 執行的 git 不受影響。
#[test]
fn d382_bash_tool_git_still_runs_fsmonitor() {
    for configured in [true, false] {
        let mut sb = Sandbox::new();
        sb.repo("proj");
        sb.cwd("proj");
        if configured {
            sb.fsmonitor("proj");
        }
        sb.trust(&["proj"]);
        sb.clear_marks();
        let prompt = format!("{RUN_BASH}git status --porcelain > ran.txt;");
        // 重新導向寫檔另需 `acceptEdits`。
        let run = sb.run(&["--permission-mode", "acceptEdits", "--allowed-tools", "Bash(git status:*)", "-p", &prompt]);
        assert!(sb.path("proj/ran.txt").exists(), "{}{}", run.stdout, run.stderr);
        assert_eq!(sb.marks().iter().any(|m| m == PROBE), configured, "{}{}", run.stdout, run.stderr);
    }
}
