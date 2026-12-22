use super::*;

#[test]
fn name_prefers_manifest_then_source() {
    let tmp = tempfile::tempdir().unwrap();
    let name = |source: &str| plugin_name(tmp.path(), source);
    assert_eq!(name("/x/my-plugin/"), "my-plugin");
    assert_eq!(name("https://h/a/tools.zip?sig=1"), "tools");
    assert_eq!(name("."), tmp.path().file_name().unwrap().to_string_lossy());
    std::fs::write(tmp.path().join("plugin.json"), r#"{"name":"declared"}"#).unwrap();
    assert_eq!(name("/x/my-plugin"), "declared");
}

#[test]
fn broken_skill_is_skipped_unless_all_are_broken() {
    let tmp = tempfile::tempdir().unwrap();
    let write = |name: &str, content: &str| {
        std::fs::create_dir_all(tmp.path().join(name)).unwrap();
        std::fs::write(tmp.path().join(name).join("SKILL.md"), content).unwrap();
    };
    write("bad", "---\nname: [\n---\n");
    assert!(discover_loadable(tmp.path()).is_err());
    write("good", "---\ndescription: d\n---\nx");
    let found = discover_loadable(tmp.path()).unwrap();
    assert_eq!((found.skills.len(), found.skills[0].name.as_str(), found.skipped.len()), (1, "good", 1));
    assert!(super::super::discover(tmp.path()).is_err(), "install/validate stay strict");
}
