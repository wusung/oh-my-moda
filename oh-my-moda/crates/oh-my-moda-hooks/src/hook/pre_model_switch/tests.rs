use super::*;
use crate::{Hooks, PluginHooks};
use oh_my_moda_config::settings::{HookCommand, HookMatcher, Settings};
use serde_json::{json, Value};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;
use tempfile::TempDir;

const EVENT: &str = "PreModelSwitch";

fn input<'a>() -> PreModelSwitchInput<'a> {
    PreModelSwitchInput {
        session_id: "s1",
        cwd: "/tmp",
        from_model: "claude-opus-5-6",
        to_model: "claude-sonnet-5-6",
        requested_model: Some("sonnet"),
        source: "command",
        context_tokens: Some(50001),
        prompt_cache_warm: Some(true),
        cache_ttl: Some("5m"),
        estimated_cache_write_usd: Some(0.125),
        pricing: Some("catalog"),
    }
}

/// 只註冊 PreModelSwitch 的設定；handlers 是每個 hook 的完整 JSON 物件。
fn hooks_with(handlers: &[Value]) -> Hooks {
    let mut settings = Settings::default();
    let hooks: Vec<HookCommand> = handlers
        .iter()
        .map(|h| serde_json::from_value(h.clone()).unwrap())
        .collect();
    settings
        .hooks
        .hooks.insert(EVENT.to_string(), vec![HookMatcher { matcher: "*".into(), hooks, ..Default::default() }]);
    Hooks::new(settings)
}

/// 寫一個印出 output 並以 exit 結束的本機腳本，回傳路徑。
fn stub(root: &TempDir, name: &str, output: &str, exit: i32) -> String {
    let path = root.path().join(name);
    std::fs::write(
        &path,
        format!("#!/bin/sh\nprintf '%s' '{output}'\nexit {exit}\n", output = output, exit = exit),
    )
    .unwrap();
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    path.to_str().unwrap().to_string()
}

/// 寫一個把 stdin JSON 存到 capture、再印出 output、以 exit 結束的腳本。
fn stub_capture(root: &TempDir, name: &str, capture: &Path, output: &str, exit: i32) -> String {
    let path = root.path().join(name);
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\ncat > '{capture}'\nprintf '%s' '{output}'\nexit {exit}\n",
            capture = capture.display(),
            output = output,
            exit = exit
        ),
    )
    .unwrap();
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    path.to_str().unwrap().to_string()
}

fn block(cmd: &str, on_failure: Option<&str>) -> Value {
    let mut h = json!({"type": "command", "command": cmd});
    if let Some(f) = on_failure {
        h["onFailure"] = json!(f);
    }
    h
}

fn assert_decision(outcome: &PreModelSwitchOutcome, decision: PreModelSwitchDecision) {
    assert_eq!(outcome.decision, decision, "{:?}", outcome);
}

fn assert_payload(capture: &Path, source: &str, requested: Option<&str>) {
    let text = std::fs::read_to_string(capture).unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    let obj = v.as_object().expect("hook input must be a JSON object");
    assert!(
        obj.get("session_id").and_then(Value::as_str).map(|s| !s.is_empty()).unwrap_or(false),
        "session_id 應非空：{v}"
    );
    assert!(
        obj.get("cwd").and_then(Value::as_str).map(|s| !s.is_empty()).unwrap_or(false),
        "cwd 應非空：{v}"
    );
    assert_eq!(obj.get("hook_event_name"), Some(&json!("PreModelSwitch")));
    assert_eq!(obj.get("from_model"), Some(&json!("claude-opus-5-6")));
    assert_eq!(obj.get("to_model"), Some(&json!("claude-sonnet-5-6")));
    assert_eq!(obj.get("source"), Some(&json!(source)));
    assert_eq!(obj.get("context_tokens"), Some(&json!(50001)));
    assert_eq!(obj.get("prompt_cache_warm"), Some(&json!(true)));
    assert_eq!(obj.get("cache_ttl"), Some(&json!("5m")));
    assert_eq!(obj.get("estimated_cache_write_usd"), Some(&json!(0.125)));
    assert_eq!(obj.get("pricing"), Some(&json!("catalog")));
    match requested {
        Some(r) => assert_eq!(obj.get("requested_model"), Some(&json!(r))),
        None => assert!(!obj.contains_key("requested_model"), "requested_model 應省略：{v}"),
    }
}

