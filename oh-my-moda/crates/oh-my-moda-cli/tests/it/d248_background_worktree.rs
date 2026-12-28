//! D-248（REQ-055、REQ-036、REQ-062，REQ-189 FR-189-17、18）：`--background --worktree` 只建立一次
//! worktree，背景行程與 `respawn` 都在其中執行。
#![cfg(unix)]

use crate::d114_support::{alive, SLOW};
use crate::d235_support::*;
use crate::d248_support::*;
use crate::d251_support::Chat;
use crate::d248_support;
use crate::d114_support;
use crate::d235_support;
use crate::d251_support;

const FOO: &str = "proj/.ommd-worktrees/foo";

/// 只多了一個 worktree，沒有巢狀的，紀錄的目錄就是它；回傳它的位置。
#[track_caller]
fn only_worktree(bg: &Bg, done: &Finished) -> String {
    let added = bg.added();
    assert_eq!(added.len(), 1, "{added:?}");
    assert!(!bg.exists(&format!("{}/.ommd-worktrees", added[0])));
    assert_eq!(done.record["cwd"], bg.str(&added[0]));
    added[0].clone()
}

// ---- L1：只建立一次，工作在其中執行 ----

#[test]
fn l1_named_worktree_runs_the_work_once() {
    let mut bg = Bg::new();
    for i in 0..2 {
        let name = format!("foo{i}");
        let done = bg.background_in("proj", &["--worktree", &name, "hi"], vec![]);
        assert_eq!(bg.model_requests(), 1, "{}", done.out.stderr);
        assert_eq!(bg.added().len(), i + 1);
        assert_eq!(done.record["cwd"], bg.str(&format!("proj/.ommd-worktrees/{name}")));
        assert!(!bg.exists(&format!("proj/.ommd-worktrees/{name}/.ommd-worktrees")));
        let agents = bg.run_in("proj", &["agents"]).stdout;
        assert!(agents.contains(&format!("CWD: {}", bg.str(&format!("proj/.ommd-worktrees/{name}")))), "{agents}");
    }
}

#[test]
fn l1_work_runs_in_the_named_worktree() {
    let mut bg = Bg::new();
    let done = bg.background_in("proj", &["--worktree", "foo", "hi"], vec![pwd()]);
    assert_eq!(only_worktree(&bg, &done), FOO);
    done.out.at(0, &bg, FOO);
}

/// L1、範圍 6：自動產生的名稱，前景與背景相同；`respawn` 也沿用。
#[test]
fn l1_unnamed_worktree_is_shared_by_every_process() {
    let mut bg = Bg::new();
    let done = bg.background_in("proj", &["hi", "--worktree"], vec![pwd()]);
    let worktree = only_worktree(&bg, &done);
    assert!(worktree.starts_with("proj/.ommd-worktrees/ommd-"), "{worktree}");
    done.out.at(0, &bg, &worktree);

    let again = bg.respawn(&done.id, vec![pwd()]);
    assert_eq!(only_worktree(&bg, &again), worktree);
    again.out.at(0, &bg, &worktree);
}

// ---- L2：respawn ----

#[test]
fn l2_respawn_uses_the_same_worktree() {
    let mut bg = Bg::new();
    let first = bg.background_in("proj", &["--worktree", "foo", "hi"], vec![]);
    for _ in 0..2 {
        let again = bg.respawn(&first.id, vec![pwd()]);
        again.out.at(0, &bg, FOO);
        assert_eq!(only_worktree(&bg, &again), FOO);
        assert_eq!(again.conversation(), first.conversation());
    }
}

