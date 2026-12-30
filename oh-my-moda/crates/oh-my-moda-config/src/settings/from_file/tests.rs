//! SA-035 P1：設定鍵 `agent` 必須由 `from_obj` 解析（FR-035-05）。

use super::*;
use std::path::Path;

fn parse(v: serde_json::Value) -> ParsedSettings {
    Settings::from_obj(v.as_object().unwrap().clone(), Path::new("/x"), "user")
}

#[test]
fn agent_key_is_parsed() {
    let p = parse(serde_json::json!({"agent": "x"}));
    assert_eq!(p.settings.agent.as_deref(), Some("x"));
    assert!(p.failures.is_empty(), "{:?}", p.failures);
}

#[test]
fn missing_agent_key_is_none() {
    let p = parse(serde_json::json!({"model": {"name": "m"}}));
    assert_eq!(p.settings.agent, None);
}

#[test]
fn agent_type_error_is_reported_and_other_sections_load() {
    let p = parse(serde_json::json!({"agent": 5, "outputStyle": "Explanatory"}));
    assert_eq!(p.settings.agent, None);
    assert!(p.failures.iter().any(|f| f.starts_with("agent：")), "{:?}", p.failures);
    assert_eq!(p.settings.output_style.as_deref(), Some("Explanatory"));
}
