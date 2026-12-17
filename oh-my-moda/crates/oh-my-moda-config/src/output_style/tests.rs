use super::*;

#[test]
fn builtin_styles_include_default_and_four() {
    let set = OutputStyleSet::builtin_only();
    let names: Vec<&str> = set.list().iter().map(|s| s.name.as_str()).collect();
    assert!(names.contains(&"Default"));
    assert!(names.contains(&"Proactive"));
    assert!(names.contains(&"Concise"));
    assert!(names.contains(&"Explanatory"));
    assert!(names.contains(&"Learning"));
    assert_eq!(names.len(), 5);
}

#[test]
fn default_style_has_empty_content() {
    let set = OutputStyleSet::builtin_only();
    let d = set.find("Default").unwrap();
    assert!(d.content.is_empty());
}

#[test]
fn selected_returns_default_when_unset() {
    let set = OutputStyleSet::builtin_only();
    assert_eq!(set.selected().unwrap().name, "Default");
}

#[test]
fn selected_falls_back_to_default_when_unknown() {
    let mut set = OutputStyleSet::builtin_only();
    set.set_selected(Some("NoSuchStyle".to_string()));
    assert_eq!(set.selected().unwrap().name, "Default");
}

#[test]
fn selected_is_case_sensitive() {
    let mut set = OutputStyleSet::builtin_only();
    // 大小寫完全相符才命中。
    set.set_selected(Some("Explanatory".to_string()));
    assert_eq!(set.selected().unwrap().name, "Explanatory");
    // 設定值大小寫敏感：小寫拼錯不命中，退回 Default（AC-075-02）。
    set.set_selected(Some("explanatory".to_string()));
    assert_eq!(set.selected().unwrap().name, "Default");
    set.set_selected(Some("CONCISE".to_string()));
    assert_eq!(set.selected().unwrap().name, "Default");
}

#[test]
fn find_is_case_insensitive() {
    let set = OutputStyleSet::builtin_only();
    assert!(set.find("concise").is_some());
    assert!(set.find("CONCISE").is_some());
    assert!(set.find("Concise").is_some());
}

#[test]
fn list_is_sorted_by_name() {
    let set = OutputStyleSet::builtin_only();
    let names: Vec<&str> = set.list().iter().map(|s| s.name.as_str()).collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
}

#[test]
fn parse_style_file_with_frontmatter() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("terse.md");
    std::fs::write(
        &path,
        "---\nname: Terse\ndescription: short replies\nkeep-coding-instructions: true\n---\n\
         Be terse.\n",
    )
    .unwrap();
    let style = parse_style_file(&path, OutputStyleSource::Project);
    assert_eq!(style.name, "Terse");
    assert_eq!(style.description.as_deref(), Some("short replies"));
    assert_eq!(style.content, "Be terse.\n");
    assert!(style.keep_coding_instructions);
    assert!(!style.force_for_plugin);
    assert_eq!(style.source, OutputStyleSource::Project);
}

#[test]
fn parse_style_file_unknown_fields_ignored() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("weird.md");
    std::fs::write(
        &path,
        "---\nname: Weird\nnmae: typo\n---\ncontent here\n",
    )
    .unwrap();
    let style = parse_style_file(&path, OutputStyleSource::Project);
    assert_eq!(style.name, "Weird");
    assert_eq!(style.content, "content here\n");
}

#[test]
fn parse_style_file_bad_yaml_falls_back_to_filename() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("broken.md");
    std::fs::write(&path, "---\nname: [unclosed\n---\nbody\n").unwrap();
    let style = parse_style_file(&path, OutputStyleSource::User);
    assert_eq!(style.name, "broken");
    assert!(style.content.contains("body"));
    assert_eq!(style.description, None);
}

#[test]
fn parse_style_file_no_frontmatter_uses_filename() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("plain.md");
    std::fs::write(&path, "just instructions\n").unwrap();
    let style = parse_style_file(&path, OutputStyleSource::User);
    assert_eq!(style.name, "plain");
    assert_eq!(style.content, "just instructions\n");
}

#[test]
fn load_dir_recursively_finds_md() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("sub")).unwrap();
    std::fs::write(tmp.path().join("a.md"), "---\nname: A\n---\na\n").unwrap();
    std::fs::write(tmp.path().join("sub").join("b.md"), "---\nname: B\n---\nb\n").unwrap();
    std::fs::write(tmp.path().join("c.txt"), "not a style\n").unwrap();
    let styles = load_dir(tmp.path(), OutputStyleSource::Project);
    let names: Vec<&str> = styles.iter().map(|s| s.name.as_str()).collect();
    assert!(names.contains(&"A"));
    assert!(names.contains(&"B"));
    assert_eq!(styles.len(), 2);
}

#[test]
fn project_nested_nearest_wins() {
    let tmp = tempfile::tempdir().unwrap();
    let deep = tmp.path().join("a").join("b");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::create_dir_all(tmp.path().join(".claude").join("output-styles")).unwrap();
    std::fs::create_dir_all(deep.join(".claude").join("output-styles")).unwrap();
    // cwd = tmp/a/b
    std::fs::write(tmp.path().join(".claude").join("output-styles").join("dup.md"),
                   "---\nname: Dup\n---\nroot\n").unwrap();
    std::fs::write(deep.join(".claude").join("output-styles").join("dup.md"),
                   "---\nname: Dup\n---\ndeep\n").unwrap();
    let styles = load_project_nested(deep.as_path());
    let dup = styles.iter().find(|s| s.content.trim() == "deep").unwrap();
    assert_eq!(dup.name, "Dup");
    // 最接近 cwd 的 "Dup" 應贏過較遠層的 "Dup"：不應只有 root 內容。
    assert!(styles.iter().any(|s| s.name == "Dup" && s.content.trim() == "deep"));
}

#[test]
fn user_dir_missing_does_not_panic() {
    // 目錄不存在時 load_user_dir 不應 panic（空結果）。
    let _ = load_user_dir();
}
