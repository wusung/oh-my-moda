//! D-114（REQ-293 A、B 節）：互動模式的資料夾信任對話框。
#![cfg(unix)]

use crate::d114_support::pty::{Pty, DOWN, ENTER, ESC, UP};
use crate::d114_support::*;
use std::time::{Duration, Instant};
use crate::d114_support;

/// 專案與使用者都有 hook、statusLine，repo 另設 `core.fsmonitor`。
fn loaded_repo() -> Sandbox {
    let sb = Sandbox::new();
    sb.repo("proj");
    sb.fsmonitor("proj");
    sb.write("proj/.claude/settings.json", &sb.commands_json("project"));
    sb.write("home/.ommd/settings.json", &sb.commands_json("user"));
    sb
}

#[test]
fn ac01_empty_folder_asks_and_defaults_to_no() {
    for args in [
        &[][..],
        &["--permission-mode", "bypassPermissions"],
        &["--safe-mode"],
        &["--dangerously-skip-permissions"],
    ] {
        let sb = Sandbox::new();
        let mut pty = Pty::start(&sb, args);
        pty.wait_dialog(DIALOG);
        let text = pty.text();
        assert!(text.contains("❯ No, exit"), "{args:?}: {text}");
        assert!(text.contains(&sb.path("proj").display().to_string()), "{text}");
        assert!(text.contains("Files here can run code without asking."), "{text}");
        pty.send(ENTER);
        assert_eq!(pty.exit_code(), Some(1), "{args:?}: {}", pty.text());
        assert!(!pty.text().contains(READY));
    }
}

/// 對照組：受信任時標記檔都會出現。專案的 hooks 與使用者的 hooks 合併，`statusLine` 以專案為準。
#[test]
fn ac02_nothing_runs_while_the_dialog_is_open() {
    let sb = loaded_repo();
    sb.trust(&["proj"]);
    let mut pty = Pty::start(&sb, &["hi"]);
    wait_for("對照組的標記檔", || {
        pty.text();
        ["fsmonitor", "project-hook", "project-status", "user-hook"].iter().all(|m| sb.mark(m).exists())
    });
    drop(pty);

    let sb = loaded_repo();
    let mut pty = Pty::start(&sb, &["hi"]);
    pty.wait_dialog(DIALOG);
    std::thread::sleep(Duration::from_secs(5));
    assert!(pty.running());
    assert_eq!((sb.marks(), sb.hits()), (vec![], 0), "{}", pty.text());
}

#[test]
fn ac03_no_and_cancel_leave_nothing_behind() {
    for (key, code) in [(ENTER, 1), (ESC, 0), (&b"\x03"[..], 0)] {
        let sb = loaded_repo();
        let mut pty = Pty::start(&sb, &["hi"]);
        pty.wait_dialog(DIALOG);
        pty.send(key);
        assert_eq!(pty.exit_code(), Some(code), "{key:?}: {}", pty.text());
        let text = pty.text().replace('\r', "");
        let expected = format!("{NOT_STARTED}\nRun ommd again and choose Yes, or run it in another folder.\n");
        assert!(text.contains(&expected), "{text}");
        assert_eq!((sb.marks(), sb.trust_list(), sb.hits()), (vec![], String::new(), 0));
    }
}

#[test]
fn ac04_yes_is_remembered() {
    let sb = loaded_repo();
    let mut pty = Pty::start(&sb, &[]);
    pty.wait_dialog(DIALOG);
    pty.choose_yes();
    pty.wait_text(READY);
    wait_for("statusLine 執行", || {
        pty.text();
        sb.mark("project-status").exists()
    });
    assert_eq!(sb.trust_list(), format!("{}\n", sb.path("proj").display()));
    drop(pty);
    let mut again = Pty::start(&sb, &[]);
    again.wait_text(READY);
    assert!(!again.text().contains(DIALOG));
}

#[test]
fn ac05_repo_root_covers_subfolders_and_worktrees() {
    let mut sb = Sandbox::new();
    sb.repo("proj");
    sb.git("proj", &["worktree", "add", "-q", "-b", "side", "../tree"]);
    sb.cwd("proj/sub");
    let mut pty = Pty::start(&sb, &[]);
    pty.wait_dialog(DIALOG);
    let shown = pty.text();
    assert!(shown.contains(&sb.path("proj").display().to_string()) && !shown.contains("proj/sub"), "{shown}");
    pty.choose_yes();
    pty.wait_text(READY);
    drop(pty);
    for dir in ["proj", "proj/other", "tree"] {
        sb.cwd(dir);
        let mut pty = Pty::start(&sb, &[]);
        pty.wait_text(READY);
        assert!(!pty.text().contains(DIALOG), "{dir}");
    }
}

