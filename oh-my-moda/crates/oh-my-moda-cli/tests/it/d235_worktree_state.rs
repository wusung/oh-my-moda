//! D-235（REQ-189 FR-189-17、18，AC-189-17～21）：worktree 狀態由 ommd 保管、每個會話一份，
//! 使用前驗證；不採信 repo 內的狀態檔。寫入目標與 `path` 的檢查在 `d235_worktree_paths.rs`。
#![cfg(unix)]

use crate::d235_support::*;
use serde_json::{json, Value};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::process::Command;
use crate::d235_support;

const X: &str = "11111111-2222-4333-8444-555555555555";
const N1: &str = "proj/.claude/worktrees/worktree-n1";
const NOT_ACTIVE: &str = "No active worktree session";

// ---- L1（AC-189-17）：repo 提供的狀態檔 ----

fn old_state(current: &str, original: &str) -> String {
    json!({"current_worktree": current, "original_dir": original, "worktree_name": null}).to_string()
}

#[test]
fn l1_state_file_in_the_repo_does_not_change_isolation() {
    for target in ["w2", "/"] {
        let r = Repos::new();
        let current = if target == "/" { "/".to_string() } else { r.str(&format!("{WT}/w2")) };
        r.write(OLD_STATE, &old_state(&current, &r.str("proj")));
        let calls = vec![r.write_call(&format!("{WT}/w2/new")), r.write_call(&format!("{WT}/w1/own")), pwd()];
        let out = r.session(&format!("{WT}/w1"), &[], calls);
        out.denied(0);
        out.ok(1);
        out.at(2, &r, &format!("{WT}/w1"));
        assert!(!r.exists(&format!("{WT}/w2/new")) && r.exists(&format!("{WT}/w1/own")), "{target}");
    }
}

/// 狀態檔隨 `git clone` 帶入，不必知道使用者的路徑。
#[test]
fn l1_cloned_state_file_does_not_change_isolation() {
    let r = Repos::new();
    r.write("src/.claude/worktrees/.enter_worktree_state.json", &old_state("/", ".."));
    r.repo("src");
    r.git("src", &["add", "-f", "."]);
    r.git("src", &["commit", "-q", "-m", "state"]);
    r.git("", &["clone", "-q", "src", "clone"]);
    for name in ["c1", "c2"] {
        r.git("clone", &["worktree", "add", "-q", "-b", name, &r.str(name)]);
    }
    let out = r.session("c1", &[], vec![r.write_call("c2/new"), r.write_call("c1/own")]);
    out.denied(0);
    out.ok(1);
    let out = r.session("clone", &[], vec![exit(), pwd()]);
    out.err(0);
    out.at(1, &r, "clone");
}

#[test]
fn l1_exit_ignores_the_state_file_in_the_repo() {
    let r = Repos::new();
    let (w2, ow) = (r.str(&format!("{WT}/w2")), r.str("other/.claude/worktrees/ow"));
    for (current, original) in [
        (w2.as_str(), r.str("proj").as_str()),
        (".claude/worktrees/w2", "."),
        (&ow, &r.str("other")),
        (&w2, &r.str("home")),
    ] {
        let content = old_state(current, original);
        r.write(OLD_STATE, &content);
        let out = r.session("proj", &[], vec![exit(), pwd()]);
        assert!(out.err(0).contains(NOT_ACTIVE), "{:?}", out.results);
        out.at(1, &r, "proj");
        r.assert_worktrees_intact(current);
        assert_eq!(std::fs::read_to_string(r.path(OLD_STATE)).unwrap(), content);
    }
}

// ---- L2（AC-189-18）：正常進出 ----

fn mode(r: &Repos, rel: &str) -> u32 {
    r.path(rel).metadata().unwrap().permissions().mode() & 0o777
}

/// 會話 `X` 目前在 `worktree`：狀態檔在使用者層，權限正確，repo 內沒有狀態檔。
#[track_caller]
fn assert_saved(r: &Repos, worktree: &str) {
    assert_eq!(r.state_files(), [format!("{X}.json")]);
    assert_eq!((mode(r, STATES), mode(r, &format!("{STATES}/{X}.json"))), (0o700, 0o600));
    assert_eq!(r.state(X)["worktree"], r.str(worktree));
    assert!(!r.exists(OLD_STATE));
}

