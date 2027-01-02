use super::*;
use crate::tool::test_cwd::lock;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::sync::Arc;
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

/// D-394：不含 `/` 的 glob 模式（`*.txt`）應在任何深度比對檔名，
/// 等同 `**/*.txt`，對標 Claude Code（REQ-250 FR-250-05-05）。
#[tokio::test]
async fn glob_star_txt_matches_any_depth() {
    let _guard = lock();
    let dir = tempdir().unwrap();
    let prev = std::env::current_dir().expect("讀取目前目錄");
    let _ = std::env::set_current_dir(dir.path());

    fs::write(dir.path().join("a.txt"), "a\n").unwrap();
    fs::write(dir.path().join(".hidden.txt"), "h\n").unwrap();
    fs::create_dir_all(dir.path().join("sub/deep")).unwrap();
    fs::write(dir.path().join("sub/b.txt"), "b\n").unwrap();
    fs::write(dir.path().join("sub/deep/c.txt"), "c\n").unwrap();
    fs::write(dir.path().join("e.md"), "e\n").unwrap();

    let tool = glob_tool();
    let result = tool
        .invoke(json!({ "pattern": "*.txt" }))
        .await
        .expect("glob 執行不應失敗");
    let files = files_of(&result);

    // *.txt 等同 **/*.txt：頂層與子目錄的符合檔都列出
    assert!(files.iter().any(|f| f == "a.txt"), "{files:?}");
    assert!(files.iter().any(|f| f == ".hidden.txt"), "{files:?}");
    assert!(files.iter().any(|f| f == "sub/b.txt"), "{files:?}");
    assert!(files.iter().any(|f| f == "sub/deep/c.txt"), "{files:?}");
    // 副檔名不符的不列出
    assert!(!files.iter().any(|f| f == "e.md"), "{files:?}");

    let _ = std::env::set_current_dir(&prev);
}

/// 含目錄部分的樣式只比該層（不受 D-394 變遞迴影響）。
#[tokio::test]
async fn glob_sub_star_txt_only_one_layer() {
    let _guard = lock();
    let dir = tempdir().unwrap();
    let prev = std::env::current_dir().expect("讀取目前目錄");
    let _ = std::env::set_current_dir(dir.path());

    fs::write(dir.path().join("a.txt"), "a\n").unwrap();
    fs::create_dir_all(dir.path().join("sub/deep")).unwrap();
    fs::write(dir.path().join("sub/b.txt"), "b\n").unwrap();
    fs::write(dir.path().join("sub/deep/c.txt"), "c\n").unwrap();

    let tool = glob_tool();
    let result = tool
        .invoke(json!({ "pattern": "sub/*.txt" }))
        .await
        .expect("glob 執行不應失敗");
    let files = files_of(&result);

    assert!(files.iter().any(|f| f == "sub/b.txt"), "{files:?}");
    assert!(!files.iter().any(|f| f == "sub/deep/c.txt"), "{files:?}");

    let _ = std::env::set_current_dir(&prev);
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
            .invoke_filtered(args, &Arc::new(HiddenPaths::default()))
            .await
            .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("unexpected parameter"), "{msg}");
        assert!(msg.contains(key), "{msg}");
    }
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
            &Arc::new(HiddenPaths::default()),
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
            &Arc::new(HiddenPaths::default()),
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
            &Arc::new(HiddenPaths::default()),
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
