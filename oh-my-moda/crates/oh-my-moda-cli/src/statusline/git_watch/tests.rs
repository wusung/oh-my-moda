//! `GitWatch` 的排程與快取。查詢換成假函式：每次開始時回報 target，等測試給結果才返回，
//! 因此先後順序由測試決定，不靠等待時間。

use super::super::git_info::RepoInfo;
use super::*;
use serde_json::json;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

const WAIT: Duration = Duration::from_secs(20);

struct Harness {
    watch: GitWatch,
    updates: Receiver<Msg>,
    started: Receiver<Target>,
    results: Sender<GitFields>,
}

impl Harness {
    fn new() -> Self {
        let (tx, updates) = channel();
        let (started_tx, started) = channel();
        let (results, results_rx) = channel::<GitFields>();
        let io = Mutex::new((started_tx, results_rx));
        let query = move |target: &Target| {
            let io = io.lock().unwrap();
            io.0.send(target.clone()).unwrap();
            // 測試結束時通道關閉，執行緒不必再回傳有意義的結果。
            io.1.recv().unwrap_or_default()
        };
        Self { watch: GitWatch::spawn(tx, Arc::new(query)), updates, started, results }
    }

    fn submit(&self, target: &Target, seq: u32) {
        self.watch.submit(target.clone(), json!({"seq": seq, "workspace": {}}), false);
    }

    /// 下一次更新的 (seq, git_worktree)。
    fn update(&self) -> (u64, Option<String>) {
        let Msg::Trigger { payload, .. } = self.updates.recv_timeout(WAIT).expect("沒有更新") else {
            panic!("預期 Trigger");
        };
        let name = payload["workspace"].get("git_worktree").map(|v| v.as_str().expect("不可為 null").to_string());
        (payload["seq"].as_u64().unwrap(), name)
    }

    fn query_started(&self) -> Target {
        self.started.recv_timeout(WAIT).expect("沒有開始查詢")
    }

    /// 給出結果，並等背景執行緒處理完（快取與更新在同一次鎖定內寫入）。
    fn finish_query(&self, fields: GitFields) {
        self.watch.shared.lock().cache = None;
        self.results.send(fields).unwrap();
        let start = Instant::now();
        while self.watch.shared.lock().cache.is_none() {
            assert!(start.elapsed() < WAIT, "查詢結果沒有處理");
            std::thread::yield_now();
        }
    }

    /// 處理完之後沒有多送更新，也沒有多查一次：下一個開始的查詢與下一次更新都屬於新的目錄。
    fn assert_idle(&self) {
        let end = target("/end");
        self.submit(&end, 99);
        assert_eq!(self.query_started(), end, "多查了一次");
        assert_eq!(self.update().0, 99, "多送了一次更新");
    }
}

fn target(cwd: &str) -> Target {
    Target { cwd: cwd.into(), worktree: None }
}

fn named(name: &str) -> GitFields {
    GitFields { git_worktree: Some(name.into()), ..GitFields::default() }
}

#[test]
fn first_update_does_not_wait_for_git() {
    let (h, a) = (Harness::new(), target("/a"));
    h.submit(&a, 1);
    assert_eq!(h.query_started(), a);
    // 查詢還沒結束，狀態列已更新。
    assert_eq!(h.update(), (1, None));
    h.results.send(named("wt")).unwrap();
    assert_eq!(h.update(), (1, Some("wt".into())));
}

#[test]
fn unchanged_result_comes_from_the_cache_without_a_second_update() {
    let (h, a) = (Harness::new(), target("/a"));
    h.submit(&a, 1);
    h.results.send(named("wt")).unwrap();
    assert_eq!((h.update(), h.update()), ((1, None), (1, Some("wt".into()))));
    h.query_started();
    h.submit(&a, 2);
    assert_eq!(h.update(), (2, Some("wt".into())));
    h.query_started();
    h.finish_query(named("wt"));
    h.assert_idle();
}

#[test]
fn submits_during_a_query_collapse_into_the_last_one() {
    let (h, a) = (Harness::new(), target("/a"));
    h.submit(&a, 1);
    h.query_started();
    for seq in 2..=4 {
        h.submit(&a, seq);
    }
    for seq in 1..=4 {
        assert_eq!(h.update(), (seq, None));
    }
    h.results.send(named("old")).unwrap();
    // 第一次的結果已過期，不送；之後只再查一次，內容屬於最後一次。
    h.query_started();
    h.finish_query(named("new"));
    assert_eq!(h.update(), (4, Some("new".into())));
    h.assert_idle();
}

#[test]
fn changing_directory_never_shows_the_previous_directory() {
    let (h, a, b) = (Harness::new(), target("/a"), target("/b"));
    h.submit(&a, 1);
    h.results.send(named("in-a")).unwrap();
    assert_eq!((h.update(), h.update()), ((1, None), (1, Some("in-a".into()))));
    assert_eq!(h.query_started(), a);
    h.submit(&b, 2);
    assert_eq!(h.update(), (2, None));
    assert_eq!(h.query_started(), b);
    h.results.send(named("in-b")).unwrap();
    assert_eq!(h.update(), (2, Some("in-b".into())));
}

#[test]
fn a_value_that_disappears_is_removed() {
    let (h, a) = (Harness::new(), target("/a"));
    h.submit(&a, 1);
    h.results.send(named("wt")).unwrap();
    assert_eq!((h.update(), h.update()), ((1, None), (1, Some("wt".into()))));
    h.submit(&a, 2);
    assert_eq!(h.update(), (2, Some("wt".into())));
    h.results.send(GitFields::default()).unwrap();
    assert_eq!(h.update(), (2, None));
}

#[test]
fn set_git_writes_every_field_and_removes_missing_ones() {
    let inside = Target { cwd: "/r/wt/sub".into(), worktree: Some(("/r/wt".into(), "/r/src".into())) };
    let fields = GitFields {
        git_worktree: Some("wt".into()),
        repo: Some(RepoInfo { host: "h".into(), owner: "g/sub".into(), name: "n".into() }),
        branch: Some("topic".into()),
        original_branch: Some("main".into()),
    };
    let mut payload = json!({"cwd": "/r", "workspace": {"added_dirs": []}});
    set_git(&mut payload, &inside, &fields);
    let worktree = json!({"name": "wt", "path": "/r/wt", "original_cwd": "/r/src", "branch": "topic", "original_branch": "main"});
    assert_eq!(payload["worktree"], worktree);
    let repo = json!({"host": "h", "owner": "g/sub", "name": "n"});
    assert_eq!(payload["workspace"], json!({"added_dirs": [], "git_worktree": "wt", "repo": repo}));
    // 查不到分支（例：detached）時只省略分支。
    set_git(&mut payload, &inside, &GitFields::default());
    assert_eq!(payload["worktree"], json!({"name": "wt", "path": "/r/wt", "original_cwd": "/r/src"}));
    set_git(&mut payload, &target("/r"), &GitFields::default());
    assert_eq!(payload, json!({"cwd": "/r", "workspace": {"added_dirs": []}}));
}
