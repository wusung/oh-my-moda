//! SA-150：PreModelSwitch／PostModelSwitch hook 事件已從 UNSUPPORTED 移到 SUPPORTED，
//! 且可在 CLI 設定中註冊與執行（事件本身；/model 與 set_model 觸發點由後續 PR 補齊）。
use oh_my_moda_config::settings::hook_events::{is_supported, SUPPORTED};
use oh_my_moda_hooks::Hooks;
use oh_my_moda_config::settings::{HookCommand, HookMatcher, Settings};
use serde_json::json;

#[test]
fn sa150_model_switch_events_are_supported() {
    assert!(is_supported("PreModelSwitch"), "PreModelSwitch 應為支援事件");
    assert!(is_supported("PostModelSwitch"), "PostModelSwitch 應為支援事件");

    let names: Vec<&str> = SUPPORTED.iter().map(|(n, _)| *n).collect();
    assert!(names.contains(&"PreModelSwitch"), "SUPPORTED 應含 PreModelSwitch：{names:?}");
    assert!(names.contains(&"PostModelSwitch"), "SUPPORTED 應含 PostModelSwitch：{names:?}");
}

#[test]
fn sa150_model_switch_hooks_can_be_registered() {
    let mut settings = Settings::default();
    let hook: HookCommand = serde_json::from_value(json!({"type": "command", "command": "echo x"})).unwrap();
    settings.hooks.hooks.insert(
        "PreModelSwitch".to_string(),
        vec![HookMatcher { matcher: "*".into(), hooks: vec![hook.clone()], ..Default::default() }],
    );
    settings.hooks.hooks.insert(
        "PostModelSwitch".to_string(),
        vec![HookMatcher { matcher: "*".into(), hooks: vec![hook], ..Default::default() }],
    );
    let hooks = Hooks::new(settings);
    // matcher "*" 匹配任意 to_model
    assert!(hooks.has_pre_model_switch("claude-sonnet-5-6"), "PreModelSwitch 應匹配 to_model");
    assert!(hooks.has_post_model_switch("claude-sonnet-5-6"), "PostModelSwitch 應匹配 to_model");
    assert!(hooks.has_pre_model_switch("any-model"), "matcher * 應匹配任意 to_model");
    assert!(hooks.has_post_model_switch("any-model"), "matcher * 應匹配任意 to_model");
}
