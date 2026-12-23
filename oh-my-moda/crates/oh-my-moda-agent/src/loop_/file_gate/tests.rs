//! D-148：核准後參數被改寫（prompt tool 的 `updatedInput`、全域參數）時，不得繞過 deny。

use super::*;
use async_trait::async_trait;
use futures::Stream;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::json;
use std::collections::HashMap;
use std::pin::Pin;

struct NoModel;

#[async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        anyhow::bail!("not expected")
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        anyhow::bail!("not expected")
    }
}

#[tokio::test]
async fn rewritten_arguments_are_checked_against_deny_again() {
    let mut settings = Settings::default();
    settings.permissions.deny = vec!["Edit(secret.txt)".to_string()];
    let write: Arc<dyn Tool> = Arc::new(crate::tool::WriteTool);
    let loop_ = AgenticLoop::new(Arc::new(NoModel), HashMap::from([("write".to_string(), write)]), Arc::new(settings));
    let asked = json!({"path": "ok.txt", "content": "x"});
    let target = loop_.file_target("write", &asked);
    let same = loop_.check_before_run("write", &asked, &asked, target.clone(), false).await.unwrap();
    assert_eq!(same, target, "沒有改寫時沿用判定過的路徑");
    let moved = json!({"path": "sub/other.txt", "content": "x"});
    let changed = loop_.check_before_run("write", &asked, &moved, target.clone(), false).await.unwrap().unwrap();
    assert!(changed.access().path.ends_with("sub/other.txt"), "執行的是改寫後的路徑");
    let rewritten = json!({"path": "sub/../secret.txt", "content": "x"});
    let (_, message) = loop_.check_before_run("write", &asked, &rewritten, target, false).await.unwrap_err();
    assert!(message.contains("Edit(secret.txt)"), "{message}");
}
