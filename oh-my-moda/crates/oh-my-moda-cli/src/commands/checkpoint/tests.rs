//! Unit tests for `ommd checkpoint` (REQ-074 / FR-074-01～08).

use super::*;
use std::collections::BTreeMap;
use tempfile::TempDir;

fn make_files(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[test]
fn create_and_list_checkpoints() {
    let mut store = CheckpointStore::new();
    let id1 = store.create("prompt one".to_string(), make_files(&[("a.txt", "v1")]));
    let id2 = store.create("prompt two".to_string(), make_files(&[("b.txt", "v2")]));
    assert_ne!(id1, id2);

    let list = store.list();
    assert_eq!(list.len(), 2);
    // 最新在前
    assert_eq!(list[0].id, id2);
    assert_eq!(list[1].id, id1);

    let cp = store.get(&id1).unwrap();
    assert_eq!(cp.prompt, "prompt one");
    assert_eq!(cp.files.get("a.txt").unwrap(), "v1");
}

#[test]
fn max_checkpoints_evicts_oldest() {
    let mut store = CheckpointStore::new();
    // checkpoint 0：a.txt 第一次出現（首份快照，不可回收）
    store.create("prompt 0".to_string(), make_files(&[("a.txt", "v0")]));
    // checkpoints 1-98：a.txt 再次修改（非首份，可回收）
    for i in 1..99 {
        store.create(format!("prompt {i}"), make_files(&[("a.txt", &format!("v{i}"))]));
    }
    // checkpoint 99：b.txt 第一次出現（首份快照，不可回收）
    store.create("prompt 99".to_string(), make_files(&[("b.txt", "w0")]));
    assert_eq!(store.len(), 100);

    // 第 101 個：最舊可回收的是 checkpoint 1（a.txt 已在 checkpoint 0 出現過）
    store.create("prompt 100".to_string(), make_files(&[("c.txt", "x")]));
    assert_eq!(store.len(), 100);

    let prompts: Vec<String> = store.list().iter().map(|c| c.prompt.clone()).collect();
    // checkpoint 0 (prompt 0) 應保留（a.txt 首份）
    assert!(prompts.iter().any(|p| p == "prompt 0"));
    // checkpoint 1 (prompt 1) 應被回收（最舊非首份）
    assert!(!prompts.iter().any(|p| p == "prompt 1"));
    // 新檢查點應存在
    assert!(prompts.iter().any(|p| p == "prompt 100"));
}

#[test]
fn first_snapshot_preserved_on_eviction() {
    let mut store = CheckpointStore::new();
    // checkpoint 0：a.txt 第一次出現（首份快照，不可回收）
    store.create("p0".to_string(), make_files(&[("a.txt", "v0")]));
    // checkpoint 1：a.txt 再次修改（非首份，可回收）
    store.create("p1".to_string(), make_files(&[("a.txt", "v1")]));
    // checkpoint 2：b.txt 第一次出現（首份快照，不可回收）
    store.create("p2".to_string(), make_files(&[("b.txt", "w0")]));
    // 填滿到 100 個（除了現有 3 個外再加 97 個，每個含唯一檔案）
    for i in 3..100 {
        store.create(format!("p{i}"), make_files(&[(&format!("uniq{i}.txt"), &format!("x{i}"))]));
    }
    assert_eq!(store.len(), 100);

    // 加入第 101 個：checkpoint 0 (p0) 是 a.txt 首份，應保留；
    // checkpoint 1 (p1) 非任何檔案首份，應被回收
    store.create("p100".to_string(), make_files(&[("z.txt", "z")]));
    assert_eq!(store.len(), 100);

    let prompts: Vec<String> = store.list().iter().map(|c| c.prompt.clone()).collect();
    assert!(prompts.iter().any(|p| p == "p0"));
    assert!(!prompts.iter().any(|p| p == "p1"));
}

#[test]
fn restore_files_writes_regular_file() {
    let tmp = TempDir::new().unwrap();
    let file_path = tmp.path().join("a.txt");
    std::fs::write(&file_path, "old content").unwrap();

    let mut files = BTreeMap::new();
    files.insert(file_path.to_str().unwrap().to_string(), "new content".to_string());
    let checkpoint = Checkpoint {
        id: "test".to_string(),
        prompt: "test prompt".to_string(),
        files,
    };

    let (restored, skipped) = restore_files(&checkpoint).unwrap();
    assert_eq!(restored, 1);
    assert_eq!(skipped, 0);

    let content = std::fs::read_to_string(&file_path).unwrap();
    assert_eq!(content, "new content");
}

#[test]
fn restore_files_skips_symlink() {
    let tmp = TempDir::new().unwrap();
    let target = tmp.path().join("target.txt");
    std::fs::write(&target, "target content").unwrap();
    let link_path = tmp.path().join("link.txt");

    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &link_path).unwrap();
    #[cfg(not(unix))]
    {
        // 非 Unix 無法建立 symlink，用複本（不會被視為 symlink，故不跳過）
        std::fs::copy(&target, &link_path).unwrap();
    }

    let mut files = BTreeMap::new();
    files.insert(link_path.to_str().unwrap().to_string(), "should not write".to_string());
    let checkpoint = Checkpoint {
        id: "test".to_string(),
        prompt: "test prompt".to_string(),
        files,
    };

    let (restored, skipped) = restore_files(&checkpoint).unwrap();

    #[cfg(unix)]
    {
        assert_eq!(restored, 0);
        assert_eq!(skipped, 1);
        // symlink 目標內容不應被改寫
        let content = std::fs::read_to_string(&target).unwrap();
        assert_eq!(content, "target content");
    }
    #[cfg(not(unix))]
    {
        assert_eq!(restored, 1);
        assert_eq!(skipped, 0);
    }
}

