use super::*;

const ID: &str = "00000001-0000-4000-8000-000000000000";

#[test]
fn only_background_session_file_names_have_an_id() {
    assert_eq!(background_id(&format!("{ID}.json")), Some(ID));
    assert_eq!(background_id(&format!("{ID}.log")), Some(ID));
    for name in ["notes.txt", "removed", ID, ".log", &format!("{ID}.messages.jsonl"), &format!("{}.log", ID.replace('-', ""))] {
        assert_eq!(background_id(name), None, "{name}");
    }
}

/// FR-069-15 (e)：計畫顯示後才開始執行的工作保留；結束後同一份清單可以刪除。
#[test]
fn a_session_started_after_the_plan_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let files = [".log", ".json"].map(|ext| dir.path().join(format!("{ID}{ext}")));
    fs::write(&files[0], "output").unwrap();
    let write = |status: &str| {
        let record = BackgroundSessionRecord { id: ID.into(), short_id: ID[..8].into(), status: status.into(), ..Default::default() };
        fs::write(&files[1], serde_json::to_vec(&record).unwrap()).unwrap();
    };
    write("running");
    assert_eq!(delete(&files), Ok(false));
    assert!(files.iter().all(|file| file.exists()));
    write("stopped");
    assert_eq!(delete(&files), Ok(true));
    assert!(files.iter().all(|file| !file.exists()));
}
