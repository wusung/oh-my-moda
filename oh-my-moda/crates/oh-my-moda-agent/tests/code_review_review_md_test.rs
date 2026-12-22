//! SA-119：非 ultra `/code-review` 載入並套用 REVIEW.md 規則（FR-110-01～08）。
//!
//! 驗證：預設分支根目錄 REVIEW.md、各變更檔向上目錄 REVIEW.md（含括號資料夾）、
//! 超過 150,000 位元組不靜默略過、無適用規則不誤報。

mod code_review_common;

use code_review_common::*;
use oh_my_moda_agent::code_review::command::{run, Context};
use oh_my_moda_agent::code_review::git::ReviewEnv;
use oh_my_moda_agent::code_review::session::SessionState;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::path::Path;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};
use futures::stream::{self, Stream};
use anyhow::Error;

/// 捕捉模型收到的 prompt，斷言其中是否夾帶 REVIEW.md 規則內容。
#[derive(Default)]
pub struct RuleMock {
    pub calls: AtomicUsize,
    pub last_prompt: Mutex<Option<String>>,
    pub fix_patch: Mutex<String>,
}

#[async_trait::async_trait]
impl Model for RuleMock {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, Error> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        *self.last_prompt.lock().unwrap() = Some(prompt.to_string());
        let text = if prompt.starts_with("You are verifying") {
            let n = prompt.matches("\n").count();
            let all: Vec<usize> = (1..=n).collect();
            serde_json::to_string(&all).unwrap()
        } else {
            Value::Array(findings_from_diff(prompt)).to_string()
        };
        Ok(Generation { thinking: Vec::new(), usage: None, text, tool_calls: Vec::new() })
    }
    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, Error>> + Send>>, Error> {
        Ok(Box::pin(stream::empty()))
    }
}

fn ctx<'a>(model: &Arc<RuleMock>, dir: &Path, state: &'a Mutex<SessionState>) -> Context<'a> {
    Context { model: model.clone(), env: ReviewEnv::new(dir), state, claude_md: None }
}

/// 預設分支根目錄 + 子目錄（含括號名稱）REVIEW.md 都夾帶進審查 prompt。
#[tokio::test]
async fn fr110_root_and_directory_review_md_are_applied() {
    let dir = feature_repo();
    let d = dir.path();

    // 預設分支根目錄 REVIEW.md
    commit(d, "REVIEW.md", "Root rule: forbid TODO comments.\n", "root review");
    // 子目錄 REVIEW.md
    commit(d, "src/a/REVIEW.md", "A-dir rule: no panic in src/a.\n", "a dir review");
    // 資料夾名含括號的 REVIEW.md（不得被略過）
    commit(d, "src/(v2)/REVIEW.md", "Bracketed-dir rule: no unsafe in src/(v2).\n", "bracketed dir review");
    // 變更檔放在括號資料夾內，觸發向上蒐集
    commit(d, "src/(v2)/z.rs", "fn z() { let x = unsafe { 1 }; }\n", "bracketed change");

    let m = Arc::new(RuleMock::default());
    let state = Mutex::new(SessionState::default());
    let out = run(&ctx(&m, d, &state), &[]).await.unwrap();

    let prompt = m.last_prompt.lock().unwrap().clone().expect("prompt captured");
    assert!(prompt.contains("Root rule: forbid TODO comments."), "root REVIEW.md 未夾帶: {prompt}");
    assert!(prompt.contains("A-dir rule: no panic in src/a."), "src/a REVIEW.md 未夾帶: {prompt}");
    assert!(
        prompt.contains("Bracketed-dir rule: no unsafe in src/(v2)."),
        "括號資料夾 REVIEW.md 未夾帶: {prompt}"
    );
    assert!(prompt.contains("<claude_md>"), "prompt 應含 <claude_md> 區塊: {prompt}");
    // 審查仍能正常產出
    assert!(out.contains("BUG") || out.contains("no issues"), "{out}");
}

/// 超過 150,000 位元組的 REVIEW.md 不靜默略過，回傳明確錯誤（FR-110-04）。
#[tokio::test]
async fn fr110_oversized_review_md_is_explicit_error() {
    let dir = feature_repo();
    let d = dir.path();
    let big = "x".repeat(150_001);
    commit(d, "REVIEW.md", &big, "oversized root review");

    let m = Arc::new(RuleMock::default());
    let state = Mutex::new(SessionState::default());
    let err = run(&ctx(&m, d, &state), &[]).await.unwrap_err().to_string();
    assert!(
        err.contains("超過") || err.contains("150_000") || err.contains("150000"),
        "應回傳明確超出上限錯誤: {err}"
    );
    assert_eq!(m.calls.load(Ordering::SeqCst), 0, "過大規則檔不應送模型審查");
}

/// 無任何 REVIEW.md 時不誤報，正常審查（FR-110-08：無適用規則不誤報）。
#[tokio::test]
async fn fr110_no_review_md_still_reviews_normally() {
    let dir = feature_repo();
    let d = dir.path();

    let m = Arc::new(RuleMock::default());
    let state = Mutex::new(SessionState::default());
    let out = run(&ctx(&m, d, &state), &[]).await.unwrap();

    // 無 REVIEW.md 不應導致錯誤或誤報 "wasn't followed"
    assert!(!out.contains("wasn't followed"), "{out}");
    assert!(!out.contains("was not followed"), "{out}");
    let prompt = m.last_prompt.lock().unwrap().clone().expect("prompt captured");
    assert!(!prompt.contains("REVIEW.md"), "無規則時不應夾帶 REVIEW.md: {prompt}");
}
