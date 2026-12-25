//! D-285：子代理的工具事件與模型回覆不得顯示在主 TUI。

use crate::loop_::AgenticLoop;
use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;

struct NoopModel;

#[async_trait]
impl Model for NoopModel {
    async fn generate(&self, _prompt: &str, _tools: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        Ok(Generation {
            thinking: Vec::new(),
            usage: None,
            text: String::new(),
            tool_calls: Vec::new(),
        })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        Ok(Box::pin(futures::stream::empty()))
    }
}

fn new_loop() -> AgenticLoop {
    AgenticLoop::new(Arc::new(NoopModel), HashMap::new(), Arc::new(Settings::default()))
}

#[test]
fn subagent_loop_hides_tool_events_and_reply_stream() {
    let mut loop_ = new_loop();
    loop_.render_tool_events = true;
    loop_.suppress_spinner = true;
    assert!(!loop_.tool_events_visible());
}

#[test]
fn interactive_loop_shows_tool_events_and_reply_stream() {
    let mut loop_ = new_loop();
    loop_.render_tool_events = true;
    loop_.suppress_spinner = false;
    assert!(loop_.tool_events_visible());
}
