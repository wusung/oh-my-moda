//! REQ-094 自動壓縮視窗：解析、換算、優先序、settings 讀寫。

use super::*;
use AutocompactWindow::{Off, Percent, Tokens};

#[test]
fn parse_accepts_tokens_percent_suffix_and_keywords() {
    assert_eq!(parse_window("100000"), Ok(Tokens(100_000)));
    assert_eq!(parse_window("500k"), Ok(Tokens(500_000)));
    assert_eq!(parse_window("500K"), Ok(Tokens(500_000)));
    assert_eq!(parse_window("50%"), Ok(Percent(50)));
    assert_eq!(parse_window(" 100% "), Ok(Percent(100)));
    assert_eq!(parse_window("0"), Ok(Off));
    assert_eq!(parse_window("0%"), Ok(Off));
    assert_eq!(parse_window("auto"), Ok(AutocompactWindow::Auto));
    assert_eq!(parse_window("AUTO"), Ok(AutocompactWindow::Auto));
    // 相容舊格式
    assert_eq!(parse_window("tokens:500"), Ok(Tokens(500)));
    assert_eq!(parse_window("disabled"), Ok(Off));
}

#[test]
fn parse_rejects_invalid_values() {
    // AC-094-06 / NFR-094-02
    for bad in ["abc", "101%", "-5", "-5%", "", "  ", "50 %x", "%", "k", "1.5k", "tokens:abc"] {
        assert!(parse_window(bad).is_err(), "應拒絕：{bad:?}");
    }
}

#[test]
fn effective_tokens_follow_context_window() {
    // AC-094-02：200K 模型 50% → 100K；600000 → 整個 200K。
    assert_eq!(Percent(50).effective_tokens(200_000), Some(100_000));
    assert_eq!(Tokens(600_000).effective_tokens(200_000), Some(200_000));
    assert_eq!(Tokens(80_000).effective_tokens(200_000), Some(80_000));
    assert_eq!(Off.effective_tokens(200_000), None);
    assert_eq!(Tokens(600_000).percent_of(200_000), 100);
    assert_eq!(Tokens(64_000).percent_of(128_000), 50);
}

#[test]
fn canonical_round_trips() {
    for w in [Off, Percent(25), Tokens(123_000)] {
        assert_eq!(parse_window(&w.canonical()), Ok(w));
    }
}

#[test]
fn resolve_precedence_flag_env_settings_legacy_default() {
    assert_eq!(resolve(Some("10%"), Some("25%"), Some("30%"), Some("tokens:9")).0, Percent(10));
    assert_eq!(resolve(None, Some("25%"), Some("30%"), None).0, Percent(25));
    assert_eq!(resolve(None, None, Some("30%"), Some("tokens:9")).0, Percent(30));
    assert_eq!(resolve(None, None, None, Some("tokens:9")).0, Tokens(9));
    assert_eq!(resolve(None, None, None, Some("")).0, Percent(50));
    assert_eq!(resolve(None, None, None, None), (Percent(50), vec![]));
}

#[test]
fn resolve_skips_invalid_layer_with_warning() {
    let (w, warnings) = resolve(Some("abc"), Some("101%"), Some("30%"), None);
    assert_eq!(w, Percent(30));
    assert_eq!(warnings.len(), 2);
    assert!(warnings[1].contains(ENV_VAR));
}

#[test]
fn read_and_persist_settings_value() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing.json");
    let file = dir.path().join("settings.json");
    std::fs::write(&file, r#"{"model":"x","autoCompactWindow":"30%"}"#).unwrap();
    let found = read_settings_value(&[missing.clone(), file.clone()]).unwrap();
    assert_eq!(found, ("30%".to_string(), file.clone()));

    // AC-094-05：寫回後頂層值為 80%，其他鍵保留。
    persist_window(&file, Percent(80)).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(json["autoCompactWindow"], "80%");
    assert_eq!(json["model"], "x");

    // 舊鍵 context.autoCompactWindow 仍可讀（相容舊設定檔）。
    let legacy = dir.path().join("legacy.json");
    std::fs::write(&legacy, r#"{"context":{"autoCompactWindow":"25%"}}"#).unwrap();
    assert_eq!(read_settings_value(&[legacy]).unwrap().0, "25%");

    // 不存在的檔案：建立新檔。
    let nested = dir.path().join("sub").join("settings.json");
    persist_window(&nested, Off).unwrap();
    assert_eq!(read_settings_value(&[nested]).unwrap().0, "0");
}

#[test]
fn persist_refuses_yaml_and_broken_json() {
    let dir = tempfile::tempdir().unwrap();
    assert!(persist_window(&dir.path().join("s.yaml"), Off).is_err());
    let broken = dir.path().join("broken.json");
    std::fs::write(&broken, "{not json").unwrap();
    assert!(persist_window(&broken, Off).is_err());
    assert_eq!(std::fs::read_to_string(&broken).unwrap(), "{not json");
}