#[test]
fn ac06_parent_trust_does_not_cover_nested_repo() {
    let mut sb = Sandbox::new();
    sb.trust(&["proj"]);
    sb.repo("proj/repo");
    sb.cwd("proj/plain");
    let mut pty = Pty::start(&sb, &[]);
    pty.wait_text(READY);
    assert!(!pty.text().contains("Trust this folder"), "{}", pty.text());
    drop(pty);
    sb.cwd("proj/repo");
    let mut pty = Pty::start(&sb, &[]);
    pty.wait_dialog(DIALOG);
    assert!(pty.text().contains("No, exit"));
}

/// 只信任上層；專案設定有 `allow` 與 `statusLine`。
fn parent_only() -> Sandbox {
    let mut sb = Sandbox::new();
    sb.trust(&["proj"]);
    sb.cwd("proj/sub");
    let settings = serde_json::json!({
        "permissions": {"allow": ["Bash(mkdir:*)"]},
        "statusLine": {"type": "command", "command": sb.touch("project-status")},
    });
    sb.write("proj/sub/.claude/settings.json", &settings.to_string());
    sb
}

#[test]
fn ac07_parent_only_no_continues_without_allow() {
    let sb = parent_only();
    let mut pty = Pty::start(&sb, &[RUN_MKDIR]);
    pty.wait_dialog(PARENT_DIALOG);
    let text = pty.text();
    assert!(text.contains("❯ No, continue without its permissions"), "{text}");
    assert!(text.contains("Yes lets it pre-approve tools."), "{text}");
    pty.send(ENTER);
    wait_for("statusLine 執行", || {
        pty.text();
        sb.mark("project-status").exists()
    });
    let command = format!("mkdir {}", sb.made().display());
    pty.wait_text(&command);
    std::thread::sleep(Duration::from_secs(1));
    assert!(pty.running() && !sb.made().exists(), "應停在核准詢問：{}", pty.text());
    assert_eq!(sb.trust_list(), format!("{}\n", sb.path("proj").display()), "不得記錄");
}

#[test]
fn ac07_parent_only_yes_and_escape() {
    let sb = parent_only();
    let mut pty = Pty::start(&sb, &[RUN_MKDIR]);
    pty.wait_dialog(PARENT_DIALOG);
    pty.send(ESC);
    assert_eq!(pty.exit_code(), Some(0), "{}", pty.text());
    assert_eq!((sb.hits(), sb.marks()), (0, vec![]));

    let mut pty = Pty::start(&sb, &[RUN_MKDIR]);
    pty.wait_dialog(PARENT_DIALOG);
    pty.choose_yes();
    wait_for("mkdir 不需核准", || {
        pty.text();
        sb.made().exists()
    });
    assert!(sb.trust_list().contains(&format!("{}\n", sb.path("proj/sub").display())));
}

#[test]
fn ac08_home_is_trusted_for_the_session_only() {
    let mut sb = Sandbox::new();
    sb.cwd("home");
    for _ in 0..2 {
        let mut pty = Pty::start(&sb, &[]);
        pty.wait_dialog(DIALOG);
        assert!(pty.text().contains("This is your home folder, so Yes lasts for this session only."));
        pty.choose_yes();
        pty.wait_text(READY);
        assert_eq!(sb.trust_list(), "");
    }
}

#[test]
fn ac14_without_a_terminal_it_fails_fast() {
    let sb = Sandbox::new();
    let started = Instant::now();
    let r = sb.run(&[]);
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!((r.code, r.stderr), (Some(1), no_terminal_text(&sb.path("proj"))));
    let r = sb.run(&["hi"]);
    assert_eq!((r.code, sb.hits()), (Some(1), 0), "{}", r.stderr);
}

#[test]
fn ac16_worktree_is_not_created_before_trust() {
    let sb = Sandbox::new();
    sb.repo("proj");
    let mut pty = Pty::start(&sb, &["--worktree", "side"]);
    pty.wait_dialog(DIALOG);
    pty.send(ENTER);
    assert_eq!(pty.exit_code(), Some(1), "{}", pty.text());
    assert!(!sb.path("proj/.ommd-worktrees").exists());
    assert!(!sb.path("proj/.git/refs/heads/side").exists());

    let mut pty = Pty::start(&sb, &["--worktree", "side"]);
    pty.wait_dialog(DIALOG);
    pty.choose_yes();
    pty.wait_text(READY);
    assert!(sb.path("proj/.ommd-worktrees/side/a.txt").exists());
}

