use crate::args::Args;
use crate::tools::{apply_tool_selection, tool_tokens};
use clap::Parser;
use oh_my_moda_config::settings::Settings;

fn tokens(values: &[&str]) -> Vec<String> {
    tool_tokens(&values.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

/// SA-017 / REQ-016 AC-016-01：`""` 合法，表示沒有內建工具（不報錯）。
#[test]
fn tokens_empty_is_no_tools() {
    assert_eq!(tokens(&[""]), Vec::<String>::new());
    assert_eq!(tokens(&["   ,   "]), Vec::<String>::new());
}

/// REQ-016 FR-016-01：每個引數再以逗號或空白切分，去頭尾空白。
#[test]
fn tokens_split_on_comma_and_space() {
    assert_eq!(tokens(&["Read, Write, Edit"]), vec!["Read", "Write", "Edit"]);
    assert_eq!(tokens(&["Bash", "Edit", "Read"]), vec!["Bash", "Edit", "Read"]);
    assert_eq!(tokens(&["Bash,Edit", "Read"]), vec!["Bash", "Edit", "Read"]);
}

/// SA-017 / REQ-016 FR-016-03：未知名稱不在這裡過濾，留給 `Agent::new` 靜默忽略。
#[test]
fn tokens_keep_unknown_names() {
    assert_eq!(tokens(&["read,bogus,write"]), vec!["read", "bogus", "write"]);
}

fn selection(argv: &[&str]) -> Settings {
    let args = Args::try_parse_from(std::iter::once("ommd").chain(argv.iter().copied())).expect("args");
    let mut settings = Settings::default();
    apply_tool_selection(&mut settings, &args);
    settings
}

/// REQ-016 FR-016-04：`default` 單獨出現與未指定相同（None）。
#[test]
fn apply_default_alone_is_unset() {
    assert_eq!(selection(&["--tools", "default"]).tools, None);
    assert_eq!(selection(&[]).tools, None);
}

/// REQ-016 FR-016-01：`default` 與其他名稱混用時不展開（`Agent::new` 忽略它）。
#[test]
fn apply_default_mixed_is_not_expanded() {
    assert_eq!(selection(&["--tools", "Read,default"]).tools, Some(vec!["Read".to_string(), "default".to_string()]));
}

/// REQ-050 FR-050-02、04：`--restricted` 移除 bash、webfetch；`--tools` 逐一指名才恢復。
#[test]
fn apply_restricted_removes_and_explicit_restores() {
    assert_eq!(selection(&["--restricted"]).tool_removals, vec!["bash", "webfetch"]);
    assert_eq!(selection(&["--restricted", "--tools", "bash,read"]).tool_removals, vec!["webfetch"]);
    assert_eq!(selection(&["--restricted", "--tools", "Bash", "Read"]).tool_removals, vec!["webfetch"]);
    assert!(selection(&[]).tool_removals.is_empty());
}
