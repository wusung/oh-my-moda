//! `/permission-mode` 單元測試（D-161）。
use super::*;
use oh_my_moda_config::permission_mode::PermissionMode;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use std::sync::Arc;

struct MockModel;

#[async_trait::async_trait]
impl Model for MockModel {
    async fn generate(
        &self,
        _prompt: &str,
        _tools: Option<Vec<serde_json::Value>>,
    ) -> Result<Generation, anyhow::Error> {
        Ok(Generation {
            thinking: Vec::new(),
            usage: None,
            text: "x".to_string(),
            tool_calls: Vec::new(),
        })
    }
    async fn stream(
        &self,
        _prompt: &str,
        _tools: Option<Vec<serde_json::Value>>,
    ) -> Result<
        std::pin::Pin<Box<dyn futures::Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>,
        anyhow::Error,
    > {
        Ok(Box::pin(futures::stream::empty()))
    }
}

fn make_agent() -> Agent {
    Agent::new(Arc::new(MockModel), Arc::new(Settings::default()))
}

async fn set_mode(agent: &mut Agent, arg: &str) -> Option<String> {
    handle_permission_mode(vec!["/permission-mode", arg], agent).await.expect("handler should not error")
}

async fn query_mode(agent: &mut Agent) -> Option<String> {
    handle_permission_mode(vec!["/permission-mode"], agent).await.expect("handler should not error")
}

/// 各可切換名稱皆能切換，訊息格式維持 `Permission mode set to: …`。
#[tokio::test]
async fn switchable_modes_change_mode() {
    for (arg, expected) in [
        ("default", PermissionMode::Manual),
        ("manual", PermissionMode::Manual),
        ("acceptEdits", PermissionMode::AcceptEdits),
        ("ACCEPTEDITS", PermissionMode::AcceptEdits),
        ("plan", PermissionMode::Plan),
        ("auto", PermissionMode::Auto),
        ("accept", PermissionMode::AcceptEdits),
        ("ACCEPT", PermissionMode::AcceptEdits),
    ] {
        let mut agent = make_agent();
        let msg = set_mode(&mut agent, arg).await;
        assert_eq!(msg, Some(format!("Permission mode set to: {:?}", expected)), "{arg}");
        assert_eq!(agent.plan_mode.get(), expected, "{arg} 應切換為 {expected:?}");
    }
}

/// 大小寫不敏感：DEFAULT、Auto、Plan 等皆可切換。
#[tokio::test]
async fn case_insensitive() {
    let mut agent = make_agent();
    let msg = set_mode(&mut agent, "DEFAULT").await;
    assert_eq!(msg, Some("Permission mode set to: Manual".to_string()));
    assert_eq!(agent.plan_mode.get(), PermissionMode::Manual);

    let mut agent = make_agent();
    let msg = set_mode(&mut agent, "AuTo").await;
    assert_eq!(msg, Some("Permission mode set to: Auto".to_string()));
    assert_eq!(agent.plan_mode.get(), PermissionMode::Auto);
}

/// bypassPermissions 與 dontAsk 不能在會話中切換，模式不變。
#[tokio::test]
async fn locked_modes_do_not_change() {
    for arg in ["bypassPermissions", "dontAsk", "BYPASSPERMISSIONS", "DontAsk"] {
        let mut agent = make_agent();
        let before = agent.plan_mode.get();
        let msg = set_mode(&mut agent, arg).await;
        assert_eq!(agent.plan_mode.get(), before, "{arg} 不應變更模式");
        assert!(
            msg.as_deref().unwrap_or("").contains("cannot be changed in-session"),
            "{arg} 應回不可切換說明，實際：{msg:?}"
        );
        assert!(
            msg.as_deref().unwrap_or("").contains("--permission-mode"),
            "{arg} 應提及 --permission-mode，實際：{msg:?}"
        );
    }
}

/// 無效名稱：模式不變，錯誤訊息列出可切換名稱。
#[tokio::test]
async fn invalid_mode_leaves_mode_unchanged() {
    let mut agent = make_agent();
    let before = agent.plan_mode.get();
    let msg = set_mode(&mut agent, "nosuch").await;
    assert_eq!(agent.plan_mode.get(), before);
    assert!(
        msg.as_deref().unwrap_or("").contains("invalid permission mode \"nosuch\""),
        "實際：{msg:?}"
    );
    assert!(
        msg.as_deref().unwrap_or("").contains("'default', 'manual', 'acceptEdits', 'plan', 'auto', 'accept'"),
        "實際：{msg:?}"
    );
}

/// 過多參數回 usage 訊息，模式不變。
#[tokio::test]
async fn too_many_args() {
    let mut agent = make_agent();
    let before = agent.plan_mode.get();
    let msg = handle_permission_mode(vec!["/permission-mode", "auto", "extra"], &mut agent)
        .await
        .expect("handler should not error");
    assert_eq!(msg, Some("Too many arguments for /permission-mode".to_string()));
    assert_eq!(agent.plan_mode.get(), before);
}

/// 查詢回 `Current permission mode: …`。
#[tokio::test]
async fn query_shows_current_mode() {
    let mut agent = make_agent();
    let msg = query_mode(&mut agent).await;
    assert_eq!(msg, Some("Current permission mode: Manual".to_string()));
}

/// auto-mode 閘門啟用時，auto 不切換，訊息說明來源；模式不變。
#[tokio::test]
async fn auto_blocked_by_gate() {
    let mut agent = make_agent();
    let settings = Arc::make_mut(&mut agent.settings);
    settings.disable_auto_gate.enabled = true;
    settings.disable_auto_gate.source = Some("/etc/oh-my-moda/managed.json".to_string());
    let before = agent.plan_mode.get();
    let msg = set_mode(&mut agent, "auto").await;
    assert_eq!(agent.plan_mode.get(), before, "auto 受閘門擋下不應切換");
    assert!(
        msg.as_deref().unwrap_or("").contains("is disabled by the auto-mode gate"),
        "實際：{msg:?}"
    );
    assert!(
        msg.as_deref().unwrap_or("").contains("/etc/oh-my-moda/managed.json"),
        "實際：{msg:?}"
    );
    assert!(
        msg.as_deref().unwrap_or("").contains("mode unchanged"),
        "實際：{msg:?}"
    );
}

/// 對照：沒有閘門時 auto 可以切換。
#[tokio::test]
async fn auto_allowed_without_gate() {
    let mut agent = make_agent();
    assert!(!agent.settings.disable_auto_gate.enabled);
    let msg = set_mode(&mut agent, "auto").await;
    assert_eq!(msg, Some("Permission mode set to: Auto".to_string()));
    assert_eq!(agent.plan_mode.get(), PermissionMode::Auto);
}
