use super::{Lines, MAX_MENTIONS, Mentions, Places, QUOTE, find};
use std::path::Path;

const NEWLINE: char = 10u8 as char;

fn run(text: &str) -> Mentions {
    find(text, &Places { cwd: Path::new("/work"), home: Some(Path::new("/home/me")) })
}

fn paths(text: &str) -> Vec<String> {
    run(text).kept.iter().map(|found| found.path.display().to_string()).collect()
}

fn lines(text: &str) -> Option<(usize, usize)> {
    run(text).kept[0].lines.map(|Lines { first, last }| (first, last))
}

#[test]
fn starts_at_the_beginning_or_after_whitespace() {
    assert_eq!(paths("@a.txt"), ["/work/a.txt"]);
    assert_eq!(paths(&format!("see{NEWLINE}@a.txt end")), ["/work/a.txt"]);
    for text in ["x@a.txt", "`@a.txt`", "(@a.txt)", "@", "a @ b", "@...", ""] {
        assert!(paths(text).is_empty(), "{text}");
    }
}

#[test]
fn accepts_every_kind_of_path() {
    assert_eq!(paths("@./a.txt @/abs/b.txt @~/c.txt @dir/"), ["/work/a.txt", "/abs/b.txt", "/home/me/c.txt", "/work/dir"]);
    assert_eq!(paths("@../out/o.txt @~ @~other/x"), ["/work/../out/o.txt", "/home/me", "/work/~other/x"]);
}

#[test]
fn quotes_allow_spaces_on_one_line() {
    assert_eq!(paths(&format!("@{QUOTE}sp ace.txt{QUOTE}, @b.txt")), ["/work/sp ace.txt", "/work/b.txt"]);
    assert_eq!(lines(&format!("@{QUOTE}sp ace.txt#L4{QUOTE}")), Some((4, 4)));
    for text in [format!("@{QUOTE}open"), format!("@{QUOTE}{QUOTE}"), format!("@{QUOTE}a{NEWLINE}b{QUOTE}")] {
        assert!(paths(&text).is_empty(), "{text}");
    }
}

#[test]
fn drops_punctuation_unless_the_file_exists() {
    assert_eq!(paths("@a.txt, and @b.txt. @c.txt?!"), ["/work/a.txt", "/work/b.txt", "/work/c.txt"]);
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("odd."), "x").unwrap();
    let found = find("@odd. @odd.,", &Places { cwd: dir.path(), home: None });
    let names: Vec<_> = found.kept.iter().map(|found| found.path.clone()).collect();
    assert_eq!(names, [dir.path().join("odd."), dir.path().join("odd")]);
}

#[test]
fn line_ranges() {
    assert_eq!(lines("@a.txt#L2-3"), Some((2, 3)));
    assert_eq!(lines("@a.txt#L2,"), Some((2, 2)));
    assert_eq!(paths("@a.txt#L2-3."), ["/work/a.txt"]);
    for name in ["a.txt#L0", "a.txt#L3-2", "a.txt#L", "a.txt#L+1", "a.txt#L1-", "a.txt#2", "#L2"] {
        let text = format!("@{name}");
        assert_eq!((paths(&text), lines(&text)), (vec![format!("/work/{name}")], None));
    }
}

#[test]
fn repeated_mentions_count_once() {
    let found = run("@a.txt @./a.txt @a.txt, @a.txt#L1");
    assert_eq!((found.kept.len(), found.total), (2, 2));
}

#[test]
fn keeps_the_first_hundred() {
    let text: String = (0..120).map(|n| format!("@f{n} @f0 ")).collect();
    let found = run(&text);
    assert_eq!((found.kept.len(), found.total), (MAX_MENTIONS, 120));
    assert_eq!(found.kept[99].path, Path::new("/work/f99"));
}

#[test]
fn full_width_punctuation_follows_the_first_existing_spelling() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["a.txt", "中文.txt", "a.txt，然後"] {
        std::fs::write(dir.path().join(name), "x").unwrap();
    }
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    let kept = |text: &str| find(text, &Places { cwd: dir.path(), home: None }).kept;
    let names = |text: &str| -> Vec<String> {
        kept(text).iter().map(|found| found.path.file_name().unwrap().to_string_lossy().into_owned()).collect()
    };
    assert_eq!(names("看 @a.txt，然後說明"), ["a.txt"]);
    assert_eq!(names("看 @a.txt。"), ["a.txt"]);
    assert_eq!(names("看 @a.txt；謝謝"), ["a.txt"]);
    assert_eq!(names("看 @a.txt) x"), ["a.txt"]);
    assert_eq!(names("看 @中文.txt 說明"), ["中文.txt"]);
    assert_eq!(names("看 @sub/ 說明"), ["sub"]);
    assert_eq!(names("看 @a.txt，然後 說明"), ["a.txt，然後"]);
    assert_eq!(names("看 @a.txt、@b.txt"), ["a.txt、@b.txt"]);
    assert!(names("看@a.txt 說明").is_empty());
    let with_range = kept("看 @a.txt#L2-3，然後");
    assert_eq!(with_range[0].lines.map(|Lines { first, last }| (first, last)), Some((2, 3)));
    assert_eq!(names("看 @a.txt#L2-3，然後"), ["a.txt"]);
}
