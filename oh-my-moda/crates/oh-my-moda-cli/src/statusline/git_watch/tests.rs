//! SA-377 第 2 批單元測試：GitWatch 背景查詢與快取（假的 query，不啟動 git；用
//! gate 控制 query 何時完成，不用 sleep 猜時間）。

use super::*;
use super::worker::Msg;
use crate::statusline::git_info::{GitFields, Target};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

fn target(cwd: &str) -> Target {
    Target { cwd: cwd.into(), worktree: None }
}

fn fields(gw: &str) -> GitFields {
    GitFields { git_worktree: Some(gw.to_string()), ..Default::default() }
}

/// 假的查詢函式：呼叫時記錄 target，然後等待 gate 打開才回傳結果。
struct Fake {
    targets: Mutex<Vec<Target>>,
    gate: Arc<(Mutex<bool>, Condvar)>,
    result: Mutex<GitFields>,
}

impl Fake {
    fn new() -> Self {
        Self {
            targets: Mutex::new(Vec::new()),
            gate: Arc::new((Mutex::new(false), Condvar::new())),
            result: Mutex::new(GitFields::default()),
        }
    }
    fn query(&self, target: &Target) -> GitFields {
        self.targets.lock().unwrap().push(target.clone());
        let (lock, cvar) = &*self.gate;
        let mut started = lock.lock().unwrap();
        while !*started {
            started = cvar.wait(started).unwrap();
        }
        self.result.lock().unwrap().clone()
    }
    fn open(&self) {
        let (lock, cvar) = &*self.gate;
        *lock.lock().unwrap() = true;
        cvar.notify_all();
    }
    fn close(&self) {
        let (lock, _) = &*self.gate;
        *lock.lock().unwrap() = false;
    }
    fn set_result(&self, r: GitFields) {
        *self.result.lock().unwrap() = r;
    }
    fn calls(&self) -> Vec<Target> {
        self.targets.lock().unwrap().clone()
    }
}

/// 啟動 GitWatch，回傳 (watch, receiver, fake)。
fn harness(fake: &Arc<Fake>) -> (GitWatch, std::sync::mpsc::Receiver<Msg>) {
    let (tx, rx) = std::sync::mpsc::channel();
    let fake_clone = Arc::clone(fake);
    let query: Arc<dyn Fn(&Target) -> GitFields + Send + Sync> =
        Arc::new(move |t| fake_clone.query(t));
    let watch = GitWatch::spawn(tx, query);
    (watch, rx)
}

/// 取出 Msg::Trigger 的 payload。
fn payload_of(m: Msg) -> Value {
    match m {
        Msg::Trigger { payload, .. } => payload,
        Msg::Config(_) => panic!("unexpected Config message"),
    }
}

/// git_worktree 欄位是否存在。
fn has_git_worktree(v: &Value) -> bool {
    v["workspace"].get("git_worktree").is_some()
}

/// 第一次 submit：立刻收到沒有 git 欄位的 Trigger；查詢完成後收到第二個，有欄位。
#[test]
fn first_submit_omits_git_then_query_adds_it() {
    let fake = Arc::new(Fake::new());
    fake.close();
    let (watch, rx) = harness(&fake);
    let t = target("/a");
    watch.submit(t.clone(), json!({}), false);
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert!(!has_git_worktree(&v), "{v}");
    fake.set_result(fields("wt"));
    fake.open();
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert!(has_git_worktree(&v), "{v}");
    assert_eq!(v["workspace"]["git_worktree"], "wt");
}

/// 相同 target 再次 submit、結果不變：嵌入欄位取快取，query 只呼叫一次後不再重複。
#[test]
fn same_target_unchanged_result_uses_cache() {
    let fake = Arc::new(Fake::new());
    fake.close();
    let (watch, rx) = harness(&fake);
    let t = target("/a");
    watch.submit(t.clone(), json!({}), false);
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert!(!has_git_worktree(&v), "{v}");
    fake.set_result(fields("wt"));
    fake.open();
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert_eq!(v["workspace"]["git_worktree"], "wt");
    // 再次 submit 相同 target：embedded 取快取 fields("wt")，送一個有欄位的 Trigger；
    // 背景查詢回傳 fields("wt") 與 embedded 相同，不再送。
    watch.submit(t.clone(), json!({}), false);
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert_eq!(v["workspace"]["git_worktree"], "wt");
    assert_eq!(fake.calls().len(), 2, "{:?}", fake.calls());
    // 再沒有額外的 Trigger。
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(1)),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
    );
}

/// 查詢進行中連續 submit 三次：之後只再查詢一次；最後一個 Trigger 的內容屬於
/// 最後一次 submit。
#[test]
fn continuous_submit_during_query_queries_once_last_wins() {
    let fake = Arc::new(Fake::new());
    fake.close();
    let (watch, rx) = harness(&fake);
    let t = target("/a");
    watch.submit(t.clone(), json!({"seq": 1}), false);
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert_eq!(v["seq"], 1);
    assert!(!has_git_worktree(&v), "{v}");
    watch.submit(t.clone(), json!({"seq": 2}), false);
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert_eq!(v["seq"], 2);
    watch.submit(t.clone(), json!({"seq": 3}), false);
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert_eq!(v["seq"], 3);
    fake.set_result(fields("wt"));
    fake.open();
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert_eq!(v["seq"], 3, "{v}");
    assert_eq!(v["workspace"]["git_worktree"], "wt");
    // 再沒有額外的 Trigger。
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(1)),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
    );
    // query 只被呼叫 1 次（取最後一次 submit 的 target）。
    let calls = fake.calls();
    assert_eq!(calls.len(), 1, "{:?}", calls);
    assert_eq!(calls[0].cwd, "/a");
}

/// 換 target：第一個 Trigger 沒有舊目錄的欄位；查詢只針對新 target。
#[test]
fn switch_target_no_stale_fields() {
    let fake = Arc::new(Fake::new());
    fake.close();
    let (watch, rx) = harness(&fake);
    let ta = target("/a");
    let tb = target("/b");
    watch.submit(ta.clone(), json!({}), false);
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert!(!has_git_worktree(&v), "{v}");
    watch.submit(tb.clone(), json!({}), false);
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert!(!has_git_worktree(&v), "{v}");
    fake.set_result(fields("wtb"));
    fake.open();
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert_eq!(v["workspace"]["git_worktree"], "wtb");
    assert_eq!(v["cwd"], "/b");
    let calls = fake.calls();
    assert_eq!(calls.len(), 1, "{:?}", calls);
    assert_eq!(calls[0].cwd, "/b");
}

/// 結果由有值變成沒有值：第二個 Trigger 沒有該鍵。
#[test]
fn result_from_some_to_none_removes_key() {
    let fake = Arc::new(Fake::new());
    fake.close();
    let (watch, rx) = harness(&fake);
    let t = target("/a");
    watch.submit(t.clone(), json!({}), false);
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert!(!has_git_worktree(&v), "{v}");
    fake.set_result(fields("wt"));
    fake.open();
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert_eq!(v["workspace"]["git_worktree"], "wt");
    // 再次 submit：embedded 取快取 fields("wt")，送有欄位的 Trigger；背景查詢回傳
    // default（無值）後移除欄位。
    fake.close();
    watch.submit(t.clone(), json!({}), false);
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert_eq!(v["workspace"]["git_worktree"], "wt");
    fake.open();
    let v = payload_of(rx.recv_timeout(Duration::from_secs(5)).unwrap());
    assert!(!has_git_worktree(&v), "{v}");
}
