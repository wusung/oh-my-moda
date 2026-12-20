use super::*;
use serde_json::json;

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn read(cwd: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(settings_local_path(cwd)).unwrap()).unwrap()
}

#[test]
fn record_creates_file_with_both_lists() {
    let tmp = tempfile::tempdir().unwrap();
    record(tmp.path(), &names(&["a"]), &names(&["b"])).unwrap();
    let v = read(tmp.path());
    assert_eq!(v, json!({"enabledMcpjsonServers": ["a"], "disabledMcpjsonServers": ["b"]}));
}

#[test]
fn record_keeps_other_keys_dedups_and_moves_between_lists() {
    let tmp = tempfile::tempdir().unwrap();
    let path = settings_local_path(tmp.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, json!({"permissions": {"allow": ["Bash(ls)"]}, "enabledMcpjsonServers": ["a"],
                            "disabledMcpjsonServers": ["c"]}).to_string()).unwrap();
    record(tmp.path(), &names(&["a", "c"]), &[]).unwrap();
    let v = read(tmp.path());
    assert_eq!(v["permissions"], json!({"allow": ["Bash(ls)"]}));
    assert_eq!(v["enabledMcpjsonServers"], json!(["a", "c"]));
    assert_eq!(v["disabledMcpjsonServers"], json!([]));
    assert!(fs::read_dir(path.parent().unwrap()).unwrap().count() == 1, "不得殘留暫存檔");
}

#[test]
fn record_refuses_to_overwrite_non_object() {
    let tmp = tempfile::tempdir().unwrap();
    let path = settings_local_path(tmp.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "[1]").unwrap();
    assert!(record(tmp.path(), &names(&["a"]), &[]).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "[1]");
}

#[test]
fn clear_removes_only_listed_names_and_keeps_other_keys() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(clear(tmp.path(), &names(&["a"])).unwrap(), 0);
    assert!(!settings_local_path(tmp.path()).exists(), "檔案不存在時不建立");
    record(tmp.path(), &names(&["a", "keep"]), &names(&["b"])).unwrap();
    let path = settings_local_path(tmp.path());
    let mut v = read(tmp.path());
    v["model"] = json!("x");
    fs::write(&path, v.to_string()).unwrap();
    assert_eq!(clear(tmp.path(), &names(&["a", "b"])).unwrap(), 2);
    let v = read(tmp.path());
    assert_eq!(v["enabledMcpjsonServers"], json!(["keep"]));
    assert_eq!(v["disabledMcpjsonServers"], json!([]));
    assert_eq!(v["model"], "x");
}
