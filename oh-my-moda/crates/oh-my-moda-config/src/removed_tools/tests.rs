use super::*;

fn run(tools: &[&str]) -> Vec<String> {
    replace_fs(&tools.iter().map(|t| t.to_string()).collect::<Vec<_>>())
}

#[test]
fn fs_becomes_read_write_glob_in_place() {
    assert_eq!(run(&["fs"]), ["read", "write", "glob"]);
    assert_eq!(run(&["FS"]), ["read", "write", "glob"]);
    assert_eq!(run(&["bash", " Fs ", "grep"]), ["bash", "read", "write", "glob", "grep"]);
}

#[test]
fn duplicates_are_dropped_ignoring_case() {
    assert_eq!(run(&["Glob", "fs", "Read", "fs", "edit"]), ["Glob", "read", "write", "edit"]);
}

#[test]
fn lists_without_fs_are_untouched() {
    assert_eq!(run(&["Read", "read", "fsx", "mcp__fs__read"]), ["Read", "read", "fsx", "mcp__fs__read"]);
    assert!(run(&[]).is_empty());
}
