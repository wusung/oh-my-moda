use super::*;

fn server(t: &str) -> McpServerConfig {
    McpServerConfig { transport: t.to_string(), command: Some("node".into()), approved: true, ..Default::default() }
}

/// 寫入保留其他鍵、權限 0600、欄位為 `type`；讀回同一份。
#[test]
fn save_preserves_other_keys_and_roundtrips() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join(".ommd.json");
    fs::write(&path, r#"{"theme":"dark","projects":{"/other":{"x":1}}}"#).unwrap();
    let cwd = Path::new("/work/proj");
    let servers = BTreeMap::from([("s".to_string(), server("stdio"))]);
    save_to(&path, cwd, &servers).unwrap();
    let v: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(v["theme"], "dark");
    assert_eq!(v["projects"]["/other"]["x"], 1);
    assert_eq!(v["projects"]["/work/proj"]["mcpServers"]["s"]["type"], "stdio");
    assert!(v["projects"]["/work/proj"]["mcpServers"]["s"].get("transport").is_none());
    assert_eq!(load_from(&path, cwd).unwrap(), servers);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    }
}

/// 既有 `projects` 不是物件時拒絕覆寫使用者資料。
#[test]
fn save_refuses_non_object_projects() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join(".ommd.json");
    fs::write(&path, r#"{"projects":[1]}"#).unwrap();
    assert!(save_to(&path, Path::new("/p"), &BTreeMap::new()).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), r#"{"projects":[1]}"#);
}
