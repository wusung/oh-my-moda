use super::*;
use serde_json::json;
use std::fs;

const CWD: &str = "/work/proj";

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn read(state: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(state).unwrap()).unwrap()
}

#[test]
fn record_creates_file_with_both_lists() {
    let tmp = tempfile::tempdir().unwrap();
    let state = tmp.path().join(".ommd.json");
    record(&state, Path::new(CWD), &names(&["a"]), &names(&["b"])).unwrap();
    let project = json!({"enabledMcpjsonServers": ["a"], "disabledMcpjsonServers": ["b"]});
    assert_eq!(read(&state), json!({"projects": {CWD: project}}));
}

#[test]
fn record_keeps_other_keys_dedups_and_moves_between_lists() {
    let tmp = tempfile::tempdir().unwrap();
    let state = tmp.path().join(".ommd.json");
    let project = json!({"mcpServers": {"loc": {"command": "x"}}, "enabledMcpjsonServers": ["a"], "disabledMcpjsonServers": ["c"]});
    let mut expected = json!({"keep": 1, "projects": {"/other": {"enabledMcpjsonServers": ["z"]}, CWD: project}});
    fs::write(&state, expected.to_string()).unwrap();
    record(&state, Path::new(CWD), &names(&["a", "c"]), &[]).unwrap();
    expected["projects"][CWD]["enabledMcpjsonServers"] = json!(["a", "c"]);
    expected["projects"][CWD]["disabledMcpjsonServers"] = json!([]);
    assert_eq!(read(&state), expected);
    assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1, "不得殘留暫存檔");
}

#[test]
fn record_refuses_to_overwrite_non_object() {
    let tmp = tempfile::tempdir().unwrap();
    let state = tmp.path().join(".ommd.json");
    for content in ["[1]", r#"{"projects":[1]}"#] {
        fs::write(&state, content).unwrap();
        assert!(record(&state, Path::new(CWD), &names(&["a"]), &[]).is_err());
        assert_eq!(fs::read_to_string(&state).unwrap(), content);
    }
}

#[test]
fn clear_removes_only_listed_names_of_this_project() {
    let tmp = tempfile::tempdir().unwrap();
    let state = tmp.path().join(".ommd.json");
    clear(&state, Path::new(CWD), &names(&["a"])).unwrap();
    assert!(!state.exists(), "沒有紀錄時不建立檔案");
    let other = json!({"enabledMcpjsonServers": ["a"]});
    let project = json!({"enabledMcpjsonServers": ["a", "keep"], "disabledMcpjsonServers": ["b"]});
    fs::write(&state, json!({"projects": {"/other": other, CWD: project}}).to_string()).unwrap();
    clear(&state, Path::new(CWD), &names(&["a", "b"])).unwrap();
    let project = json!({"enabledMcpjsonServers": ["keep"], "disabledMcpjsonServers": []});
    assert_eq!(read(&state), json!({"projects": {"/other": other, CWD: project}}));
}
