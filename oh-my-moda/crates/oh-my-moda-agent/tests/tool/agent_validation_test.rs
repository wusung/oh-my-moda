use oh_my_moda_agent::tool::{AgentTool, Tool};
use serde_json::json;

#[test]
fn test_validate_args_missing_required_fields() {
    let tool = AgentTool::new();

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
    let tool = AgentTool::new();

    let args = json!({
        "description": "Test",
        "prompt": "Test prompt",
        "subagent_type": "invalid_type"
    });
    assert_eq!(
        tool.validate_args(&args).unwrap_err(),
        "Invalid subagent_type: invalid_type. Expected: 'fork' or one of [fork, claude, claude-code-guide, explore, general-purpose, plan, statusline-setup]"
    );
}

#[test]
fn test_validate_args_invalid_model() {
    let tool = AgentTool::new();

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
    let tool = AgentTool::new();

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
    let tool = AgentTool::new();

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
    let tool = AgentTool::new();

    let args = json!({
        "description": "Test",
        "prompt": "Test prompt",
        "subagent_type": "fork",
        "model": "sonnet",
        "effort": "high",
        "isolation": "worktree"
    });
    assert!(tool.validate_args(&args).is_ok());
}