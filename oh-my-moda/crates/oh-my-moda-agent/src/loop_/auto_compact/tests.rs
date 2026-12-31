use super::*;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{GenerationChunk, Model};
use std::collections::HashMap;
use std::sync::Arc;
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
        std::pin::Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        unimplemented!()
    }
}

/// SA-347：子代理不送壓縮事件，否則 `--forward-subagent-text` 時子代理的
/// `compact_boundary` 會被當成主對話的。
#[test]
fn emit_compact_event_main_once_subagent_zero() {
    let mut main_calls = 0usize;
    let mut main = AgenticLoop::new(
        Arc::new(SilentModel) as Arc<dyn Model>,
        HashMap::new(),
        Arc::new(Settings::default()),
    );
    main.event_sink = Some(Box::new(move |_| { main_calls += 1; }));
    main.emit_compact_event(serde_json::json!({"type": "compact_boundary"}));
    assert_eq!(main_calls, 1, "主對話應送出 1 次壓縮事件");

    let mut sub_calls = 0usize;
    let mut sub = AgenticLoop::new(
        Arc::new(SilentModel) as Arc<dyn Model>,
        HashMap::new(),
        Arc::new(Settings::default()),
    );
    sub.is_subagent = true;
    sub.event_sink = Some(Box::new(move |_| { sub_calls += 1; }));
    sub.emit_compact_event(serde_json::json!({"type": "compact_boundary"}));
    assert_eq!(sub_calls, 0, "子代理不應送任何壓縮事件");
}
