//! D-225（AC-320-04）：找不到 bash 時退回 `sh`，工具說明與權限判定跟著改變。
//!
//! 選用結果在行程內固定，所以自成一個測試執行檔，並在使用工具前指定沒有任何搜尋位置的結果。
#![cfg(unix)]

use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_agent::plan_mode::PlanModeState;
use oh_my_moda_agent::tool::{BashTool, Tool};
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_config::bash_script::ShellKind;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::shell::{self, Search, NOT_FOUND};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model, ToolCall};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use crate::tool;

/// 依序執行各命令，並記下每次請求的內容。
struct Script {
    commands: Mutex<Vec<String>>,
    prompts: Mutex<Vec<String>>,
}

#[async_trait]
impl Model for Script {
    async fn generate(&self, prompt: &str, _: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        self.prompts.lock().unwrap().push(prompt.to_string());
        let next = self.commands.lock().unwrap().pop();
        let tool_calls: Vec<ToolCall> =
            next.into_iter().map(|c| ToolCall { id: "c1".into(), name: "bash".into(), args: json!({"command": c}) }).collect();
        Ok(Generation { thinking: Vec::new(), usage: None, text: "done".into(), tool_calls })
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        Ok(Box::pin(futures::stream::empty()))
    }
}

#[tokio::test]
async fn everything_follows_the_fallback() {
    crate::isolated::isolated!();
    let choice = Search::default().choose();
    assert_eq!(choice.warnings, [NOT_FOUND]);
    shell::fix(choice.shell).unwrap();
    assert_eq!(shell::current().kind(), ShellKind::Sh);

    let tool = BashTool::new();
    let about = tool.description();
    assert!(about.contains("POSIX sh") && about.contains("[[ ]]") && about.contains("arrays") && about.contains("<( )"), "{about}");
    assert!(!about.contains('/') || !about.contains("/bin"), "{about}");
    assert!(tool.input_schema()["properties"]["command"]["description"].as_str().unwrap().contains("sh"));
    let result = tool.invoke(json!({"command": "echo hi"})).await.unwrap();
    assert_eq!((result["stdout"].as_str(), result["status"].as_i64()), (Some("hi\n"), Some(0)));

    // dash 把 `echo a &>f touch pwn` 拆成背景的 `echo a` 與 `>f touch pwn`
    let dir = tempfile::tempdir().unwrap();
    let mark = |name: &str| dir.path().join(name).display().to_string();
    let command = format!("echo a &>/dev/null touch '{}'", mark("pwn"));
    let mut settings = Settings::default();
    settings.permissions.allow = vec!["Bash(echo *)".into()];
    let model = Arc::new(Script { commands: Mutex::new(vec!["echo ran".into(), command]), prompts: Mutex::default() });
    let tools: HashMap<String, Arc<dyn Tool>> = HashMap::from([("bash".to_string(), Arc::new(tool) as Arc<dyn Tool>)]);
    let mode = settings.permissions.mode;
    let mut agent = AgenticLoop::new(Arc::clone(&model) as Arc<dyn Model>, tools, Arc::new(settings));
    agent.plan_mode = PlanModeState::new(mode);
    agent.run("go".into(), None).await.unwrap();
    assert!(!dir.path().join("pwn").exists());
    let prompts = model.prompts.lock().unwrap();
    assert_eq!(prompts.len(), 3);
    assert!(prompts[2].contains(r"ran\\n"), "對照組應該執行：{}", prompts[2]);
}
