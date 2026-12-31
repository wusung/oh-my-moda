//! SA-177（REQ-177）：`modelOverrides` 把模型名稱對應到送出的 ID。
//!
//! 以假端點收到的 `model` 判定；端點清單為 `stub`、`m1`、`m2`。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d330_support::{pong, text, tool, Env, Out};
use serde_json::{json, Value};

fn env(settings: Value) -> Env {
    Env::new(pong, settings)
}

fn sent(settings: Value, args: &[&str]) -> (Out, Vec<String>) {
    let env = env(settings);
    let out = env.run(&[args, &["-p", "hi"]].concat(), &[], "");
    let models = env.moda.models();
    (out, models)
}

/// AC-01、02、12：請求用對應的 ID；debug log 同時記下兩個名稱，沒有對應時不記。
#[test]
fn requests_use_the_mapped_id() {
    let mapped = json!({"modelOverrides": {"claude-opus-5": "m2"}});
    let (out, models) = sent(mapped.clone(), &["--model", "claude-opus-5", "--debug"]);
    assert_eq!((out.code, models), (Some(0), vec!["m2".to_string()]), "{}", out.all);
    assert!(out.all.contains("model=m2 (logical=claude-opus-5)"), "{}", out.all);

    let (out, models) = sent(mapped.clone(), &["--model", "claude-opus-5"]);
    assert_eq!(models, ["m2"], "{}", out.all);
    assert!(!out.all.contains("logical="), "{}", out.all);

    let (out, models) = sent(mapped, &["--model", "m1", "--debug"]);
    assert_eq!(models, ["m1"], "{}", out.all);
    assert!(!out.all.contains("logical="), "{}", out.all);
}

/// `moda/` 前綴選的是供應商，去掉後才查對應。
#[test]
fn provider_prefix_is_removed_before_the_lookup() {
    let (out, models) = sent(json!({"modelOverrides": {"a": "m2"}}), &["--model", "moda/a"]);
    assert_eq!((out.code, models), (Some(0), vec!["m2".to_string()]), "{}", out.all);
}

/// AC-03：`--model` 與代理定義的模型都說明兩個名稱與可用清單，不送對話請求。
#[test]
fn an_unavailable_id_is_explained() {
    let agents = json!({"rev": {"description": "d", "prompt": "P", "model": "a"}}).to_string();
    for args in [["--model", "a", "", ""], ["--agents", &agents, "--agent", "rev"]] {
        let args: Vec<&str> = args.into_iter().filter(|a| !a.is_empty()).collect();
        let (out, models) = sent(json!({"modelOverrides": {"a": "missing"}}), &args);
        assert_eq!(out.code, Some(1), "{}", out.all);
        assert!(models.is_empty(), "{models:?}");
        assert!(out.all.contains("note: 'a' is overridden to 'missing' by modelOverrides"), "{}", out.all);
        assert!(out.all.contains("  m1"), "{}", out.all);

        let (out, models) = sent(json!({"modelOverrides": {"a": "m2"}}), &args);
        assert_eq!((out.code, models), (Some(0), vec!["m2".to_string()]), "{}", out.all);
    }
}

fn only_y_works(body: &Value) -> (u16, Value) {
    if body["model"] == "y" { text("PONG") } else { (500, json!([])) }
}

/// AC-09：備援鏈的每個模型各自對應。
#[test]
fn fallback_models_are_mapped() {
    let env = Env::new(only_y_works, json!({"fallbackModel": ["a", "b"], "modelOverrides": {"a": "x", "b": "y"}}));
    let out = env.run(&["-p", "hi"], &[], "");
    let mut models = env.moda.models();
    models.dedup();
    assert_eq!((out.code, models), (Some(0), ["stub", "x", "y"].map(String::from).to_vec()), "{}", out.all);
}

/// AC-10：政策以對應前的名稱判定；對應到允許的 ID 也不能讓被擋的名稱通過。
#[test]
fn policy_uses_the_original_name() {
    let settings = json!({"availableModels": ["m1", "a"], "modelOverrides": {"a": "m2", "b": "m1"}});
    let (out, models) = sent(settings.clone(), &["--model", "a"]);
    assert_eq!((out.code, models), (Some(0), vec!["m2".to_string()]), "{}", out.all);
    let (out, models) = sent(settings, &["--model", "b"]);
    assert_eq!(out.code, Some(1), "{}", out.all);
    assert!(models.is_empty(), "{models:?}");
}

