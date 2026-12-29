//! SA-355（REQ-316 FR-316-10～14、AC-316-11～13）：Bash 的「不再詢問」規則，端到端在 PTY 上驗證。
//!
//! 命令用 `./mytool`（測試專用腳本，每次執行把參數附加到 `runs.txt`）。模型是 stub；
//! 「不詢問」以 `runs.txt` 行數與 `❯ 1.` 選單是否出現判斷；`pwn` 不存在代表未執行。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::Term;
use crate::d217_support::stub::{bash, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::json;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;

const SIZE: (u16, u16) = (100, 40);
const SAVE_LABEL: &str = "Yes, and don't ask again for: ./mytool x *";

fn has(s: &Screen, text: &str) -> bool {
    s.lines().iter().any(|l| l.contains(text))
}

fn wait_menu(term: &Term) {
    term.wait("核准選單", |s| has(s, "❯ 1.") && has(s, "esc to cancel"));
}

/// `dir/mytool`：把參數附加到 `dir/runs.txt`。
fn install_mytool(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    let path = dir.join("mytool");
    std::fs::write(&path, "#!/bin/sh\necho \"$@\" >> runs.txt\n").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn runs(dir: &Path) -> usize {
    std::fs::read_to_string(dir.join("runs.txt")).map(|s| s.lines().count()).unwrap_or(0)
}

fn write_local(sb: &Sandbox, allow: &[&str]) {
    let dir = sb.path("proj/.claude");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("settings.local.json"), json!({"permissions": {"allow": allow}}).to_string()).unwrap();
}

/// 每個回合：一次 bash 工具呼叫，之後結束文字。
fn turns(commands: &[String]) -> Vec<Reply> {
    commands
        .iter()
        .enumerate()
        .flat_map(|(i, c)| [Reply::Json(vec![bash(&format!("b{i}"), c)]), Reply::Json(vec![text(&format!("done{i}"))])])
        .collect()
}

/// `setup` 建立檔案並回傳每個回合的命令（外部目錄的絕對路徑要在建立後才知道）。
fn start(setup: impl FnOnce(&Sandbox) -> Vec<String>) -> (Sandbox, Term, Arc<Stub>) {
    let sb = Sandbox::new();
    install_mytool(&sb.path("proj"));
    let commands = setup(&sb);
    let (stub, stub_port) = Stub::start(turns(&commands));
    let term = Term::start(&sb, stub_port, SIZE, &[]);
    (sb, term, stub)
}

fn owned(commands: &[&str]) -> Vec<String> {
    commands.iter().map(|c| c.to_string()).collect()
}

/// 送出第 `n` 回合的使用者訊息（第一回合用 `go`，之後用 `again`）。
fn send_turn(term: &mut Term, first: bool) {
    term.send(if first { "go\r" } else { "again\r" });
}

/// AC-316-12：選第 2 項後，同一條規則的其他參數不詢問；其他子命令仍詢問；存檔內容正確。
#[test]
fn save_option_skips_the_same_program_and_subcommand_only() {
    let (sb, mut term, _stub) = start(|_| owned(&["./mytool x a", "./mytool x b", "./mytool y c"]));
    let dir = sb.path("proj");
    send_turn(&mut term, true);
    wait_menu(&term);
    assert!(has(&term.screen(), SAVE_LABEL), "第 2 項文字應列出規則");
    term.send("2");
    term.wait_done(1);
    assert_eq!(runs(&dir), 1);
    send_turn(&mut term, false);
    term.wait_done(2);
    assert_eq!(runs(&dir), 2, "同一條規則的 `./mytool x b` 不應詢問");
    assert!(!has(&term.screen(), "❯ 1."), "第二回合不得出現選單");
    send_turn(&mut term, false);
    wait_menu(&term);
    assert!(!has(&term.screen(), "don't ask again for: ./mytool y"), "對照組：子命令不同的 `./mytool y` 仍詢問");
    term.send("1");
    term.wait_done(3);
    assert_eq!(runs(&dir), 3);
    let saved = std::fs::read_to_string(sb.path("proj/.claude/settings.local.json")).unwrap();
    assert!(saved.contains("Bash(./mytool x *)") && !saved.contains("./mytool y"), "{saved}");
}

/// AC-316-12 重新啟動：規則已存在的設定檔（重新啟動後的狀態）下，相同命令直接執行。
#[test]
fn saved_rule_applies_after_restart() {
    let (sb, mut term, _stub) = start(|sb| {
        write_local(sb, &["Bash(./mytool x *)"]);
        owned(&["./mytool x c"])
    });
    send_turn(&mut term, true);
    term.wait_done(1);
    assert_eq!(runs(&sb.path("proj")), 1);
    assert!(!has(&term.screen(), "❯ 1."), "存檔後重新啟動，不應詢問");
}

/// AC-316-13：allow 為 `Bash(./mytool x *)` 時，接其他命令的寫法全部詢問；拒絕（Ctrl+D）後 `pwn` 不存在。
#[test]
fn appended_commands_are_asked_and_not_run() {
    let cases = [
        "./mytool x a && touch pwn",
        "./mytool x a; touch pwn",
        "./mytool x a | tee pwn",
        "./mytool x a & touch pwn",
        "./mytool x a > pwn",
        "./mytool x a\ntouch pwn",
        "./mytool x \"$(touch pwn)\"",
    ];
    let (sb, mut term, _stub) = start(|sb| {
        write_local(sb, &["Bash(./mytool x *)"]);
        owned(&cases)
    });
    for i in 0..cases.len() {
        send_turn(&mut term, i == 0);
        wait_menu(&term);
        term.send("\x04");
        term.wait_done(i + 1);
    }
    assert!(!sb.path("proj/pwn").exists(), "拒絕後 pwn 不得產生");
}

/// 對照組：同樣的 `./mytool x a && touch pwn`，選 `Yes` 時 `pwn` 會出現。
#[test]
fn yes_on_the_appended_command_runs_it() {
    let (sb, mut term, _stub) = start(|sb| {
        write_local(sb, &["Bash(./mytool x *)"]);
        owned(&["./mytool x a && touch pwn"])
    });
    send_turn(&mut term, true);
    wait_menu(&term);
    term.send("1");
    term.wait_done(1);
    assert!(sb.path("proj/pwn").exists(), "對照組：選 Yes 後 pwn 應產生");
}

/// AC-316-11：不提供「不再詢問」的類別沒有該選項；正向對照是可提供的 `./mytool x a`。
#[test]
fn categories_without_a_save_option_show_yes_and_no_only() {
    let no_save = [
        "./mytool x $(echo a)",
        "./mytool x $HOME2",
        "eval ./mytool x a",
        "touch pwn",
        "./mytool x a > out.txt",
        "./mytool a1 && ./mytool a2 && ./mytool a3 && ./mytool a4 && ./mytool a5 && ./mytool a6",
    ];
    let (_sb, mut term, _stub) = start(|_| {
        let mut all = vec!["./mytool x a"];
        all.extend(no_save);
        owned(&all)
    });
    send_turn(&mut term, true);
    wait_menu(&term);
    assert!(has(&term.screen(), SAVE_LABEL), "對照組：可提供的命令有第 2 項");
    term.send("\x04");
    term.wait_done(1);
    for (i, command) in no_save.iter().enumerate() {
        send_turn(&mut term, false);
        wait_menu(&term);
        assert!(!has(&term.screen(), "don't ask again"), "不應提供第 2 項：{command}");
        term.send("\x04");
        term.wait_done(i + 2);
    }
}

/// 外部目錄的 `cd`：選第 2 項後，同一個 `cd <目錄> && ./mytool x` 不再詢問；另一個外部目錄仍詢問，拒絕後不執行。
#[test]
fn external_cd_rule_skips_only_that_directory() {
    let (sb, mut term, _stub) = start(|sb| {
        install_mytool(&sb.path("ext"));
        install_mytool(&sb.path("other"));
        let ext = sb.path("ext");
        let other = sb.path("other");
        vec![
            format!("cd {} && ./mytool x a", ext.display()),
            format!("cd {} && ./mytool x b", ext.display()),
            format!("cd {} && ./mytool x c", other.display()),
        ]
    });
    let ext = sb.path("ext");
    let other = sb.path("other");
    send_turn(&mut term, true);
    wait_menu(&term);
    assert!(has(&term.screen(), &format!("cd {}, ./mytool x *", ext.display())), "第 2 項應列出 cd 與規則");
    term.send("2");
    term.wait_done(1);
    assert_eq!(runs(&ext), 1);
    send_turn(&mut term, false);
    term.wait_done(2);
    assert_eq!(runs(&ext), 2, "同一外部目錄不再詢問");
    send_turn(&mut term, false);
    wait_menu(&term);
    term.send("\x04");
    term.wait_done(3);
    assert_eq!(runs(&other), 0, "拒絕後 other 不得執行");
}
