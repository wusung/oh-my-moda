use super::ignore::{add_pattern, PATTERN};
use super::*;
use std::fs;

fn fixture() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".claude").join(FILE_NAME);
    (dir, path)
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn creates_file_with_rule_and_reports_created() {
    let (_d, path) = fixture();
    assert_eq!(add_allow(&path, "WebFetch(domain:example.com)"), Ok(SaveOutcome::Added { created: true }));
    assert_eq!(read_json(&path), json!({"permissions": {"allow": ["WebFetch(domain:example.com)"]}}));
}

#[test]
fn keeps_other_fields_and_never_duplicates_rules() {
    let (_d, path) = fixture();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, r#"{"model":"x","permissions":{"deny":["Bash(rm -rf *)"],"allow":["mcp__a__b"]}}"#).unwrap();
    assert_eq!(add_allow(&path, "WebFetch(domain:example.com)"), Ok(SaveOutcome::Added { created: false }));
    assert_eq!(add_allow(&path, "WebFetch(domain:example.com)"), Ok(SaveOutcome::AlreadyPresent));
    let v = read_json(&path);
    assert_eq!(v["model"], "x");
    assert_eq!(v["permissions"]["deny"], json!(["Bash(rm -rf *)"]));
    assert_eq!(v["permissions"]["allow"], json!(["mcp__a__b", "WebFetch(domain:example.com)"]));
}

#[test]
fn invalid_json_is_not_overwritten() {
    let (_d, path) = fixture();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "{bad").unwrap();
    assert!(matches!(add_allow(&path, "mcp__a__b"), Err(SaveError::Invalid(_))));
    assert_eq!(fs::read_to_string(&path).unwrap(), "{bad");
}

#[test]
fn wrong_types_are_not_overwritten() {
    for text in [r#"{"permissions":[]}"#, r#"{"permissions":{"allow":"x"}}"#, "[1]"] {
        let (_d, path) = fixture();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        assert!(matches!(add_allow(&path, "mcp__a__b"), Err(SaveError::Invalid(_))), "{text}");
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }
}

#[test]
fn invalid_rule_writes_nothing() {
    let (_d, path) = fixture();
    assert!(matches!(add_allow(&path, "Frobnicate(x)"), Err(SaveError::Rule(_))));
    assert!(!path.exists());
}

#[test]
fn batch_with_an_invalid_rule_writes_nothing() {
    // AC-316-14：多條規則要嘛全部存入，要嘛都沒存
    let (_d, path) = fixture();
    let rules = vec!["Bash(mytool x *)".to_string(), "Frobnicate(x)".to_string()];
    assert!(matches!(add_allows(&path, &rules), Err(SaveError::Rule(_))));
    assert!(!path.exists());
}

#[test]
fn batch_stores_every_rule_once() {
    let (_d, path) = fixture();
    let rules = vec!["Bash(cd /opt/data)".to_string(), "Bash(mytool x *)".to_string()];
    assert_eq!(add_allows(&path, &rules), Ok(SaveOutcome::Added { created: true }));
    assert_eq!(add_allows(&path, &rules), Ok(SaveOutcome::AlreadyPresent));
    assert_eq!(read_json(&path)["permissions"]["allow"], json!(["Bash(cd /opt/data)", "Bash(mytool x *)"]));
}

#[cfg(unix)]
#[test]
fn symlinked_claude_dir_is_rejected_and_target_untouched() {
    let root = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(elsewhere.path(), root.path().join(".claude")).unwrap();
    let path = root.path().join(".claude").join(FILE_NAME);
    assert!(matches!(add_allow(&path, "mcp__a__b"), Err(SaveError::Link(_))));
    assert!(!elsewhere.path().join(FILE_NAME).exists());
}

#[cfg(unix)]
#[test]
fn symlinked_settings_file_is_rejected_and_target_untouched() {
    let (root, path) = fixture();
    let elsewhere = root.path().join("elsewhere.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&elsewhere, "{}").unwrap();
    std::os::unix::fs::symlink(&elsewhere, &path).unwrap();
    assert!(matches!(add_allow(&path, "mcp__a__b"), Err(SaveError::Link(_))));
    assert_eq!(fs::read_to_string(&elsewhere).unwrap(), "{}");
}

#[test]
fn settings_path_outside_git_is_under_cwd() {
    let d = tempfile::tempdir().unwrap();
    let cwd = d.path().canonicalize().unwrap();
    assert_eq!(settings_path(&cwd), cwd.join(".claude").join(FILE_NAME));
}

#[test]
fn settings_path_from_repo_subdirectory_is_repo_root() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().canonicalize().unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();
    let sub = root.join("a").join("b");
    fs::create_dir_all(&sub).unwrap();
    assert_eq!(settings_path(&sub), root.join(".claude").join(FILE_NAME));
}

#[test]
fn global_ignore_pattern_is_added_once() {
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("git").join("ignore");
    assert_eq!(add_pattern(&file), Ok(true));
    assert_eq!(add_pattern(&file), Ok(false));
    assert_eq!(fs::read_to_string(&file).unwrap(), format!("{PATTERN}\n"));
}

#[test]
fn global_ignore_keeps_last_line_without_newline() {
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("ignore");
    fs::write(&file, "node_modules").unwrap();
    assert_eq!(add_pattern(&file), Ok(true));
    assert_eq!(fs::read_to_string(&file).unwrap(), format!("node_modules\n{PATTERN}\n"));
}

#[cfg(unix)]
#[test]
fn global_ignore_symlink_is_followed_and_link_kept() {
    let d = tempfile::tempdir().unwrap();
    let target = d.path().join("real-ignore");
    let link = d.path().join("ignore");
    fs::write(&target, "node_modules\n").unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert_eq!(add_pattern(&link), Ok(true));
    assert_eq!(fs::read_to_string(&target).unwrap(), format!("node_modules\n{PATTERN}\n"));
    assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
}

#[cfg(unix)]
#[test]
fn an_existing_file_is_written_in_place() {
    use std::os::unix::fs::MetadataExt;
    let (_d, path) = fixture();
    add_allow(&path, "WebFetch(domain:a.example)").unwrap();
    let inode = fs::metadata(&path).unwrap().ino();
    add_allow(&path, "WebFetch(domain:b.example)").unwrap();
    assert_eq!(fs::metadata(&path).unwrap().ino(), inode);
    assert_eq!(read_json(&path)["permissions"]["allow"].as_array().unwrap().len(), 2);
}