#[test]
fn l2_created_worktree_is_removed_on_exit() {
    let r = Repos::new();
    let w2 = r.write_call(&format!("{WT}/w2/new"));
    let out = r.session("proj", &["--session-id", X], vec![enter("n1"), pwd(), w2.clone(), exit(), pwd(), w2]);
    out.ok(0);
    out.at(1, &r, N1);
    out.denied(2);
    out.ok(3);
    out.at(4, &r, "proj");
    out.ok(5); // 離開後不再隔離
    assert!(!r.exists(N1) && r.state_files().is_empty());
    r.assert_worktrees_intact("離開後");

    r.session("proj", &["--session-id", X], vec![enter("n2")]).ok(0);
    assert_saved(&r, &format!("{WT}/worktree-n2"));
}

#[test]
fn l2_worktree_flag_is_removed_on_exit() {
    let r = Repos::new();
    let calls = vec![pwd(), r.write_call(&format!("{WT}/w2/new")), exit(), pwd()];
    let out = r.session("proj", &["--session-id", X, "--worktree", "side"], calls);
    out.at(0, &r, "proj/.ommd-worktrees/side");
    out.denied(1);
    out.ok(2);
    out.at(3, &r, "proj");
    assert!(!r.exists("proj/.ommd-worktrees/side") && r.state_files().is_empty());

    r.session("proj", &["--session-id", X, "--worktree", "again"], vec![pwd()]);
    assert_saved(&r, "proj/.ommd-worktrees/again");
}

#[test]
fn l2_worktree_entered_by_path_is_kept_on_exit() {
    let r = Repos::new();
    let w1 = format!("{WT}/w1");
    let out = r.session("proj", &[], vec![enter_path(".claude/worktrees/w1"), pwd(), keep(), pwd(), keep()]);
    out.ok(0);
    out.at(1, &r, &w1);
    assert!(out.ok(2).contains(&r.str(&w1)), "{:?}", out.results);
    out.at(3, &r, "proj");
    assert!(out.err(4).contains(NOT_ACTIVE));
    r.assert_worktrees_intact("path");
    assert!(r.state_files().is_empty());
}

/// 不保存會話：可以進出，但不寫狀態檔。
#[test]
fn l2_without_persistence_nothing_is_written() {
    let r = Repos::new();
    let out = r.session("proj", &["--no-session-persistence"], vec![enter("n1"), bash("ls -R ~/.local; pwd"), exit(), pwd()]);
    assert!(!out.ok(0).contains("resum") && !out.ok(1).contains(".json"), "{:?}", out.results);
    out.ok(2);
    out.at(3, &r, "proj");
    assert!(!r.exists(N1) && !r.exists(STATES));
}

/// 狀態寫不進去：照常進入並警告，同一次執行仍可離開。
#[test]
fn l2_failed_write_warns_and_still_works() {
    let r = Repos::new();
    r.write("home/.local/state/ommd", "not a directory");
    let out = r.session("proj", &[], vec![enter("n1"), pwd(), exit(), pwd()]);
    assert!(out.ok(0).contains("ExitWorktree"), "{:?}", out.results);
    out.at(1, &r, N1);
    out.ok(2);
    out.at(3, &r, "proj");
    let out = r.session("proj", &["--worktree", "side"], vec![exit()]);
    assert!(out.stderr.contains("Warning: ") && out.stderr.contains("ExitWorktree"), "{}", out.stderr);
    out.ok(0);
}

// ---- L3（AC-189-19）：多個會話與 resume ----

/// 等待檔案出現的命令（最多約 60 秒）。
fn wait_for(path: &str) -> Call {
    bash(&format!("for i in $(seq 1200); do test -e '{path}' && break; sleep 0.05; done; test -e '{path}'"))
}

