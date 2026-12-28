use super::*;

#[test]
fn warning_names_the_plugin_without_controls_or_content() {
    assert_eq!(warning(0, "p"), None);
    assert_eq!(
        warning(1, "p\u{1b}[2J\n").unwrap(),
        "plugin \"p[2J\": ommd does not run plugin hooks; its hooks will not run (1 hook(s))."
    );
}

#[test]
fn present_counts_a_broken_hook_file_or_a_declared_hooks_key() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(!present(tmp.path()));
    std::fs::create_dir_all(tmp.path().join("hooks")).unwrap();
    std::fs::write(tmp.path().join("hooks/hooks.json"), "{").unwrap();
    assert!(present(tmp.path()), "損壞的 hooks.json 仍算外掛含有 hook");

    let manifest = tempfile::tempdir().unwrap();
    std::fs::write(manifest.path().join("plugin.json"), r#"{"hooks": "./missing.json"}"#).unwrap();
    assert!(present(manifest.path()));
}

#[test]
fn manifest_file_needs_dot_slash_and_stays_inside_the_plugin() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("plugin");
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    std::fs::write(root.join("hooks.json"), "{}").unwrap();
    std::fs::write(tmp.path().join("outside.json"), "{}").unwrap();
    assert_eq!(manifest_file(&root, "hooks.json"), Err("路徑必須以 ./ 開頭"));
    assert_eq!(manifest_file(&root, "./nope.json"), Err("路徑不存在"));
    assert_eq!(manifest_file(&root, "./../outside.json"), Err("路徑解析後在外掛目錄外"));
    assert_eq!(manifest_file(&root, "./hooks.json"), Ok(root.join("hooks.json").canonicalize().unwrap()));
}
