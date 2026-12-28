//! SA-329（REQ-301 AC-301-01～10）：`-p` 訊息中的 `@路徑`，檢查送給模型的請求。
#![cfg(unix)]

use crate::d114_support::Sandbox;
use std::io::Write;
use std::process::Stdio;

/// 執行一次 `-p`，回傳這次送出的請求與 stderr。
#[track_caller]
fn ask(sb: &Sandbox, args: &[&str]) -> (String, String) {
    let before = sb.requests().len();
    let run = sb.run(args);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    (sb.requests()[before..].concat(), run.stderr)
}

/// 附上檔案時工具結果的開頭（見 `mentions/content.rs`）。
const READ_RESULT: &str = "Result of calling the read tool";

#[test]
fn ac01_file_is_sent_with_line_numbers_and_absolute_path() {
    let sb = Sandbox::new();
    sb.write("proj/a.txt", "alpha body");
    let (sent, _) = ask(&sb, &["-p", "see @a.txt end"]);
    assert!(sent.contains("see @a.txt end") && sent.contains("1\\talpha body"), "{sent}");
    assert!(sent.contains(&sb.path("proj/a.txt").display().to_string()), "{sent}");
}

#[test]
fn ac02_line_range_sends_only_those_lines() {
    let sb = Sandbox::new();
    sb.write("proj/a.txt", "l1\nl2\nl3\nl4\n");
    let (sent, _) = ask(&sb, &["-p", "@a.txt#L2-3"]);
    assert!(sent.contains("2\\tl2") && sent.contains("3\\tl3"), "{sent}");
    assert!(!sent.contains("1\\tl1") && !sent.contains("4\\tl4"), "{sent}");
}

#[test]
fn ac03_directory_sends_names_only() {
    let sb = Sandbox::new();
    sb.write("proj/dd/inner.txt", "inner body");
    let (sent, _) = ask(&sb, &["-p", "look @dd"]);
    assert!(sent.contains("Directory listing") && sent.contains("inner.txt"), "{sent}");
    assert!(!sent.contains("inner body"), "{sent}");
}