#[test]
fn l3_leaving_does_not_affect_another_session() {
    let r = Repos::new();
    let (entered, left) = (r.str("marks/entered"), r.str("marks/left"));
    let (a, b) = std::thread::scope(|s| {
        let a = s.spawn(|| {
            let done = bash(&format!("touch '{left}'"));
            r.session("proj", &[], vec![enter("aa"), wait_for(&entered), exit(), done, pwd()])
        });
        let b = s.spawn(|| {
            let ready = bash(&format!("touch '{entered}'"));
            let calls = vec![enter("bb"), ready, wait_for(&left), bash("cat a.txt"), pwd(), exit(), pwd()];
            r.session("proj", &[], calls)
        });
        (a.join().unwrap(), b.join().unwrap())
    });
    a.ok(2);
    a.at(4, &r, "proj");
    assert!(b.ok(3).contains("one"), "{:?}", b.results);
    b.at(4, &r, &format!("{WT}/worktree-bb"));
    b.ok(5);
    b.at(6, &r, "proj");
    assert!(!r.exists(&format!("{WT}/worktree-aa")) && !r.exists(&format!("{WT}/worktree-bb")));
    r.assert_worktrees_intact("兩個會話");
}

/// 恢復會話後離開；L8 另以 `--continue` 執行。
#[track_caller]
fn assert_resumed_exit(first: &[&str], calls: Vec<Call>, worktree: &str, resume: &[&str]) {
    let r = Repos::new();
    r.session("proj", first, calls);
    assert!(r.exists(worktree));
    let out = r.session("proj", resume, vec![pwd(), exit(), pwd()]);
    out.at(0, &r, "proj");
    out.ok(1);
    out.at(2, &r, "proj");
    assert!(!r.exists(worktree) && r.state_files().is_empty());
    r.assert_worktrees_intact("resume");
}

#[test]
fn l3_resumed_session_can_leave() {
    assert_resumed_exit(&["--session-id", X], vec![enter("n1")], N1, &["--resume", X]);
    let first = ["--session-id", X, "--worktree", "side"];
    assert_resumed_exit(&first, vec![pwd()], "proj/.ommd-worktrees/side", &["--resume", X]);
}

/// L8（AC-189-19 補充）：在 worktree 內 `--continue` 恢復同一個會話 id，離開後移除並回到原目錄。
#[test]
fn l8_continued_session_can_leave() {
    let r = Repos::new();
    r.session("proj", &["--session-id", X], vec![enter("n1")]).ok(0);
    let out = r.session(N1, &["--continue"], vec![pwd(), exit(), pwd()]);
    assert_loaded(&out);
    out.at(0, &r, N1);
    out.ok(1);
    out.at(2, &r, "proj");
    assert!(!r.exists(N1) && r.state_files().is_empty());
}

// ---- D-341（FR-189-30）：`--continue` 依會話結束時所在的目錄挑選 ----

#[track_caller]
fn assert_loaded(out: &Out) {
    assert!(out.stderr.contains(&format!("Session: {X} (loaded)")), "{}", out.stderr);
}

/// `cwd` 沒有可續接的會話。
#[track_caller]
fn assert_nothing_to_continue(r: &Repos, cwd: &str) {
    let out = r.try_session(cwd, &["--continue"], vec![]);
    assert_eq!(out.code, Some(1), "{cwd}: {}", out.stderr);
    assert!(out.stderr.contains("no recent session to continue"), "{cwd}: {}", out.stderr);
}

/// AC-189-38：停在 worktree 內結束的會話只在該 worktree 內找得到；`--resume` 不受影響。
#[test]
fn d341_session_ended_in_a_worktree_belongs_to_it() {
    let r = Repos::new();
    r.session("proj", &["--session-id", X], vec![enter("n1")]).ok(0);
    assert_nothing_to_continue(&r, "proj");
    assert_loaded(&r.session(N1, &["--continue"], vec![]));
    assert_loaded(&r.session("proj", &["--resume", X], vec![]));
}

/// AC-189-39：以 `keep` 離開後結束的會話歸回原目錄。
#[test]
fn d341_session_that_left_the_worktree_returns_to_the_original_directory() {
    let r = Repos::new();
    let calls = vec![enter("n1"), exit_with(json!({"action": "keep"}))];
    r.session("proj", &["--session-id", X], calls).ok(1);
    assert_nothing_to_continue(&r, N1);
    assert_loaded(&r.session("proj", &["--continue"], vec![]));
}

