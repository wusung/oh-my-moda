//! D-105：重問次數、計時與中斷（FR-180-14、NFR-180-03）。

use super::*;
use oh_my_moda_config::settings::AutoModeSettings;
use oh_my_moda_model::anthropic::sse_error::MaxTokensError;
use oh_my_moda_model::traits::{GenerationChunk, Model};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// 腳本中的一次回覆。
enum Step {
    Text(&'static str),
    /// 延遲後回空白。
    BlankAfter(Duration),
    Fail(anyhow::Error),
    Hang,
}

/// 依腳本回覆並記下每次 prompt；腳本用完回 allow，多問就會被測出。
struct Script {
    steps: Mutex<VecDeque<Step>>,
    prompts: Mutex<Vec<String>>,
}

#[async_trait::async_trait]
impl Model for Script {
    async fn generate(&self, prompt: &str, _tools: Option<Vec<Value>>) -> anyhow::Result<Generation> {
        self.prompts.lock().unwrap().push(prompt.to_string());
        let step = self.steps.lock().unwrap().pop_front();
        let text = match step.unwrap_or(Step::Text("allow")) {
            Step::Text(t) => t,
            Step::BlankAfter(delay) => {
                tokio::time::sleep(delay).await;
                ""
            }
            Step::Fail(e) => return Err(e),
            Step::Hang => std::future::pending().await,
        };
        Ok(Generation { text: text.into(), ..Default::default() })
    }

    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<Value>>,
    ) -> anyhow::Result<Pin<Box<dyn futures::Stream<Item = anyhow::Result<GenerationChunk>> + Send>>> {
        anyhow::bail!("stream not used by classifier")
    }
}

fn scripted(timeout: Duration, steps: Vec<Step>) -> (Classifier, Arc<Script>) {
    let model = Arc::new(Script { steps: Mutex::new(steps.into()), prompts: Mutex::default() });
    let classifier = Classifier { model: model.clone(), model_name: "stub".into(), debug: None, timeout };
    (classifier, model)
}

/// 回傳 (verdict, 錯誤, 請求數)。
async fn outcome(steps: Vec<Step>) -> (Option<bool>, Option<ClassifierError>, usize) {
    let (classifier, model) = scripted(Duration::from_secs(30), steps);
    let o = classifier.classify("bash", &json!({"command": "ls"}), "s1", &[], &AutoModeSettings::default()).await;
    let requests = model.prompts.lock().unwrap().len();
    (o.verdict, o.error, requests)
}

#[tokio::test]
async fn blank_is_asked_again_at_most_once() {
    use Step::Text;
    assert_eq!(outcome(vec![Text(""), Text("allow")]).await, (Some(true), None, 2));
    assert_eq!(outcome(vec![Text(" \n"), Text("deny")]).await, (Some(false), None, 2));
    assert_eq!(outcome(vec![Text(""), Text(" ")]).await, (None, Some(ClassifierError::EmptyResponse), 2));
    assert_eq!(outcome(vec![Text(""), Text("maybe")]).await, (None, Some(ClassifierError::ParseError), 2));
}

#[tokio::test]
async fn other_results_are_not_asked_again() {
    use Step::{Fail, Text};
    assert_eq!(outcome(vec![Text("allow")]).await, (Some(true), None, 1));
    assert_eq!(outcome(vec![Text("deny")]).await, (Some(false), None, 1));
    assert_eq!(outcome(vec![Text("maybe")]).await, (None, Some(ClassifierError::ParseError), 1));
    let limit = Fail(MaxTokensError { limit: 10 }.into());
    assert_eq!(outcome(vec![limit]).await, (None, Some(ClassifierError::OutputLimit), 1));
    let (verdict, error, requests) = outcome(vec![Fail(anyhow::anyhow!("boom"))]).await;
    assert!(matches!(error, Some(ClassifierError::Other(_))), "{error:?}");
    assert_eq!((verdict, requests), (None, 1));
}

/// 第一次就逾時不重問。
#[tokio::test]
async fn first_timeout_is_not_asked_again() {
    let (classifier, model) = scripted(Duration::from_millis(50), vec![Step::Hang]);
    let o = classifier.classify("bash", &json!({}), "s1", &[], &AutoModeSettings::default()).await;
    assert_eq!((o.verdict, o.error), (None, Some(ClassifierError::Timeout)));
    assert_eq!(model.prompts.lock().unwrap().len(), 1);
}

/// AC-180-19：第二次請求重新計時，不沿用第一次剩下的時間；失敗類別為逾時。
#[tokio::test]
async fn second_request_gets_its_own_timeout() {
    let (limit, first) = (Duration::from_secs(1), Duration::from_millis(300));
    let (classifier, model) = scripted(limit, vec![Step::BlankAfter(first), Step::Hang]);
    let started = Instant::now();
    let o = classifier.classify("bash", &json!({}), "s1", &[], &AutoModeSettings::default()).await;
    let elapsed = started.elapsed();
    assert_eq!(o.verdict, None);
    assert_eq!(o.error.as_ref().map(ClassifierError::category), Some("逾時"));
    assert_eq!(model.prompts.lock().unwrap().len(), 2);
    assert!(elapsed >= first + limit, "第二次沒有重新計時：{elapsed:?}");
}

/// AC-180-19：正式建立的分類器，每次請求的上限是 30 秒。
#[test]
fn default_timeout_is_30_seconds() {
    let classifier = Classifier::new(&Default::default(), "stub").unwrap();
    assert_eq!(classifier.timeout, Duration::from_secs(30));
}

/// 中斷（future 被丟棄）後不送出第二次請求。
#[tokio::test]
async fn interrupt_stops_before_the_second_request() {
    let step = Step::BlankAfter(Duration::from_millis(200));
    let (classifier, model) = scripted(Duration::from_secs(30), vec![step]);
    let args = json!({});
    let interrupted = timeout(Duration::from_millis(20), classifier.classify("bash", &args, "s1", &[], &AutoModeSettings::default())).await;
    assert!(interrupted.is_err());
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(model.prompts.lock().unwrap().len(), 1);
}
