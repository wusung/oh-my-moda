//! `/code-review` 載入並套用 REVIEW.md（REQ-110；SA-119）。
#[path = "code_review_common/mod.rs"] mod code_review_common;
use anyhow::Error;
use code_review_common::{base_repo, commit, feature_repo, git, write};
use futures::stream::{self, Stream};
use oh_my_moda_agent::code_review::command::{run, Context};
use oh_my_moda_agent::code_review::git::ReviewEnv;
use oh_my_moda_agent::code_review::session::SessionState;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::path::Path;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

/// 記錄收到的 prompt；prompt 含「禁止新增 TODO」規則時回報一筆 REVIEW.md 違規。
#[derive(Default)]
struct RuleMock {
    prompts: Mutex<Vec<String>>,
}

#[async_trait::async_trait]
impl Model for RuleMock {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, Error> {
        self.prompts.lock().unwrap().push(prompt.to_string());
        let text = if prompt.starts_with("You are verifying") {
            "[1]"
        } else if prompt.contains("禁止新增 TODO") {
            r#"[{"file":"src/a/x.rs","line":2,"summary":"adds a TODO (REVIEW.md)","suggestion":"remove it","tags":["REVIEW.md"]}]"#
        } else {
            "[]"
        };
        Ok(Generation { thinking: Vec::new(), usage: None, text: text.to_string(), tool_calls: Vec::new() })
    }
    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, Error>> + Send>>, Error> {
        Ok(Box::pin(stream::empty()))
    }
}

/// 執行審查，回傳（輸出, 全部 prompt）。
async fn review(dir: &Path, tokens: &[&str]) -> (String, Vec<String>) {
    let model = Arc::new(RuleMock::default());
    let state = Mutex::new(SessionState::default());
    let ctx = Context { model: model.clone(), env: ReviewEnv::new(dir), state: &state, claude_md: None };
    let out = run(&ctx, tokens).await.map(|(o, _)| o).unwrap();
    let prompts = model.prompts.lock().unwrap().clone();
    (out, prompts)
}

/// main 上先提交 `rules`，再開 feature 分支。
fn repo_with(rules: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = base_repo();
    for (path, text) in rules {
        commit(dir.path(), path, text, "rules");
    }
    git(dir.path(), &["checkout", "-q", "-b", "feature"]);
    dir
}

// AC-110-01：根目錄規則取自預設分支，違規以 REVIEW.md 標籤呈現並列出來源。
#[tokio::test]
async fn ac01_root_rule_from_default_branch_yields_tagged_finding() {
    let dir = repo_with(&[("REVIEW.md", "禁止新增 TODO\n")]);
    commit(dir.path(), "REVIEW.md", "BRANCH VERSION\n", "weaken rules");
    commit(dir.path(), "src/a/x.rs", "fn x() {}\n// TODO later\n", "todo");
    let (out, prompts) = review(dir.path(), &[]).await;
    assert!(out.contains("src/a/x.rs:2") && out.contains("[REVIEW.md]"), "{out}");
    assert!(out.contains("- REVIEW.md (root, default branch main) — applied"), "{out}");
    let rules = prompts[0].split("<review_md>").nth(1).unwrap().split("</review_md>").next().unwrap();
    assert!(rules.contains("禁止新增 TODO") && !rules.contains("BRANCH VERSION"), "{rules}");
}

// high 以上的驗證輪也要看得到規則，否則違規會被剔除。
#[tokio::test]
async fn verification_round_receives_the_rules() {
    let dir = repo_with(&[("REVIEW.md", "禁止新增 TODO\n")]);
    commit(dir.path(), "src/a/x.rs", "fn x() {}\n// TODO later\n", "todo");
    let (out, prompts) = review(dir.path(), &["high"]).await;
    assert!(out.contains("[REVIEW.md]"), "{out}");
    let verify = prompts.iter().find(|p| p.starts_with("You are verifying")).unwrap();
    assert!(verify.contains("禁止新增 TODO"), "{verify}");
}

// AC-110-02：資料夾規則只在其下檔案變更時套用。
#[tokio::test]
async fn ac02_folder_rule_only_applies_below_its_folder() {
    let dir = repo_with(&[("pkg/a/REVIEW.md", "DOC RULE\n")]);
    commit(dir.path(), "pkg/a/deep/x.go", "x\n", "a");
    let (out, prompts) = review(dir.path(), &[]).await;
    assert!(prompts[0].contains("DOC RULE") && prompts[0].contains("only files under pkg/a/"), "{}", prompts[0]);
    assert!(out.contains("- pkg/a/REVIEW.md (folder) — applied"), "{out}");
}

// AC-110-05：只有未觸及的資料夾有規則 → 不套用、列為不適用、不出現誤導訊息。
#[tokio::test]
async fn ac05_untouched_folder_rule_is_reported_as_not_applicable() {
    let dir = repo_with(&[("pkg/a/REVIEW.md", "DOC RULE\n")]);
    commit(dir.path(), "pkg/b/y.go", "y\n", "b");
    let (out, prompts) = review(dir.path(), &[]).await;
    assert!(!prompts[0].contains("DOC RULE"), "{}", prompts[0]);
    assert!(out.contains("No applicable REVIEW.md for this change."), "{out}");
    assert!(out.contains("Not applicable to this change: pkg/a/REVIEW.md"), "{out}");
    assert!(!out.contains("wasn't followed"), "{out}");
}

// AC-110-03：含括號、方括號與空白的資料夾。
#[tokio::test]
async fn ac03_brackets_parentheses_and_spaces_in_folder_names() {
    let dir = repo_with(&[("pkg/(legacy)/[v1]/REVIEW.md", "LEGACY RULE\n"), ("my docs/REVIEW.md", "SPACE RULE\n")]);
    commit(dir.path(), "pkg/(legacy)/[v1]/z.go", "z\n", "z");
    commit(dir.path(), "my docs/a b.md", "d\n", "d");
    let (_, prompts) = review(dir.path(), &[]).await;
    assert!(prompts[0].contains("LEGACY RULE") && prompts[0].contains("SPACE RULE"), "{}", prompts[0]);
}

// AC-110-04、NFR-110-02：過大者截斷並標示、無法解碼者列出原因，審查照常完成。
#[tokio::test]
async fn ac04_oversized_and_unreadable_rules_are_reported_without_aborting() {
    let dir = repo_with(&[("REVIEW.md", &"x".repeat(150_001))]);
    commit(dir.path(), "src/a/x.rs", "fn x() { ok() }\n", "change");
    std::fs::write(dir.path().join("src/a/REVIEW.md"), [0xff, 0xfe]).unwrap();
    let (out, prompts) = review(dir.path(), &[]).await;
    assert!(out.contains("partially applied: 150001 bytes, truncated after 150000 bytes"), "{out}");
    assert!(out.contains("- src/a/REVIEW.md (folder) — not applied: cannot read: not valid UTF-8"), "{out}");
    assert!(prompts[0].contains("[REVIEW.md truncated after 150000 bytes]"));
}

// NFR-110-04：沒有 REVIEW.md 的 repo，prompt 與輸出都不受影響。
#[tokio::test]
async fn nfr04_repo_without_review_md_is_unchanged() {
    let dir = feature_repo();
    write(dir.path(), "notes.txt", "untracked\n");
    let (out, prompts) = review(dir.path(), &[]).await;
    assert_eq!(out, "Code review found no issues.");
    assert!(!prompts[0].contains("REVIEW.md") && !prompts[0].contains("review_md"), "{}", prompts[0]);
}
