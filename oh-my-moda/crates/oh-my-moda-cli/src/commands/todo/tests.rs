use super::*;
use tempfile::TempDir;
use uuid::Uuid;

fn temp_store() -> (TempDir, SessionStore) {
    let dir = TempDir::new().expect("建立臨時目錄");
    // 不設全域 OMMD_SESSIONS_DIR：所有存取皆傳入明確的 store，避免污染平行執行的其他測試。
    let id = Uuid::new_v4();
    // 預先建立一張空會話記錄，避免 save_todos_for_session 因無記錄失敗。
    store_record(&dir, &id, "[]");
    let store_dir = dir.path().to_path_buf();
    (dir, SessionStore::new(store_dir))
}

fn store_record(dir: &TempDir, id: &Uuid, todos_json: &str) {
    // 會話記錄需包含 SessionRecord 所有必填欄位，否則 serde 反序列化失敗。
    let record = format!(
        "{{ \"id\": \"{id}\", \"created_unix\": 0, \"last_used_unix\": 0, \"runs\": 0, \"todos\": {todos_json} }}"
    );
    std::fs::write(dir.path().join(format!("{id}.json")), &record)
        .expect("寫入測試用會話記錄");
}

#[test]
fn list_empty() {
    let (_dir, store) = temp_store();
    let id = Uuid::new_v4();
    store_record(&_dir, &id, "[]");
    // 只是印出，不驗證 stdout；確認不 panic / 回傳 Ok。
    assert!(run_with_store(&store, TodoCommand::List { session_id: id.to_string() }).is_ok());
}

#[test]
fn create_then_mark_complete_then_remove() {
    let (_dir, store) = temp_store();
    let id = Uuid::new_v4();
    store_record(&_dir, &id, "[]");

    run_with_store(
        &store,
        TodoCommand::Create {
            session_id: id.to_string(),
            content: "建立一個檔案".to_string(),
        },
    )
    .unwrap();
    run_with_store(
        &store,
        TodoCommand::MarkComplete {
            session_id: id.to_string(),
            id: "1".to_string(),
        },
    )
    .unwrap();
    run_with_store(
        &store,
        TodoCommand::Remove {
            session_id: id.to_string(),
            id: "1".to_string(),
        },
    )
    .unwrap();

    // 再讀回應為空（save_todos_for_session 會把空清單寫成 None，load 回傳空）。
    let list = load_todos_for_session(&store, &id).expect("讀取");
    assert!(list.is_empty());
}

#[test]
fn unknown_session_id_errors() {
    let (_dir, store) = temp_store();
    let err = run_with_store(
        &store,
        TodoCommand::List {
            session_id: "not-a-uuid".to_string(),
        },
    )
    .unwrap_err();
    assert!(err.contains("無效的 --session-id"));
}

#[test]
fn mark_complete_unknown_id_errors() {
    let (_dir, store) = temp_store();
    let id = Uuid::new_v4();
    store_record(&_dir, &id, "[]");
    let err = run_with_store(
        &store,
        TodoCommand::MarkComplete {
            session_id: id.to_string(),
            id: "9".to_string(),
        },
    )
    .unwrap_err();
    assert!(err.contains("找不到 id 為 9 的待辦事項"));
}
