//! D-187：ommd 執行期間登記使用過的目錄，供清理腳本判斷使用中（`/proc/<pid>/cwd` 已不可讀）。
#![cfg(target_os = "linux")]

mod d114_support;
mod d235_support;

use d235_support::*;

const X: &str = "d1870000-0000-4000-8000-000000000001";
const N1: &str = "proj/.claude/worktrees/worktree-n1";
const ACTIVE: &str = "home/.local/state/oh-my-moda/active";

/// 由執行中的會話印出登記檔。
fn show() -> Call {
    bash("cat ~/.local/state/oh-my-moda/active/*")
}

/// 第 `i` 次呼叫印出的登記路徑（去掉啟動時間；不含執行檔）。
#[track_caller]
fn dirs(out: &Out, i: usize) -> Vec<String> {
    let result: serde_json::Value = serde_json::from_str(out.ok(i)).unwrap();
    let rows = result["stdout"].as_str().unwrap().lines().map(|row| row.split_once('\t').unwrap().1.to_string());
    rows.filter(|path| !path.ends_with("/ommd")).collect()
}

#[test]
fn entered_worktrees_stay_registered_until_exit() {
    let r = Repos::new();
    let out = r.session("proj", &["--session-id", X], vec![show(), enter("n1"), show(), keep(), show()]);
    let (main, n1) = (r.str("proj"), r.str(N1));
    assert_eq!(dirs(&out, 0), [main.clone()], "啟動時");
    assert_eq!(dirs(&out, 2), [main.clone(), n1.clone()], "進入後主目錄與 worktree 都在使用中");
    assert_eq!(dirs(&out, 4), [main, n1], "離開後保留到行程結束");
    assert_eq!(std::fs::read_dir(r.path(ACTIVE)).unwrap().count(), 0, "正常結束時刪除登記");
}
