//! `/code-review` 整合測試共用：假模型與測試 git repo（SA-294／REQ-276）。
#![allow(dead_code)]

use futures::Stream;
use oh_my_moda_agent::code_review::command::Context;
use oh_my_moda_agent::code_review::git::ReviewEnv;
use oh_my_moda_agent::code_review::session::SessionState;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::{json, Value};
use std::path::Path;
use std::pin::Pin;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// 假審查模型：把 diff 中新增且含 `BUG` 的行回報為 finding；
/// 該行含 `NIT` 標 Nit、含 `PRE` 標 Pre-existing。驗證輪全部確認。
#[derive(Default)]
pub struct ReviewMock {
    pub calls: AtomicUsize,
    /// `--fix` 時回傳的 patch。
    pub fix_patch: Mutex<String>,
}

pub fn findings_from_diff(prompt: &str) -> Vec<Value> {
    let diff = prompt.split("<diff>\n").nth(1).unwrap_or("");
    let (mut file, mut line, mut out) = (String::new(), 0usize, Vec::new());
    for l in diff.lines() {
        if let Some(f) = l.strip_prefix("+++ ") {
            file = f.trim_start_matches("b/").to_string();
        } else if let Some(h) = l.strip_prefix("@@ -") {
            let plus = h.split(" +").nth(1).unwrap_or("1");
            line = plus.split(|c| c == ',' || c == ' ').next().unwrap_or("1").parse().unwrap_or(1);
        } else if l.starts_with('+') {
            if l.contains("BUG") {
                let mut tags = Vec::new();
                if l.contains("NIT") {
                    tags.push("Nit");
                }
                if l.contains("PRE") {
                    tags.push("Pre-existing");
                }
                out.push(json!({"file": file, "line": line, "summary": format!("bug: {}", l[1..].trim()),
                    "suggestion": "remove the bug", "tags": tags}));
            }
            line += 1;
        } else if l.starts_with(' ') {
            line += 1;
        }
    }
    out
}

#[async_trait::async_trait]
impl Model for ReviewMock {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let text = if prompt.starts_with("You are verifying") {
            let n = prompt.matches("\n").count();
            let all: Vec<usize> = (1..=n).collect();
            serde_json::to_string(&all).unwrap()
        } else if prompt.starts_with("You are a code fixing subagent") {
            format!("```diff\n{}```", self.fix_patch.lock().unwrap())
        } else {
            Value::Array(findings_from_diff(prompt)).to_string()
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

pub fn git(dir: &Path, args: &[&str]) {
    let st = Command::new("git").current_dir(dir).args(args).status().expect("git");
    assert!(st.success(), "git {args:?}");
}

pub fn write(dir: &Path, rel: &str, content: &str) {
    let p = dir.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

pub fn commit(dir: &Path, rel: &str, content: &str, msg: &str) {
    write(dir, rel, content);
    git(dir, &["add", rel]);
    git(dir, &["commit", "-q", "-m", msg]);
}

/// main：src/a/x.rs、src/b/y.rs；回到呼叫端時位於 main。
pub fn base_repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    git(d, &["init", "-q"]);
    git(d, &["checkout", "-q", "-b", "main"]);
    for (k, v) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")] {
        git(d, &["config", k, v]);
    }
    commit(d, "src/a/x.rs", "fn x() {}\n", "base a");
    commit(d, "src/b/y.rs", "fn y() {}\n", "base b");
    dir
}

/// feature 分支：2 個 commit 各引入 1 個 bug，另有 1 個未提交的 bug（AC-276-02）。
pub fn feature_repo() -> tempfile::TempDir {
    let dir = base_repo();
    let d = dir.path();
    git(d, &["checkout", "-q", "-b", "feature"]);
    commit(d, "src/a/x.rs", "fn x() {}\nlet one = 1; // BUG one\n", "bug one");
    commit(d, "src/b/y.rs", "fn y() {}\nlet two = 2; // BUG two\n", "bug two");
    write(d, "src/a/x.rs", "fn x() {}\nlet one = 1; // BUG one\nlet three = 3; // BUG three\n");
    dir
}

pub fn ctx<'a>(model: &Arc<ReviewMock>, dir: &Path, state: &'a Mutex<SessionState>) -> Context<'a> {
    Context { model: model.clone(), env: ReviewEnv::new(dir), state, claude_md: None }
}
