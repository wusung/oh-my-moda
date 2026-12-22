use super::*;
use crate::skill_catalog::SkillRoots;

#[tokio::test]
async fn invoke_reports_canonical_name_and_content() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join(".claude/skills/dir");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("SKILL.md"), "---\nname: nick\n---\nHi $0").unwrap();
    let roots = SkillRoots { cwd: tmp.path().into(), ..Default::default() };
    let tool = SkillTool::new();
    assert!(tool.invoke(json!({"skill": "dir"})).await.is_err(), "empty catalog");
    tool.set_catalog(Arc::new(SkillCatalog::load(&roots, &Default::default())));

    let result = tool.invoke(json!({"skill": " /nick ", "args": "A"})).await.unwrap();
    let launch = launch_from_result(&result).unwrap();
    let dir = dir.canonicalize().unwrap();
    assert_eq!((launch.name.as_str(), launch.args.as_str()), ("dir", "A"));
    assert_eq!(launch.content, format!("Base directory for this skill: {}\n\nHi A", dir.display()));
    for bad in [json!({}), json!({"skill": "/"}), json!({"skill": 3})] {
        assert_eq!(tool.invoke(bad).await.unwrap_err().to_string(), "Missing or invalid 'skill' parameter");
    }
}
