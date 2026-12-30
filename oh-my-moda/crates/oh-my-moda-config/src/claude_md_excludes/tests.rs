use super::*;

fn excluded(entries: &[&str], path: &str) -> bool {
    ClaudeMdExcludes::new(entries.iter().copied()).excludes(Path::new(path), None)
}

#[test]
fn entries_match_absolute_paths() {
    let cases = [
        ("/a/proj/AGENTS.md", "/a/proj/AGENTS.md", true),
        ("/a/proj/AGENTS.md", "/a/proj/other.md", false),
        ("/a/proj/AGENTS.md", "/x/a/proj/AGENTS.md", false),
        ("/a/b/**", "/a/b/c.md", true),
        ("/a/b/**", "/a/b/deep/c.md", true),
        ("/a/b/**", "/x/a/b/c.md", false),
        ("/a/proj/.claude/rules/**", "/a/proj/.claude/rules/deep/r.md", true),
        ("/a/proj/.claude/rules/**", "/a/proj/AGENTS.md", false),
        ("**/other/AGENTS.md", "/a/proj/other/AGENTS.md", true),
        ("**/other/AGENTS.md", "/a/proj/other/deep/AGENTS.md", false),
    ];
    for (entry, path, expected) in cases {
        assert_eq!(excluded(&[entry], path), expected, "{entry} {path}");
    }
}

#[test]
fn entries_that_cannot_match_absolute_paths_are_skipped() {
    for entry in ["AGENTS.md", "*.md", "proj/AGENTS.md", "./AGENTS.md", "!/a/proj/AGENTS.md", ""] {
        assert!(!excluded(&[entry], "/a/proj/AGENTS.md"), "{entry:?}");
        assert!(excluded(&[entry, "/a/proj/AGENTS.md"], "/a/proj/AGENTS.md"), "{entry:?} 不影響其他項目");
    }
    assert!(excluded(&["/a/proj/AGENTS.md", "!/a/proj/AGENTS.md"], "/a/proj/AGENTS.md"), "`!` 不會取消排除");
}

#[test]
fn either_the_link_or_its_target_is_enough() {
    let (link, real) = (Path::new("/a/link.md"), Some(Path::new("/b/real.md")));
    for (entry, expected) in [("/a/link.md", true), ("/b/real.md", true), ("/b/other.md", false)] {
        assert_eq!(ClaudeMdExcludes::new([entry]).excludes(link, real), expected, "{entry}");
    }
}
