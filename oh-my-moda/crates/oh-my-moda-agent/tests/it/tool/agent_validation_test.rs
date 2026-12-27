use oh_my_moda_agent::tool::{AgentTool, Tool};
use oh_my_moda_agent::subagent::SubagentManager;
use oh_my_moda_config::settings::Settings;
use serde_json::json;
use std::sync::Arc;

fn new_tool() -> AgentTool {
    AgentTool::new(
        Arc::new(SubagentManager::new(Settings::default())),
        &Settings::default(),
    )
}

#[test]
fn test_validate_args_missing_required_fields() {
    crate::isolated::isolated!();
    let tool = new_tool();

    // Missing description
    let args = json!({
        "prompt": "Test prompt"
    });
    assert_eq!(
        tool.validate_args(&args).unwrap_err(),
        "Invalid description: missing required field. Expected: non-empty string"
    );

    // Missing prompt
    let args = json!({
        "description": "Test description"
    });
    assert_eq!(
        tool.validate_args(&args).unwrap_err(),
        "Invalid prompt: missing required field. Expected: non-empty string"
    );
}

#[test]
fn test_validate_args_invalid_subagent_type() {
    crate::isolated::isolated!();
    let tool = new_tool();

    let args = json!({
        "description": "Test",
        "prompt": "Test prompt",
        "subagent_type": "invalid_type"
    });
    assert_eq!(
        tool.validate_args(&args).unwrap_err(),
        "Invalid subagent_type: invalid_type. Expected one of [claude-code-guide, code-review, default, explorer, general-purpose, plan]"
    );
}

#[test]
fn test_validate_args_invalid_model() {
    crate::isolated::isolated!();
    let tool = new_tool();

    let args = json!({
        "description": "Test",
        "prompt": "Test prompt",
        "model": "invalid_model"
    });
    assert_eq!(
        tool.validate_args(&args).unwrap_err(),
        "Invalid model: invalid_model. Expected: 'sonnet', 'opus', 'haiku', or 'fable'"
    );
}

#[test]
fn test_validate_args_invalid_effort() {
    crate::isolated::isolated!();
    let tool = new_tool();

    let args = json!({
        "description": "Test",
        "prompt": "Test prompt",
        "effort": "invalid_effort"
    });
    assert_eq!(
        tool.validate_args(&args).unwrap_err(),
        "Invalid effort: invalid_effort. Expected: 'low', 'medium', 'high', 'xhigh', or 'max'"
    );
}

#[test]
fn test_validate_args_invalid_isolation() {
    crate::isolated::isolated!();
    let tool = new_tool();

    let args = json!({
        "description": "Test",
        "prompt": "Test prompt",
        "isolation": "invalid_isolation"
    });
    assert_eq!(
        tool.validate_args(&args).unwrap_err(),
        "Invalid isolation: invalid_isolation. Expected: 'worktree' or 'remote'"
    );
}

#[test]
fn test_validate_args_valid() {
    crate::isolated::isolated!();
    let tool = new_tool();

    let args = json!({
        "description": "Test",
        "prompt": "Test prompt",
        "subagent_type": "general-purpose",
        "model": "sonnet",
        "effort": "high",
        "isolation": "worktree"
    });
    assert!(tool.validate_args(&args).is_ok());
}

// REQ-175 FR-175-11／AC-175-11：subagent 的 model 參數受 availableModels 約束；
// 違規 → 拒絕 spawn，錯誤含允許清單；未注入 settings 時維持既有行為。
#[test]
fn test_validate_args_subagent_model_rejected_by_policy() {
    crate::isolated::isolated!();
    use oh_my_moda_config::model_policy::{MatchMode, ModelPolicy};

    // 固定別名解析結果（= 字面值），避免外部 OMMD_DEFAULT_*_MODEL 影響判定；
    // 結束時還原。
    struct AliasEnvGuard(Vec<(&'static str, Option<String>)>);
    impl Drop for AliasEnvGuard {
        fn drop(&mut self) {
            for (k, v) in &self.0 {
                unsafe {
                    match v {
                        Some(v) => std::env::set_var(k, v),
                        None => std::env::remove_var(k),
                    }
                }
            }
        }
    }
    let alias_vars = [
        "OMMD_DEFAULT_OPUS_MODEL",
        "OMMD_DEFAULT_SONNET_MODEL",
        "OMMD_DEFAULT_HAIKU_MODEL",
    ];
    let saved: Vec<(&'static str, Option<String>)> = alias_vars
        .iter()
        .map(|k| (*k, std::env::var(k).ok()))
        .collect();
    unsafe {
        std::env::set_var("OMMD_DEFAULT_OPUS_MODEL", "opus");
        std::env::set_var("OMMD_DEFAULT_SONNET_MODEL", "sonnet");
        std::env::set_var("OMMD_DEFAULT_HAIKU_MODEL", "haiku");
    }
    let _guard = AliasEnvGuard(saved);

    let mut settings = Settings::default();
    settings.model_policy = ModelPolicy {
        available: Some(vec!["sonnet".to_string()]),
        denied: vec![],
        match_mode: MatchMode::Prefix,
        enforce: false,
    };
    let tool = AgentTool::with_settings(
        Arc::new(SubagentManager::new(Settings::default())),
        Arc::new(settings),
    );

    let denied = json!({
        "description": "Test",
        "prompt": "Test prompt",
        "model": "opus"
    });
    let err = tool.validate_args(&denied).unwrap_err();
    assert!(err.contains("opus"), "error should name the rejected model: {err}");
    assert!(err.contains("sonnet"), "error should contain the allowed list: {err}");

    let allowed = json!({
        "description": "Test",
        "prompt": "Test prompt",
        "model": "sonnet"
    });
    assert!(tool.validate_args(&allowed).is_ok());

    // 未注入 settings 時（如純驗證路徑），維持既有列舉校驗行為。
    let bare = new_tool();
    assert!(bare.validate_args(&denied).is_ok());
}
