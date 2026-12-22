use super::*;

#[test]
fn names_are_sorted_and_unique() {
    for pair in COMMANDS.windows(2) {
        assert!(pair[0].name < pair[1].name, "{} 應排在 {} 之後", pair[0].name, pair[1].name);
    }
}

#[test]
fn only_review_commands_run_in_foreground() {
    let names: Vec<_> = COMMANDS.iter().filter(|c| c.print == PrintKind::ForegroundReview).map(|c| c.name).collect();
    assert_eq!(names, ["/code-review", "/review"]);
}

#[test]
fn prompt_name_ends_at_first_whitespace() {
    for prompt in ["/code-review", "/code-review high", "/code-review\nhigh", "/code-review\t--fix"] {
        assert_eq!(from_prompt(prompt).map(|c| c.name), Some("/code-review"), "{prompt:?}");
    }
    for prompt in ["", "/", "/ code-review", " /code-review", "/code-reviewx", "/CODE-REVIEW", "please run /code-review"] {
        assert_eq!(from_prompt(prompt), None, "{prompt:?}");
    }
}

/// 分派的每個分支都要在表內，否則互動模式會回 `Unknown command`。
#[test]
fn every_dispatched_command_is_listed() {
    let source = include_str!("../../slash_commands.rs");
    let arms = source.lines().map(str::trim).filter(|l| l.starts_with("\"/") && l.contains("=>"));
    let mut seen = 0;
    for name in arms.flat_map(|l| l.split("=>").next().unwrap_or("").split('|')) {
        let name = name.trim().trim_matches('"');
        assert!(find(name).is_some(), "{name} 不在判定表");
        seen += 1;
    }
    assert!(seen > 20, "只找到 {seen} 個分派分支");
}
