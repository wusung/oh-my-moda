use super::*;

fn matches(patterns: &[&str], path: &str) -> bool {
    Globs::new(patterns.iter().copied()).matches(Path::new(path))
}

/// 對照 Claude Code 2.1.358 的實測結果。
#[test]
fn patterns_match_like_gitignore() {
    let cases: &[(&[&str], &str, bool)] = &[
        (&["**/*.ts"], "a/b/x.ts", true),
        (&["**/*.ts"], "x.ts", true),
        (&["**/*.ts"], "x.js", false),
        (&["src/**/*"], "src/a/b.rs", true),
        (&["src/**/*"], "lib/a/b.rs", false),
        (&["*.md"], "a/b/x.md", true),
        (&["/*.md"], "x.md", true),
        (&["/*.md"], "a/x.md", false),
        (&["src/components/*.tsx"], "src/components/a.tsx", true),
        (&["src/components/*.tsx"], "src/components/b/a.tsx", false),
        (&["D/*.TS"], "d/f.ts", true),
        (&["cdir"], "cdir/f.ts", true),
        (&["v"], "z/v/f.ts", true),
        (&["src/api"], "src/api/a/f.ts", true),
        (&["src/api"], "z/src/api/f.ts", false),
        (&["s/"], "s/f.ts", true),
        (&["n/f.ts/"], "n/f.ts", false),
        (&["f[0-9]?.ts"], "f12.ts", true),
        (&["f[0-9]?.ts"], "fa2.ts", false),
        (&["ph [2024", "j/*.ts"], "j/f.ts", true),
        (&["ph [2024"], "ph [2024/f.ts", false),
        (&[r"ph \[2024"], "ph [2024/f.ts", true),
        (&["./o/*.ts"], "o/f.ts", false),
        (&["o/*.ts"], "o/f.ts", true),
        (&["/"], "f.ts", false),
        (&[], "f.ts", false),
    ];
    for (patterns, path, expected) in cases {
        assert_eq!(matches(patterns, path), *expected, "{patterns:?} {path}");
    }
}

#[test]
fn later_exclusions_win_unless_the_directory_already_matched() {
    let patterns = ["b/*.ts", "!b/no.ts"];
    assert!(matches(&patterns, "b/yes.ts"));
    assert!(!matches(&patterns, "b/no.ts"));
    assert!(matches(&["!b/no.ts", "b/*.ts"], "b/no.ts"));
    assert!(matches(&["j", "!j/no.ts"], "j/no.ts"));
}