#[tokio::test]
async fn sa150_approve_allows_switch() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "a.sh", "{\"decision\":\"approve\"}", 0);
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Allow);
    assert!(got.failures.is_empty(), "{:?}", got);
}

#[tokio::test]
async fn sa150_block_with_reason() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "b.sh", "{\"decision\":\"block\",\"reason\":\"RB\"}", 0);
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Block("RB".to_string()));
    assert_eq!(got.source, super::HookSource::Settings);
}

#[tokio::test]
async fn sa150_deny_blocks_with_reason() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "c.sh", "{\"hookSpecificOutput\":{\"hookEventName\":\"PreModelSwitch\",\"permissionDecision\":\"deny\",\"permissionDecisionReason\":\"WD\"}}", 0);
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Block("WD".to_string()));
}

#[tokio::test]
async fn sa150_ask_requires_confirmation() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "d.sh", "{\"hookSpecificOutput\":{\"permissionDecision\":\"ask\",\"permissionDecisionReason\":\"Q1\"}}", 0);
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Ask("Q1".to_string()));
}

#[tokio::test]
async fn sa150_exit2_blocks_with_stderr() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "e.sh", "", 2);
    // stderr 寫法：shell 腳本把原因印到 stderr
    let path = root.path().join("e.sh");
    std::fs::write(&path, "#!/bin/sh\nprintf '%s' 'NOPE2' >&2\nexit 2\n").unwrap();
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    let got = hooks_with(&[block(path.to_str().unwrap(), None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Block("NOPE2".to_string()));
}

#[tokio::test]
async fn sa150_exit1_passes_with_failure_recorded() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "f.sh", "{}", 1);
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Unset);
    assert!(!got.failures.is_empty(), "非零結束碼無有效決策應回報失敗：{:?}", got);
}

#[tokio::test]
async fn sa150_bad_json_passes_silently() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "g.sh", "not json", 0);
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Unset);
    assert!(got.failures.is_empty(), "壞 JSON 應放行且不記錄失敗：{:?}", got);
}

#[tokio::test]
async fn sa150_plain_text_passes() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "h.sh", "hello", 0);
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Unset);
    assert!(got.failures.is_empty(), "{:?}", got);
}

#[tokio::test]
async fn sa150_timeout_blocks_regardless_of_on_failure() {
    let root = TempDir::new().unwrap();
    let path = root.path().join("slow.sh");
    std::fs::write(&path, "#!/bin/sh\nsleep 3\nexit 0\n").unwrap();
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    let mut cmd = block(path.to_str().unwrap(), Some("continue"));
    cmd.as_object_mut().unwrap().insert("timeout".to_string(), json!(1));
    let got = hooks_with(&[cmd]).run_pre_model_switch(input()).await;
    assert!(matches!(got.decision, PreModelSwitchDecision::Block(_)), "{:?}", got);
    let reason = match &got.decision {
        PreModelSwitchDecision::Block(r) => r.clone(),
        _ => String::new(),
    };
    assert!(reason.contains("timeout"), "{reason}");
}

#[tokio::test]
async fn sa150_on_failure_block_turns_failure_into_block() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "i.sh", "{}", 1);
    let got = hooks_with(&[block(&cmd, Some("block"))]).run_pre_model_switch(input()).await;
    assert!(matches!(got.decision, PreModelSwitchDecision::Block(_)), "{:?}", got);
    let reason = match &got.decision {
        PreModelSwitchDecision::Block(r) => r.clone(),
        _ => String::new(),
    };
    assert!(reason.contains("blocking because onFailure"), "{reason}");
}

#[tokio::test]
async fn sa150_deny_wins_over_allow_in_any_order() {
    let root = TempDir::new().unwrap();
    let allow = stub(&root, "j1.sh", "{\"hookSpecificOutput\":{\"permissionDecision\":\"allow\"}}", 0);
    let deny = stub(&root, "j2.sh", "{\"hookSpecificOutput\":{\"permissionDecision\":\"deny\",\"permissionDecisionReason\":\"D\"}}", 0);
    for handlers in &[&[block(&allow, None), block(&deny, None)][..], &[block(&deny, None), block(&allow, None)][..]] {
        let got = hooks_with(handlers).run_pre_model_switch(input()).await;
        assert_decision(&got, PreModelSwitchDecision::Block("D".to_string()));
    }
}

