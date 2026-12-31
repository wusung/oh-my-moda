//! `/code-review` 指令整合測試（REQ-276 AC-276-01～03、05～07、09～12；SA-294）。
#[path = "code_review_common/mod.rs"] mod code_review_common;
use code_review_common::*;
use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::code_review::args::{parse, MaxFindings};
use oh_my_moda_agent::code_review::background::{BackgroundReviews, Notification};
use oh_my_moda_agent::code_review::command::{run, ULTRA_FLAGS_UNSUPPORTED};
use oh_my_moda_agent::code_review::git::ReviewEnv;
use oh_my_moda_agent::code_review::level::Level;
use oh_my_moda_agent::code_review::session::SessionState;
use oh_my_moda_agent::slash_commands::SlashCommandHandler;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::pin::Pin;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use anyhow::Error;
use futures::stream::{self, Stream};

fn mock() -> Arc<ReviewMock> {
    Arc::new(ReviewMock::default())
}

// AC-276-01／11：兩個命令名都分派到本指令（不出現 Unknown command）。
#[tokio::test]
async fn ac01_code_review_and_review_alias_dispatch() {
    let mut agent = Agent::new(mock(), Arc::new(Settings::default()));
    for cmd in ["/code-review ultra --fix", "/review ultra --fix"] {
        let err = agent.handle_slash_command(cmd).await.unwrap_err().to_string();
        assert_eq!(err, ULTRA_FLAGS_UNSUPPORTED, "{cmd}");
        assert!(!err.contains("Unknown command"), "{cmd}: {err}");
    }
    let err = agent.handle_slash_command("/review --fixx").await.unwrap_err().to_string();
    assert!(err.contains("`--fixx`"), "{err}");
    let help = agent.handle_slash_command("/help").await.unwrap().unwrap();
    assert!(help.contains("/code-review"), "{help}");
}

// AC-276-02：無 target 只審已提交變更（2 個 commit 的 bug），不含未提交者。
#[tokio::test]
async fn ac02_default_target_reviews_all_commits_not_uncommitted() {
    let (dir, m, state) = (feature_repo(), mock(), Mutex::new(SessionState::default()));
    let out = run(&ctx(&m, dir.path(), &state), &[]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("BUG one") && out.contains("BUG two"), "{out}");
    assert!(!out.contains("BUG three"), "{out}");
    assert!(out.contains("src/a/x.rs:2"), "{out}");
}

