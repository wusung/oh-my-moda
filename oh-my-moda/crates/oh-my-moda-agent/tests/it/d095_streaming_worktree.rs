//! D-095（REQ-189 FR-189-13）：`run_streaming`（只有遠端控制使用）與 `run` 對 worktree 工具的判定相同。
//!
//! 測試的 stdin 不是終端，需要詢問的呼叫一律視為拒絕。
#![cfg(unix)]

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::tool::worktree_access::state;
use oh_my_moda_agent::tool::{BashTool, EnterWorktreeTool, ExitWorktreeTool, Tool};
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::Command;
use std::sync::{Arc, Mutex};
use crate::tool;

/// 依序要求 `0` 的呼叫，之後只回文字。
struct Script(Mutex<std::vec::IntoIter<(&'static str, Value)>>);

#[async_trait]
impl Model for Script {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        let next = self.0.lock().unwrap().next();
        let call = next.map(|(name, args)| ToolCall { id: "c1".into(), name: name.into(), args });
        let text = if call.is_some() { String::new() } else { "done".into() };
        Ok(Generation { thinking: Vec::new(), usage: None, text, tool_calls: call.into_iter().collect() })
    }

    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("not used")
    }
}

fn git(dir: &Path, args: &[&str]) {
    let identity = ["-c", "user.name=t", "-c", "user.email=t@example.invalid"];
    let out = Command::new("git").current_dir(dir).args(identity).args(args).output().unwrap();
    assert!(out.status.success(), "git {args:?}：{}", String::from_utf8_lossy(&out.stderr));
}

struct Case {
    mode: PermissionMode,
    streaming: bool,
}

impl Case {
    /// 執行 `calls`，回傳結束時的目前目錄。
    async fn run(&self, allow: &[&str], ask: &[&str], calls: Vec<(&'static str, Value)>) -> PathBuf {
        let mut settings = Settings::default();
        settings.permissions.mode = self.mode;
        settings.permissions.allow = allow.iter().map(|r| r.to_string()).collect();
        settings.permissions.ask = ask.iter().map(|r| r.to_string()).collect();
        let settings = Arc::new(settings);
        let tools: [Arc<dyn Tool>; 3] =
            [Arc::new(EnterWorktreeTool::new(settings.clone())), Arc::new(ExitWorktreeTool::new()), Arc::new(BashTool::new())];
        let tools: HashMap<_, _> = tools.into_iter().map(|t| (t.name(), t)).collect();
        let mut agent = AgenticLoop::new(Arc::new(Script(Mutex::new(calls.into_iter()))), tools, settings);
        if self.streaming {
            agent.run_streaming("go".into(), None, |_| Box::pin(async {})).await.unwrap();
        } else {
            agent.run("go".into(), None).await.unwrap();
        }
        oh_my_moda_agent::exec_cwd::current().unwrap()
    }
}

/// 目前目錄與會話狀態屬於整個行程，因此只有一個測試。
#[tokio::test]
async fn both_loops_follow_the_table() {
    crate::isolated::isolated!();
    use PermissionMode::{AcceptEdits, BypassPermissions, DontAsk, Manual, Plan};
    const ENTER: &str = "EnterWorktreeTool";
    const EXIT: &str = "ExitWorktreeTool";
    state::bind(None);
    for mode in [Manual, AcceptEdits, Plan, DontAsk, BypassPermissions] {
        for streaming in [false, true] {
            let case = Case { mode, streaming };
            let text = format!("{mode:?} streaming={streaming}");
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path().canonicalize().unwrap();
            let (main, outside) = (root.join("r"), root.join("out"));
            let (inside, made) = (main.join(".claude/worktrees/in"), main.join(".claude/worktrees/worktree-n"));
            std::fs::create_dir(&main).unwrap();
            git(&main, &["init", "-q", "-b", "main"]);
            git(&main, &["commit", "-q", "--allow-empty", "-m", "init"]);
            for (branch, path) in [("in", &inside), ("out", &outside)] {
                git(&main, &["worktree", "add", "-q", "-b", branch, path.to_str().unwrap()]);
            }
            std::env::set_current_dir(&main).unwrap();
            oh_my_moda_agent::exec_cwd::set(&main); // 清除上一輪留下的主 session 目錄覆寫
            let name = || (ENTER, json!({"name": "n"}));
            let (keep, remove) = (|| (EXIT, json!({"action": "keep"})), || (EXIT, json!({"action": "remove"})));
            let discard = || (EXIT, json!({"action": "remove", "discard_changes": true}));

            // ask 規則命中，沒有人能回答
            assert_eq!(case.run(&[], &[ENTER], vec![name()]).await, main, "{text}");
            assert!(!made.exists(), "{text}");
            // 直接執行
            assert_eq!(case.run(&[], &[], vec![(ENTER, json!({"path": inside}))]).await, inside, "{text}");
            assert_eq!(case.run(&[], &[], vec![keep()]).await, main, "{text}");
            assert_eq!(case.run(&[], &[], vec![name()]).await, made, "{text}");
            assert_eq!(case.run(&[], &[], vec![remove()]).await, main, "{text}");
            assert!(!made.exists(), "{text}");
            // 需要核准
            assert_eq!(case.run(&[ENTER], &[], vec![(ENTER, json!({"path": outside}))]).await, main, "{text}");
            // 沒有 discard_changes 一律拒絕；允許規則可免除核准
            assert_eq!(case.run(&[], &[], vec![name()]).await, made, "{text}");
            std::fs::write(made.join("new.txt"), "x").unwrap();
            assert_eq!(case.run(&[EXIT], &[], vec![remove()]).await, made, "{text}");
            if mode != BypassPermissions {
                assert_eq!(case.run(&[], &[], vec![discard()]).await, made, "{text}");
                assert!(made.join("new.txt").exists(), "{text}");
                // 對照：需要權限的工具仍不執行
                case.run(&[], &[], vec![("bash", json!({"command": "git init -q ran"}))]).await;
                assert!(!made.join("ran").exists(), "{text}");
            }
            assert_eq!(case.run(&[EXIT], &[], vec![discard()]).await, main, "{text}");
            assert!(!made.exists(), "{text}");
            std::env::set_current_dir("/").unwrap();
            state::clear();
        }
    }
}
