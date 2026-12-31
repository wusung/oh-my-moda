use super::*;
use std::path::Path;

fn write_json(dir: &Path, name: &str, body: &str) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, body).unwrap();
    p
}

#[test]
fn decide_safe_mode_off() {
    assert!(!decide(Some("1"), true, Some(true)));
    assert!(!decide(Some("true"), true, Some(true)));
    assert!(!decide(None, true, Some(true)));
}

#[test]
fn decide_env_disabled_values() {
    for v in ["1", "true", "TRUE", "Yes", "ON"] {
        assert!(!decide(Some(v), false, Some(true)), "{v} 應關閉");
    }
    for v in ["0", "false", "no", "off", "other"] {
        assert!(decide(Some(v), false, Some(true)), "{v} 不應關閉");
    }
    assert!(decide(None, false, Some(true)));
    assert!(decide(None, false, None)); // 未設＝開啟
}

#[test]
fn decide_setting_false_off() {
    assert!(!decide(None, false, Some(false)));
}

#[test]
fn read_value_first_bool_wins() {
    let dir = tempfile::tempdir().unwrap();
    let bad = write_json(dir.path(), "a.json", r#"{"autoMemoryEnabled":"yes"}"#);
    let on = write_json(dir.path(), "b.json", r#"{"autoMemoryEnabled":true}"#);
    let off = write_json(dir.path(), "c.json", r#"{"autoMemoryEnabled":false}"#);
    assert_eq!(read_value(&[bad.clone(), on.clone(), off.clone()]), Some(true));
    assert_eq!(read_value(&[off, on]), Some(false));
    assert_eq!(read_value(&[bad, dir.path().join("missing.json")]), None);
}

#[test]
fn read_value_non_bool_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let num = write_json(dir.path(), "a.json", r#"{"autoMemoryEnabled":42}"#);
    let on = write_json(dir.path(), "b.json", r#"{"autoMemoryEnabled":true}"#);
    assert_eq!(read_value(&[num, on]), Some(true));
}

#[test]
fn managed_wins_over_user_layer() {
    let dir = tempfile::tempdir().unwrap();
    let managed = write_json(dir.path(), "managed.json", r#"{"autoMemoryEnabled":false}"#);
    let user = write_json(dir.path(), "user.json", r#"{"autoMemoryEnabled":true}"#);
    assert_eq!(read_value(&[managed, user]), Some(false));
}