#[test]
fn ac04_every_listed_form_is_attached_and_the_bare_forms_are_not() {
    let sb = Sandbox::new();
    sb.write("proj/sp ace.txt", "quoted body");
    sb.write("proj/a.txt", "alpha body");
    sb.write("proj/tr.txt", "trail body");
    sb.write("home/h.txt", "home body");
    sb.write("out/o.txt", "parent body");
    let abs = format!("@{}", sb.path("proj/a.txt").display());
    let cases = [
        (r#"@"sp ace.txt""#, "quoted body"),
        ("@./a.txt", "alpha body"),
        (abs.as_str(), "alpha body"),
        ("@~/h.txt", "home body"),
        ("@../out/o.txt", "parent body"),
    ];
    for (prompt, body) in cases {
        let (sent, _) = ask(&sb, &["-p", prompt]);
        assert!(sent.contains(body), "{prompt}: {sent}");
    }
    let (sent, _) = ask(&sb, &["-p", "@a.txt, and @tr.txt."]);
    assert!(sent.contains("alpha body") && sent.contains("trail body"), "{sent}");
    // FR-301-02：同一檔案只附一次。
    let (sent, _) = ask(&sb, &["-p", "@a.txt @a.txt"]);
    assert_eq!(sent.matches("alpha body").count(), 1, "{sent}");
    for prompt in ["x@a.txt", "`@a.txt`", "(@a.txt)"] {
        let (sent, _) = ask(&sb, &["-p", prompt]);
        assert!(!sent.contains(READ_RESULT), "{prompt}: {sent}");
    }
}

#[test]
fn ac05_missing_and_denied_are_left_out_silently() {
    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", r#"{"permissions":{"deny":["Read(./sec.txt)"]}}"#);
    sb.write("proj/sec.txt", "hidden body");
    let (sent, stderr) = ask(&sb, &["-p", "@sec.txt @./sec.txt @nofile.txt"]);
    assert!(sent.contains("@nofile.txt") && !sent.contains("hidden body"), "{sent}");
    assert!(!stderr.contains("not attached"), "{stderr}");
}

#[test]
fn ac06_denied_file_is_hidden_by_name_symlink_and_listing() {
    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", r#"{"permissions":{"deny":["Read(./sec.txt)"]}}"#);
    sb.write("proj/sec.txt", "hidden body");
    sb.write("proj/a.txt", "alpha body");
    std::os::unix::fs::symlink(sb.path("proj/sec.txt"), sb.path("proj/link")).unwrap();
    for prompt in ["@sec.txt", "@./sec.txt", "@link"] {
        let (sent, _) = ask(&sb, &["-p", prompt]);
        assert!(!sent.contains("hidden body"), "{prompt}: {sent}");
    }
    let (sent, _) = ask(&sb, &["-p", "@."]);
    assert!(sent.contains("a.txt") && !sent.contains("sec.txt"), "{sent}");
}

#[test]
fn ac07_read_fence_applies() {
    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", r#"{"permissions":{"blockReadsOutsideWorkingDirectories":true}}"#);
    sb.write("out/o.txt", "outside body");
    sb.write("proj/a.txt", "alpha body");
    let (sent, _) = ask(&sb, &["-p", "@../out/o.txt @a.txt"]);
    assert!(sent.contains("alpha body") && !sent.contains("outside body"), "{sent}");
}

#[test]
fn ac08_subdirectory_memory_is_loaded_once_per_session() {
    let sb = Sandbox::new();
    sb.write("proj/sub/z.txt", "z body");
    sb.write("proj/sub/AGENTS.md", "agents body");
    let (sent, _) = ask(&sb, &["-p", "see @sub/z.txt"]);
    assert!(sent.contains("z body"), "{sent}");
    assert_eq!(sent.matches("agents body").count(), 1, "{sent}");
    let (sent, _) = ask(&sb, &["--continue", "-p", "again @sub/z.txt"]);
    assert_eq!(sent.matches("agents body").count(), 1, "{sent}");
}

#[test]
fn ac08_claude_md_symlink_to_agents_md_is_loaded_once() {
    let sb = Sandbox::new();
    sb.write("proj/sub/z.txt", "z body");
    sb.write("proj/sub/AGENTS.md", "agents body");
    std::os::unix::fs::symlink(sb.path("proj/sub/AGENTS.md"), sb.path("proj/sub/CLAUDE.md")).unwrap();
    let (sent, _) = ask(&sb, &["-p", "see @sub/z.txt"]);
    assert_eq!(sent.matches("agents body").count(), 1, "{sent}");
}

#[test]
fn ac08_denied_subdirectory_memory_is_not_attached() {
    let sb = Sandbox::new();
    sb.write("proj/.claude/settings.json", r#"{"permissions":{"deny":["Read(./sub/AGENTS.md)"]}}"#);
    sb.write("proj/sub/z.txt", "z body");
    sb.write("proj/sub/AGENTS.md", "agents body");
    let (sent, _) = ask(&sb, &["-p", "see @sub/z.txt"]);
    assert!(sent.contains("z body") && !sent.contains("agents body"), "{sent}");
}

#[test]
fn ac09_piped_input_is_expanded() {
    let sb = Sandbox::new();
    sb.write("proj/a.txt", "alpha body");
    let before = sb.requests().len();
    let mut cmd = sb.command(&["-p"]);
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"see @a.txt").unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    let sent = sb.requests()[before..].concat();
    assert!(sent.contains("alpha body"), "{sent}");
}

#[test]
fn ac10_continued_session_keeps_the_original_content() {
    let sb = Sandbox::new();
    sb.write("proj/a.txt", "alpha body");
    ask(&sb, &["-p", "@a.txt"]);
    sb.write("proj/a.txt", "changed body");
    let (sent, _) = ask(&sb, &["--continue", "-p", "next"]);
    assert!(sent.contains("alpha body") && !sent.contains("changed body"), "{sent}");
}
