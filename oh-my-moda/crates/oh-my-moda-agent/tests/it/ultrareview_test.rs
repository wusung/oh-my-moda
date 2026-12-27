//! `ommd ultrareview` 本機多代理審查（REQ-060 AC-060-03～09、12、13；SA-060）。
//! 假模型依 prompt 的專責焦點辨識審查代理；假 `gh` 以 PATH 注入。
#[path = "code_review_common/mod.rs"] mod code_review_common;
use code_review_common::{commit, feature_repo, findings_from_diff, git};
use futures::Stream;
use oh_my_moda_agent::code_review::git::ReviewEnv;
use oh_my_moda_agent::code_review::level::Reviewer;
use oh_my_moda_agent::code_review::ultra::{self, UltraError};
use oh_my_moda_agent::code_review::Tag;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const LONG: Duration = Duration::from_secs(60);
const PR_DIFF: &str = "diff --git a/src/z.rs b/src/z.rs\n--- a/src/z.rs\n+++ b/src/z.rs\n@@ -1,1 +1,2 @@\n fn z() {}\n+let p = 1; // BUG pr one\n";

/// 假模型：記錄每個請求的種類（審查代理名或 `verify`）；`fail` 中的代理回模型錯誤；`delay` 模擬慢端點。
#[derive(Default)]
struct UltraMock {
    log: Mutex<Vec<String>>,
    fail: Vec<Reviewer>,
    delay: Option<Duration>,
}

const ULTRA: [Reviewer; 4] = [Reviewer::Correctness, Reviewer::Security, Reviewer::Conventions, Reviewer::Regression];

#[async_trait::async_trait]
impl Model for UltraMock {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        if let Some(d) = self.delay {
            tokio::time::sleep(d).await;
        }
        let text = if prompt.starts_with("You are verifying") {
            self.log.lock().unwrap().push("verify".into());
            let n = prompt.split("<findings>").nth(1).unwrap_or("").matches(" — ").count();
            serde_json::to_string(&(1..=n).collect::<Vec<_>>()).unwrap()
        } else {
            let r = ULTRA.into_iter().find(|r| prompt.contains(r.focus())).expect("prompt names its focus");
            self.log.lock().unwrap().push(r.name().into());
            if self.fail.contains(&r) {
                anyhow::bail!("mock model error for {}", r.name());
            }
            // 只由 correctness 回報，避免依賴去重；其他代理回空陣列。
            if r == Reviewer::Correctness { Value::Array(findings_from_diff(prompt)).to_string() } else { "[]".into() }
        };
        Ok(Generation { thinking: Vec::new(), usage: None, text, tool_calls: Vec::new() })
    }
    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        Ok(Box::pin(futures::stream::empty()))
    }
}

/// 假 `gh`：記錄參數（欄位 \x1f、呼叫 \x1e）；`pr diff 404` 失敗，其他 `pr diff` 回 PR_DIFF。
fn fake_gh(dir: &Path) -> (PathBuf, std::ffi::OsString) {
    let bin = dir.join(".bin");
    std::fs::create_dir_all(&bin).unwrap();
    let (log, diff) = (dir.join(".gh.log"), dir.join(".pr.diff"));
    std::fs::write(&diff, PR_DIFF).unwrap();
    let script = format!(
        "#!/bin/sh\nprintf '%s\\037' \"$@\" >> '{log}'\nprintf '\\036' >> '{log}'\n\
         case \"$1 $2\" in\n'pr diff') if [ \"$3\" = 404 ]; then echo 'no such PR' >&2; exit 1; fi; cat '{diff}';;\n\
         *) ;;\nesac\n",
        log = log.display(),
        diff = diff.display()
    );
    let gh = bin.join("gh");
    std::fs::write(&gh, script).unwrap();
    std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
    (log, format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default()).into())
}

fn gh_calls(log: &Path) -> Vec<Vec<String>> {
    let s = std::fs::read_to_string(log).unwrap_or_default();
    s.split('\x1e').filter(|c| !c.is_empty()).map(|c| c.split('\x1f').filter(|a| !a.is_empty()).map(str::to_string).collect()).collect()
}

