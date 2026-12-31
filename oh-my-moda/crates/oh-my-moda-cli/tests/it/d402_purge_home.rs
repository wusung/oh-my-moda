//! D-402：`HOME` 不是絕對路徑時 `ommd purge` 什麼都不做。
//!
//! 修正前這些案例會指向真實家目錄，所以參數固定為 `--dry-run`，不得加上 `-y` 或 `-i`。
#![cfg(target_os = "linux")]

use crate::sa344_support::{shown, Sandbox};
use std::process::Output;

/// 沙盒內有一個專案的逐字稿。
fn seeded() -> Sandbox {
    let sb = Sandbox::new();
    let key: String = sb.text("work/app").chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    sb.write(&format!("home/.claude/projects/{key}/transcripts/t.jsonl"), "{}\n");
    sb
}

/// `home` 為 `None` 時不設定 `HOME`。cwd 是沙盒根目錄。
fn dry_run(sb: &Sandbox, home: Option<&str>) -> Output {
    let mut cmd = sb.command(".", &["purge", "--dry-run", "work/app"]);
    match home {
        Some(home) => cmd.env("HOME", home),
        None => cmd.env_remove("HOME"),
    };
    cmd.output().unwrap()
}

#[test]
fn a_home_that_is_not_absolute_is_refused() {
    let sb = seeded();
    let before = sb.snapshot();
    for home in [None, Some(""), Some("home")] {
        let out = dry_run(&sb, home);
        let text = shown(&out);
        assert_eq!(out.status.code(), Some(1), "{home:?}: {text}");
        assert!(text.contains("HOME is not an absolute path") && !text.contains("Would delete"), "{home:?}: {text}");
    }
    assert_eq!(sb.snapshot(), before);
    // 對照：正常的 HOME 會列出項目。
    let out = dry_run(&sb, Some(&sb.text("home")));
    assert!(out.status.success() && shown(&out).contains("Would delete"), "{out:?}");
}
