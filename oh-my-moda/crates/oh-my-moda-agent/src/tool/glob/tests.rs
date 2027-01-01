use super::*;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::time::{Duration, SystemTime};
use tempfile::tempdir;

fn glob_tool() -> GlobTool {
    GlobTool::new()
}

fn files_of(out: &Value) -> Vec<String> {
    out["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

#[test]
fn file_use_declares_path_when_path_param_present() {
    let g = glob_tool();
    // 沒有 path → 以 pattern 的固定目錄為路徑規則主參數。
    assert!(matches!(
        g.file_use(&json!({"pattern": "src/*.rs"})),
        FileUse::Glob { .. }
    ));
    // 有 path → 權限判定與搜尋根目錄皆以 path 為主（D-392）。
    assert!(matches!(
        g.file_use(&json!({"pattern": "*.rs", "path": "src"})),
        FileUse::Path { kind: AccessKind::Search, key: "path" }
    ));
    // pattern 缺失 → None，交給工具本身回報參數錯誤。
    assert_eq!(g.file_use(&json!({"path": "src"})), FileUse::None);
}

#[test]
fn input_schema_has_pattern_and_path() {
    let g = glob_tool();
    let schema = g.input_schema();
    assert!(schema["properties"]["pattern"].is_object());
    assert!(schema["properties"]["path"].is_object());
    assert_eq!(schema["required"], json!(["pattern"]));
    assert_eq!(schema["additionalProperties"], json!(false));
}

#[tokio::test]
async fn invoke_filtered_rejects_sort_and_limit() {
    let g = glob_tool();
    for key in ["sort", "limit"] {
        let mut args = json!({"pattern": "*.txt"});
        args[key] = json!(5);
        let err = g
            .invoke_filtered(args, &HiddenPaths::default())
            .await
            .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("unexpected parameter"), "{msg}");
        assert!(msg.contains(key), "{msg}");
    }
}

#[tokio::test]
async fn invoke_filtered_lists_files_not_directories() {
    let g = glob_tool();
    let dir = tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    fs::write(root.join("a.txt"), "a").unwrap();
    fs::write(root.join("b.log"), "b").unwrap();
    fs::create_dir(root.join("d.txt")).unwrap(); // 名稱符合 *.txt 的目錄不得列出
    let pattern = root.join("**/*.txt").to_string_lossy().to_string();
    let out = g
        .invoke_filtered(json!({"pattern": pattern}), &HiddenPaths::default())
        .await
        .unwrap();
    let names = files_of(&out);
    assert!(names.iter().any(|n| n.ends_with("a.txt")), "{names:?}");
    assert!(!names.iter().any(|n| n.ends_with("b.log")), "{names:?}");
    assert!(
        !names
            .iter()
            .any(|n| std::path::Path::new(n).file_name().and_then(|n| n.to_str()) == Some("d.txt")),
        "目錄不得列出：{names:?}"
    );
}

#[tokio::test]
async fn invoke_filtered_path_limits_search_root() {
    let g = glob_tool();
    let dir = tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    fs::write(root.join("a.txt"), "a").unwrap();
    fs::create_dir_all(root.join("sub")).unwrap();
    fs::write(root.join("sub/b.txt"), "b").unwrap();
    fs::write(root.join("outside.txt"), "o").unwrap();
    let out = g
        .invoke_filtered(
            json!({"pattern": "*.txt", "path": root.join("sub").to_string_lossy()}),
            &HiddenPaths::default(),
        )
        .await
        .unwrap();
    let names = files_of(&out);
    assert_eq!(names.len(), 1, "{names:?}");
    assert!(names[0].ends_with("sub/b.txt"), "{names:?}");
}

#[tokio::test]
async fn invoke_filtered_sorts_by_mtime_oldest_first() {
    let g = glob_tool();
    let dir = tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let old = root.join("old.txt");
    let new = root.join("new.txt");
    fs::write(&old, "old").unwrap();
    fs::write(&new, "new").unwrap();
    let past = SystemTime::now() - Duration::from_secs(86400);
    File::open(&old).unwrap().set_modified(past).unwrap();
    let out = g
        .invoke_filtered(
            json!({"pattern": "*.txt", "path": root.to_string_lossy()}),
            &HiddenPaths::default(),
        )
        .await
        .unwrap();
    let names = files_of(&out);
    assert_eq!(names.len(), 2, "{names:?}");
    assert_eq!(
        std::path::Path::new(&names[0])
            .file_name()
            .and_then(|n| n.to_str()),
        Some("old.txt"),
        "{names:?}"
    );
    assert_eq!(
        std::path::Path::new(&names[1])
            .file_name()
            .and_then(|n| n.to_str()),
        Some("new.txt"),
        "{names:?}"
    );
}

#[tokio::test]
async fn invoke_filtered_limit_100_with_hint() {
    let g = glob_tool();
    let dir = tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let mut base = SystemTime::now();
    for i in 0..101usize {
        let p = root.join(format!("f{i:03}.txt"));
        fs::write(&p, "x").unwrap();
        File::open(&p).unwrap().set_modified(base).unwrap();
        base = base.checked_add(Duration::from_secs(1)).unwrap();
    }
    let out = g
        .invoke_filtered(
            json!({"pattern": "*.txt", "path": root.to_string_lossy()}),
            &HiddenPaths::default(),
        )
        .await
        .unwrap();
    let names = files_of(&out);
    assert_eq!(names.len(), 100, "{:?}", names.len());
    let notes = out["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1);
    assert!(
        notes[0].as_str().unwrap().contains("Showing 100 of 101"),
        "{notes:?}"
    );
    // 最舊的 100 筆（f000..f099）應被保留，最新的 f100 被捨棄。
    assert!(names.iter().any(|n| n.ends_with("f000.txt")), "{names:?}");
    assert!(!names.iter().any(|n| n.ends_with("f100.txt")), "{names:?}");
}
