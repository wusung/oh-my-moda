//! D-249（REQ-189 FR-189-26，AC-189-30、31 的 `-p` 部分）：`ExitWorktree` 的 `action`、`discard_changes`。
//!
//! 互動模式的核准與 `/clear` 在 `d249_exit_approval.rs`。
#![cfg(unix)]

use crate::d235_support::*;
use serde_json::{json, Value};
use crate::d235_support;

const X: &str = "d2490000-0000-4000-8000-000000000001";
const N1: &str = "proj/.claude/worktrees/worktree-n1";
const B1: &str = "worktree-n1";
const SIDE: &str = "proj/.ommd-worktrees/side";
const COMMIT: &str = "git -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m work";
const UNCHANGED: &str = "nothing was removed";

/// 以 bypassPermissions 從 `proj` 執行：先以 `name` 進入 n1，再依序執行 `calls`。結果不含進入的那一次。
#[track_caller]
fn in_n1(r: &Repos, args: &[&str], calls: Vec<Call>) -> Out {
    let mut out = r.session("proj", args, [vec![enter("n1")], calls].concat());
    out.ok(0);
    out.results.remove(0);
    out
}

/// n1 的目錄、登記與分支都已移除，其他 worktree 不變。
#[track_caller]
fn assert_gone(r: &Repos, case: &str) {
    assert!(!r.exists(N1) && !r.has_branch(B1), "{case}");
    r.assert_worktrees_intact(case);
}

// ---- 參數（AC-189-30 第 1 項）----

#[test]
fn l1_invalid_arguments_do_nothing() {
    let r = Repos::new();
    let invalid = [
        json!({}),
        json!({"action": "bad"}),
        json!({"action": null}),
        json!({"action": "keep", "foo": 1}),
        json!({"action": "remove", "discard_changes": "true"}),
        json!({"discard_changes": true}),
    ];
    let calls = invalid.iter().flat_map(|args| [exit_with(args.clone()), pwd()]).collect();
    let out = in_n1(&r, &[], calls);
    for (i, args) in invalid.iter().enumerate() {
        let error = out.err(i * 2);
        assert!(error.contains("Invalid arguments") && error.contains(UNCHANGED), "{args}：{error}");
        out.at(i * 2 + 1, &r, N1);
    }
    assert!(r.exists(N1) && r.has_branch(B1));
}

// ---- 沒有變更（AC-189-30 第 2 項）----

#[test]
fn l1_clean_worktree_is_removed_and_the_name_is_free_again() {
    let r = Repos::new();
    r.write("proj/.git/info/exclude", "*.log\n");
    let calls = vec![exit(), pwd(), enter("n1"), bash("echo x > ignored.log"), exit(), enter("n1"), discard(), pwd()];
    let out = in_n1(&r, &[], calls);
    for i in 0..7 {
        out.ok(i);
    }
    out.at(1, &r, "proj");
    out.at(7, &r, "proj");
    assert_gone(&r, "沒有變更");
}

#[test]
fn l1_worktree_flag_removes_its_branch() {
    let r = Repos::new();
    for _ in 0..2 {
        let out = r.session("proj", &["--worktree", "side"], vec![exit(), pwd()]);
        out.ok(0);
        out.at(1, &r, "proj");
        assert!(!r.exists(SIDE) && !r.has_branch("side"));
    }
}

/// 在原工作目錄合併 `B1`。worktree 內的會話不能直接對原工作目錄執行 git（FR-189-25），
/// 這裡以外部腳本代表使用者在別處合併。
fn merge_in_original(r: &Repos) -> Call {
    r.write("merge.sh", &format!("cd '{}' && git merge -q {B1}\n", r.str("proj")));
    bash(&format!("sh '{}'", r.str("merge.sh")))
}

/// commit 已經併入原分支：不會遺失，不算變更。
#[test]
fn l1_merged_commits_are_not_changes() {
    let r = Repos::new();
    let out = in_n1(&r, &[], vec![bash(COMMIT), exit(), merge_in_original(&r), exit(), pwd()]);
    assert!(out.err(1).contains("1 commit"), "{:?}", out.results);
    out.ok(2);
    out.ok(3);
    out.at(4, &r, "proj");
    assert_gone(&r, "已併入");
}

// ---- 有變更（AC-189-30 第 3、4 項；L5）----