/// AC-11：先展開別名，再查對應。
#[test]
fn aliases_are_expanded_first() {
    let opus = "ANTHROPIC_DEFAULT_OPUS_MODEL";
    let env = env(json!({"modelOverrides": {"claude-opus-5": "m2"}}));
    let out = env.run(&["--model", "opus", "-p", "hi"], &[(opus, Some("claude-opus-5"))], "");
    assert_eq!((out.code, env.moda.models()), (Some(0), vec!["m2".to_string()]), "{}", out.all);

    // 對照：沒有設定別名的變數時維持原名稱，端點沒有這個模型而結束。
    let out = env.run(&["--model", "opus", "-p", "hi"], &[(opus, None), ("OMMD_DEFAULT_OPUS_MODEL", None)], "");
    assert_eq!((out.code, env.moda.models().len()), (Some(1), 1), "{}", out.all);
    assert!(out.all.contains("model 'opus' is not available"), "{}", out.all);
}

#[test]
fn custom_providers_are_not_mapped() {
    let env = env(json!({"modelOverrides": {"m1": "m2", "acme/m1": "m2"}}));
    let out = env.run(&["--model", "acme/m1", "-p", "hi"], &[], "");
    assert_eq!((out.code, env.acme.models()), (Some(0), vec!["m1".to_string()]), "{}", out.all);
    assert!(env.moda.models().is_empty(), "{}", out.all);
}

fn delegate_once(body: &Value) -> (u16, Value) {
    if body["model"] == "m1" && !body.to_string().contains("tool_result") {
        return tool("Agent", json!({"description": "d", "prompt": "go", "subagent_type": "rev"}));
    }
    text("PONG")
}

#[test]
fn subagent_models_are_mapped() {
    let env = Env::new(delegate_once, json!({"modelOverrides": {"a": "m2"}}));
    let agents = json!({"rev": {"description": "d", "prompt": "P", "model": "a"}}).to_string();
    let out = env.run(&["--model", "m1", "--agents", &agents, "-p", "hi"], &[], "");
    assert_eq!((out.code, env.moda.models()), (Some(0), ["m1", "m2", "m1"].map(String::from).to_vec()), "{}", out.all);
}

/// FR-177-11：managed 有設定時整組以 managed 為準。
#[test]
fn managed_overrides_replace_the_user_ones() {
    for (model, expected) in [("a", "m2"), ("b", "b")] {
        let env = env(json!({"modelOverrides": {"a": "m1", "b": "m1"}}));
        std::fs::write(env.sb.path("managed.json"), json!({"modelOverrides": {"a": "m2"}}).to_string()).unwrap();
        let out = env.run(&["-p", "hi"], &[("OMMD_MODEL", Some(model))], "");
        assert_eq!(env.moda.models(), [expected], "{}", out.all);
    }
}

/// AC-07、08。
#[test]
fn invalid_settings_only_warn() {
    let (out, models) = sent(json!({"modelOverrides": {"x": 123, "a": "m2"}}), &["--model", "a"]);
    assert_eq!((out.code, models), (Some(0), vec!["m2".to_string()]), "{}", out.all);
    assert_eq!(out.all.matches("modelOverrides[x]").count(), 1, "{}", out.all);
    let (out, models) = sent(json!({"modelOverrides": "text"}), &[]);
    assert_eq!((out.code, models), (Some(0), vec!["stub".to_string()]), "{}", out.all);
    assert_eq!(out.all.matches("modelOverrides：必須是 JSON 物件").count(), 1, "{}", out.all);
}

/// AC-05、06：`m1` 本身有對應但 ID 不可用，不列為可選。
#[test]
fn model_command_shows_and_switches_to_mapped_names() {
    let env = env(json!({"modelOverrides": {"a": "m2", "m1": "missing", "z": "missing", "hidden": "m2"}, "availableModels": ["stub", "m1", "m2", "a", "z"]}));
    let mut term = Term::start(&env.sb, env.moda.port, (120, 40), &["--prompt-suggestions", "false"]);
    let has = |term: &Term, line: &str| term.screen().all().iter().any(|l| l.trim_end() == line);
    term.send("/model\r");
    term.wait("對應的名稱", |s| s.all().iter().any(|l| l.trim_end() == "  a  (→ m2)"));
    let shown = term.screen().all().join("\n");
    assert!(has(&term, "* stub") && has(&term, "  m2"), "{shown}");
    assert!(shown.contains("'z' → 'missing' is not available at this endpoint"), "{shown}");
    assert!(shown.contains("'m1' → 'missing' is not available at this endpoint"), "{shown}");
    assert!(!has(&term, "  m1") && !shown.contains("  z  (→") && !shown.contains("hidden"), "{shown}");

    term.send("/model a\r");
    term.wait("切換", |s| s.all().iter().any(|l| l.contains("Model switched to a  (→ m2)")));
    term.send("hello\r");
    term.wait_done(1);
    assert_eq!(env.moda.models(), ["m2"]);
    term.send("/model\r");
    term.wait("目前的模型", |s| s.all().iter().any(|l| l.trim_end() == "* a  (→ m2)"));

    term.send("/model z\r");
    term.wait("說明", |s| s.all().iter().any(|l| l.contains("note: 'z' is overridden to 'missing' by modelOverrides")));
}
