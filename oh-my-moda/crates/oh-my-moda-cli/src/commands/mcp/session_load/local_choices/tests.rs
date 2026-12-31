use super::*;
use serde_json::json;

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn read(cwd: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(settings_local_path(cwd)).unwrap()).unwrap()
}

#[test]
fn clear_removes_only_listed_names_and_keeps_other_keys() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(clear(tmp.path(), &names(&["a"])).unwrap(), 0);
    assert!(!settings_local_path(tmp.path()).exists(), "檔案不存在時不建立");
    let path = settings_local_path(tmp.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let v = json!({"enabledMcpjsonServers": ["a", "keep"], "disabledMcpjsonServers": ["b"], "model": "x"});
    fs::write(&path, v.to_string()).unwrap();
    assert_eq!(clear(tmp.path(), &names(&["a", "b"])).unwrap(), 2);
    let v = read(tmp.path());
    assert_eq!(v["enabledMcpjsonServers"], json!(["keep"]));
    assert_eq!(v["disabledMcpjsonServers"], json!([]));
    assert_eq!(v["model"], "x");
}

#[test]
fn clear_refuses_to_overwrite_non_object() {
    let tmp = tempfile::tempdir().unwrap();
    let path = settings_local_path(tmp.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "[1]").unwrap();
    assert!(clear(tmp.path(), &names(&["a"])).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "[1]");
}

#[cfg(unix)]
#[test]
fn clear_writes_in_place() {
    use std::os::unix::fs::MetadataExt;
    let tmp = tempfile::tempdir().unwrap();
    let path = settings_local_path(tmp.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, json!({"enabledMcpjsonServers": ["a"]}).to_string()).unwrap();
    let inode = fs::metadata(&path).unwrap().ino();
    assert_eq!(clear(tmp.path(), &names(&["a"])).unwrap(), 1);
    assert_eq!(fs::metadata(&path).unwrap().ino(), inode);
    assert_eq!(read(tmp.path())["enabledMcpjsonServers"], json!([]));
}

#[cfg(unix)]
#[test]
fn clear_refuses_links() {
    use std::os::unix::fs::symlink;
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("settings.local.json");
    let content = json!({"enabledMcpjsonServers": ["a"]}).to_string();
    fs::write(&target, &content).unwrap();
    for link_the_directory in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let path = settings_local_path(tmp.path());
        if link_the_directory {
            symlink(outside.path(), path.parent().unwrap()).unwrap();
        } else {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            symlink(&target, &path).unwrap();
        }
        assert!(clear(tmp.path(), &names(&["a"])).is_err());
        assert_eq!(fs::read_to_string(&target).unwrap(), content);
    }
}
