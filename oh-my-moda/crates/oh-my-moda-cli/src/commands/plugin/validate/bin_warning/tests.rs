use super::check;
use std::fs;

#[test]
fn no_bin_dir_no_warning() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(check(tmp.path()).is_none());
}

#[test]
fn empty_bin_dir_no_warning() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("bin/nested")).unwrap();
    assert!(check(tmp.path()).is_none());
}

#[test]
fn nested_file_warns_with_manifest_name() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("bin/sub")).unwrap();
    fs::write(tmp.path().join("bin/sub/tool"), "x").unwrap();
    fs::create_dir_all(tmp.path().join(".claude-plugin")).unwrap();
    fs::write(tmp.path().join(".claude-plugin/plugin.json"), r#"{"name":"demo"}"#).unwrap();
    let w = check(tmp.path()).expect("warning");
    assert!(w.starts_with("warning: demo: bin/ directory contains files ("), "{w}");
    assert!(w.ends_with("); claude.ai rejects plugins with bin/ contents"), "{w}");
}
