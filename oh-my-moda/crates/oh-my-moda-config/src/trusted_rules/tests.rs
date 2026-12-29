use super::*;

fn allows(entries: &[&str], path: &str) -> bool {
    TrustedRules::new(entries.iter().copied()).allows(Path::new(path))
}

#[test]
fn a_file_entry_matches_only_that_file() {
    assert!(allows(&["/team/rules.md"], "/team/rules.md"));
    assert!(!allows(&["/team/rules.md"], "/team/rules.md/x"));
    assert!(!allows(&["/team/rules.md"], "/team/other.md"));
    assert!(!allows(&["/team"], "/team/rules.md"), "沒有結尾的 `/` 就不是目錄前綴");
}

#[test]
fn a_trailing_slash_covers_everything_below() {
    assert!(allows(&["/team/"], "/team/rules.md"));
    assert!(allows(&["/team/"], "/team/deep/rules.md"));
    assert!(!allows(&["/team/"], "/team2/rules.md"));
}

#[test]
fn relative_entries_are_ignored() {
    for entry in ["", "team/", "./", "~/team/", "../"] {
        assert!(!allows(&[entry], "/team/rules.md"), "{entry}");
    }
}

#[test]
fn network_paths_are_never_allowed() {
    for path in ["/net/host/rules.md", "/Network/host/rules.md"] {
        assert!(!allows(&["/", "/net/", "/Network/", path], path), "{path}");
    }
    assert!(allows(&["/"], "/network/rules.md"));
}

/// 設定寫連結路徑時，比對連結指向的位置。
#[test]
fn entries_may_go_through_a_symlink() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    std::fs::create_dir(root.join("real")).unwrap();
    std::fs::write(root.join("real/rules.md"), "x").unwrap();
    std::os::unix::fs::symlink(root.join("real"), root.join("link")).unwrap();
    let real = root.join("real/rules.md");
    let real = real.to_str().unwrap();
    assert!(allows(&[&format!("{}/link/", root.display())], real));
    assert!(allows(&[&format!("{}/link/rules.md", root.display())], real));
}
