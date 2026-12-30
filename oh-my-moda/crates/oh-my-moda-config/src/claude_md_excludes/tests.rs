use super::*;

fn mk(patterns: &[&str]) -> ClaudeMdExcludes {
    ClaudeMdExcludes(Globs::new(patterns.iter().copied()))
}

#[test]
fn absolute_file_entry_matches_only_that_file() {
    let e = mk(&["/abs/proj/AGENTS.md"]);
    assert!(e.excludes(Path::new("/abs/proj/AGENTS.md"), None));
    assert!(!e.excludes(Path::new("/abs/proj/AGENTS.md/x"), None));
    assert!(!e.excludes(Path::new("/abs/proj/other.md"), None));
    assert!(!e.excludes(Path::new("/x/abs/proj/AGENTS.md"), None));
}

#[test]
fn glob_star_star_does_not_escape_prefix() {
    // `/a/b/**` 不可匹配 `/x/a/b/c`
    let e = mk(&["/a/b/**"]);
    assert!(e.excludes(Path::new("/a/b/c.md"), None));
    assert!(e.excludes(Path::new("/a/b/deep/c.md"), None));
    assert!(!e.excludes(Path::new("/x/a/b/c.md"), None));
    assert!(!e.excludes(Path::new("/x/a/b/deep/c.md"), None));
}

#[test]
fn double_star_matches_any_depth() {
    let e = mk(&["**/other/AGENTS.md"]);
    assert!(e.excludes(Path::new("/abs/proj/other/AGENTS.md"), None));
    assert!(e.excludes(Path::new("/abs/other/AGENTS.md"), None));
    assert!(!e.excludes(Path::new("/abs/proj/other/deep/AGENTS.md"), None));
}

#[test]
fn rules_directory_glob_matches_files_under_it() {
    let e = mk(&["/abs/proj/.claude/rules/**"]);
    assert!(e.excludes(Path::new("/abs/proj/.claude/rules/foo.md"), None));
    assert!(e.excludes(Path::new("/abs/proj/.claude/rules/deep/bar.md"), None));
    assert!(!e.excludes(Path::new("/abs/proj/.claude/rules"), None));
    assert!(!e.excludes(Path::new("/x/abs/proj/.claude/rules/foo.md"), None));
}

#[test]
fn link_path_or_real_path_excludes() {
    let e = mk(&["/abs/proj/real.md"]);
    // 連結路徑符合
    assert!(e.excludes(Path::new("/abs/proj/link.md"), Some(Path::new("/abs/proj/real.md"))));
    // 解析後路徑符合
    assert!(e.excludes(Path::new("/abs/proj/link.md"), Some(Path::new("/abs/proj/real.md"))));
    // 兩者都不符合
    assert!(!e.excludes(Path::new("/abs/proj/other.md"), Some(Path::new("/abs/proj/real2.md"))));
}

#[test]
fn bang_items_are_skipped_not_exclusion() {
    // `!` 開頭的項目不當作排除樣式，而是略過
    let e = mk(&["!/abs/proj/AGENTS.md", "/abs/proj/KEEP.md"]);
    assert!(!e.excludes(Path::new("/abs/proj/AGENTS.md"), None));
    assert!(e.excludes(Path::new("/abs/proj/KEEP.md"), None));
}

#[test]
fn non_absolute_entries_do_not_match_absolute_paths() {
    let e = mk(&["proj/AGENTS.md", "./AGENTS.md"]);
    assert!(!e.excludes(Path::new("/abs/proj/AGENTS.md"), None));
}
