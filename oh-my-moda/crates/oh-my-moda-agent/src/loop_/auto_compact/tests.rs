use super::*;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{GenerationChunk, Model};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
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
    let main_calls = Arc::new(AtomicUsize::new(0));
    let mut main = AgenticLoop::new(
        Arc::new(SilentModel) as Arc<dyn Model>,
        HashMap::new(),
        Arc::new(Settings::default()),
    );
    let calls = Arc::clone(&main_calls);
    main.event_sink = Some(Box::new(move |_| { calls.fetch_add(1, Ordering::Relaxed); }));
    main.emit_compact_event(serde_json::json!({"type": "compact_boundary"}));
    assert_eq!(main_calls.load(Ordering::Relaxed), 1, "主對話應送出 1 次壓縮事件");

    let sub_calls = Arc::new(AtomicUsize::new(0));
    let mut sub = AgenticLoop::new(
        Arc::new(SilentModel) as Arc<dyn Model>,
        HashMap::new(),
        Arc::new(Settings::default()),
    );
    sub.is_subagent = true;
    let calls = Arc::clone(&sub_calls);
    sub.event_sink = Some(Box::new(move |_| { calls.fetch_add(1, Ordering::Relaxed); }));
    sub.emit_compact_event(serde_json::json!({"type": "compact_boundary"}));
    assert_eq!(sub_calls.load(Ordering::Relaxed), 0, "子代理不應送任何壓縮事件");
}
