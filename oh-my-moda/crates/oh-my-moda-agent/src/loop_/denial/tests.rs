use crate::denials::Source;
use crate::loop_::tool_permission::ToolPermission;
use super::*;
use async_trait::async_trait;
use oh_my_moda_config::settings::{PermissionPrompts, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use futures::stream::Stream;
use std::pin::Pin;
use std::sync::Arc;

struct NoModel;

#[async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<serde_json::Value>>) -> Result<Generation, anyhow::Error> {
        anyhow::bail!("not expected")
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<serde_json::Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        anyhow::bail!("not expected")
    }
}

#[test]
fn answer_source_local_approver_is_user() {
    let settings = Settings::default();
    let loop_ = AgenticLoop::new(Arc::new(NoModel), Default::default(), Arc::new(settings));
    let permission = ToolPermission::Deny("test".to_string());
    assert_eq!(loop_.answer_source(&permission, true), Source::User);
}

#[test]
fn answer_source_not_answerable_deny_is_default() {
    let mut settings = Settings::default();
    settings.permissions.prompts = PermissionPrompts::Deny;
    let loop_ = AgenticLoop::new(Arc::new(NoModel), Default::default(), Arc::new(settings));
    let permission = ToolPermission::Deny("test".to_string());
    assert_eq!(loop_.answer_source(&permission, false), Source::Default);
}

#[test]
fn answer_source_not_answerable_allow_is_default() {
    let mut settings = Settings::default();
    settings.permissions.prompts = PermissionPrompts::Deny;
    let loop_ = AgenticLoop::new(Arc::new(NoModel), Default::default(), Arc::new(settings));
    let permission = ToolPermission::Allow;
    assert_eq!(loop_.answer_source(&permission, false), Source::Default);
}