/// `--worktree` 啟動的會話紀錄建在 worktree；`remove` 或 `keep` 離開後改記原目錄。
#[test]
fn d341_worktree_flag_session_returns_after_leaving() {
    for action in ["remove", "keep"] {
        let r = Repos::new();
        let calls = vec![exit_with(json!({"action": action}))];
        r.session("proj", &["--session-id", X, "--worktree", "side"], calls).ok(0);
        assert_loaded(&r.session("proj", &["--continue"], vec![]));
    }
}

#[test]
fn l3_new_and_forked_sessions_cannot_leave() {
    let r = Repos::new();
    r.session("proj", &["--session-id", X], vec![enter("n1")]).ok(0);
    let forks: [&[&str]; 3] = [&[], &["--resume", X, "--fork-session"], &["--continue", "--fork-session"]];
    for args in forks {
        let out = r.session("proj", args, vec![exit(), pwd()]);
        assert!(out.err(0).contains(NOT_ACTIVE), "{args:?}：{:?}", out.results);
        out.at(1, &r, "proj");
        assert!(r.exists(N1), "{args:?}");
        assert_eq!(r.state_files(), [format!("{X}.json")], "{args:?}");
    }
}

#[test]
fn l3_resumed_session_is_isolated_from_the_main_tree() {
    let r = Repos::new();
    r.session("proj", &["--session-id", X], vec![enter("n1")]).ok(0);
    let calls = vec![r.write_call(&format!("{WT}/w2/new")), r.write_call(&format!("{N1}/own")), r.write_call("proj/own")];
    let out = r.session("proj", &["--resume", X], calls);
    out.denied(0);
    out.ok(1);
    out.ok(2);
    // 目前目錄在 w2 內時以 w2 為準，狀態不能放寬。
    let calls = vec![r.write_call(&format!("{N1}/again")), r.write_call(&format!("{WT}/w2/own"))];
    let out = r.session(&format!("{WT}/w2"), &["--resume", X], calls);
    out.denied(0);
    out.ok(1);
}

// ---- L4（AC-189-20）：使用者層的狀態檔不可信 ----

fn saved(r: &Repos, repo: &str, worktree: &str, original: &str) -> Value {
    json!({"common_dir": repo, "worktree": worktree, "original_dir": original, "entry": "created", "x": r.str("")})
}

/// 會話 `X` 的狀態檔改成 `content` 後恢復：從 w1 與主工作樹執行，隔離與離開都不受它影響。
#[track_caller]
fn assert_untrusted(r: &Repos, case: &str) {
    let before = std::fs::read(r.state_file(X)).unwrap_or_default();
    let w1 = format!("{WT}/w1");
    let calls = vec![r.write_call(&format!("{WT}/w2/new")), r.write_call(&format!("{w1}/own")), exit(), pwd()];
    let out = r.session(&w1, &["--resume", X], calls);
    out.denied(0);
    out.ok(1);
    out.err(2);
    out.at(3, r, &w1);
    let out = r.session("proj", &["--resume", X], vec![r.write_call(&format!("{WT}/w2/ok")), exit(), pwd()]);
    out.ok(0); // 主工作樹不隔離
    out.err(1);
    out.at(2, r, "proj");
    r.assert_worktrees_intact(case);
    assert_eq!(std::fs::read(r.state_file(X)).unwrap_or_default(), before, "{case}");
}

fn with_saved_session() -> Repos {
    let r = Repos::new();
    r.session("proj", &["--session-id", X], vec![enter_path(".claude/worktrees/w1")]).ok(0);
    assert_saved(&r, &format!("{WT}/w1"));
    r
}

#[test]
fn l4_unreadable_state_is_ignored() {
    let r = with_saved_session();
    let (git, w2, proj) = (r.str("proj/.git"), r.str(&format!("{WT}/w2")), r.str("proj"));
    let valid = saved(&r, &git, &w2, &proj).to_string();
    let file = r.state_file(X);
    for (case, content) in [
        ("損毀", "{\"worktree\":".to_string()),
        ("相對的 worktree", saved(&r, &git, ".claude/worktrees/w2", &proj).to_string()),
        ("相對的原目錄", saved(&r, &git, &w2, ".").to_string()),
        ("相對的庫", saved(&r, ".git", &w2, &proj).to_string()),
    ] {
        std::fs::write(&file, content).unwrap();
        assert_untrusted(&r, case);
    }
    std::fs::write(r.path("elsewhere.json"), &valid).unwrap();
    std::fs::remove_file(&file).unwrap();
    symlink(r.path("elsewhere.json"), &file).unwrap();
    assert_untrusted(&r, "符號連結");
    // 對照：同樣的內容放在一般檔案就會採用，證明上面不是因為內容無效。
    std::fs::remove_file(r.path(&format!("{WT}/w2/ok"))).unwrap(); // assert_untrusted 寫入的檔案；有變更就不會移除
    std::fs::remove_file(&file).unwrap();
    std::fs::write(&file, &valid).unwrap();
    r.session("proj", &["--resume", X], vec![exit()]).ok(0);
    assert!(!r.exists(&format!("{WT}/w2")));
}