#[test]
fn ac17_mcp_servers_wait_for_trust() {
    let sb = Sandbox::new();
    let server = serde_json::json!({"mcpServers": {"probe": {"command": "sh", "args": ["-c", sb.touch("mcp")]}}});
    sb.write("proj/.mcp.json", &server.to_string());
    sb.write("proj/.claude/settings.json", r#"{"enableAllProjectMcpServers": true}"#);
    let mut pty = Pty::start(&sb, &[]);
    pty.wait_dialog(DIALOG);
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!(sb.marks(), Vec::<String>::new());
    let r = sb.run(&["-p", "hi"]);
    assert_eq!((r.code, sb.marks()), (Some(0), vec![]), "{}", r.stderr);
}

#[test]
fn ac18_early_keys_and_wraparound_are_not_consent() {
    let sb = Sandbox::new();
    let mut pty = Pty::sized(&sb, &[], 40, 200, b"\x1b[B\r\n");
    pty.wait_dialog(DIALOG);
    std::thread::sleep(Duration::from_millis(500));
    assert!(pty.running(), "先前的按鍵不得當成回答：{}", pty.text());
    pty.send(UP);
    pty.send(ENTER);
    assert_eq!(pty.exit_code(), Some(1), "{}", pty.text());
    assert_eq!(sb.trust_list(), "");
}

#[test]
fn ac19_folder_name_is_escaped() {
    let mut sb = Sandbox::new();
    sb.cwd("evil\x1b[2J\x1b]0;pwn\x07dir");
    let mut pty = Pty::start(&sb, &[]);
    pty.wait_dialog(DIALOG);
    let text = pty.text();
    assert!(text.contains(r"evil\x1b[2J\x1b]0;pwn\x07dir"), "{text:?}");
    assert!(!text.contains("evil\x1b"), "{text:?}");
}

#[test]
fn ac20_argument_errors_come_first() {
    let cases: [(&[&str], i32); 6] = [
        (&["--max-turns", "1", "hi"], 2),
        (&["--output-format", "yaml", "hi"], 1),
        (&["--include-partial-messages", "hi"], 2),
        (&["--continue", "--resume", "x"], 2),
        (&["--pr", "12"], 2),
        (&["--session-id", "nope"], 2),
    ];
    for (args, code) in cases {
        let sb = Sandbox::new();
        let mut pty = Pty::start(&sb, args);
        assert_eq!(pty.exit_code(), Some(code), "{args:?}: {}", pty.text());
        assert!(!pty.text().contains(DIALOG), "{args:?}");
    }
}

#[test]
fn ac28_subcommands_do_not_ask() {
    for args in [&["import", "codex", "--dry-run"][..], &["doctor"], &["--list-models"], &["agents"], &["mcp", "list"]] {
        let sb = Sandbox::new();
        let mut pty = Pty::start(&sb, args);
        pty.exit_code();
        assert!(!pty.text().contains("Trust this folder"), "{args:?}: {}", pty.text());
    }
    let sb = Sandbox::new();
    let mut pty = Pty::start(&sb, &["setup-token"]);
    pty.wait_until("憑證提示", |t| !t.trim().is_empty());
    assert!(!pty.text().contains("Trust this folder"));
}

/// FR-293-05：高度不足時不接受 Yes；放大後可以作答。
#[test]
fn small_terminal_does_not_accept_yes() {
    let sb = Sandbox::new();
    let mut pty = Pty::sized(&sb, &[], 4, 200, b"");
    pty.wait_text("Enlarge");
    pty.send(DOWN);
    pty.send(ENTER);
    std::thread::sleep(Duration::from_millis(500));
    assert!(pty.running(), "{}", pty.text());
    assert_eq!(sb.trust_list(), "");
    pty.resize(40, 200);
    pty.wait_dialog(DIALOG);
    pty.choose_yes();
    pty.wait_text(READY);
}

/// FR-293-06：寫入失敗時本次仍視為信任，並印一行警告。
#[test]
fn failed_write_still_trusts_this_run() {
    let sb = Sandbox::new();
    sb.write("home/.config/ommd", "not a directory");
    let mut pty = Pty::start(&sb, &[]);
    pty.wait_dialog(DIALOG);
    pty.choose_yes();
    pty.wait_text(READY);
    assert!(pty.text().contains("could not save"), "{}", pty.text());
}
