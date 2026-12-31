//! D-401：`<key>` 是連結時 `ommd purge` 不穿過它刪除。
//!
//! 每個會真的刪除的案例執行前呼叫 `guard()`：`HOME` 與連結目標都在沙盒內。
#![cfg(target_os = "linux")]

use crate::sa344_support::{shown, Sandbox};
use std::fs;
use std::io::Write;
use std::os::unix::fs::symlink;
use std::process::Output;

const DATA: &str = "transcripts/t.jsonl";

fn projects(sb: &Sandbox, project: &str) -> String {
    let key: String = sb.text(project).chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    format!("home/.claude/projects/{key}")
}

/// `project` 的 `<key>` 是真目錄，內有一個逐字稿。回傳資料檔的相對路徑。
fn real(sb: &Sandbox, project: &str) -> String {
    let file = format!("{}/{DATA}", projects(sb, project));
    sb.write(&file, "{}\n");
    file
}

/// `<key>` 是指向 `elsewhere` 的連結。回傳目標內資料檔的相對路徑。
fn linked(sb: &Sandbox, project: &str) -> String {
    let file = format!("elsewhere/{DATA}");
    sb.write(&file, "{}\n");
    let key = sb.path(&projects(sb, project));
    fs::create_dir_all(key.parent().unwrap()).unwrap();
    symlink(sb.path("elsewhere"), key).unwrap();
    file
}

fn purge(sb: &Sandbox, args: &[&str]) -> Output {
    sb.guard();
    sb.run(args)
}

#[test]
fn a_linked_key_is_not_followed() {
    for (link, kept) in [(true, true), (false, false)] {
        let sb = Sandbox::new();
        let file = if link { linked(&sb, "work/app") } else { real(&sb, "work/app") };
        let out = purge(&sb, &["-y", "work/app"]);
        let text = shown(&out);
        assert_eq!(out.status.code(), Some(i32::from(link)), "{text}");
        assert_eq!(sb.path(&file).exists(), kept, "{text}");
        assert_eq!(text.contains("is a symbolic link"), link, "{text}");
    }
}

/// `--all`：另一個專案照常刪除。
#[test]
fn all_keeps_only_the_linked_project() {
    let sb = Sandbox::new();
    let (kept, gone) = (linked(&sb, "work/app"), real(&sb, "work/app-2"));
    sb.seed_state(&["work/app", "work/app-2"]);
    let out = purge(&sb, &["--all", "-y"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(sb.path(&kept).exists() && !sb.path(&gone).exists(), "{out:?}");
}

/// 末層目錄本身是連結時只刪連結。
#[test]
fn a_linked_subdirectory_loses_only_the_link() {
    let sb = Sandbox::new();
    sb.write("elsewhere/t.jsonl", "{}\n");
    let link = sb.path(&projects(&sb, "work/app")).join("transcripts");
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    symlink(sb.path("elsewhere"), &link).unwrap();
    let out = purge(&sb, &["-y", "work/app"]);
    assert!(out.status.success(), "{out:?}");
    assert!(link.symlink_metadata().is_err() && sb.path("elsewhere/t.jsonl").exists());
}

#[test]
fn interactive_yes_does_not_follow_the_link() {
    for link in [true, false] {
        let sb = Sandbox::new();
        let file = if link { linked(&sb, "work/app") } else { real(&sb, "work/app") };
        sb.guard();
        let mut child = sb.command(".", &["purge", "-i", "work/app"]).stdin(std::process::Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(b"y\n").unwrap();
        let out = child.wait_with_output().unwrap();
        assert_eq!(sb.path(&file).exists(), link, "{out:?}");
    }
}

#[test]
fn dry_run_marks_what_it_would_keep() {
    for link in [true, false] {
        let sb = Sandbox::new();
        let file = if link { linked(&sb, "work/app") } else { real(&sb, "work/app") };
        let before = sb.snapshot();
        let text = shown(&sb.run(&["--dry-run", "work/app"]));
        assert_eq!(text.contains("Would NOT delete"), link, "{text}");
        let count = if link { "Dry-run: 0 item(s)" } else { "Dry-run: 1 item(s)" };
        assert!(text.contains(count), "{text}");
        assert!(sb.path(&file).exists() && sb.snapshot() == before);
    }
}