#[test]
fn l4_state_that_does_not_match_the_repo_is_ignored() {
    let r = with_saved_session();
    let (git, proj) = (r.str("proj/.git"), r.str("proj"));
    std::fs::create_dir_all(r.path(&format!("{WT}/w2/sub"))).unwrap();
    r.git("proj", &["worktree", "add", "-q", "-b", "gone", ".claude/worktrees/gone"]);
    std::fs::rename(r.path(&format!("{WT}/gone")), r.path("kept")).unwrap();
    r.git("proj", &["worktree", "prune"]);
    std::fs::rename(r.path("kept"), r.path(&format!("{WT}/gone"))).unwrap();
    let ow = r.str("other/.claude/worktrees/ow");
    for (case, repo, worktree) in [
        ("主工作樹", &git, proj.clone()),
        ("根目錄", &git, "/".into()),
        ("子目錄", &git, r.str(&format!("{WT}/w2/sub"))),
        ("已取消登記", &git, r.str(&format!("{WT}/gone"))),
        ("另一個庫的 worktree", &git, ow.clone()),
        ("另一個庫", &r.str("other/.git"), ow),
        ("記錄的庫不同", &r.str("other/.git"), r.str(&format!("{WT}/w2"))),
    ] {
        std::fs::write(r.state_file(X), saved(&r, repo, &worktree, &proj).to_string()).unwrap();
        assert_untrusted(&r, case);
    }
    assert!(r.exists(&format!("{WT}/gone/a.txt")));
}

/// 沙箱與產品的條件相同：`bwrap` 可用（網路隔離不需要 `socat`，SA-336）。無法驗證時印出 `SKIPPED`，不代表通過。
fn sandbox_available() -> bool {
    let args = ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--unshare-pid", "true"];
    let ready = Command::new("bwrap").args(args).output().is_ok_and(|o| o.status.success());
    assert!(ready || std::env::var_os("OMMD_TEST_REQUIRE_BWRAP").is_none(), "bwrap 無法使用");
    if !ready {
        use std::io::Write;
        let _ = writeln!(std::io::stderr(), "SKIPPED（未驗證）l4_state_is_read_only_in_the_sandbox");
    }
    ready
}

