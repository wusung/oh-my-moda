use super::*;
use std::io::Write;

fn write_skill(dir: &Path, name: &str, frontmatter: &str, body: &str) -> PathBuf {
    let skill_dir = dir.join(name);
    std::fs::create_dir_all(&skill_dir).unwrap();
    let content = format!("---\n{frontmatter}\n---\n{body}");
    std::fs::write(skill_dir.join("SKILL.md"), content).unwrap();
    skill_dir
}

#[test]
fn parses_valid_skill_md() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = write_skill(tmp.path(), "hello", "name: hello\ndescription: greets", "Say hi");
    let skill = load_skill_from_dir(&dir).unwrap();
    assert_eq!(skill.name, "hello");
    assert_eq!(skill.description, "greets");
    assert_eq!(ignored_script_fields(&dir, true, &skill.body), (None, false));
    assert_eq!(skill.body, "Say hi");
}

#[test]
fn rejects_skill_name_with_path_traversal() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("evil");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("SKILL.md"), "---\nname: ../escape\n---\nbody").unwrap();
    assert!(load_skill_from_dir(&dir).is_err());
}

#[test]
fn rejects_missing_frontmatter() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("bad");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("SKILL.md"), "no frontmatter here").unwrap();
    assert!(load_skill_from_dir(&dir).is_err());
}

#[test]
fn find_skill_searches_paths_in_order() {
    let tmp = tempfile::tempdir().unwrap();
    let p1 = tmp.path().join("a");
    let p2 = tmp.path().join("b");
    std::fs::create_dir_all(&p1).unwrap();
    std::fs::create_dir_all(&p2).unwrap();
    write_skill(&p2, "greet", "name: greet\ndescription: from-b", "");
    let found = find_skill(&[p1.clone(), p2.clone()], "greet").unwrap();
    assert_eq!(found.description, "from-b");
    assert!(find_skill(&[p1, p2], "missing").is_err());
}

#[test]
fn list_installed_skills_finds_valid_and_warns_on_invalid() {
    let tmp = tempfile::tempdir().unwrap();
    write_skill(tmp.path(), "good", "name: good\ndescription: ok", "");
    std::fs::create_dir_all(tmp.path().join("broken")).unwrap(); // no SKILL.md -> skipped silently
    let bad = tmp.path().join("bad");
    std::fs::create_dir_all(&bad).unwrap();
    std::fs::write(bad.join("SKILL.md"), "---\nname: bad name with spaces!\n---\n").unwrap();
    let (skills, warnings) = list_installed_skills(&[tmp.path().to_path_buf()]);
    assert_eq!(skills.len(), 1);
    assert_eq!(skills[0].name, "good");
    assert_eq!(warnings.len(), 1);
}
