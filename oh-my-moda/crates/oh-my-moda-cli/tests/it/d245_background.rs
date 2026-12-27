//! D-245：代理網址無法解析時，在建立 worktree（D-248）與終止舊的背景行程之前結束。
#![cfg(unix)]

use crate::d114_support::{alive, Run, SLOW};
use crate::d235_support::Repos;
use crate::d114_support;
use crate::d235_support;

#[track_caller]
fn assert_stopped(run: &Run) {
    assert_eq!(run.code, Some(1), "{}{}", run.stdout, run.stderr);
    assert!(run.stderr.contains("HTTPS_PROXY") && run.stderr.contains("http://proxy.example.com:8080"), "{}", run.stderr);
    assert!(!run.stderr.contains("fakepass"), "{}", run.stderr);
}

fn break_proxy(repos: &mut Repos) {
    repos.0.env("HTTPS_PROXY", "http://fakeuser:fakepass@127.0.0.1:1x");
}

#[test]
fn no_worktree_is_created() {
    let mut repos = Repos::new();
    break_proxy(&mut repos);
    let before = repos.worktrees("proj");
    for args in [&["--background", "--worktree", "foo", "-p", "hi"][..], &["--worktree", "foo", "-p", "hi"]] {
        assert_stopped(&repos.run(args));
        assert_eq!(repos.worktrees("proj"), before, "{args:?}");
        assert!(!repos.exists("proj/.ommd-worktrees") && !repos.has_branch("foo"), "{args:?}");
        assert!(repos.records().is_empty(), "{args:?}");
        assert_eq!(repos.hits(), 0, "{args:?}");
    }
}

#[test]
fn respawn_keeps_the_old_process() {
    let mut repos = Repos::new();
    let id = repos.background(&["--worktree", "foo", "-p", SLOW]);
    let pid = repos.pid(&id);
    repos.wait_slow_requests("舊行程送出請求", 0);
    let (record, worktrees, hits) = (repos.record(&id), repos.worktrees("proj"), repos.hits());
    break_proxy(&mut repos);
    for args in [&["respawn", &id][..], &["respawn", "--all"]] {
        assert_stopped(&repos.run(args));
        assert!(alive(pid), "{args:?}：舊行程應繼續執行");
        assert_eq!(repos.record(&id), record, "{args:?}");
    }
    assert_eq!((repos.worktrees("proj"), repos.hits()), (worktrees, hits));
}
