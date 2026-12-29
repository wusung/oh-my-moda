use super::*;
use std::fs;
use std::path::Path;

fn write(path: PathBuf, content: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn skill(base: &Path, name: &str, content: &str) {
    write(base.join(name).join("SKILL.md"), content);
}

fn plugin(root: PathBuf, name: &str, dirs: &[&str]) -> PluginSkills {
    PluginSkills { plugin: name.into(), data_dir: None, skill_dirs: dirs.iter().map(|d| root.join(d)).collect(), root }
}

fn names(c: &SkillCatalog) -> Vec<&str> {
    c.entries().iter().map(|e| e.name.as_str()).collect()
}

#[test]
fn order_is_source_then_name_and_duplicates_keep_the_winner() {
    let tmp = tempfile::tempdir().unwrap();
    let (home, repo) = (tmp.path().join("home"), tmp.path().join("repo"));
    let cwd = repo.join("sub");
    fs::create_dir_all(repo.join(".git")).unwrap();
    for n in ["z", "b", "dup"] {
        skill(&home.join(".claude/skills"), n, "user");
    }
    for n in ["dup", "y", "near"] {
        skill(&repo.join(".claude/skills"), n, "root");
    }
    skill(&cwd.join(".claude/skills"), "near", "cwd");
    skill(&tmp.path().join("extra"), "near", "configured");
    skill(&tmp.path().join("extra"), "a", "configured");
    write(home.join(".claude/commands/c.md"), "user-command");
    write(repo.join(".claude/commands/c.md"), "project-command");
    write(repo.join(".claude/commands/y.md"), "loses to skill");
    write(repo.join(".claude/commands/n/s.md"), "nested");
    skill(&tmp.path().join("plug"), "dup", "plugin");
    let roots = SkillRoots {
        home: Some(home),
        cwd,
        configured: vec![tmp.path().join("extra")],
        plugins: vec![plugin(tmp.path().join("plug"), "p", &["dup"])],
        ..Default::default()
    };
    let c = SkillCatalog::load(&roots, &SkillOverrides::new());
    assert_eq!(names(&c), ["b", "dup", "z", "a", "near", "y", "c", "n:s", "p:dup"]);
    let body = |n: &str| c.resolve(n).unwrap().body.as_str();
    assert_eq!((body("dup"), body("near"), body("c"), body("y")), ("user", "cwd", "user-command", "root"));
}

#[test]
fn names_aliases_and_plugin_prefix() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join(".claude/skills");
    skill(&base, "dir", "---\nname: nick\n---\nx");
    skill(&base, "nick2", "---\nname: dir\n---\ny");
    skill(&tmp.path().join("p1"), "only", "---\nname: o\n---\n");
    skill(&tmp.path().join("p1"), "both", "1");
    skill(&tmp.path().join("p2"), "both", "2");
    write(tmp.path().join("solo/SKILL.md"), "solo body");
    let roots = SkillRoots {
        cwd: tmp.path().into(),
        plugins: vec![
            plugin(tmp.path().join("p1"), "p1", &["only", "both"]),
            plugin(tmp.path().join("p2"), "p2", &["both"]),
            PluginSkills { plugin: "solo".into(), data_dir: None, root: tmp.path().join("solo"), skill_dirs: vec![tmp.path().join("solo")] },
        ],
        ..Default::default()
    };
    let c = SkillCatalog::load(&roots, &SkillOverrides::new());
    let resolved = |n: &str| c.resolve(n).map(|e| e.name.as_str());
    assert_eq!(resolved("nick"), Some("dir"));
    assert_eq!(resolved("dir"), Some("dir"), "directory name beats another skill's alias");
    for n in ["p1:only", "p1:o", "only", "o"] {
        assert_eq!(resolved(n), Some("p1:only"), "{n}");
    }
    assert_eq!(resolved("both"), None, "ambiguous without prefix");
    assert_eq!(resolved("solo"), Some("solo:solo"));
    assert_eq!(c.resolve("dir").unwrap().display_name(), "dir (nick)");
    assert_eq!(c.resolve("p1:only").unwrap().display_name(), "p1:only (o)");
    assert_eq!(c.resolve("p1:only").unwrap().other_names(), ["p1:o", "only", "o"]);
}

#[test]
fn overrides_skip_plugins_and_broken_files_are_reported() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join(".claude/skills");
    skill(&base, "a", "x");
    skill(&base, "bad", "---\nname: [\n---\n");
    fs::create_dir_all(base.join("bin")).unwrap();
    fs::write(base.join("bin/SKILL.md"), [0xff, 0xfe]).unwrap();
    skill(&tmp.path().join("p"), "a", "x");
    let roots = SkillRoots {
        cwd: tmp.path().into(),
        plugins: vec![plugin(tmp.path().join("p"), "p", &["a"])],
        ..Default::default()
    };
    let overrides = ["a", "p:a"].map(|n| (n.to_string(), SkillOverride::Off)).into_iter().collect();
    let c = SkillCatalog::load(&roots, &overrides);
    assert_eq!(names(&c), ["a", "p:a"]);
    assert_eq!(c.entries()[0].skill_override, SkillOverride::Off);
    assert_eq!(c.entries()[1].skill_override, SkillOverride::On);
    assert_eq!(c.warnings().len(), 2, "{:?}", c.warnings());
}

/// FR-302-08：每個技能有自己的目錄與共用變數；外掛技能另有外掛目錄。
#[test]
fn variables_depend_on_the_source() {
    let tmp = tempfile::tempdir().unwrap();
    skill(&tmp.path().join(".claude/skills"), "a", "x");
    skill(&tmp.path().join("p"), "b", "x");
    let data = PathBuf::from("/data/p");
    let roots = SkillRoots {
        cwd: tmp.path().into(),
        plugins: vec![PluginSkills { data_dir: Some(data), ..plugin(tmp.path().join("p"), "p", &["b"]) }],
        variables: vec![("CLAUDE_SESSION_ID", "s1".into())],
        ..Default::default()
    };
    let c = SkillCatalog::load(&roots, &SkillOverrides::new());
    let value = |skill: &str, name: &str| {
        c.resolve(skill).unwrap().variables.iter().find(|(known, _)| *known == name).map(|(_, value)| value.clone())
    };
    let text = |path: PathBuf| Some(path.to_string_lossy().into_owned());
    let real = tmp.path().canonicalize().unwrap();
    assert_eq!(value("a", "CLAUDE_SKILL_DIR"), text(real.join(".claude/skills/a")));
    assert_eq!(value("p:b", "CLAUDE_SKILL_DIR"), text(real.join("p/b")));
    assert_eq!(value("p:b", "CLAUDE_PLUGIN_ROOT"), text(tmp.path().join("p")));
    assert_eq!(value("p:b", "CLAUDE_PLUGIN_DATA").as_deref(), Some("/data/p"));
    assert_eq!(value("a", "CLAUDE_PLUGIN_ROOT"), None);
    for skill in ["a", "p:b"] {
        assert_eq!(value(skill, "CLAUDE_SESSION_ID").as_deref(), Some("s1"), "{skill}");
    }
}
