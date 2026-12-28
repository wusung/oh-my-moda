use super::super::{Lines, Mention};
use super::{MAX_ENTRIES, NEWLINE, attach};
use serde_json::json;
use std::fs;
use std::path::Path;

const TAB: char = 9u8 as char;

fn run(path: &Path, lines: Option<(usize, usize)>, max_tokens: u64) -> Result<String, String> {
    let lines = lines.map(|(first, last)| Lines { first, last });
    let visible = |path: &Path| !path.ends_with("secret.txt");
    attach(&Mention { path: path.to_path_buf(), lines }, max_tokens, &visible)
}

#[test]
fn a_file_looks_like_a_read_result() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.txt");
    fs::write(&path, ["one", "two", "three", "four"].join(&NEWLINE.to_string())).unwrap();
    let text = run(&path, None, 1000).unwrap();
    let input = json!({"path": path.display().to_string()});
    assert!(text.starts_with(&format!("Called the read tool with the following input: {input}{NEWLINE}")), "{text}");
    assert!(text.contains(&format!("1{TAB}one{NEWLINE}2{TAB}two")) && text.ends_with(&format!("4{TAB}four")), "{text}");

    let text = run(&path, Some((2, 3)), 1000).unwrap();
    let input = json!({"path": path.display().to_string(), "offset": 2, "limit": 2});
    assert!(text.contains(&input.to_string()), "{text}");
    assert!(text.ends_with(&format!(":{NEWLINE}2{TAB}two{NEWLINE}3{TAB}three")), "{text}");
}

#[test]
fn files_that_cannot_be_attached() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x");
    assert!(run(&path, None, 1000).is_err());
    for bytes in [vec![0xff, 0xfe], vec![b'a', 0, b'b'], vec![b'a'; 300 * 1024]] {
        fs::write(&path, bytes).unwrap();
        assert!(run(&path, None, 1_000_000).is_err());
    }
    // 整檔超過 token 上限時不附第一頁。
    fs::write(&path, format!("some words{NEWLINE}").repeat(200)).unwrap();
    assert!(run(&path, None, 100).unwrap_err().contains("100 tokens"));
    assert!(run(&path, Some((1, 2)), 100).is_ok());
}

#[cfg(unix)]
#[test]
fn special_files_are_not_opened() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("socket");
    let _listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
    assert_eq!(run(&path, None, 1000).unwrap_err(), "not a regular file");
}

#[test]
fn a_directory_lists_visible_names_only() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    for name in ["b.txt", "a.txt", "secret.txt", "sub/deep.txt"] {
        fs::write(dir.path().join(name), "body").unwrap();
    }
    let text = run(dir.path(), None, 1000).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert!(lines[0].ends_with("(3 entries):"), "{text}");
    assert_eq!(lines[1..], ["a.txt", "b.txt", "sub/"]);
}

#[test]
fn a_large_directory_is_cut_with_the_total() {
    let dir = tempfile::tempdir().unwrap();
    for n in 0..MAX_ENTRIES + 5 {
        fs::write(dir.path().join(format!("f{n:04}")), "").unwrap();
    }
    let text = run(dir.path(), None, 1000).unwrap();
    assert!(text.contains("(first 1000 of 1005 entries):") && text.ends_with("f0999"));
}
