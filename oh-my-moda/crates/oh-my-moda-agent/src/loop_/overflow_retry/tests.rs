use super::*;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, Model};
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
        std::pin::Pin<Box<dyn Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        unimplemented!()
    }
}

fn silent_model() -> Arc<dyn Model> {
    Arc::new(SilentModel)
}

#[test]
fn reads_both_numbers_from_the_endpoint_error() {
    let text = "HTTP 400: prompt is too long: 250000 tokens > 200000 maximum";
    assert_eq!(reported_tokens(text), Some((250_000, 200_000)));
    for text in ["context_length_exceeded", "too many tokens > limit", "12 tokens > x"] {
        assert_eq!(reported_tokens(text), None, "{text}");
    }
}

#[test]
fn keeps_only_messages_after_the_last_answer() {
    let message = |text: &str| Generation { thinking: Vec::new(), usage: None, text: text.into(), tool_calls: Vec::new() };
    let texts = |kept: Vec<Generation>| kept.into_iter().map(|m| m.text).collect::<Vec<_>>();
    let result = message("\x00TOOL_CALL_ID:t1\nout");
    assert_eq!(texts(unanswered(&[message("sys"), result.clone(), message("new")])), ["new"]);
    assert!(unanswered(&[message("sys"), message("old"), result]).is_empty());
}

/// SA-347：子代理一律 `Prompt is too long`（`/clear` 對子代理沒有意義）；
/// 主對話（非 headless、自動壓縮未關）應建議 `/clear`。
#[test]
fn disabled_text_subagent_is_prompt_too_long() {
    let settings = Arc::new(Settings::default());

    let mut sub = AgenticLoop::new(silent_model(), HashMap::new(), settings.clone());
    sub.is_subagent = true;
    assert_eq!(sub.disabled_text(), "Prompt is too long", "子代理：{:?}", sub.disabled_text());

    let mut main = AgenticLoop::new(silent_model(), HashMap::new(), settings);
    main.is_subagent = false;
    let text = main.disabled_text();
    assert!(text.contains("/clear"), "主對話應建議 /clear：{text:?}");
}
