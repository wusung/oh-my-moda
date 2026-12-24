//! SA-329（REQ-301）：`-p` 訊息中的 `@路徑`，檢查送給模型的請求。
#![cfg(unix)]

mod d114_support;

use d114_support::Sandbox;

/// 執行一次 `-p`，回傳這次送出的請求與 stderr。
#[track_caller]
fn ask(sb: &Sandbox, args: &[&str]) -> (String, String) {
    let before = sb.requests().len();
    let run = sb.run(args);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    (sb.requests()[before..].concat(), run.stderr)
}

#[test]
fn a_file_is_sent_with_the_message() {
    let sb = Sandbox::new();
    sb.write("proj/a.txt", "alpha body");
    let (sent, _) = ask(&sb, &["-p", "see @a.txt end"]);
    assert!(sent.contains("see @a.txt end") && sent.contains("alpha body"), "{sent}");
    assert!(sent.contains(&sb.path("proj/a.txt").display().to_string()), "{sent}");
}

#[test]
fn denied_and_missing_files_are_left_out_silently() {
    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", r#"{"permissions":{"deny":["Read(./sec.txt)"]}}"#);
    sb.write("proj/sec.txt", "hidden body");
    let (sent, stderr) = ask(&sb, &["-p", "@sec.txt @./sec.txt @nofile.txt"]);
    assert!(sent.contains("@nofile.txt") && !sent.contains("hidden body"), "{sent}");
    assert!(!stderr.contains("not attached"), "{stderr}");
}

#[test]
fn the_read_fence_applies() {
    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", r#"{"permissions":{"blockReadsOutsideWorkingDirectories":true}}"#);
    sb.write("out/o.txt", "outside body");
    sb.write("proj/a.txt", "alpha body");
    let (sent, _) = ask(&sb, &["-p", "@../out/o.txt @a.txt"]);
    assert!(sent.contains("alpha body") && !sent.contains("outside body"), "{sent}");
}

#[test]
fn a_continued_session_keeps_the_original_content() {
    let sb = Sandbox::new();
    sb.write("proj/a.txt", "alpha body");
    ask(&sb, &["-p", "@a.txt"]);
    sb.write("proj/a.txt", "changed body");
    let (sent, _) = ask(&sb, &["--continue", "-p", "next"]);
    assert!(sent.contains("alpha body") && !sent.contains("changed body"), "{sent}");
}

#[test]
fn only_the_first_hundred_are_sent() {
    let sb = Sandbox::new();
    let mut prompt = String::new();
    for n in 0..120 {
        sb.write(&format!("proj/f{n}"), &format!("body-{n};"));
        prompt.push_str(&format!("@f{n} "));
    }
    let (sent, stderr) = ask(&sb, &["-p", &prompt]);
    assert!(sent.contains("body-99;") && !sent.contains("body-100;"), "{stderr}");
    assert_eq!(stderr.lines().filter(|line| line.contains("first 100 of 120 @ references")).count(), 1, "{stderr}");
}
