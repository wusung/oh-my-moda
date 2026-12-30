use super::*;
use super::Piece::{Block, Inline, Text};
use crate::skill_catalog::{SkillCatalog, SkillRoots};

/// AC-302-01 的語法部分（S1～S3）。
#[test]
fn commands_are_found_in_the_original_text() {
    let cases: [(&str, &[Piece]); 12] = [
        ("X !`echo hi` Y", &[Text("X "), Inline("echo hi"), Text(" Y")]),
        ("!`a`!`b`", &[Inline("a"), Text("!`b`")]),
        ("K=!`echo no`", &[Text("K=!`echo no`")]),
        ("K=!`x` !`y`", &[Text("K=!`x` "), Inline("y")]),
        ("a\n\t!`b`\n", &[Text("a\n\t"), Inline("b"), Text("\n")]),
        ("!`` !` ` !`open", &[Text("!`` !` ` !`open")]),
        ("!`two\nlines`", &[Text("!`two\nlines`")]),
        ("中 !`值` 文", &[Text("中 "), Inline("值"), Text(" 文")]),
        ("a\n```!\none\ntwo\n```\nb", &[Text("a\n"), Block("one\ntwo\n"), Text("\nb")]),
        ("```!\nx", &[Text("```!\nx")]),
        ("```!\n\n```", &[Text("```!\n\n```")]),
        ("```sh\nls\n```", &[Text("```sh\nls\n```")]),
    ];
    for (body, want) in cases {
        assert_eq!(split(body), want, "{body:?}");
    }
}

fn entry(front: &str, body: &str) -> (tempfile::TempDir, SkillEntry) {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join(".claude/skills/sk");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("SKILL.md"), format!("---\ndescription: d\n{front}---\n{body}")).unwrap();
    let roots = SkillRoots { cwd: tmp.path().into(), ..Default::default() };
    let skill = SkillCatalog::load(&roots, &Default::default()).resolve("sk").unwrap().clone();
    (tmp, skill)
}

fn commands(launch: &Launch) -> Vec<&str> {
    launch.commands().iter().map(|c| c.command.as_str()).collect()
}

/// AC-302-08、09：參數代入命令，但參數值與輸出中的標記只是文字。
#[test]
fn only_commands_written_in_the_skill_count() {
    let (_tmp, skill) = entry("", "A !`echo $0` $1");
    let launch = Launch::new(&skill, "'a;id' '!`touch p`'");
    assert_eq!(commands(&launch), ["echo a;id"]);
    assert_eq!(launch.commands()[0].pattern, "!`echo a;id`");
    let text = launch.fill(|_| "!`touch q` $0".to_string());
    assert!(text.ends_with("\n\nA !`touch q` $0 !`touch p`"), "{text}");
    assert!(launch.literal().ends_with("A !`echo a;id` !`touch p`"));
}

/// 參數只用在命令裡時也算使用過，不再附在最後；都沒用到才附加。
#[test]
fn arguments_used_in_a_command_are_not_appended() {
    let (_tmp, skill) = entry("", "!`echo $ARGUMENTS`");
    assert!(Launch::new(&skill, "x y").literal().ends_with("\n\n!`echo x y`"));
    let (_tmp, skill) = entry("", "```!\necho a\n```\nend");
    let launch = Launch::new(&skill, "x");
    assert_eq!(launch.commands()[0].pattern, "```!\necho a\n```");
    assert!(launch.fill(|_| "a".into()).ends_with("\n\na\nend\n\nARGUMENTS: x"));
}

/// `allowed-tools` 代入變數；無效的規則與會變寬的路徑不採用。
#[test]
fn allowed_tools_become_rules() {
    let (_tmp, mut skill) = entry("allowed-tools: Bash(echo *), Bash(${CLAUDE_SKILL_DIR}/run.sh)\n", "x");
    skill.variables = vec![("CLAUDE_SKILL_DIR", "/s/dir".into())];
    assert_eq!(allow_rules(&skill), ["Bash(echo *)", "Bash(/s/dir/run.sh)"]);
    skill.variables = vec![("CLAUDE_SKILL_DIR", "/s/*".into())];
    assert_eq!(allow_rules(&skill), ["Bash(echo *)"]);
    skill.allowed_tools = vec!["*".into()];
    assert!(allow_rules(&skill).is_empty(), "只有星號不放行任何工具");
}
