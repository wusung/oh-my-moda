//! SA-336 C：沙箱網路依實際生效的權限模式判斷。

use super::*;
use crate::loop_::pre_tool_hook::HookGate;
use oh_my_moda_config::permission_gate::GateState;
use oh_my_moda_config::settings::PermissionPrompts;
use oh_my_moda_model::anthropic::AnthropicModel;

fn settings(base: PermissionMode) -> Settings {
    let mut settings = Settings::default();
    settings.permissions.mode = base;
    settings
}

fn on() -> GateState {
    GateState { enabled: true, ..Default::default() }
}

/// plan 模式只有在會話底層是 bypassPermissions 時才直接連線，停用 bypassPermissions 後不行。
#[test]
fn plan_connects_directly_only_over_bypass() {
    let mut bypass = settings(PermissionMode::BypassPermissions);
    assert_eq!(network_mode(PermissionMode::Plan, &bypass), PermissionMode::BypassPermissions);
    bypass.disable_bypass_gate = on();
    assert_eq!(network_mode(PermissionMode::Plan, &bypass), PermissionMode::Plan);
    let manual = settings(PermissionMode::Manual);
    assert_eq!(network_mode(PermissionMode::Plan, &manual), PermissionMode::Plan);
}

#[test]
fn a_disabled_mode_is_not_used() {
    let mut settings = settings(PermissionMode::Manual);
    for mode in [PermissionMode::BypassPermissions, PermissionMode::Auto] {
        assert_eq!(network_mode(mode, &settings), mode);
    }
    settings.disable_bypass_gate = on();
    settings.disable_auto_gate = on();
    for mode in [PermissionMode::BypassPermissions, PermissionMode::Auto] {
        assert_eq!(network_mode(mode, &settings), PermissionMode::Manual, "{mode:?}");
    }
}

/// 底層是 bypassPermissions 也不影響其他模式。
#[test]
fn other_modes_are_unchanged() {
    let settings = settings(PermissionMode::BypassPermissions);
    for mode in [PermissionMode::Manual, PermissionMode::DontAsk, PermissionMode::AcceptEdits] {
        assert_eq!(network_mode(mode, &settings), mode);
    }
}

/// SA-437：同時是關鍵刪除與讀取封鎖的命令，兩個原因都要列。只做判定，不執行命令。
#[test]
fn sa437_read_block_keeps_the_removal_warning() {
    let mut settings = settings(PermissionMode::BypassPermissions);
    settings.permissions.prompts = PermissionPrompts::User;
    let model = Arc::new(AnthropicModel::new("http://127.0.0.1:9".to_string(), None, "stub".to_string()));
    let agent = AgenticLoop::new(model, Default::default(), Arc::new(settings.clone()));
    let why = read_block::Why::Outside(PathBuf::from("/outside/file"));
    let hook = HookGate::default();
    let gate = |command: &str| {
        let args = serde_json::json!({ "command": command });
        let ctx = GateCtx::new("bash", &args, None, &hook);
        let (mode, prompts) = (PermissionMode::BypassPermissions, PermissionPrompts::User);
        let rules = agent.gate_sync(&ctx, &settings, mode, prompts);
        let before = match &rules {
            SyncOutcome::Ready(ToolPermission::NeedsPrompt(reason, _)) => Some(reason.clone()),
            _ => None,
        };
        let SyncOutcome::Ready(ToolPermission::NeedsPrompt(after, _)) = require_ask(&ctx, &settings, mode, prompts, rules, &why) else {
            panic!("{command}: 須詢問");
        };
        (before, after)
    };
    let (before, after) = gate("rm -rf /");
    let removal = before.expect("關鍵刪除本來就要詢問");
    assert_eq!(after, format!("{removal}; {why}"));
    let (before, after) = gate("cat /outside/file");
    assert_eq!((before, after), (None, why.to_string()));
}