#[tokio::test]
async fn sa150_ask_wins_over_allow() {
    let root = TempDir::new().unwrap();
    let allow = stub(&root, "k1.sh", "{\"hookSpecificOutput\":{\"permissionDecision\":\"allow\"}}", 0);
    let ask = stub(&root, "k2.sh", "{\"hookSpecificOutput\":{\"permissionDecision\":\"ask\",\"permissionDecisionReason\":\"A\"}}", 0);
    let got = hooks_with(&[block(&allow, None), block(&ask, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Ask("A".to_string()));
    let rev = hooks_with(&[block(&ask, None), block(&allow, None)]).run_pre_model_switch(input()).await;
    assert_decision(&rev, PreModelSwitchDecision::Ask("A".to_string()));
}

#[tokio::test]
async fn sa150_payload_matches_cc_realtime() {
    let root = TempDir::new().unwrap();
    let capture = root.path().join("input.json");
    let cmd = stub_capture(&root, "m.sh", &capture, "{\"decision\":\"approve\"}", 0);
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Allow);
    assert_payload(&capture, "command", Some("sonnet"));
}

#[tokio::test]
async fn sa150_payload_resume_omits_requested_model() {
    let root = TempDir::new().unwrap();
    let capture = root.path().join("input.json");
    let cmd = stub_capture(&root, "n.sh", &capture, "{\"decision\":\"approve\"}", 0);
    let mut inn = input();
    inn.source = "resume";
    inn.requested_model = None;
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(inn).await;
    assert_decision(&got, PreModelSwitchDecision::Allow);
    assert_payload(&capture, "resume", None);
}

#[tokio::test]
async fn sa150_if_hook_never_runs() {
    let root = TempDir::new().unwrap();
    let capture = root.path().join("input.json");
    let mut conditional = block(&stub_capture(&root, "o.sh", &capture, "{\"decision\":\"block\"}", 0), None);
    conditional.as_object_mut().unwrap().insert("if".to_string(), json!({"foo": 1}));
    let got = hooks_with(&[conditional]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Unset);
    assert!(!capture.exists(), "帶 if 的 hook 應永不執行");
}

#[tokio::test]
async fn sa150_matcher_compares_to_model() {
    let root = TempDir::new().unwrap();
    let capture = root.path().join("input.json");
    let matches = stub_capture(&root, "p.sh", &capture, "{\"decision\":\"approve\"}", 0);
    let mut settings = Settings::default();
    let hook: HookCommand = serde_json::from_value(block(&matches, None)).unwrap();
    settings.hooks.hooks.insert(
        EVENT.to_string(),
        vec![HookMatcher { matcher: "claude-sonnet-5-6".into(), hooks: vec![hook], ..Default::default() }],
    );
    let got = Hooks::new(settings).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Allow);
    assert_payload(&capture, "command", Some("sonnet"));

    // 不命中：另一個模型不執行
    let capture2 = root.path().join("input2.json");
    let no_match = stub_capture(&root, "q.sh", &capture2, "{\"decision\":\"block\",\"reason\":\"X\"}", 0);
    let hook: HookCommand = serde_json::from_value(block(&no_match, None)).unwrap();
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        EVENT.to_string(),
        vec![HookMatcher { matcher: "claude-opus-.*".into(), hooks: vec![hook], ..Default::default() }],
    );
    let got = Hooks::new(settings).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Unset);
    assert!(!capture2.exists(), "matcher 不命中時 hook 不執行");
}

#[tokio::test]
async fn sa150_system_message_and_context_recorded() {
    let root = TempDir::new().unwrap();
    let cmd = stub(
        &root,
        "r.sh",
        "{\"systemMessage\":\"HI\",\"hookSpecificOutput\":{\"additionalContext\":\"CTX\"}}",
        0,
    );
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_eq!(got.system_messages, vec!["HI".to_string()]);
    assert_eq!(got.contexts, vec!["CTX".to_string()]);
    assert_decision(&got, PreModelSwitchDecision::Unset);
}

#[tokio::test]
async fn sa150_updated_input_and_continue_ignored() {
    let root = TempDir::new().unwrap();
    let cmd = stub(
        &root,
        "s.sh",
        "{\"permissionDecision\":\"allow\",\"updatedInput\":{\"x\":1},\"continue\":false}",
        0,
    );
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Unset);
    assert!(got.failures.is_empty(), "{:?}", got);
}