fn model(m: &Arc<UltraMock>) -> Arc<dyn Model> {
    m.clone()
}

// AC-060-03：4 個專責審查請求，之後 1 個驗證請求；findings 含 檔案:行號 與建議修法。
#[tokio::test]
async fn ac03_four_reviewers_then_one_verifier() {
    let (dir, m) = (feature_repo(), Arc::new(UltraMock::default()));
    let r = ultra::run(model(&m), &ReviewEnv::new(dir.path()), None, None, LONG).await.unwrap();
    let log = m.log.lock().unwrap().clone();
    assert_eq!(log.len(), 5, "{log:?}");
    let mut reviewers = log[..4].to_vec();
    reviewers.sort();
    assert_eq!(reviewers, ["conventions", "correctness", "security", "tests-regression"]);
    assert_eq!(log[4], "verify");
    let text = ultra::render_text(&r);
    assert!(text.contains("src/a/x.rs:2 — bug: let one = 1; // BUG one"), "{text}");
    assert!(text.contains("Suggested fix: remove the bug") && !text.contains("BUG three"), "{text}");
}

// AC-060-04：PR 編號以 `gh pr diff` 取 diff；失敗時報錯且不審 checked-out 分支。
#[tokio::test]
async fn ac04_pr_target_uses_gh_and_stops_on_failure() {
    let (dir, m) = (feature_repo(), Arc::new(UltraMock::default()));
    let (log, path) = fake_gh(dir.path());
    let env = ReviewEnv { repo: dir.path().into(), path_env: Some(path) };
    let r = ultra::run(model(&m), &env, Some("123"), None, LONG).await.unwrap();
    assert_eq!(gh_calls(&log)[0], ["pr", "diff", "123"]);
    assert_eq!(r.findings.len(), 1);
    assert_eq!(r.findings[0].finding.file, "src/z.rs");
    let before = m.log.lock().unwrap().len();
    let err = ultra::run(model(&m), &env, Some("404"), None, LONG).await.unwrap_err().to_string();
    assert!(err.contains("gh pr diff 404") && err.contains("not reviewed"), "{err}");
    assert_eq!(m.log.lock().unwrap().len(), before);
}

// AC-060-05：基礎分支只審 merge-base..HEAD；不存在的分支報錯。
#[tokio::test]
async fn ac05_base_branch_target() {
    let (dir, m) = (feature_repo(), Arc::new(UltraMock::default()));
    let d = dir.path();
    git(d, &["checkout", "-q", "-b", "mid"]);
    git(d, &["checkout", "-q", "-b", "top"]);
    git(d, &["checkout", "-q", "--", "."]);
    commit(d, "src/c.rs", "let c = 3; // BUG top only\n", "top");
    let env = ReviewEnv::new(d);
    let r = ultra::run(model(&m), &env, Some("mid"), None, LONG).await.unwrap();
    let text = ultra::render_text(&r);
    assert!(text.contains("BUG top only") && !text.contains("BUG one"), "{text}");
    let err = ultra::run(model(&m), &env, Some("no-such-branch"), None, LONG).await.unwrap_err();
    assert!(matches!(err, UltraError::Target(_)) && err.to_string().contains("no-such-branch"), "{err}");
}

// AC-060-06：無變更 → `Code review found no issues.`，不呼叫模型。
#[tokio::test]
async fn ac06_no_changes() {
    let (dir, m) = (code_review_common::base_repo(), Arc::new(UltraMock::default()));
    let r = ultra::run(model(&m), &ReviewEnv::new(dir.path()), None, None, LONG).await.unwrap();
    assert_eq!(ultra::render_text(&r), "Code review found no issues.");
    assert!(m.log.lock().unwrap().is_empty());
}

// AC-060-07：--json 可解析，findings 欄位同 REQ-276 審查代理結構。
#[tokio::test]
async fn ac07_json_payload() {
    let (dir, m) = (feature_repo(), Arc::new(UltraMock::default()));
    let r = ultra::run(model(&m), &ReviewEnv::new(dir.path()), None, None, LONG).await.unwrap();
    let v: Value = serde_json::from_str(&ultra::to_json(&r).to_string()).unwrap();
    let f = &v["findings"][0];
    for k in ["file", "line", "summary", "suggestion", "tags"] {
        assert!(f.get(k).is_some(), "missing {k}: {v}");
    }
    assert_eq!(v["failed_agents"], serde_json::json!([]));
}