#[test]
fn restore_files_skips_hard_link() {
    #[cfg(unix)]
    {
        let tmp = TempDir::new().unwrap();
        let orig = tmp.path().join("orig.txt");
        std::fs::write(&orig, "original").unwrap();
        let link_path = tmp.path().join("hard.txt");
        std::fs::hard_link(&orig, &link_path).unwrap();

        let mut files = BTreeMap::new();
        files.insert(link_path.to_str().unwrap().to_string(), "should not write".to_string());
        let checkpoint = Checkpoint {
            id: "test".to_string(),
            prompt: "test prompt".to_string(),
            files,
        };

        let (restored, skipped) = restore_files(&checkpoint).unwrap();
        assert_eq!(restored, 0);
        assert_eq!(skipped, 1);

        // 原始檔案內容不應被改寫
        let content = std::fs::read_to_string(&orig).unwrap();
        assert_eq!(content, "original");
    }
    #[cfg(not(unix))]
    {
        // 非 Unix 跳過硬連結測試
    }
}

#[test]
fn restore_files_creates_nonexistent_path() {
    let tmp = TempDir::new().unwrap();
    let file_path = tmp.path().join("subdir").join("new.txt");

    let mut files = BTreeMap::new();
    files.insert(file_path.to_str().unwrap().to_string(), "brand new".to_string());
    let checkpoint = Checkpoint {
        id: "test".to_string(),
        prompt: "test prompt".to_string(),
        files,
    };

    let (restored, skipped) = restore_files(&checkpoint).unwrap();
    assert_eq!(restored, 1);
    assert_eq!(skipped, 0);

    let content = std::fs::read_to_string(&file_path).unwrap();
    assert_eq!(content, "brand new");
}

#[test]
fn restore_files_error_on_unwritable_path() {
    #[cfg(unix)]
    {
        // /proc 是只讀檔案系統，寫入會失敗（錯誤必須回傳，不靜默部分成功，NFR-074-03）
        let mut files = BTreeMap::new();
        files.insert("/proc/ommd_rewind_test/file.txt".to_string(), "content".to_string());
        let checkpoint = Checkpoint {
            id: "test".to_string(),
            prompt: "test prompt".to_string(),
            files,
        };
        let result = restore_files(&checkpoint);
        assert!(result.is_err(), "寫入 /proc 應該失敗");
    }
    #[cfg(not(unix))]
    {
        let mut files = BTreeMap::new();
        files.insert("C:\\ommd_rewind_test\\file.txt".to_string(), "content".to_string());
        let checkpoint = Checkpoint {
            id: "test".to_string(),
            prompt: "test prompt".to_string(),
            files,
        };
        let result = restore_files(&checkpoint);
        assert!(result.is_err());
    }
}