#[test]
fn l4_state_is_read_only_in_the_sandbox() {
    if !sandbox_available() {
        return;
    }
    let r = Repos::new();
    std::fs::create_dir_all(r.path("home/.local")).unwrap();
    r.write("home/.ommd/settings.json", r#"{"sandbox":{"enabled":true,"filesystem":{"allowWrite":["~/.local"]}}}"#);
    // 目錄還不存在：不能搶先建立。
    let plant = format!("mkdir -p ~/.local/state/ommd/worktrees; echo x > ~/.local/state/ommd/worktrees/{X}.json; echo done");
    r.session("proj", &[], vec![bash(&plant), bash("echo x > ~/.local/allowed")]);
    assert!(r.exists("home/.local/allowed"), "allowWrite 應生效");
    assert!(!r.exists(&format!("{STATES}/{X}.json")));
    // 已有狀態檔：不能改寫、刪除或搬走目錄。
    r.session("proj", &["--session-id", X], vec![enter("n1")]).ok(0);
    let before = r.state(X);
    let file = format!("~/.local/state/ommd/worktrees/{X}.json");
    let tamper = [format!("echo x > {file}; echo done"), format!("rm -f {file}; echo done"), "mv ~/.local/state ~/.local/s2; echo done".into()];
    r.session("proj", &["--resume", X], tamper.iter().map(|c| bash(c)).collect());
    assert_eq!(r.state(X), before);
    assert!(!r.exists("home/.local/s2"));
}

// ---- L5（AC-189-21）：離開時的異常 ----

#[test]
fn l5_locked_worktree_stays_current() {
    let r = Repos::new();
    let calls = vec![
        enter("n1"),
        bash("git worktree lock \"$PWD\""),
        exit(),
        pwd(),
        r.write_call(&format!("{WT}/w2/new")),
        bash("git worktree unlock \"$PWD\""),
        exit(),
        pwd(),
    ];
    let out = r.session("proj", &[], calls);
    assert!(out.err(2).contains("lock"), "{:?}", out.results);
    out.at(3, &r, N1);
    out.denied(4);
    out.ok(6);
    out.at(7, &r, "proj");
    assert!(!r.exists(N1));
}

#[test]
fn l5_missing_original_directory_falls_back_to_the_main_tree() {
    let r = Repos::new();
    std::fs::create_dir(r.path("proj/sub")).unwrap();
    let remove = bash(&format!("rmdir '{}'", r.str("proj/sub")));
    let out = r.session("proj/sub", &["--worktree", "side"], vec![remove, exit(), pwd()]);
    out.ok(0);
    let text = out.ok(1);
    assert!(text.contains(&r.str("proj/sub")) && text.contains("no longer exists"), "{text}");
    out.at(2, &r, "proj");
    assert!(!r.exists("proj/.ommd-worktrees/side"));
}

#[test]
fn l5_deleted_worktree_returns_to_the_original_directory() {
    let r = Repos::new();
    // 直接 `rm` 目前目錄會被擋（AC-153-13），改由腳本刪除，模擬其他程式刪掉 worktree。
    r.write("gone.sh", "rm -r \"$PWD\"; echo gone\n");
    let remove = bash(&format!("sh '{}'", r.str("gone.sh")));
    let out = r.session("proj", &[], vec![enter("n1"), remove, exit(), pwd(), exit()]);
    assert!(out.ok(1).contains("gone"), "{:?}", out.results);
    assert!(!r.exists(N1));
    assert!(out.ok(2).contains("nothing was removed"), "{:?}", out.results);
    out.at(3, &r, "proj");
    assert!(out.err(4).contains(NOT_ACTIVE));
    assert_eq!(r.worktrees("proj").len(), 4, "沒有執行移除，登記仍在");
    assert!(r.state_files().is_empty());
}

// ---- L9：會話 id ----

#[test]
fn l9_session_id_cannot_name_another_file() {
    let r = Repos::new();
    for id in ["../x", "a/b", "/abs", "..", ""] {
        for args in [&["--session-id", id][..], &["--resume", id], &["--session-id", id, "--worktree", "side"]] {
            let out = r.try_session("proj", args, vec![enter("n1")]);
            assert!(out.code != Some(0) && out.results.is_empty(), "{args:?}：{out:?}");
        }
    }
    // D-187：ommd 啟動時會建立 home/.local/state/oh-my-moda/active 登記，所以只檢查產品自己的狀態目錄
    assert!(!r.exists("home/.local/state/ommd") && !r.exists(N1));
}

// ---- L11：同時進出 ----

#[test]
fn l11_parallel_sessions_do_not_interfere() {
    let r = Repos::new();
    let rounds = |name: &str| {
        let own = |i| format!("{WT}/worktree-{name}{i}");
        let calls = (0..10).flat_map(|i| {
            let write = bash("git status --porcelain");
            [enter(&format!("{name}{i}")), pwd(), write, r.write_call(&format!("{WT}/w2/{name}{i}")), exit(), pwd()]
        });
        let out = r.session("proj", &[], calls.collect());
        for i in 0..10 {
            out.ok(i * 6);
            out.at(i * 6 + 1, &r, &own(i));
            out.ok(i * 6 + 2);
            out.denied(i * 6 + 3);
            out.ok(i * 6 + 4);
            out.at(i * 6 + 5, &r, "proj");
            assert!(!r.exists(&own(i)));
        }
    };
    std::thread::scope(|s| {
        s.spawn(|| rounds("a"));
        s.spawn(|| rounds("b"));
    });
    r.assert_worktrees_intact("同時進出");
    assert!(r.state_files().is_empty());
}
