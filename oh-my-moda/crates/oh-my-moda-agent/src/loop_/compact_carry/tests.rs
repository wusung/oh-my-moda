use super::*;
use crate::cli_session_store::SessionRecord;
use crate::loop_::AgenticLoop;
use crate::tool::todo::{TodoContext, TodoWrite};
use crate::todo::{TodoItem, TodoStatus};
use crate::tool::Tool;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, Model};
use std::collections::HashMap;
use std::sync::Arc;
use tempfile::tempdir;
use uuid::Uuid;
use async_trait::async_trait;
use futures::Stream;
use serde_json::Value;

struct SilentModel;
#[async_trait]
impl Model for SilentModel {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        Ok(Generation { thinking: Vec::new(), usage: None, text: "x".into(), tool_calls: Vec::new() })
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> Result<
        std::pin::Pin<Box<dyn Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        unimplemented!()
    }
}

#[test]
fn latest_plan_has_the_largest_number_of_this_session() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(latest_plan_file(dir.path(), "s1"), None);
    for name in ["s1-2.md", "s1-9.md", "s1-10.md", "s2-99.md", "s1-x.md", "s1-50.txt"] {
        std::fs::write(dir.path().join(name), "").unwrap();
    }
    assert_eq!(latest_plan_file(dir.path(), "s1"), Some(dir.path().join("s1-10.md")));
    assert_eq!(latest_plan_file(&dir.path().join("missing"), "s1"), None);
}

/// SA-347：子代理不共用主對話的待辦與子代理清單；只收集本子代理啟動的
/// 背景命令。主對話有待辦時，子代理的 collect_live() 必須是空的。
#[test]
fn collect_live_subagent_drops_todos_and_subagents() {
    let dir = tempdir().expect("tempdir");
    let session_id = Uuid::new_v4();
    std::fs::write(
        dir.path().join(format!("{session_id}.json")),
        serde_json::to_string(&SessionRecord {
            id: session_id.to_string(),
            created_unix: 0,
            last_used_unix: 0,
            runs: 0,
            pr: None,
            name: None,
            cwd: None,
            task: None,
            agent: None,
            agent_prompt: None,
            agent_model: None,
            agent_provider: None,
            todos: Some(vec![TodoItem {
                id: "1".into(),
                content: "write code".into(),
                status: TodoStatus::Pending,
                created_at: 0,
                completed_at: None,
            }]),
        })
        .unwrap(),
    )
    .unwrap();

    let todo = TodoWrite::with_context(TodoContext {
        sessions_dir: dir.path().to_path_buf(),
        session_id: session_id.to_string(),
    });
    let mut tools = HashMap::new();
    tools.insert("todowrite".to_string(), Arc::new(todo) as Arc<dyn Tool>);

    let make_loop = |is_subagent: bool| {
        let mut loop_ = AgenticLoop::new(
            Arc::new(SilentModel) as Arc<dyn Model>,
            tools.clone(),
            Arc::new(Settings::default()),
        );
        loop_.is_subagent = is_subagent;
        loop_
    };

    let main = make_loop(false);
    let live = main.collect_live();
    assert_eq!(live.todos.len(), 1, "主對話應有待辦");
    assert_eq!(live.todos[0].content, "write code");

    let sub = make_loop(true);
    let live = sub.collect_live();
    assert!(live.todos.is_empty(), "子代理不應帶主對話待辦");
    assert!(live.subagents.is_empty(), "子代理 subagents 應空");
}
