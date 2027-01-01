use super::*;
use crate::Hooks;
use oh_my_moda_config::settings::{HookCommand, HookMatcher, Settings};
use serde_json::{json, Value};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use tempfile::TempDir;

const EVENT: &str = "PostModelSwitch";

fn input<'a>() -> PostModelSwitchInput<'a> {
    PostModelSwitchInput {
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

/// 只註冊 PostModelSwitch 的設定；handlers 是每個 hook 的完整 JSON 物件。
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

fn block(cmd: &str) -> Value {
    json!({"type": "command", "command": cmd})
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
    assert_eq!(obj.get("hook_event_name"), Some(&json!("PostModelSwitch")));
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
async fn sa150_post_block_does_not_roll_back() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "a.sh", "{\"decision\":\"block\",\"reason\":\"RB\"}", 0);
    let got = hooks_with(&[block(&cmd)]).run_post_model_switch(input()).await;
    // 切換已生效：不擋下、不回滾，沒有失敗
    assert!(got.failures.is_empty(), "{:?}", got);
    assert!(got.system_messages.is_empty());
    assert!(got.contexts.is_empty());
}

#[tokio::test]
async fn sa150_post_continue_false_no_effect() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "b.sh", "{\"continue\":false}", 0);
    let got = hooks_with(&[block(&cmd)]).run_post_model_switch(input()).await;
    assert!(got.failures.is_empty(), "{:?}", got);
}

#[tokio::test]
async fn sa150_post_exit2_reported_but_not_blocked() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "c.sh", "", 2);
    // 覆寫成把原因寫到 stderr
    let path = root.path().join("c.sh");
    std::fs::write(&path, "#!/bin/sh\nprintf '%s' 'NOPE2' >&2\nexit 2\n").unwrap();
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    let got = hooks_with(&[block(path.to_str().unwrap())]).run_post_model_switch(input()).await;
    assert_eq!(got.failures, vec!["NOPE2".to_string()], "{:?}", got);
}

#[tokio::test]
async fn sa150_post_timeout_reported_but_not_blocked() {
    let root = TempDir::new().unwrap();
    let path = root.path().join("slow.sh");
    std::fs::write(&path, "#!/bin/sh\nsleep 3\nexit 0\n").unwrap();
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    let mut cmd = block(path.to_str().unwrap());
    cmd.as_object_mut().unwrap().insert("timeout".to_string(), json!(1));
    let got = hooks_with(&[cmd]).run_post_model_switch(input()).await;
    assert!(!got.failures.is_empty(), "{:?}", got);
    assert!(got.failures[0].contains("timeout"), "{}", got.failures[0]);
}

#[tokio::test]
async fn sa150_post_system_message_formatted() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "d.sh", "{\"systemMessage\":\"PSYS\"}", 0);
    let got = hooks_with(&[block(&cmd)]).run_post_model_switch(input()).await;
    assert_eq!(got.system_messages, vec!["PostModelSwitch:claude-sonnet-5-6 says: PSYS".to_string()]);
}

#[tokio::test]
async fn sa150_post_additional_context_delivered() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "e.sh", "{\"hookSpecificOutput\":{\"additionalContext\":\"CTX\"}}", 0);
    let got = hooks_with(&[block(&cmd)]).run_post_model_switch(input()).await;
    assert_eq!(got.contexts, vec!["CTX".to_string()]);
}

#[tokio::test]
async fn sa150_post_payload_matches_cc_realtime() {
    let root = TempDir::new().unwrap();
    let capture = root.path().join("input.json");
    let cmd = stub_capture(&root, "f.sh", &capture, "{\"decision\":\"approve\"}", 0);
    let got = hooks_with(&[block(&cmd)]).run_post_model_switch(input()).await;
    assert!(got.failures.is_empty(), "{:?}", got);
    assert_payload(&capture, "command", Some("sonnet"));
}

#[tokio::test]
async fn sa150_post_payload_resume_omits_requested_model() {
    let root = TempDir::new().unwrap();
    let capture = root.path().join("input.json");
    let cmd = stub_capture(&root, "g.sh", &capture, "{\"decision\":\"approve\"}", 0);
    let mut inn = input();
    inn.source = "resume";
    inn.requested_model = None;
    let got = hooks_with(&[block(&cmd)]).run_post_model_switch(inn).await;
    assert!(got.failures.is_empty(), "{:?}", got);
    assert_payload(&capture, "resume", None);
}

#[tokio::test]
async fn sa150_post_exit1_failure_recorded() {
    let root = TempDir::new().unwrap();
    let cmd = stub(&root, "h.sh", "{}", 1);
    let got = hooks_with(&[block(&cmd)]).run_post_model_switch(input()).await;
    assert!(!got.failures.is_empty(), "{:?}", got);
}

#[tokio::test]
async fn sa150_post_if_hook_never_runs() {
    let root = TempDir::new().unwrap();
    let capture = root.path().join("input.json");
    let mut conditional = block(&stub_capture(&root, "i.sh", &capture, "{\"decision\":\"block\"}", 0));
    conditional.as_object_mut().unwrap().insert("if".to_string(), json!({"foo": 1}));
    let got = hooks_with(&[conditional]).run_post_model_switch(input()).await;
    assert!(got.failures.is_empty(), "{:?}", got);
    assert!(!capture.exists(), "帶 if 的 hook 應永不執行");
}

#[tokio::test]
async fn sa150_post_matcher_compares_to_model() {
    let root = TempDir::new().unwrap();
    let capture = root.path().join("input.json");
    let matches = stub_capture(&root, "j.sh", &capture, "{\"decision\":\"approve\"}", 0);
    let mut settings = Settings::default();
    let hook: HookCommand = serde_json::from_value(block(&matches)).unwrap();
    settings.hooks.hooks.insert(
        EVENT.to_string(),
        vec![HookMatcher { matcher: "claude-sonnet-5-6".into(), hooks: vec![hook], ..Default::default() }],
    );
    let got = Hooks::new(settings).run_post_model_switch(input()).await;
    assert!(got.failures.is_empty(), "{:?}", got);
    assert_payload(&capture, "command", Some("sonnet"));

    let capture2 = root.path().join("input2.json");
    let no_match = stub_capture(&root, "k.sh", &capture2, "{\"decision\":\"block\",\"reason\":\"X\"}", 0);
    let hook: HookCommand = serde_json::from_value(block(&no_match)).unwrap();
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        EVENT.to_string(),
        vec![HookMatcher { matcher: "claude-opus-.*".into(), hooks: vec![hook], ..Default::default() }],
    );
    let got = Hooks::new(settings).run_post_model_switch(input()).await;
    assert!(got.failures.is_empty(), "{:?}", got);
    assert!(!capture2.exists(), "matcher 不命中時 hook 不執行");
}
