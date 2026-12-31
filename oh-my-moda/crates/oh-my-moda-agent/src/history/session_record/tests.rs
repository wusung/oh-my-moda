use super::*;
use crate::history::{HistoryEntry, HistoryRecorder};
use crate::todo::TodoItem;

fn read(store: &SessionStore, id: &Uuid) -> SessionRecord {
    serde_json::from_slice(&fs::read(store.record_path(id)).unwrap()).unwrap()
}

#[test]
fn deleted_record_is_recreated_without_purged_content() {
    let dir = tempfile::tempdir().unwrap();
    let store = SessionStore::new(dir.path().to_path_buf());
    let id = Uuid::new_v4();
    let todo: TodoItem = serde_json::from_value(serde_json::json!({"id": "1", "content": "secret", "status": "pending"})).unwrap();
    let original = SessionRecord {
        id: id.to_string(),
        created_unix: 5,
        last_used_unix: 6,
        runs: 3,
        pr: Some("1".into()),
        name: Some("secret".into()),
        cwd: Some("/work/app".into()),
        task: Some("T-1".into()),
        agent: None,
        agent_prompt: None,
        agent_model: None,
        agent_provider: None,
        todos: Some(vec![todo]),
    };
    let original_json = serde_json::to_string(&original).unwrap();
    fs::write(store.record_path(&id), &original_json).unwrap();
    let recorder =
        HistoryRecorder::open(store.messages_path(&id), Vec::new()).with_record_keeper(RecordKeeper::new(&store, &id));
    let say = |text: &str| recorder.record(HistoryEntry::User { text: text.into() });

    say("one");
    assert_eq!(fs::read_to_string(store.record_path(&id)).unwrap(), original_json, "an existing record is not touched");

    fs::remove_file(store.messages_path(&id)).unwrap();
    fs::remove_file(store.record_path(&id)).unwrap();
    say("two");

    let record = read(&store, &id);
    assert_eq!((record.id, record.created_unix), (id.to_string(), 5));
    assert_eq!((record.cwd.as_deref(), record.task.as_deref()), (Some("/work/app"), Some("T-1")));
    assert!(record.name.is_none() && record.pr.is_none() && record.todos.is_none());
    assert!(record.last_used_unix > 6);
    let transcript = fs::read_to_string(store.messages_path(&id)).unwrap();
    assert!(transcript.contains("two") && !transcript.contains("one"));

    fs::remove_file(store.record_path(&id)).unwrap();
    recorder.record_raw(&serde_json::json!({"type": "goal"}));
    assert!(store.record_exists(&id), "every kind of line keeps the record");
}

#[test]
fn old_record_without_cwd_gets_the_current_directory() {
    let dir = tempfile::tempdir().unwrap();
    let store = SessionStore::new(dir.path().to_path_buf());
    let id = Uuid::new_v4();
    fs::write(store.record_path(&id), format!(r#"{{"id":"{id}","created_unix":5,"last_used_unix":6,"runs":1}}"#)).unwrap();
    let keeper = RecordKeeper::new(&store, &id);
    fs::remove_file(store.record_path(&id)).unwrap();
    keeper.ensure();
    let cwd = std::env::current_dir().unwrap();
    assert_eq!(read(&store, &id).cwd.as_deref(), cwd.to_str());
}
