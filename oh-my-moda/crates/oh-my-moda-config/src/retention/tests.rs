//! REQ-176：`cleanupPeriodDays` 解析與驗證（AC-176-03／04／10）。
use super::*;
use serde_json::json;
use std::path::PathBuf;

fn src(dir: &tempfile::TempDir, name: &str, body: &str) -> SettingsSource {
    let path: PathBuf = dir.path().join(name);
    std::fs::write(&path, body).unwrap();
    SettingsSource { layer: "user".into(), path }
}

#[test]
fn parse_value_accepts_positive_integers() {
    assert_eq!(parse_value(&json!(1)), Ok(1));
    assert_eq!(parse_value(&json!(3650)), Ok(3650));
}

#[test]
fn parse_value_rejects_zero_with_key_and_value() {
    // AC-176-03
    let e = parse_value(&json!(0)).unwrap_err();
    assert!(e.contains("cleanupPeriodDays"), "{e}");
    assert!(e.contains('0'), "{e}");
}

#[test]
fn parse_value_rejects_non_integers() {
    // AC-176-04：字串；浮點、布林、負數同樣失敗
    for v in [json!("30"), json!(30.5), json!(true), json!(-1), json!(null)] {
        let e = parse_value(&v).unwrap_err();
        assert!(e.contains("cleanupPeriodDays"), "{e}");
        assert!(e.contains(&v.to_string()), "{e}");
    }
}

#[test]
fn resolve_defaults_to_30_when_unset() {
    // AC-176-10
    let d = tempfile::tempdir().unwrap();
    let s = src(&d, "settings.json", r#"{"model":"x"}"#);
    assert_eq!(resolve(&[s]), Ok(Retention::Days(30)));
    assert_eq!(resolve(&[]), Ok(Retention::Days(DEFAULT_CLEANUP_PERIOD_DAYS)));
}

#[test]
fn resolve_first_layer_wins_and_yaml_supported() {
    let d = tempfile::tempdir().unwrap();
    let managed = src(&d, "managed.json", r#"{"cleanupPeriodDays": 7}"#);
    let user = src(&d, "settings.yaml", "cleanupPeriodDays: 90\n");
    assert_eq!(resolve(&[managed, user.clone()]), Ok(Retention::Days(7)));
    assert_eq!(resolve(&[user]), Ok(Retention::Days(90)));
}

#[test]
fn resolve_fails_closed_on_any_invalid_layer() {
    let d = tempfile::tempdir().unwrap();
    let ok = src(&d, "a.json", r#"{"cleanupPeriodDays": 7}"#);
    let bad = src(&d, "b.json", r#"{"cleanupPeriodDays": 0}"#);
    let e = resolve(&[ok, bad]).unwrap_err();
    assert!(e.contains("cleanupPeriodDays") && e.contains("b.json"), "{e}");
}

#[test]
fn resolve_unreadable_higher_layer_is_undetermined() {
    let d = tempfile::tempdir().unwrap();
    let gone = SettingsSource { layer: "managed".into(), path: d.path().join("missing.json") };
    let user = src(&d, "u.json", r#"{"cleanupPeriodDays": 7}"#);
    assert_eq!(resolve(&[gone.clone(), user.clone()]), Ok(Retention::Undetermined));
    // 已在較高層取得值時，較低層不可讀不影響結果
    assert_eq!(resolve(&[user, gone]), Ok(Retention::Days(7)));
}
