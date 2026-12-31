use super::*;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};
use tempfile::TempDir;

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn base_record(id: &Uuid, runs: u64, last_used_unix: u64) -> SessionRecord {
    SessionRecord {
        id: id.to_string(),
        created_unix: 1000,
        last_used_unix: last_used_unix,
        runs: runs,
        pr: None,
        name: None,
        cwd: None,
        task: None,
        agent: None,
        agent_prompt: None,
        agent_model: None,
        agent_provider: None,
        todos: None,
    }
}

/// D-046 回歸：`read_existing` 是唯讀載入，不改 `runs`、`last_used_unix`、不寫檔。
/// 被拒絕的會話（task 不符）在先唯讀載入、檢查 task 失敗後，session 檔內容必須不變。
#[test]
fn read_existing_does_not_mutate_record() {
    let dir = TempDir::new().unwrap();
    let store = SessionStore::new(dir.path().to_path_buf());
    let id = Uuid::new_v4();
    let record = base_record(&id, 5, 1000);
    let path = store.record_path(&id);
    fs::write(&path, serde_json::to_string_pretty(&record).unwrap())
        .unwrap();

    let loaded = store.read_existing(&id).unwrap().unwrap();
    assert_eq!(loaded.runs, 5);
    assert_eq!(loaded.last_used_unix, 1000);

    // 檔案內容完全不變（沒有寫回）。
    let after = fs::read_to_string(&path).unwrap();
    assert_eq!(after, serde_json::to_string_pretty(&record).unwrap());
}

/// `load_existing` 會標記會話為使用過（runs +1、last_used_unix 更新），
/// 這是 task 通過後才執行的路徑。
#[test]
fn load_existing_marks_used() {
    let dir = TempDir::new().unwrap();
    let store = SessionStore::new(dir.path().to_path_buf());
    let id = Uuid::new_v4();
    let record = base_record(&id, 5, 1000);
    let path = store.record_path(&id);
    fs::write(&path, serde_json::to_string_pretty(&record).unwrap())
        .unwrap();

    let before = now();
    let marked = store.load_existing(&id).unwrap().unwrap();
    assert_eq!(marked.runs, 6);
    assert_ne!(marked.last_used_unix, 1000);
    assert!(before <= marked.last_used_unix && marked.last_used_unix <= now());
}