// AC-060-08：--post 對 PR 發一則一般留言，內含全部 findings。
#[tokio::test]
async fn ac08_post_single_comment() {
    let (dir, m) = (feature_repo(), Arc::new(UltraMock::default()));
    let (log, path) = fake_gh(dir.path());
    let env = ReviewEnv { repo: dir.path().into(), path_env: Some(path) };
    let r = ultra::run(model(&m), &env, Some("123"), None, LONG).await.unwrap();
    ultra::post(&env, r.pr.as_ref().unwrap(), &ultra::post_body(&r)).unwrap();
    let posts: Vec<_> = gh_calls(&log).into_iter().filter(|c| c[..2] == ["pr", "comment"]).collect();
    assert_eq!(posts.len(), 1);
    assert_eq!(posts[0][2], "123");
    assert!(posts[0][4].contains("src/z.rs:2") && posts[0][4].contains("BUG pr one"), "{:?}", posts[0]);
    assert!(!ultra::is_pr_number("main"));
}

// AC-060-09：逾時中止全部代理、回逾時錯誤、不給 findings。
#[tokio::test]
async fn ac09_timeout_stops_review() {
    let dir = feature_repo();
    let m = Arc::new(UltraMock { delay: Some(Duration::from_secs(30)), ..Default::default() });
    let start = std::time::Instant::now();
    let err = ultra::run(model(&m), &ReviewEnv::new(dir.path()), None, None, Duration::from_millis(200)).await.unwrap_err();
    assert!(matches!(err, UltraError::Timeout(_)), "{err}");
    assert!(start.elapsed() < Duration::from_secs(10));
}

// AC-060-12：2 個代理失敗仍完成並註明；3 個失敗即錯誤。
#[tokio::test]
async fn ac12_partial_failure() {
    let dir = feature_repo();
    let m = Arc::new(UltraMock { fail: vec![Reviewer::Security, Reviewer::Regression], ..Default::default() });
    let r = ultra::run(model(&m), &ReviewEnv::new(dir.path()), None, None, LONG).await.unwrap();
    let text = ultra::render_text(&r);
    assert!(text.contains("BUG one") && text.contains("2 of 4 review agents failed"), "{text}");
    let failed: Vec<_> = ultra::to_json(&r)["failed_agents"].as_array().unwrap().iter().map(|a| a["agent"].clone()).collect();
    assert_eq!(failed, ["security", "tests-regression"]);
    let m = Arc::new(UltraMock { fail: vec![Reviewer::Security, Reviewer::Regression, Reviewer::Conventions], ..Default::default() });
    let err = ultra::run(model(&m), &ReviewEnv::new(dir.path()), None, None, LONG).await.unwrap_err();
    assert!(matches!(err, UltraError::TooFewReviewers { ok: 1, .. }), "{err}");
    assert!(!m.log.lock().unwrap().contains(&"verify".to_string()));
}

// AC-060-13：Nit／Pre-existing 全顯示且不截斷（> REQ-276 xhigh 上限 25）。
#[tokio::test]
async fn ac13_all_minor_findings_shown() {
    let (dir, m) = (feature_repo(), Arc::new(UltraMock::default()));
    let body: String = (0..30).map(|i| format!("let v{i} = {i}; // BUG {} {i}\n", if i % 2 == 0 { "NIT" } else { "PRE" })).collect();
    commit(dir.path(), "src/many.rs", &body, "many");
    let r = ultra::run(model(&m), &ReviewEnv::new(dir.path()), None, None, LONG).await.unwrap();
    assert_eq!(r.findings.len(), 32);
    let text = ultra::render_text(&r);
    assert!(text.contains("\n32. ") && !text.contains("not shown") && !text.contains("hidden"), "{text}");
    assert_eq!(r.findings.iter().filter(|f| f.has(Tag::Nit)).count(), 15);
    assert_eq!(r.findings.iter().filter(|f| f.has(Tag::PreExisting)).count(), 15);
}