// AC-276-03：`plus uncommitted changes` 納入未提交（含未追蹤檔）。
#[tokio::test]
async fn ac03_range_plus_uncommitted_reports_all() {
    let (dir, m, state) = (feature_repo(), mock(), Mutex::new(SessionState::default()));
    write(dir.path(), "src/c/new.rs", "let four = 4; // BUG four\n");
    let toks = ["main...HEAD", "plus", "uncommitted", "changes"];
    let out = run(&ctx(&m, dir.path(), &state), &toks).await.map(|(o, _)| o).unwrap();
    for b in ["BUG one", "BUG two", "BUG three", "BUG four"] {
        assert!(out.contains(b), "{b}: {out}");
    }
    let out = run(&ctx(&m, dir.path(), &state), &["main...HEAD"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("BUG two") && !out.contains("BUG three"), "{out}");
}

// AC-276-05：路徑 target 只回報該路徑內的 findings。
#[tokio::test]
async fn ac05_path_target_limits_findings() {
    let (dir, m, state) = (feature_repo(), mock(), Mutex::new(SessionState::default()));
    let out = run(&ctx(&m, dir.path(), &state), &["src/a/"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("BUG one"), "{out}");
    assert!(!out.contains("BUG two") && !out.contains("src/b/"), "{out}");
}

// 分支 target：不 checkout，只讀 git 物件。
#[tokio::test]
async fn branch_target_reviews_named_branch() {
    let (dir, m, state) = (feature_repo(), mock(), Mutex::new(SessionState::default()));
    git(dir.path(), &["checkout", "-q", "--", "src/a/x.rs"]);
    git(dir.path(), &["checkout", "-q", "main"]);
    let out = run(&ctx(&m, dir.path(), &state), &["feature"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("BUG one") && out.contains("BUG two"), "{out}");
}

// AC-276-06：無問題 → 固定訊息；有問題 → 編號清單＋檔案:行號＋建議修法，不以 JSON 結尾。
#[tokio::test]
async fn ac06_no_issues_and_numbered_list() {
    let (dir, m, state) = (base_repo(), mock(), Mutex::new(SessionState::default()));
    git(dir.path(), &["checkout", "-q", "-b", "clean"]);
    commit(dir.path(), "src/a/x.rs", "fn x() { ok() }\n", "clean");
    let out = run(&ctx(&m, dir.path(), &state), &[]).await.map(|(o, _)| o).unwrap();
    assert_eq!(out, "Code review found no issues.");
    let dir = feature_repo();
    let out = run(&ctx(&m, dir.path(), &state), &[]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("\n1. src/") && out.contains("\n2. src/"), "{out}");
    assert!(out.contains("Suggested fix: remove the bug"), "{out}");
    assert!(!out.trim_end().ends_with(']') && !out.trim_end().ends_with('}'), "{out}");
}

fn nit_repo() -> tempfile::TempDir {
    let dir = base_repo();
    git(dir.path(), &["checkout", "-q", "-b", "nit"]);
    let body = "fn x() {}\nlet a = 1; // BUG real\nlet b = 2; // BUG NIT minor\nlet c = 3; // BUG PRE old\n";
    commit(dir.path(), "src/a/x.rs", body, "nit");
    dir
}

// AC-276-07：medium 預設隱藏 Nit；--include-nits 顯示並帶標籤。
#[tokio::test]
async fn ac07_medium_hides_nit_until_flag() {
    let (dir, m, state) = (nit_repo(), mock(), Mutex::new(SessionState::default()));
    let out = run(&ctx(&m, dir.path(), &state), &["medium"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("BUG real") && !out.contains("BUG NIT") && !out.contains("BUG PRE"), "{out}");
    assert!(out.contains("2 minor finding(s) hidden"), "{out}");
    let out = run(&ctx(&m, dir.path(), &state), &["medium", "--include-nits"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("BUG NIT minor [Nit]") && !out.contains("BUG PRE"), "{out}");
    let out = run(&ctx(&m, dir.path(), &state), &["--include-pre-existing"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("BUG PRE old [Pre-existing]") && !out.contains("BUG NIT"), "{out}");
}

// AC-276-12：max 不加旗標，Nit 與 Pre-existing 都顯示並帶標籤。
#[tokio::test]
async fn ac12_max_shows_all_tags() {
    let (dir, m, state) = (nit_repo(), mock(), Mutex::new(SessionState::default()));
    let out = run(&ctx(&m, dir.path(), &state), &["max"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("[Nit]") && out.contains("[Pre-existing]") && out.contains("BUG real"), "{out}");
    assert!(!out.contains("hidden"), "{out}");
    // max：3 個審查 subagent＋1 輪驗證。
    assert_eq!(m.calls.load(Ordering::SeqCst), 4);
}

// AC-276-09：拼錯旗標點名並列出有效旗標。
#[tokio::test]
async fn ac09_unknown_flag_names_flag_and_lists_valid() {
    let (dir, m, state) = (feature_repo(), mock(), Mutex::new(SessionState::default()));
    let err = run(&ctx(&m, dir.path(), &state), &["--fixx"]).await.map(|(o, _)| o).unwrap_err().to_string();
    assert!(err.contains("`--fixx`"), "{err}");
    for f in ["--comment", "--fix", "--include-nits", "--include-pre-existing", "--max-findings"] {
        assert!(err.contains(f), "{f}: {err}");
    }
    assert_eq!(m.calls.load(Ordering::SeqCst), 0);
}

// AC-276-10：未給 level 時沿用上次（high），首次預設 medium。
#[tokio::test]
async fn ac10_level_sticks_within_session() {
    let (dir, m, state) = (feature_repo(), mock(), Mutex::new(SessionState::default()));
    let out = run(&ctx(&m, dir.path(), &state), &[]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("(medium effort)"), "{out}");
    run(&ctx(&m, dir.path(), &state), &["high"]).await.map(|(o, _)| o).unwrap();
    let out = run(&ctx(&m, dir.path(), &state), &[]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("(high effort)"), "{out}");
    assert_eq!(state.lock().unwrap().last_level(), Some(Level::High));
}

// AC-276-11（REQ-060 OQ-2）：ultra 交給本機 ultrareview：4 審查＋1 驗證，findings 全顯示。
#[tokio::test]
async fn ac11_ultra_runs_local_ultrareview() {
    let (dir, m, state) = (feature_repo(), mock(), Mutex::new(SessionState::default()));
    let out = run(&ctx(&m, dir.path(), &state), &["ultra"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("Ultrareview (4 review agents + 1 verification agent)"), "{out}");
    assert!(out.contains("BUG one") && out.contains("BUG two") && !out.contains("BUG three"), "{out}");
    assert_eq!(m.calls.load(Ordering::SeqCst), 5);
    let err = run(&ctx(&m, dir.path(), &state), &["ultra", "--comment"]).await.map(|(o, _)| o).unwrap_err().to_string();
    assert_eq!(err, ULTRA_FLAGS_UNSUPPORTED);
}

// FR-276-07：--max-findings 沿用到 default。
#[tokio::test]
async fn max_findings_persists_until_default() {
    let (dir, m, state) = (feature_repo(), mock(), Mutex::new(SessionState::default()));
    let out = run(&ctx(&m, dir.path(), &state), &["--max-findings", "1"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("1 more finding(s) not shown") && !out.contains("\n2. "), "{out}");
    let out = run(&ctx(&m, dir.path(), &state), &[]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("1 more finding(s) not shown"), "{out}");
    let out = run(&ctx(&m, dir.path(), &state), &["--max-findings", "default"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("\n2. ") && !out.contains("not shown"), "{out}");
    assert_eq!(parse(&["--max-findings=all"]).unwrap().max_findings, Some(MaxFindings::All));
    assert!(parse(&["--max-findings", "0"]).is_err());
}

// NFR-276-01：merge-base 無法解析時明確報錯並提示 unshallow。
#[tokio::test]
async fn merge_base_failure_is_explicit() {
    let (dir, m, state) = (base_repo(), mock(), Mutex::new(SessionState::default()));
    git(dir.path(), &["checkout", "-q", "--orphan", "lonely"]);
    commit(dir.path(), "z.rs", "let z = 1; // BUG z\n", "orphan");
    let err = run(&ctx(&m, dir.path(), &state), &[]).await.map(|(o, _)| o).unwrap_err().to_string();
    assert!(err.contains("merge-base") && err.contains("git fetch --unshallow"), "{err}");
    assert_eq!(m.calls.load(Ordering::SeqCst), 0);
}

// FR-276-09：--fix 把修正套用到工作樹。
#[tokio::test]
async fn fix_applies_patch_to_worktree() {
    let (dir, m, state) = (base_repo(), mock(), Mutex::new(SessionState::default()));
    git(dir.path(), &["checkout", "-q", "-b", "fixme"]);
    commit(dir.path(), "src/a/x.rs", "fn x() {}\nlet a = 1; // BUG fixme\n", "bug");
    *m.fix_patch.lock().unwrap() = "--- a/src/a/x.rs\n+++ b/src/a/x.rs\n@@ -1,2 +1,2 @@\n fn x() {}\n-let a = 1; // BUG fixme\n+let a = 1;\n".into();
    let out = run(&ctx(&m, dir.path(), &state), &["--fix"]).await.map(|(o, _)| o).unwrap();
    assert!(out.contains("applied fixes for 1 finding(s)"), "{out}");
    let now = std::fs::read_to_string(dir.path().join("src/a/x.rs")).unwrap();
    assert_eq!(now, "fn x() {}\nlet a = 1;\n");
}

// D-088：互動模式下 /code-review／/review（含 ultra）在背景執行，完成後排入 task notification。

/// 審查請求卡在 `gate`，直到測試放行；放行前斜線命令若等待審查就會逾時失敗。
struct GatedModel {
    gate: tokio::sync::Semaphore,
    inner: ReviewMock,
}

#[async_trait::async_trait]
impl Model for GatedModel {
    async fn generate(&self, prompt: &str, tools: Option<Vec<Value>>) -> Result<Generation, Error> {
        let _permit = self.gate.acquire().await?;
        self.inner.generate(prompt, tools).await
    }
    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, Error>> + Send>>, Error> {
        Ok(Box::pin(stream::empty()))
    }
}

fn gated() -> Arc<GatedModel> {
    Arc::new(GatedModel { gate: tokio::sync::Semaphore::new(0), inner: ReviewMock::default() })
}

async fn wait_note(reviews: &BackgroundReviews) -> Notification {
    let reviews = reviews.clone();
    let wait = tokio::task::spawn_blocking(move || {
        assert!(reviews.wait_ready(), "沒有執行中的審查也沒有通知");
        reviews.take_ready().remove(0)
    });
    tokio::time::timeout(Duration::from_secs(60), wait).await.expect("背景審查未完成").unwrap()
}

/// 一般審查與 ultra、兩個命令名：審查未放行時就返回，放行後通知含 findings。
#[tokio::test(flavor = "multi_thread")]
async fn d088_reviews_run_in_background_and_queue_notification() {
    let dir = feature_repo();
    for (parts, agent_name) in [
        (vec!["/code-review", "main...HEAD"], "@code-review"),
        (vec!["/review", "main...HEAD"], "@review"),
        (vec!["/code-review", "ultra"], "@code-review"),
    ] {
        let (reviews, model) = (BackgroundReviews::default(), gated());
        let out = reviews.start(&parts, model.clone(), ReviewEnv::new(dir.path())).unwrap();
        assert_eq!(out, format!("Running in the background as {agent_name}"));
        assert!(reviews.is_running() && !reviews.has_ready(), "{parts:?}");

        model.gate.add_permits(100);
        let note = wait_note(&reviews).await;
        assert!(!reviews.is_running(), "{parts:?}");
        assert!(note.headline().starts_with(&format!("Agent \"{}\" finished · ", parts[0])), "{}", note.headline());
        let prompt = note.to_prompt();
        assert!(prompt.contains("<status>completed</status>") && prompt.contains("BUG one"), "{parts:?}: {prompt}");
    }
}

/// 回歸：第一個參數不得被當成命令名丟掉（`/code-review <target>` 曾審成預設 target）。
#[tokio::test(flavor = "multi_thread")]
async fn d088_background_keeps_first_argument() {
    let dir = feature_repo();
    let reviews = BackgroundReviews::default();
    reviews.start(&["/code-review", "src/a/"], mock(), ReviewEnv::new(dir.path())).unwrap();
    let body = wait_note(&reviews).await.body().to_string();
    assert!(body.contains("BUG one") && !body.contains("BUG two"), "{body}");
}

/// 審查失敗也要通知；錯誤旗標則立即回報、不進背景。
#[tokio::test(flavor = "multi_thread")]
async fn d088_failures_are_reported() {
    let dir = feature_repo();
    let reviews = BackgroundReviews::default();
    for (parts, want) in [(["/code-review", "--fixx"], "`--fixx`"), (["/review", "--max-findings"], "needs a value")] {
        let err = reviews.start(&parts, mock(), ReviewEnv::new(dir.path())).unwrap_err().to_string();
        assert!(err.contains(want), "{err}");
    }
    assert!(!reviews.is_running());
    reviews.start(&["/code-review", "no-such-ref...HEAD"], mock(), ReviewEnv::new(dir.path())).unwrap();
    let note = wait_note(&reviews).await;
    assert!(note.result.is_err() && note.to_prompt().contains("<status>failed</status>"), "{note:?}");
}

/// 斜線命令入口（暫存 agent）登記到 handler 自己的佇列。
#[tokio::test(flavor = "multi_thread")]
async fn d088_slash_handler_shares_queue() {
    let model = gated();
    let agent = Agent::new(model.clone(), Arc::new(Settings::default()));
    let manager = agent.subagent_manager.clone();
    let handler =
        SlashCommandHandler::new(model.as_ref(), Settings::default(), manager, Arc::new(Mutex::new(agent)), None);
    let out = handler.handle_command("/code-review").await.unwrap();
    assert!(out.contains("Running in the background as @code-review"), "{out}");
    model.gate.add_permits(100);
    // cwd 的 git 狀態因環境而異：只驗證通知有回到 handler，不看審查結果。
    assert_eq!(wait_note(&handler.background_reviews).await.command, "/code-review");
}
