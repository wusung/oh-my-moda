//! D-249（REQ-189 FR-189-26、AC-189-32）：`run` 與 `run_streaming` 都不得未經核准就捨棄 worktree 的變更。
//!
//! `ommd -p`（包含 `--output-format stream-json`）與互動模式都走 `run`；只有遠端控制走 `run_streaming`。
//! 測試的 stdin 不是終端，需要詢問的呼叫一律視為拒絕。
#![cfg(unix)]

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::tool::worktree_access::state::{self, Entry};
use oh_my_moda_agent::tool::{ExitWorktreeTool, Tool};
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::pin::Pin;
use std::process::Command;
use std::sync::{Arc, Mutex};
use crate::tool;

/// 第一輪要求捨棄變更，之後只回文字。
struct Discard(Mutex<bool>);

#[async_trait]
impl Model for Discard {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        let asked = std::mem::replace(&mut *self.0.lock().unwrap(), true);
        let args = json!({"action": "remove", "discard_changes": true});
        let call = ToolCall { id: "c1".into(), name: "ExitWorktreeTool".into(), args };
        let (text, tool_calls) = if asked { ("done".into(), vec![]) } else { (String::new(), vec![call]) };
        Ok(Generation { thinking: Vec::new(), usage: None, text, tool_calls })
    }

    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("not used")
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let identity = ["-c", "user.name=t", "-c", "user.email=t@example.invalid"];
    let out = Command::new("git").current_dir(dir).args(identity).args(args).output().unwrap();
    assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().trim_end().to_string()
}

async fn discard(mode: PermissionMode, streaming: bool) {
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    settings.model.endpoint = "http://127.0.0.1:9".into(); // `auto` 的分類器：沒有審查結果
    let tools = HashMap::from([("ExitWorktreeTool".to_string(), Arc::new(ExitWorktreeTool::new()) as Arc<dyn Tool>)]);
    let mut agent = AgenticLoop::new(Arc::new(Discard(Mutex::new(false))), tools, Arc::new(settings));
    if streaming {
        agent.run_streaming("go".into(), None, |_| Box::pin(async {})).await.unwrap();
    } else {
        agent.run("go".into(), None).await.unwrap();
    }
}

/// 目前目錄與會話狀態屬於整個行程，因此只有一個測試。
#[tokio::test]
async fn changes_are_kept_without_approval() {
    crate::isolated::isolated!();
    use PermissionMode::{AcceptEdits, Auto, BypassPermissions, DontAsk, Manual, Plan};
    state::bind(None);
    for mode in [Plan, DontAsk, Auto, Manual, AcceptEdits, BypassPermissions] {
        for streaming in [false, true] {
            for commit in [false, true] {
                let case = format!("{mode:?} streaming={streaming} commit={commit}");
                let tmp = tempfile::tempdir().unwrap();
                let root = tmp.path().canonicalize().unwrap();
                let (main, worktree) = (root.join("r"), root.join("w"));
                std::fs::create_dir(&main).unwrap();
                git(&main, &["init", "-q", "-b", "main"]);
                git(&main, &["commit", "-q", "--allow-empty", "-m", "init"]);
                git(&main, &["worktree", "add", "-q", "-b", "w", worktree.to_str().unwrap()]);
                assert_eq!(state::enter(&worktree, &main, Entry::Created), None);
                if commit {
                    git(&worktree, &["commit", "-q", "--allow-empty", "-m", "work"]);
                } else {
                    std::fs::write(worktree.join("new.txt"), "x").unwrap();
                }
                std::env::set_current_dir(&worktree).unwrap();
                // 主 session 目錄與行程目錄一致（清除上一輪測試留下的覆寫）
                oh_my_moda_agent::exec_cwd::set(&worktree);
                discard(mode, streaming).await;

                let cwd = oh_my_moda_agent::exec_cwd::current().unwrap();
                std::env::set_current_dir("/").unwrap();
                state::clear();
                if mode == BypassPermissions {
                    assert!(cwd == main && !worktree.exists(), "對照組應移除：{case}");
                    continue;
                }
                assert_eq!(cwd, worktree, "{case}");
                assert_eq!(git(&main, &["log", "-1", "--format=%s", "w"]), if commit { "work" } else { "init" }, "{case}");
                assert_eq!(worktree.join("new.txt").exists(), !commit, "{case}");
            }
        }
    }
}