/// 沒有 `discard_changes` 時拒絕，變更都在；加上後移除。
#[test]
fn l1_changes_are_only_removed_with_discard_changes() {
    for (make, count) in [
        ("echo x > new.txt", "1 uncommitted file"),
        ("echo x > a.txt; mkdir d; echo x > d/one; echo x > d/two", "3 uncommitted files"),
        (COMMIT, "1 commit"),
        ("git rm -q a.txt", "1 uncommitted file"),
    ] {
        let r = Repos::new();
        let look = bash("git status --porcelain --untracked-files=all; cat new.txt d/* 2>/dev/null; git log --format=%s");
        let calls = vec![bash(make), look.clone(), exit(), pwd(), look, discard(), pwd()];
        let out = in_n1(&r, &[], calls);
        let error = out.err(2);
        assert!(error.contains(count) && error.contains("discard_changes") && error.contains(UNCHANGED), "{make}：{error}");
        out.at(3, &r, N1);
        assert_eq!(out.ok(4), out.ok(1), "{make}");
        out.ok(5);
        out.at(6, &r, "proj");
        assert_gone(&r, make);
    }
}

#[test]
fn l1_keep_leaves_everything() {
    for args in [json!({"action": "keep"}), json!({"action": "keep", "discard_changes": true})] {
        let r = Repos::new();
        let calls = vec![bash(&format!("{COMMIT}; echo x > new.txt")), exit_with(args), pwd(), r.write_call("proj/main.txt")];
        let out = in_n1(&r, &[], calls);
        let text = out.ok(1);
        assert!(text.contains(&r.str(N1)) && text.contains(B1), "{text}");
        out.at(2, &r, "proj");
        out.ok(3);
        assert_eq!(std::fs::read_to_string(r.path(&format!("{N1}/new.txt"))).unwrap(), "x\n");
        r.git("proj", &["rev-parse", "--verify", "-q", &format!("{B1}~1")]);
        assert!(r.state_files().is_empty());
    }
}

/// 使用者的設定讓 `git status` 不列出未追蹤的檔案：仍須視為變更。
#[test]
fn l1_untracked_files_count_even_when_status_hides_them() {
    let r = Repos::new();
    r.git("proj", &["config", "status.showUntrackedFiles", "no"]);
    let out = in_n1(&r, &[], vec![bash("echo x > new.txt"), exit(), pwd()]);
    assert!(out.err(1).contains("1 uncommitted file"), "{:?}", out.results);
    out.at(2, &r, N1);
    assert!(r.exists(&format!("{N1}/new.txt")));
}

/// submodule 內未推送的 commit 會一起消失，無法判斷，因此視為有變更。
#[test]
fn l1_undetermined_counts_as_changes() {
    let r = Repos::new();
    let add = format!(
        "git -c protocol.file.allow=always submodule --quiet add '{}' sub && git add -A && {COMMIT}",
        r.str("other")
    );
    let out = in_n1(&r, &[], vec![bash(&add), merge_in_original(&r), exit(), pwd(), discard(), pwd()]);
    out.ok(0);
    out.ok(1);
    let error = out.err(2);
    assert!(error.contains("submodule") && error.contains(UNCHANGED), "{error}");
    out.at(3, &r, N1);
    out.ok(4);
    out.at(5, &r, "proj");
    assert_gone(&r, "submodule");
}

// ---- 背景任務（AC-189-30 第 5 項）----

/// 離開作用域時結束測試留下的 `sleep`。
struct Sleeper(std::path::PathBuf);

impl Sleeper {
    fn pid(&self) -> libc::pid_t {
        std::fs::read_to_string(&self.0).unwrap().trim().parse().unwrap()
    }

    fn alive(&self) -> bool {
        // SAFETY: 訊號 0 只查詢行程是否存在。
        unsafe { libc::kill(self.pid(), 0) == 0 }
    }
}

impl Drop for Sleeper {
    fn drop(&mut self) {
        if self.0.exists() {
            // SAFETY: pid 來自這個測試啟動的 `sleep`。
            unsafe { libc::kill(self.pid(), libc::SIGKILL) };
        }
    }
}

#[test]
fn l1_background_tasks_block_removal() {
    let r = Repos::new();
    let sleeper = Sleeper(r.path("marks/pid"));
    let start = format!("sleep 300 >/dev/null 2>&1 & echo $! > '{}'", r.str("marks/pid"));
    let out = in_n1(&r, &[], vec![bash(&start), exit(), pwd(), discard(), pwd()]);
    let error = out.err(1);
    assert!(error.contains("1 background task") && error.contains("sleep 300") && error.contains(UNCHANGED), "{error}");
    out.at(2, &r, N1);
    out.ok(3);
    out.at(4, &r, "proj");
    assert_gone(&r, "背景任務");
    assert!(sleeper.alive(), "只列出，不結束那些行程");
}

