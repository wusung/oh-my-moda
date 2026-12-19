use super::*;
use std::fs;
use tempfile::TempDir;

fn temp_store() -> (TempDir, SessionStore) {
    let dir = TempDir::new().expect("建立臨時目錄");
    // 不設全域 OMMD_SESSIONS_DIR：所有存取皆傳入明確的 store，避免污染平行執行的其他測試。
    let store_dir = dir.path().to_path_buf();
    (dir, SessionStore::new(store_dir))
}

fn write_record(store: &SessionStore, id: &Uuid, todos_json: &str) {
    // 會話記錄需包含 SessionRecord 所有必填欄位，否則 serde 反序列化失敗。
    let record = format!(
        "{{ \"id\": \"{id}\", \"created_unix\": 0, \"last_used_unix\": 0, \"runs\": 0, \"todos\": {todos_json} }}"
    );
    fs::write(store.record_path(id), &record).expect("寫入測試用會話記錄");
}

#[test]
fn todo_list_add_assigns_ids_in_order() {
    let mut list = TodoList::new();
    let first = list.add("第一項".to_string());
    let second = list.add("第二項".to_string());
    assert_eq!(first, "1");
    assert_eq!(second, "2");
    assert_eq!(list.items().len(), 2);
    assert_eq!(list.items()[0].content, "第一項");
    assert_eq!(list.items()[0].status, TodoStatus::Pending);
    assert!(list.items()[0].completed_at.is_none());
}

#[test]
fn todo_list_set_status_marks_completed_at() {
    let mut list = TodoList::new();
    let id = list.add("做某事".to_string());
    assert!(list.set_status(&id, TodoStatus::Completed));
    let item = list.items().iter().find(|i| i.id == id).expect("項目存在");
    assert_eq!(item.status, TodoStatus::Completed);
    assert!(item.completed_at.is_some());
    // 再設回非 Completed，完成時間應清除。
    assert!(list.set_status(&id, TodoStatus::InProgress));
    let item = list.items().iter().find(|i| i.id == id).expect("項目存在");
    assert_eq!(item.status, TodoStatus::InProgress);
    assert!(item.completed_at.is_none());
    // 不存在的 id 回傳 false。
    assert!(!list.set_status("999", TodoStatus::Completed));
}

#[test]
fn todo_list_remove() {
    let mut list = TodoList::new();
    let id = list.add("待刪除".to_string());
    assert!(list.remove(&id));
    assert!(list.is_empty());
    assert!(!list.remove(&id));
}

#[test]
fn todo_list_rebase_next_id_after_load() {
    let mut list = TodoList::new();
    list.add("舊項".to_string());
    list.add("舊項二".to_string());
    let mut rebased = TodoList { items: list.items.clone(), ..Default::default() };
    rebased.rebase_next_id();
    let next = rebased.add("新項".to_string());
    assert_eq!(next, "3");
}

#[test]
fn load_and_save_todos_for_session_round_trip() {
    let (_dir, store) = temp_store();
    let id = Uuid::new_v4();
    // 不存在的會話回傳空清單。
    let empty = load_todos_for_session(&store, &id).expect("讀取空會話");
    assert!(empty.is_empty());

    // 寫入再讀回。
    let mut list = TodoList::new();
    let id1 = list.add("項目一".to_string());
    let id2 = list.add("項目二".to_string());
    list.set_status(&id1, TodoStatus::Completed);
    save_todos_for_session(&store, &id, &list).expect("寫入待辦");

    let loaded = load_todos_for_session(&store, &id).expect("讀回待辦");
    assert_eq!(loaded.items().len(), 2);
    assert_eq!(loaded.items()[0].id, id1);
    assert_eq!(loaded.items()[0].status, TodoStatus::Completed);
    assert_eq!(loaded.items()[1].status, TodoStatus::Pending);

    // 清空後再讀應回傳空清單（並不遺留 null 欄位干擾）。
    let mut cleared = TodoList::new();
    save_todos_for_session(&store, &id, &cleared).expect("清空待辦");
    let after = load_todos_for_session(&store, &id).expect("讀取清空後");
    assert!(after.is_empty());
}

#[test]
fn save_creates_record_when_missing() {
    let (_dir, store) = temp_store();
    let id = Uuid::new_v4();
    let mut list = TodoList::new();
    list.add("項目".to_string());
    save_todos_for_session(&store, &id, &list).expect("不存在的會話記錄也能寫入並自動建立");
    let loaded = load_todos_for_session(&store, &id).expect("讀回");
    assert_eq!(loaded.items().len(), 1);
    assert_eq!(loaded.items()[0].content, "項目");
}
