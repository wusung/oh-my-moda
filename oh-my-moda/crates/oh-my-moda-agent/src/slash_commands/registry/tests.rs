use super::*;
use std::collections::HashSet;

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

/// REQ-296 FR-296-06：`unsupported::COMMANDS` 與 `unsupported::SKILLS` 一行一個、依字母序、
/// 沒有重複，且互相不重疊，也不與 `registry::COMMANDS` 重疊（只給 `-p` 使用）。
#[test]
fn unsupported_lists_are_sorted_unique_and_non_overlapping() {
    for list in [unsupported::COMMANDS, unsupported::SKILLS] {
        for pair in list.windows(2) {
            assert!(pair[0] < pair[1], "{} 應排在 {} 之後", pair[0], pair[1]);
        }
        let unique: HashSet<_> = list.iter().collect();
        assert_eq!(unique.len(), list.len(), "{list:?} 不得有重複名稱");
    }
    let overlap: Vec<_> = unsupported::COMMANDS
        .iter()
        .filter(|n| unsupported::SKILLS.contains(n))
        .collect();
    assert!(overlap.is_empty(), "COMMANDS 與 SKILLS 不得重疊：{overlap:?}");
    let cmd_names: Vec<&str> = COMMANDS.iter().map(|c| c.name).collect();
    let overlap_cmd: Vec<_> = unsupported::COMMANDS
        .iter()
        .filter(|n| cmd_names.contains(n))
        .collect();
    assert!(overlap_cmd.is_empty(), "unsupported::COMMANDS 不得與 registry::COMMANDS 重疊：{overlap_cmd:?}");
    let overlap_skill: Vec<_> = unsupported::SKILLS
        .iter()
        .filter(|n| cmd_names.contains(n))
        .collect();
    assert!(overlap_skill.is_empty(), "unsupported::SKILLS 不得與 registry::COMMANDS 重疊：{overlap_skill:?}");
}

/// REQ-296：這些指令恰好是 `Unavailable` 的全部。`/config` 等 D-339、`/model` 等 SA-365 完成後才開放。
#[test]
fn unavailable_commands_are_exactly_these() {
    let names: Vec<_> = COMMANDS
        .iter()
        .filter(|c| c.print == PrintKind::Unavailable)
        .map(|c| c.name)
        .collect();
    assert_eq!(
        names,
        [
            "/agent", "/config", "/copy", "/exit", "/help", "/keybindings", "/login", "/logout", "/model",
            "/permission-mode", "/permissions", "/plan", "/quit", "/resume", "/run", "/skill", "/skill-doctor",
            "/status", "/statusline", "/tasks", "/teleport", "/usage-credits",
        ]
    );
}

#[test]
fn only_goal_without_a_condition_is_answered_locally() {
    for prompt in ["/goal", "/goal \n", "/usage", "/cost extra", "/clear"] {
        assert!(answers_locally(prompt), "{prompt:?}");
    }
    for prompt in ["/goal do it", "  /usage", "/USAGE", "/help", "/context", "go"] {
        assert!(!answers_locally(prompt), "{prompt:?}");
    }
}
