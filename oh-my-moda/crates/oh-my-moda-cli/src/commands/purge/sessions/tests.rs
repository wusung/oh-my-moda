use super::*;

const ID: &str = "00000001-0000-4000-8000-000000000000";

#[test]
fn only_session_file_names_have_an_id() {
    assert_eq!(session_id(&format!("{ID}.json")), Some(ID));
    assert_eq!(session_id(&format!("{ID}.messages.jsonl")), Some(ID));
    let simple = ID.replace('-', "");
    for name in ["usage-snapshot.json", "notes.txt", ".json", ID, &format!("{ID}.json.tmp-1-2"), &format!("{ID}.jsonl"), &format!("{simple}.json")] {
        assert_eq!(session_id(name), None, "{name}");
    }
}

#[test]
fn plan_files_need_the_full_id_and_a_number() {
    assert!(is_plan_of(&format!("{ID}-1.md"), ID) && is_plan_of(&format!("{ID}-10.md"), ID));
    for name in [format!("{ID}.md"), format!("{ID}-.md"), format!("{ID}-a.md"), format!("{ID}-1-2.md"), format!("{ID}-1.txt"), format!("x{ID}-1.md")] {
        assert!(!is_plan_of(&name, ID), "{name}");
    }
}

#[test]
fn normalize_is_lexical() {
    assert_eq!(normalize(Path::new("/a/./b/../c/")), Path::new("/a/c"));
    assert_eq!(normalize(Path::new("/../a")), Path::new("/a"));
}

#[test]
fn missing_directories_are_empty() {
    let dir = tempfile::tempdir().unwrap();
    let gone = dir.path().join("gone");
    let found = find(&gone, &gone, Scope::All).unwrap();
    assert!(found.groups.is_empty() && found.kept == Kept::default());
}

#[test]
fn a_lossy_working_directory_is_unknown() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(format!("{ID}.json")), r#"{"cwd": "/work/a\ufffd"}"#).unwrap();
    let found = find(dir.path(), &dir.path().join("plans"), Scope::Project(Path::new("/work"))).unwrap();
    assert!(found.groups.is_empty());
    assert_eq!(found.kept, Kept { no_cwd: 1, ..Default::default() });
}
