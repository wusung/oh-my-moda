use super::latest_plan_file;

#[test]
fn latest_plan_has_the_largest_number_of_this_session() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(latest_plan_file(dir.path(), "s1"), None);
    for name in ["s1-2.md", "s1-9.md", "s1-10.md", "s2-99.md", "s1-x.md", "s1-50.txt"] {
        std::fs::write(dir.path().join(name), "").unwrap();
    }
    assert_eq!(latest_plan_file(dir.path(), "s1"), Some(dir.path().join("s1-10.md")));
    assert_eq!(latest_plan_file(&dir.path().join("missing"), "s1"), None);
}