/// 對照：在別的目錄啟動的背景任務不算。
#[test]
fn l1_background_tasks_elsewhere_do_not_count() {
    let r = Repos::new();
    let _sleeper = Sleeper(r.path("marks/pid"));
    let start = format!("sleep 300 >/dev/null 2>&1 & echo $! > '{}'", r.str("marks/pid"));
    let out = r.session("proj", &[], vec![bash(&start), enter("n1"), exit()]);
    out.ok(2);
    assert_gone(&r, "別處的背景任務");
}

// ---- 核准，`-p`（AC-189-31 第 3 項）----

#[test]
fn l1_print_mode_needs_an_allow_rule_to_discard() {
    for mode in ["default", "acceptEdits"] {
        let r = Repos::new();
        let start = |args: &[&str], id: &str, calls| {
            let args = [&["--allowedTools", "Bash(touch new.txt)", "--allowedTools", "Bash(pwd)", "--worktree", id], args].concat();
            let out = r.session_in(mode, "proj", &args, calls);
            assert_eq!(out.code, Some(0), "{}", out.stderr);
            out
        };
        let out = start(&[], "side", vec![bash("touch new.txt"), exit(), discard(), pwd()]);
        out.ok(0);
        assert!(out.err(1).contains("discard_changes"), "{:?}", out.results);
        let error = out.err(2);
        assert!(error.contains("needs approval") && error.contains("1 uncommitted file"), "{mode}：{error}");
        out.at(3, &r, SIDE);
        assert!(r.exists(&format!("{SIDE}/new.txt")) && r.has_branch("side"));

        // 沒有變更：不需要核准。
        let out = start(&[], "clean", vec![exit(), pwd()]);
        out.ok(0);
        out.at(1, &r, "proj");

        for rule in ["ExitWorktreeTool", "ExitWorktree"] {
            let out = start(&["--allowedTools", rule], rule, vec![bash("touch new.txt"), discard(), pwd()]);
            out.ok(0);
            out.ok(1);
            out.at(2, &r, "proj");
            assert!(!r.exists(&format!("proj/.ommd-worktrees/{rule}")) && !r.has_branch(rule), "{rule}");
        }
    }
}

#[test]
fn l1_deny_rules_hide_the_tool() {
    for rule in ["ExitWorktreeTool", "ExitWorktree"] {
        let r = Repos::new();
        let out = r.session("proj", &["--worktree", "side", "--disallowedTools", rule], vec![exit(), pwd()]);
        out.err(0);
        out.at(1, &r, SIDE);
        assert!(r.has_branch("side"), "{rule}");
    }
}

// ---- L3：以 `path` 進入 ----

#[test]
fn l3_worktree_entered_by_path_can_only_be_kept() {
    let r = Repos::new();
    let w1 = format!("{WT}/w1");
    let calls = vec![enter_path(".claude/worktrees/w1"), exit(), pwd(), discard(), pwd(), keep(), pwd()];
    let out = r.session("proj", &[], calls);
    for i in [1, 3] {
        let error = out.err(i);
        assert!(error.contains("did not create") && error.contains("keep") && error.contains(UNCHANGED), "{error}");
        out.at(i + 1, &r, &w1);
    }
    out.ok(5);
    out.at(6, &r, "proj");
    r.assert_worktrees_intact("path");
    assert!(r.has_branch("w1"));
}

// ---- L6：分支 ----

/// worktree 已切換到別的分支：兩個分支都保留。
#[test]
fn l6_other_branches_are_kept() {
    for (extra, call) in [("true", exit()), (COMMIT, discard())] {
        let r = Repos::new();
        let out = in_n1(&r, &[], vec![bash(&format!("git switch -q -c mine && {extra}")), call, pwd()]);
        let text = out.ok(1);
        assert!(text.contains("mine") && text.contains(B1) && text.contains("no branch was deleted"), "{text}");
        out.at(2, &r, "proj");
        assert!(!r.exists(N1) && r.has_branch("mine") && r.has_branch(B1), "{extra}");
    }
}

/// 沒有記錄分支的舊狀態檔：目前分支就是 ommd 建立的才刪除。
#[test]
fn l6_state_without_a_branch() {
    for (first, created, worktree) in [(vec![], B1, N1), (vec!["--worktree", "side"], "side", SIDE)] {
        for switched in [false, true] {
            let r = Repos::new();
            let enter_first = if first.is_empty() { enter("n1") } else { pwd() };
            let switch = bash(if switched { "git switch -q -c mine" } else { "true" });
            r.session("proj", &[&["--session-id", X], &first[..]].concat(), vec![enter_first, switch]).ok(1);
            let mut state = r.state(X);
            assert_eq!(state["branch"], created);
            let fields = state.as_object_mut().unwrap();
            assert!(fields.remove("branch").is_some() && fields.remove("base").is_some());
            std::fs::write(r.state_file(X), Value::to_string(&state)).unwrap();

            let out = r.session("proj", &["--resume", X], vec![exit()]);
            out.ok(0);
            assert!(!r.exists(worktree), "{created}");
            assert_eq!((r.has_branch(created), r.has_branch("mine")), (switched, switched), "{created}");
        }
    }
}