/// 執行中的工作階段：舊行程結束，新行程在同一個目錄執行。
#[test]
fn l2_running_session_is_replaced_in_place() {
    let r = Repos::new();
    let id = r.background(&["--worktree", "foo", SLOW]);
    let old = r.pid(&id);
    let before = r.wait_slow_requests("舊行程送出請求", 0);
    let run = r.run(&["respawn", &id]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    assert!(!alive(old) && r.pid(&id) != old);
    r.wait_slow_requests("重啟後的行程送出請求", before);
    assert_eq!(r.worktrees("proj").len(), 4);
    assert_eq!(r.record(&id)["cwd"], r.str(FOO));
}

/// 目錄已刪除，或原處變成一般目錄：報錯，不改用其他目錄，也不另外建立。
#[test]
fn l2_respawn_reports_a_missing_worktree() {
    let mut bg = Bg::new();
    let done = bg.background_in("proj", &["--worktree", "foo", "hi"], vec![]);
    bg.script(vec![]);
    bg.git("proj", &["worktree", "remove", ".ommd-worktrees/foo"]);
    for case in ["deleted", "ordinary directory"] {
        for args in [&["respawn", &done.id][..], &["respawn"]] {
            let run = bg.run_in("proj", args);
            assert_eq!(run.code, Some(1), "{case}：{}{}", run.stdout, run.stderr);
            assert!(run.stderr.contains(&bg.str(FOO)), "{case}：{}", run.stderr);
            assert_eq!((bg.added(), bg.record(&done.id)), (vec![], done.record.clone()), "{case}");
        }
        std::fs::create_dir_all(bg.path(FOO)).unwrap();
    }
    assert_eq!(bg.model_requests(), 0);
}

/// 執行中的工作階段：worktree 不見時 `respawn` 報錯，舊行程不受影響。
#[test]
fn l2_failed_respawn_keeps_the_old_process() {
    let r = Repos::new();
    let id = r.background(&["--worktree", "foo", SLOW]);
    let old = r.pid(&id);
    std::fs::remove_dir_all(r.path(FOO)).unwrap();
    for args in [&["respawn", &id][..], &["respawn", "--all"]] {
        let run = r.run(args);
        assert_eq!(run.code, Some(1), "{}{}", run.stdout, run.stderr);
        assert!(run.stderr.contains(&r.str(FOO)), "{}", run.stderr);
        assert!(alive(old) && r.pid(&id) == old);
    }
}

/// 修正前建立的紀錄沒有 worktree 資訊：報錯，不再建立巢狀的 worktree。
#[test]
fn l2_records_from_older_versions_are_refused() {
    let mut bg = Bg::new();
    let done = bg.background_in("proj", &["--worktree", "foo", "hi"], vec![]);
    bg.edit_record(&done.id, |r| drop(r.as_object_mut().unwrap().remove("worktree")));
    bg.script(vec![]);
    let run = bg.run_in("proj", &["respawn", &done.id]);
    assert_eq!(run.code, Some(1), "{}{}", run.stdout, run.stderr);
    assert!(run.stderr.contains("older version"), "{}", run.stderr);
    assert_eq!((only_worktree(&bg, &done).as_str(), bg.model_requests()), (FOO, 0));
}

// ---- L3：前景就報錯 ----

#[test]
fn l3_existing_worktree_or_branch_fails_in_the_foreground() {
    let mut bg = Bg::new();
    bg.git("proj", &["branch", "taken"]);
    bg.git("proj", &["worktree", "add", "-q", "-b", "used", ".ommd-worktrees/used"]);
    let before = bg.worktrees("proj");
    bg.script(vec![]);
    for name in ["taken", "used"] {
        let run = bg.run_in("proj", &["--background", "--worktree", name, "hi"]);
        assert_eq!(run.code, Some(1), "{name}：{}{}", run.stdout, run.stderr);
        assert!(!run.stdout.contains(STARTED) && !run.stderr.contains(STARTED), "{name}：{}", run.stdout);
        assert!(run.stderr.contains("already exists"), "{name}：{}", run.stderr);
        assert!(bg.records().is_empty(), "{name}");
    }
    assert_eq!((bg.worktrees("proj"), bg.model_requests()), (before, 0));
}

// ---- L4：會話狀態（FR-189-17、18）----

/// 背景工作階段在 `foo` 內結束，寫入其他 worktree 被拒絕。
#[track_caller]
fn finished_in_foo(bg: &mut Bg, cwd: &str) -> Finished {
    let calls = vec![bg.write_call(&format!("{WT}/w2/new")), bg.write_call(&format!("{FOO}/new.ignored"))];
    bg.write("proj/.git/info/exclude", "*.ignored\n");
    let done = bg.background_in(cwd, &["--worktree", "foo", "hi"], calls);
    done.out.denied(0);
    done.out.ok(1);
    assert!(!bg.exists(&format!("{WT}/w2/new")));
    let state = bg.state(&done.conversation());
    assert_eq!((&state["worktree"], &state["original_dir"]), (&bg.str(FOO).into(), &bg.str(cwd).into()));
    // `ExitWorktree` 依這兩個欄位刪除分支、計算新的 commit（D-249）。
    assert_eq!((&state["branch"], &state["base"]), (&"foo".into(), &commit_of(bg, "main").unwrap().into()));
    assert_eq!(state, done.record["worktree"], "與紀錄相同");
    done
}

/// 分支 `name` 指向的 commit；分支不存在時為 `None`。
fn commit_of(bg: &Bg, name: &str) -> Option<String> {
    let args = ["rev-parse", "--verify", "-q", &format!("refs/heads/{name}")];
    let out = std::process::Command::new("git").current_dir(bg.path("proj")).args(args).output().unwrap();
    out.status.success().then(|| String::from_utf8(out.stdout).unwrap().trim().to_string())
}

/// `foo` 與它的分支都已移除，其他 worktree 不變。
#[track_caller]
fn assert_foo_removed(bg: &Bg, case: &str) {
    assert!(!bg.exists(FOO), "{case}");
    assert_eq!(commit_of(bg, "foo"), None, "{case}");
    bg.assert_worktrees_intact(case);
}

/// 從 worktree 或主工作樹恢復，都能離開並回到最初的目錄。
#[test]
fn l4_resumed_session_returns_to_the_first_directory() {
    for from in [FOO, "proj"] {
        let mut bg = Bg::new();
        std::fs::create_dir(bg.path("proj/sub")).unwrap();
        let conversation = finished_in_foo(&mut bg, "proj/sub").conversation();
        let calls = vec![bg.write_call(&format!("{WT}/w2/new")), exit(), pwd()];
        let out = bg.session(from, &["--resume", &conversation], calls);
        out.denied(0);
        out.ok(1);
        out.at(2, &bg, "proj/sub");
        assert_foo_removed(&bg, from);
    }
}

#[test]
fn l4_attached_session_can_leave() {
    let mut bg = Bg::new();
    let done = finished_in_foo(&mut bg, "proj");
    let mut chat = Chat::start(&bg, "proj", &["attach", &done.id]);
    let out = chat.turn(vec![pwd(), exit(), pwd()]);
    out.at(0, &bg, FOO);
    out.ok(1);
    out.at(2, &bg, "proj");
    assert_foo_removed(&bg, "attach");
}

/// 背景工作階段自己離開；之後 `respawn` 報錯，不另外建立。
#[test]
fn l4_background_session_can_leave_by_itself() {
    let mut bg = Bg::new();
    let done = bg.background_in("proj", &["--worktree", "foo", "hi"], vec![exit(), pwd()]);
    done.out.ok(0);
    done.out.at(1, &bg, "proj");
    assert_foo_removed(&bg, "背景離開");
    let run = bg.run_in("proj", &["respawn", &done.id]);
    assert_eq!((run.code, bg.added().len()), (Some(1), 0), "{}{}", run.stdout, run.stderr);
}

#[test]
fn l4_respawned_session_can_leave() {
    let mut bg = Bg::new();
    let id = finished_in_foo(&mut bg, "proj").id;
    let again = bg.respawn(&id, vec![bg.write_call(&format!("{WT}/w2/new")), exit(), pwd()]);
    again.out.denied(0);
    again.out.ok(1);
    again.out.at(2, &bg, "proj");
    assert_foo_removed(&bg, "respawn");
}

/// 基礎是建立時的 commit，不是 `respawn` 時的：先前的 commit 仍算變更，不會被直接移除（D-249）。
#[test]
fn l4_commits_from_before_a_respawn_are_not_discarded() {
    let mut bg = Bg::new();
    let commit = "git -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m work";
    let first = bg.background_in("proj", &["--worktree", "foo", "hi"], vec![bash(commit), keep(), pwd()]);
    first.out.ok(1);
    first.out.at(2, &bg, "proj");
    let work = commit_of(&bg, "foo");
    assert!(work.is_some() && work != commit_of(&bg, "main"));

    let again = bg.respawn(&first.id, vec![exit(), pwd()]);
    assert!(again.out.err(0).contains("1 commit"), "{}", again.out.err(0));
    again.out.at(1, &bg, FOO);
    assert_eq!((only_worktree(&bg, &again).as_str(), commit_of(&bg, "foo")), (FOO, work));
}

// ---- L5：行程之間的資訊 ----

#[test]
fn l5_tools_do_not_inherit_background_variables() {
    let mut bg = Bg::new();
    let first = bg.background_in("proj", &["--worktree", "foo", "hi"], vec![bash("env")]);
    let again = bg.respawn(&first.id, vec![bash("env")]);
    for done in [first, again] {
        let env = done.out.ok(0);
        assert!(env.contains("HOME=") && !env.contains("OMMD_BG_"), "{env}");
        assert!(!env.to_ascii_lowercase().contains("worktree="), "{env}");
    }
}

/// 使用者自行設定背景行程的變數（不存在的或別人的紀錄）：worktree 照常建立，不採用紀錄的目錄。
#[test]
fn l5_variables_set_by_the_user_do_not_skip_creation() {
    let mut bg = Bg::new();
    let done = bg.background_in("proj", &["--worktree", "foo", "hi"], vec![]);
    let real = done.record["id"].as_str().unwrap().to_string();
    let mut expected = vec![FOO.to_string()];
    for (i, var) in ["OMMD_BG_WORKER", "OMMD_BG_RESPAWN"].iter().enumerate() {
        for (j, value) in [real.as_str(), "../../elsewhere"].iter().enumerate() {
            let name = format!("n{i}{j}");
            bg.script(vec![pwd()]);
            let out = bg.command(&["-p", "hi", "--worktree", &name]).env(var, value).output().unwrap();
            assert!(out.status.success(), "{var}={value}：{}", String::from_utf8_lossy(&out.stderr));
            assert_eq!(bg.model_requests(), 2);
            expected.push(format!("proj/.ommd-worktrees/{name}"));
            let mut added = bg.added();
            added.sort();
            assert_eq!(added, expected, "{var}={value}");
        }
    }
}

/// 同上，搭配 `--background`：另開新的紀錄，不改用別的工作階段的紀錄。
#[test]
fn l5_background_ignores_a_respawn_variable_set_by_the_user() {
    for own in [true, false] {
        let mut bg = Bg::new();
        let done = bg.background_in("proj", &["--worktree", "foo", "hi"], vec![]);
        let value = if own { done.record["id"].as_str().unwrap() } else { "../../elsewhere" };
        bg.repos.0.env("OMMD_BG_RESPAWN", value);
        let next = bg.background_in("proj", &["--worktree", "bar", "hi"], vec![pwd()]);
        next.out.at(0, &bg, "proj/.ommd-worktrees/bar");
        assert_eq!(bg.added().len(), 2);
        assert_eq!(bg.record(&done.id), done.record);
    }
}

// ---- L6：其他組合 ----

/// 未信任的資料夾（`--bg`）：沒有終端機時，`--bg` 在未信任資料夾內直接報錯，
/// 不建立 worktree、不送模型請求、不寫紀錄。
#[test]
fn l6_untrusted_folder() {
    let mut bg = Bg::new();
    bg.repos.0.env("OMMD_TRUST_WORKSPACE", "0");
    let before = bg.repos.records().len();
    let run = bg.run_in("proj", &["--background", "--worktree", "foo", "hi"]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    assert!(
        run.stderr.contains("this folder is not trusted"),
        "stderr 應含信任錯誤：{}",
        run.stderr
    );
    assert!(bg.added().is_empty(), "不應建立新 worktree：{:?}", bg.added());
    assert_eq!(bg.model_requests(), 0, "不應送模型請求");
    assert_eq!(
        bg.repos.records().len(),
        before,
        "不應寫入新紀錄"
    );
}

#[test]
fn l6_each_flag_alone_still_works() {
    let mut bg = Bg::new();
    let done = bg.background_in("proj", &["hi"], vec![pwd()]);
    done.out.at(0, &bg, "proj");
    assert!(bg.added().is_empty() && done.record["worktree"].is_null());
    let again = bg.respawn(&done.id, vec![pwd()]);
    again.out.at(0, &bg, "proj");

    let out = bg.session("proj", &["--worktree", "foo"], vec![pwd(), exit(), pwd()]);
    out.at(0, &bg, FOO);
    out.at(2, &bg, "proj");
    bg.assert_worktrees_intact("--worktree");
}

/// 從子目錄啟動，並以 `--name` 命名；可用名稱重啟。
#[test]
fn l6_subdirectory_and_name() {
    let mut bg = Bg::new();
    std::fs::create_dir(bg.path("proj/sub")).unwrap();
    let args = ["--worktree", "foo", "--name", "nightly", "hi"];
    let done = bg.background_in("proj/sub", &args, vec![pwd()]);
    done.out.at(0, &bg, FOO);
    assert_eq!((only_worktree(&bg, &done).as_str(), &done.record["name"]), (FOO, &"nightly".into()));
    bg.script(vec![pwd()]);
    let run = bg.run_in("proj", &["respawn", "nightly"]);
    assert_eq!((run.code, bg.added()), (Some(0), vec![FOO.to_string()]), "{}", run.stderr);
}
