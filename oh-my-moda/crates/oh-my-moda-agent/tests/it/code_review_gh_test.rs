//! `/code-review` 與 `gh` 互動（PATH 假執行檔）：AC-276-04、AC-276-08、NFR-276-03（SA-294）。
//! 假 `gh` 為 /bin/sh 腳本＋chmod，僅 unix（D-040）。
#![cfg(unix)]
#[path = "code_review_common/mod.rs"] mod code_review_common;
use code_review_common::*;
use oh_my_moda_agent::code_review::command::run;
use oh_my_moda_agent::code_review::session::SessionState;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

const PR_DIFF: &str = "diff --git a/src/z.rs b/src/z.rs\n--- a/src/z.rs\n+++ b/src/z.rs\n@@ -1,2 +1,4 @@\n fn z() {}\n+let p = 1; // BUG pr one\n ok();\n+let q = 2; // BUG pr two\n";

/// 假 `gh`：記錄參數（欄位以 \x1f、呼叫以 \x1e 分隔）；`pr diff 404` 失敗；
/// `pr view --json number` 失敗（目前分支沒有 PR）。
fn fake_gh(dir: &Path) -> (PathBuf, std::ffi::OsString) {
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let log = dir.join("gh.log");
    let diff = dir.join("pr.diff");
    std::fs::write(&diff, PR_DIFF).unwrap();
    let script = format!(
        "#!/bin/sh\nprintf '%s\\037' \"$@\" >> '{log}'\nprintf '\\036' >> '{log}'\n\
         case \"$1 $2\" in\n\
         'pr diff') if [ \"$3\" = 404 ]; then echo 'GraphQL: Could not resolve to a PullRequest' >&2; exit 1; fi; cat '{diff}';;\n\
         'pr view') case \"$*\" in *number*) echo 'no pull requests found' >&2; exit 1;; esac; echo deadbeef;;\n\
         *) echo '{{}}';;\n\
         esac\n",
        log = log.display(),
        diff = diff.display()
    );
    let gh = bin.join("gh");
    std::fs::write(&gh, script).unwrap();
    std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    (log, path.into())
}

fn calls(log: &Path) -> Vec<Vec<String>> {
    let s = std::fs::read_to_string(log).unwrap_or_default();
    s.split('\x1e')
        .filter(|c| !c.is_empty())
        .map(|c| c.split('\x1f').filter(|a| !a.is_empty()).map(str::to_string).collect())
        .collect()
}

// AC-276-04：PR 讀取失敗 → 明確錯誤、不審查 checked-out 分支。
#[tokio::test]
async fn ac04_unreadable_pr_stops_without_fallback() {
    let (dir, m, state) = (feature_repo(), Arc::new(ReviewMock::default()), Mutex::new(SessionState::default()));
    let (log, path) = fake_gh(dir.path());
    let mut c = ctx(&m, dir.path(), &state);
    c.env.path_env = Some(path);
    for target in ["404", "#404"] {
        let err = run(&c, &[target]).await.map(|(o, _)| o).unwrap_err().to_string();
        assert!(err.contains("cannot read 404") && err.contains("gh pr diff 404"), "{err}");
        assert!(err.contains("not reviewed") && err.contains("Could not resolve"), "{err}");
    }
    assert_eq!(m.calls.load(Ordering::SeqCst), 0, "不得改審 checked-out 分支");
    assert_eq!(calls(&log).len(), 2);
}

// AC-276-08＋NFR-276-03：每個 finding 一則 inline comment，檔案與行號正確；重跑不重複發布。
#[tokio::test]
async fn ac08_comment_posts_inline_once_per_finding() {
    let (dir, m, state) = (feature_repo(), Arc::new(ReviewMock::default()), Mutex::new(SessionState::default()));
    let (log, path) = fake_gh(dir.path());
    let mut c = ctx(&m, dir.path(), &state);
    c.env.path_env = Some(path);
    let out = run(&c, &["--comment", "7"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("BUG pr one") && out.contains("posted 2 comment(s) to 7"), "{out}");
    let posts: Vec<Vec<String>> = calls(&log).into_iter().filter(|c| c[0] == "api").collect();
    assert_eq!(posts.len(), 2, "{posts:?}");
    let mut lines = Vec::new();
    for p in &posts {
        assert!(p.contains(&"repos/{owner}/{repo}/pulls/7/comments".to_string()), "{p:?}");
        assert!(p.contains(&"path=src/z.rs".to_string()) && p.contains(&"commit_id=deadbeef".to_string()), "{p:?}");
        lines.extend(p.iter().filter(|a| a.starts_with("line=")).cloned());
    }
    assert_eq!(lines, vec!["line=2".to_string(), "line=4".to_string()]);
    let out = run(&c, &["--comment", "7"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("posted 0 comment(s)") && out.contains("2 already posted"), "{out}");
    assert_eq!(calls(&log).iter().filter(|c| c[0] == "api").count(), 2, "重試不得重複發布");
}

// FR-276-08：target 沒有對應 PR 時照常審查，說明 `--comment` 已忽略。
#[tokio::test]
async fn comment_without_pr_is_ignored_with_a_note() {
    let (dir, m, state) = (feature_repo(), Arc::new(ReviewMock::default()), Mutex::new(SessionState::default()));
    let (log, path) = fake_gh(dir.path());
    let mut c = ctx(&m, dir.path(), &state);
    c.env.path_env = Some(path);
    let out = run(&c, &["--comment"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("BUG one") && out.contains("--comment 已忽略"), "{out}");
    assert_eq!(calls(&log).iter().filter(|c| c[0] == "api").count(), 0);
}