/// 本機 main 落後 `origin/main`：新 worktree 預設以 `origin/main` 為基礎（AC-189-30、修正輪 1）。
fn behind_origin() -> Repos {
    let r = Repos::new();
    r.git("proj", &["commit", "-q", "--allow-empty", "-m", "ahead"]);
    r.git("proj", &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    r.git("proj", &["reset", "-q", "--hard", "HEAD~1"]);
    r
}

/// 沒有變更：分支刪除，之後以同名再進入。
#[test]
fn l6_branch_ahead_of_local_main_is_deleted() {
    let r = behind_origin();
    let out = in_n1(&r, &[], vec![exit(), pwd(), enter("n1"), pwd(), exit()]);
    let result: Value = serde_json::from_str(out.ok(0)).unwrap();
    assert_eq!(result["deleted_branch"], B1, "{result}");
    out.at(1, &r, "proj");
    out.ok(2);
    out.at(3, &r, N1);
    out.ok(4);
    assert_gone(&r, "本機 main 落後");
}

/// 未推送的 commit 仍算變更：沒有 `discard_changes` 時拒絕，commit 還在。
#[test]
fn l6_unpushed_commits_are_still_changes() {
    let r = behind_origin();
    let out = in_n1(&r, &[], vec![bash(COMMIT), exit(), pwd()]);
    let error = out.err(1);
    assert!(error.contains("1 commit not on the original branch") && error.contains(UNCHANGED), "{error}");
    out.at(2, &r, N1);
    assert_eq!(r.subject(B1), "work");
}

/// 沒有記錄基礎的舊狀態檔：`origin/main` 多出的 commit 也算變更，要求 `discard_changes`，不會遺失。
#[test]
fn l6_state_without_a_base_asks_for_discard() {
    let r = behind_origin();
    r.session("proj", &["--session-id", X], vec![enter("n1")]).ok(0);
    let mut state = r.state(X);
    assert!(state.as_object_mut().unwrap().remove("base").is_some());
    std::fs::write(r.state_file(X), Value::to_string(&state)).unwrap();
    let out = r.session("proj", &["--resume", X], vec![exit(), discard()]);
    assert!(out.err(0).contains("1 commit"), "{:?}", out.results);
    out.ok(1);
    assert_gone(&r, "沒有基礎");
}

/// 檢查之後，分支被移到別的 commit：分支與 commit 都保留。
/// 分別在移除 worktree 之後，以及刪除分支的前一刻移動。
#[test]
fn l6_branch_moved_after_the_check_is_kept() {
    let after_removal = "if [ \"$1 $2\" = 'worktree remove' ]; then \"$GIT\" \"$@\" || exit; \"$GIT\" branch -f worktree-n1 w2; exit; fi";
    let before_deletion = "[ \"$1\" = update-ref ] && \"$GIT\" branch -f worktree-n1 w2";
    for body in [after_removal, before_deletion] {
        for (make, call) in [("true", exit()), (COMMIT, discard())] {
            let r = with_git(body);
            r.git("proj/.claude/worktrees/w2", &["commit", "-q", "--allow-empty", "-m", "moved"]);
            let out = in_n1(&r, &[], vec![bash(make), call, pwd()]);
            let result: Value = serde_json::from_str(out.ok(1)).unwrap();
            let text = result["message"].as_str().unwrap();
            assert!(text.contains(&format!("kept branch {B1}")) && result["deleted_branch"].is_null(), "{result}");
            out.at(2, &r, "proj");
            assert!(!r.exists(N1));
            assert_eq!(r.subject(B1), "moved", "{body}");
        }
    }
}

/// 分支同時在另一個 worktree 使用中：保留。
#[test]
fn l6_branch_used_by_another_worktree_is_kept() {
    for (make, call) in [("true", exit()), (COMMIT, discard())] {
        let r = Repos::new();
        let share = format!("{make} && git worktree add -q -f '{}' {B1}", r.str("proj/.claude/worktrees/dup"));
        let out = in_n1(&r, &[], vec![bash(&share), call, pwd()]);
        out.ok(0);
        let text = out.ok(1);
        assert!(text.contains(&format!("kept branch {B1}")) && text.contains(&r.str("proj/.claude/worktrees/dup")), "{text}");
        out.at(2, &r, "proj");
        assert!(!r.exists(N1) && r.has_branch(B1), "{make}");
    }
}

// ---- git 失敗（別的會話同時建立 worktree 時可能發生，D-261）----

/// 以 `body` 包裝 git：`$GIT` 是真正的 git。
fn with_git(body: &str) -> Repos {
    let mut r = Repos::new();
    let git = std::process::Command::new("sh").args(["-c", "command -v git"]).output().unwrap();
    let git = String::from_utf8(git.stdout).unwrap();
    let fake = r.script("git", &format!("GIT='{}'\n{body}\nexec \"$GIT\" \"$@\"", git.trim()));
    let path = format!("{}:{}", fake.parent().unwrap().display(), std::env::var("PATH").unwrap());
    r.0.env("PATH", &path);
    r
}

/// worktree 已移除，刪除分支時另一個 worktree 的 `commondir` 是空檔：回報分支還在與 git 的錯誤。
#[test]
fn l5_failed_branch_deletion_is_reported() {
    for (make, call) in [("true", exit()), (COMMIT, discard())] {
        let r = with_git(
            "if [ \"$1 $2\" = 'worktree remove' ]; then \"$GIT\" \"$@\" || exit; : > .git/worktrees/w2/commondir; exit 0; fi",
        );
        let commondir = r.path("proj/.git/worktrees/w2/commondir");
        let saved = std::fs::read(&commondir).unwrap();
        let out = in_n1(&r, &[], vec![bash(make), call, pwd()]);
        assert_eq!(std::fs::read(&commondir).unwrap(), b"", "移除後應已清空");
        std::fs::write(&commondir, saved).unwrap();
        let result: Value = serde_json::from_str(out.ok(1)).unwrap();
        let text = result["message"].as_str().unwrap();
        assert!(text.contains(&format!("kept branch {B1}")) && text.contains("commondir"), "{text}");
        assert!(result["deleted_branch"].is_null() && !text.contains("deleted branch"), "{result}");
        out.at(2, &r, "proj");
        assert!(!r.exists(N1) && r.has_branch(B1), "{make}");
    }
}

/// 檢查變更的任何一個 git 命令失敗：視為無法判斷，不移除。
#[test]
fn l5_failed_checks_count_as_changes() {
    for command in ["status", "rev-list", "ls-files"] {
        let r = with_git(&format!("[ \"$1\" = {command} ] && {{ echo 'fatal: made to fail' >&2; exit 128; }}"));
        let out = in_n1(&r, &[], vec![exit(), pwd()]);
        let error = out.err(0);
        assert!(error.contains("could not be checked") && error.contains("made to fail") && error.contains(UNCHANGED), "{error}");
        out.at(1, &r, N1);
        assert!(r.exists(N1) && r.has_branch(B1), "{command}");
    }
}

// ---- 移除失敗（FR-189-26 `--force`；AC-189-21）----

/// 鎖住的 worktree 即使捨棄變更也不移除。
#[test]
fn l5_locked_worktree_is_not_forced() {
    let r = Repos::new();
    let calls = vec![
        bash("echo x > new.txt; git worktree lock \"$PWD\""),
        discard(),
        pwd(),
        bash("cat new.txt; git worktree unlock \"$PWD\""),
        discard(),
        pwd(),
    ];
    let out = in_n1(&r, &[], calls);
    let error = out.err(1);
    assert!(error.contains("lock") && error.contains(&r.str(N1)) && error.contains(B1), "{error}");
    out.at(2, &r, N1);
    assert!(out.ok(3).contains('x'));
    out.ok(4);
    out.at(5, &r, "proj");
    assert_gone(&r, "解鎖後");
}

/// 目錄刪到一半失敗，git 已取消登記：不回報成功，回到原目錄並說明留下的內容。
#[test]
fn l5_partial_removal_is_reported() {
    // SAFETY: geteuid 沒有前置條件。
    if unsafe { libc::geteuid() } == 0 {
        return; // root 不受目錄權限限制
    }
    let r = Repos::new();
    let out = in_n1(&r, &[], vec![bash("mkdir ro; echo x > ro/f; chmod 555 ro"), discard(), pwd()]);
    let left = r.path(&format!("{N1}/ro"));
    let kept = left.join("f").exists();
    if left.exists() {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&left, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let error = out.err(1);
    assert!(error.contains("Failed to remove") && error.contains(&r.str(N1)) && error.contains(B1), "{error}");
    out.at(2, &r, "proj");
    assert!(kept && r.has_branch(B1));
}