#[tokio::test]
async fn sa150_exit2_without_stderr_uses_default_reason() {
    let root = TempDir::new().unwrap();
    let path = root.path().join("t.sh");
    std::fs::write(&path, "#!/bin/sh\nexit 2\n").unwrap();
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    let got = hooks_with(&[block(path.to_str().unwrap(), None)]).run_pre_model_switch(input()).await;
    assert!(matches!(got.decision, PreModelSwitchDecision::Block(_)), "{:?}", got);
    let reason = match &got.decision {
        PreModelSwitchDecision::Block(r) => r.clone(),
        _ => String::new(),
    };
    assert!(!reason.is_empty(), "{reason}");
}

#[tokio::test]
async fn sa150_plugin_pre_model_switch_block() {
    // 外掛提供的 PreModelSwitch deny 應參與合併並以 Plugin 來源阻擋切換。
    let root = TempDir::new().unwrap();
    let cmd = stub(
        &root,
        "plug.sh",
        "{\"hookSpecificOutput\":{\"permissionDecision\":\"deny\",\"permissionDecisionReason\":\"plug deny\"}}",
        0,
    );
    let hook: HookCommand = serde_json::from_value(block(&cmd, None)).unwrap();
    let mut settings = Settings::default();
    let plugin = PluginHooks {
        name: "plug".into(),
        root: root.path().to_path_buf(),
        data_dir: Some(root.path().to_path_buf()),
        groups: vec![(
            EVENT.to_string(),
            HookMatcher {
                matcher: "*".into(),
                hooks: vec![hook],
                ..Default::default()
            },
        )],
        keep_alive: Arc::new(()) as Arc<dyn std::any::Any + Send + Sync>,
    };
    let got = Hooks::new(settings)
        .with_plugins(vec![plugin])
        .run_pre_model_switch(input())
        .await;
    assert_decision(&got, PreModelSwitchDecision::Block("plug deny".to_string()));
    assert!(matches!(got.source, super::HookSource::Plugin(_)), "{:?}", got);
}

#[tokio::test]
async fn sa150_on_failure_block_bad_json_blocks() {
    // onFailure: "block" 時，壞 JSON（exit 0）也應阻擋切換（FR-141-07、AC-141-06）。
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "z.sh", "not json", 0);
    let got = hooks_with(&[block(&cmd, Some("block"))]).run_pre_model_switch(input()).await;
    assert!(
        matches!(
            &got.decision,
            PreModelSwitchDecision::Block(r) if r.contains("blocking because onFailure")
        ),
        "{:?}",
        got.decision
    );
}

#[tokio::test]
async fn sa150_on_failure_continue_bad_json_passes() {
    // onFailure 預設 continue：壞 JSON 放行且不記錄失敗（與既有行為一致）。
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "zz.sh", "not json", 0);
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Unset);
    assert!(got.failures.is_empty(), "continue 時壞 JSON 放行且不記錄失敗：{:?}", got);
}

#[tokio::test]
async fn sa150_empty_output_is_success_even_on_failure_block() {
    // REQ-141 實測：exit 0 且無輸出視為成功，onFailure: "block" 亦不得阻擋切換、不記錄失敗。
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "empty.sh", "", 0);
    let got = hooks_with(&[block(&cmd, Some("block"))]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Unset);
    assert!(got.failures.is_empty(), "{:?}", got);
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Unset);
    assert!(got.failures.is_empty(), "{:?}", got);
}

#[tokio::test]
async fn sa150_invalid_top_level_decision_blocks_when_on_failure_block() {
    // 頂層 `decision` 值無效（如 "deny"）：onFailure: "block" 時阻擋並給原因；continue 時放行。
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "inv.sh", "{\"decision\":\"deny\"}", 0);
    let got = hooks_with(&[block(&cmd, Some("block"))]).run_pre_model_switch(input()).await;
    assert!(
        matches!(&got.decision, PreModelSwitchDecision::Block(r) if r.contains("blocking because onFailure")),
        "{:?}",
        got.decision
    );
    let got = hooks_with(&[block(&cmd, None)]).run_pre_model_switch(input()).await;
    assert_decision(&got, PreModelSwitchDecision::Unset);
    assert!(got.failures.is_empty(), "{:?}", got);
}

