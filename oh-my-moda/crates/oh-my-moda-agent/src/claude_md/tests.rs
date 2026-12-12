use super::*;
use std::fs;

fn fixture(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ommd-claudemd-unit-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn root_found_by_git_dir() {
    let base = fixture("root-git");
    let repo = base.join("repo");
    let nested = repo.join("a/b/c");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir_all(repo.join(".git")).unwrap();
    assert_eq!(find_project_root(&nested), repo.canonicalize().unwrap());
}

#[test]
fn root_found_by_git_file_worktree() {
    let base = fixture("root-wt");
    let repo = base.join("wt");
    let nested = repo.join("sub");
    fs::create_dir_all(&nested).unwrap();
    fs::write(repo.join(".git"), "gitdir: /elsewhere\n").unwrap();
    assert_eq!(find_project_root(&nested), repo.canonicalize().unwrap());
}

#[test]
fn root_falls_back_to_cwd_when_no_git_anywhere() {
    // Build an isolated tree with no .git anywhere in it and no .git in
    // any ancestor we control. If the machine has a .git above the temp
    // dir (unusual), the walk stops there instead — accept either.
    let base = fixture("root-none");
    let nested = base.join("x/y");
    fs::create_dir_all(&nested).unwrap();
    let nested = nested.canonicalize().unwrap();
    let root = find_project_root(&nested);
    let is_self = root == nested;
    let is_ancestor_with_git = nested.starts_with(&root) && root.join(".git").exists();
    assert!(is_self || is_ancestor_with_git, "unexpected root: {root:?}");
}

#[test]
fn missing_files_are_skipped_silently() {
    let base = fixture("missing");
    let home = base.join("home");
    let cwd = base.join("proj");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&cwd).unwrap();
    let out = load_injection(&cwd, &home);
    assert!(out.block.is_none());
    assert!(out.warnings.is_empty());
}

#[test]
fn order_and_markers_are_stable() {
    let base = fixture("order");
    let home = base.join("home");
    let root = base.join("repo");
    fs::create_dir_all(home.join(".claude")).unwrap();
    fs::create_dir_all(root.join(".claude")).unwrap();
    fs::write(home.join(".claude").join("CLAUDE.md"), "XYZZY-USER-444").unwrap();
    fs::write(root.join("CLAUDE.md"), "XYZZY-PROJECT-111").unwrap();
    fs::write(root.join(".claude").join("CLAUDE.md"), "XYZZY-DOTDIR-222").unwrap();
    fs::write(root.join("CLAUDE.local.md"), "XYZZY-LOCAL-333").unwrap();
    fs::write(root.join(".claude").join("CLAUDE.local.md"), "XYZZY-DOTLOCAL-555").unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();

    let out = load_injection(&root, &home);
    let block = out.block.expect("block expected");
    assert!(out.warnings.is_empty());
    let pos = |m: &str| block.find(m).unwrap_or_else(|| panic!("missing {m} in:\n{block}"));
    assert!(pos("XYZZY-USER-444") < pos("XYZZY-PROJECT-111"));
    assert!(pos("XYZZY-PROJECT-111") < pos("XYZZY-DOTDIR-222"));
    assert!(pos("XYZZY-DOTDIR-222") < pos("XYZZY-LOCAL-333"));
    assert!(pos("XYZZY-LOCAL-333") < pos("XYZZY-DOTLOCAL-555"));
    // Markers wrap each layer with absolute paths.
    assert!(block.contains(&format!("<!-- user CLAUDE.md: {} -->", home.join(".claude").join("CLAUDE.md").canonicalize().unwrap_or_else(|_| home.join(".claude").join("CLAUDE.md")).display())));
    assert!(block.contains("<!-- /user CLAUDE.md -->"));
    assert!(block.contains("<!-- /local .claude/CLAUDE.local.md -->"));
}

#[test]
fn unreadable_layer_warns_and_others_still_load() {
    let base = fixture("unreadable");
    let home = base.join("home");
    let root = base.join("repo");
    fs::create_dir_all(home.join(".claude")).unwrap();
    // A directory where a file is expected is unreadable as a file on
    // every platform and every uid (chmod 000 is a no-op for root).
    fs::create_dir_all(home.join(".claude").join("CLAUDE.md")).unwrap();
    fs::create_dir_all(root.join(".claude")).unwrap();
    fs::write(root.join("CLAUDE.md"), "XYZZY-PROJECT-111").unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();

    let out = load_injection(&root, &home);
    assert_eq!(out.warnings.len(), 1, "expected exactly one warning: {:?}", out.warnings);
    assert!(out.warnings[0].contains("user CLAUDE.md"));
    assert!(!out.warnings[0].contains("XYZZY"), "warning must not leak file content");
    let block = out.block.expect("project layer must still load");
    assert!(block.contains("XYZZY-PROJECT-111"));
    assert!(!block.contains("XYZZY-USER-444"));
}

#[test]
fn content_is_injected_byte_for_byte() {
    let base = fixture("byte");
    let home = base.join("home");
    let root = base.join("repo");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();
    let raw = "line1\n\n  indented  \ntrailing no newline";
    fs::write(root.join("CLAUDE.md"), raw).unwrap();
    let out = load_injection(&root, &home);
    let block = out.block.unwrap();
    assert!(block.contains(raw), "content must be injected verbatim");
}

#[test]
fn load_stays_well_under_100ms() {
    let base = fixture("perf");
    let home = base.join("home");
    let root = base.join("repo");
    fs::create_dir_all(home.join(".claude")).unwrap();
    fs::create_dir_all(root.join(".claude")).unwrap();
    for i in 0..5 {
        let p = match i {
            0 => home.join(".claude").join("CLAUDE.md"),
            1 => root.join("CLAUDE.md"),
            2 => root.join(".claude").join("CLAUDE.md"),
            3 => root.join("CLAUDE.local.md"),
            _ => root.join(".claude").join("CLAUDE.local.md"),
        };
        fs::write(p, "x".repeat(4096)).unwrap();
    }
    fs::create_dir_all(root.join(".git")).unwrap();
    let start = std::time::Instant::now();
    let out = load_injection(&root, &home);
    let elapsed = start.elapsed();
    assert!(out.block.is_some());
    assert!(elapsed.as_millis() < 100, "load took {:?}", elapsed);
}
