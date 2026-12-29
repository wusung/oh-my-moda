//! SA-355（REQ-316 FR-316-10～16、AC-316-11～14）：Bash 的「不再詢問」規則，端到端在 PTY 上驗證。
//!
//! 命令用 `./mytool`（測試專用腳本，每次執行把參數附加到 `runs.txt`）。模型是 stub；
//! 「不詢問」以 `runs.txt` 行數與 `❯ 1.` 選單是否出現判斷；`pwn` 不存在代表未執行。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::Term;
use crate::d217_support::stub::{bash, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command as Process;
use std::sync::Arc;

const SIZE: (u16, u16) = (100, 40);
const SAVE_LABEL: &str = "Yes, and don't ask again for: ./mytool x *";

fn has(s: &Screen, text: &str) -> bool {
    s.lines().iter().any(|l| l.contains(text))
}

fn wait_menu(term: &Term) {
    term.wait("核准選單", |s| has(s, "❯ 1.") && has(s, "esc to cancel"));
}

fn no_menu(term: &Term) {
    assert!(!has(&term.screen(), "❯ 1."), "不應出現選單");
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

fn settings_file(sb: &Sandbox) -> std::path::PathBuf {
    sb.path("proj/.claude/settings.local.json")
}

fn write_local(sb: &Sandbox, allow: &[&str]) {
    write_raw(sb, &json!({"permissions": {"allow": allow}}).to_string());
}

fn write_raw(sb: &Sandbox, text: &str) {
    std::fs::create_dir_all(sb.path("proj/.claude")).unwrap();
    std::fs::write(settings_file(sb), text).unwrap();
}

/// 每個回合：一次 bash 工具呼叫，之後結束文字。
fn turns(commands: &[String]) -> Vec<Reply> {
    commands
        .iter()
        .enumerate()
        .flat_map(|(i, c)| [Reply::Json(vec![bash(&format!("b{i}"), c)]), Reply::Json(vec![text(&format!("done{i}"))])])
        .collect()
}

fn owned(commands: &[&str]) -> Vec<String> {
    commands.iter().map(|c| c.to_string()).collect()
}

/// 啟動一個互動行程；`cwd` 為 None 時在 `proj`。
fn launch(sb: &Sandbox, cwd: Option<&Path>, commands: &[String]) -> (Term, Arc<Stub>) {
    let (stub, port) = Stub::start(turns(commands));
    let mut cmd = sb.command(port, &["--interactive"]);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    (Term::spawn(cmd, SIZE), stub)
}

/// 沙盒的 `proj` 內建立 `mytool`，`setup` 回傳每個回合的命令。
fn start(setup: impl FnOnce(&Sandbox) -> Vec<String>) -> (Sandbox, Term, Arc<Stub>) {
    let sb = Sandbox::new();
    install_mytool(&sb.path("proj"));
    let commands = setup(&sb);
    let (term, stub) = launch(&sb, None, &commands);
    (sb, term, stub)
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Process::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

/// AC-316-12：選第 2 項後，同一條規則的其他參數不詢問；其他子命令仍詢問；存檔內容正確。
#[test]
fn save_option_skips_the_same_program_and_subcommand_only() {
    let (sb, mut term, _stub) = start(|_| owned(&["./mytool x a", "./mytool x b", "./mytool y c"]));
    let dir = sb.path("proj");
    term.send("go\r");
    wait_menu(&term);
    assert!(has(&term.screen(), SAVE_LABEL), "第 2 項文字應列出規則");
    term.send("2");
    term.wait_done(1);
    assert_eq!(runs(&dir), 1);
    term.send("again\r");
    term.wait_done(2);
    assert_eq!(runs(&dir), 2, "同一條規則的 `./mytool x b` 不應詢問");
    no_menu(&term);
    term.send("more\r");
    wait_menu(&term);
    assert!(has(&term.screen(), "don't ask again for: ./mytool y *"), "`./mytool y` 也可以提供第 2 項");
    assert_eq!(runs(&dir), 2, "選單出現前 `./mytool y` 未執行");
    term.send("1");
    term.wait_done(3);
    assert_eq!(runs(&dir), 3);
    let saved = std::fs::read_to_string(settings_file(&sb)).unwrap();
    assert!(saved.contains("Bash(./mytool x *)") && !saved.contains("./mytool y"), "{saved}");
}

/// AC-316-12 重新啟動：第一個行程選第 2 項並結束；同一個沙盒啟動第二個行程，同一規則不詢問，其他子命令仍詢問。
#[test]
fn saved_rule_applies_after_a_real_restart() {
    let (sb, mut term, _stub) = start(|_| owned(&["./mytool x a"]));
    term.send("go\r");
    wait_menu(&term);
    term.send("2");
    term.wait_done(1);
    drop(term);
    let (mut term, _stub) = launch(&sb, None, &owned(&["./mytool x b", "./mytool y c"]));
    term.send("go\r");
    term.wait_done(1);
    assert_eq!(runs(&sb.path("proj")), 2, "重新啟動後同一規則不詢問");
    no_menu(&term);
    term.send("again\r");
    wait_menu(&term);
    term.send("\x04");
    term.wait_done(2);
    assert_eq!(runs(&sb.path("proj")), 2, "對照組：`./mytool y` 仍詢問，拒絕後不執行");
}

/// AC-316-12 子目錄與 worktree：在子目錄選第 2 項，從 worktree 啟動的新行程同一規則不詢問；規則寫在主 checkout。
#[test]
fn saved_rule_applies_from_a_subdirectory_and_a_worktree() {
    let sb = Sandbox::new();
    let proj = sb.path("proj");
    install_mytool(&proj);
    git(&proj, &["init", "-q"]);
    git(&proj, &["commit", "-q", "--allow-empty", "-m", "init"]);
    let sub = proj.join("sub");
    install_mytool(&sub);
    let wt = sb.path("wt");
    git(&proj, &["worktree", "add", "-q", wt.to_str().unwrap(), "-b", "wt-branch"]);
    install_mytool(&wt);

    let (mut term, _stub) = launch(&sb, Some(&sub), &owned(&["./mytool x a"]));
    term.send("go\r");
    wait_menu(&term);
    term.send("2");
    term.wait_done(1);
    assert_eq!(runs(&sub), 1);
    drop(term);
    assert!(std::fs::read_to_string(settings_file(&sb)).unwrap().contains("Bash(./mytool x *)"), "規則寫在主 checkout");

    let (mut term, _stub) = launch(&sb, Some(&wt), &owned(&["./mytool x b"]));
    term.send("go\r");
    term.wait_done(1);
    assert_eq!(runs(&wt), 1, "worktree 啟動的同一規則不詢問");
    no_menu(&term);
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
        if i == 0 {
            term.send("go\r");
        } else {
            term.send("again\r");
        }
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
    term.send("go\r");
    wait_menu(&term);
    term.send("1");
    term.wait_done(1);
    assert!(sb.path("proj/pwn").exists(), "對照組：選 Yes 後 pwn 應產生");
}

/// AC-316-13：規則範圍內的串接（`&&`）與 `2>&1` 不詢問；對照組是上一例的寫入與附加命令。
#[test]
fn chained_same_rule_and_stderr_redirect_do_not_ask() {
    let (sb, mut term, _stub) = start(|sb| {
        write_local(sb, &["Bash(./mytool x *)"]);
        owned(&["./mytool x a && ./mytool x b", "./mytool x c 2>&1"])
    });
    term.send("go\r");
    term.wait_done(1);
    no_menu(&term);
    assert_eq!(runs(&sb.path("proj")), 2, "`&&` 的兩段都執行");
    term.send("again\r");
    term.wait_done(2);
    no_menu(&term);
    assert_eq!(runs(&sb.path("proj")), 3, "`2>&1` 不算寫入");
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
    let mut all = vec!["./mytool x a"];
    all.extend(no_save);
    let (_sb, mut term, _stub) = start(|_| owned(&all));
    term.send("go\r");
    wait_menu(&term);
    assert!(has(&term.screen(), SAVE_LABEL), "對照組：可提供的命令有第 2 項");
    term.send("\x04");
    term.wait_done(1);
    for (i, command) in no_save.iter().enumerate() {
        term.send("again\r");
        wait_menu(&term);
        assert!(!has(&term.screen(), "don't ask again"), "不應提供第 2 項：{command}");
        term.send("\x04");
        term.wait_done(i + 2);
    }
}

/// AC-316-14：目錄唯讀時照樣執行、顯示未存檔的警告，本次會話不再詢問同一命令。
#[test]
fn read_only_settings_dir_runs_warns_and_stays_allowed_for_the_session() {
    let (sb, mut term, _stub) = start(|sb| {
        let dir = sb.path("proj/.claude");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
        owned(&["./mytool x a", "./mytool x b"])
    });
    let dir = sb.path("proj");
    term.send("go\r");
    wait_menu(&term);
    term.send("2");
    term.wait_done(1);
    assert_eq!(runs(&dir), 1, "照樣執行");
    term.wait("未存檔的警告", |s| has(s, "未存檔"));
    term.send("again\r");
    term.wait_done(2);
    assert_eq!(runs(&dir), 2, "本次會話不再詢問");
    no_menu(&term);
    // 測試結束前恢復權限，讓暫存目錄可以刪除。
    let mut perms = std::fs::metadata(sb.path("proj/.claude")).unwrap().permissions();
    perms.set_mode(0o755);
    let _ = std::fs::set_permissions(sb.path("proj/.claude"), perms);
}

/// 啟動前就是 `{bad`：選單沒有 `don't ask again` 與 auto，按 `1` 執行一次，第二個回合仍詢問，檔案不變。
#[test]
fn invalid_settings_before_startup_no_save_and_no_auto() {
    let (sb, mut term, _stub) = start(|sb| {
        write_raw(sb, "{bad");
        owned(&["./mytool x a", "./mytool x b"])
    });
    term.send("go\r");
    wait_menu(&term);
    assert!(!has(&term.screen(), "don't ask again"), "啟動前 {bad 不得提供不要再詢問");
    assert!(!has(&term.screen(), "switch to auto mode"), "啟動前 {bad 不得提供切換 auto");
    term.send("1");
    term.wait_done(1);
    assert_eq!(runs(&sb.path("proj")), 1, "按 1 執行一次");
    term.send("again\r");
    wait_menu(&term);
    assert!(!has(&term.screen(), "auto mode on"), "狀態列沒有 auto mode on");
    assert_eq!(std::fs::read_to_string(settings_file(&sb)).unwrap(), "{bad", "原檔不得覆寫");
}

/// 啟動後才變成 `{bad`（AC-316-14）：正常啟動，選單出現後把檔案改寫成 `{bad`，按 `2` → 執行一次、顯示警告、檔案仍 {bad、第二回合不詢問。
#[test]
fn invalid_settings_after_menu_runs_warns_and_stays_allowed_for_session() {
    let sb = Sandbox::new();
    install_mytool(&sb.path("proj"));
    let (_stub, port) = Stub::start(turns(&owned(&["./mytool x a", "./mytool x b"])));
    let mut cmd = sb.command(port, &["--interactive"]);
    let mut term = Term::spawn(cmd, SIZE);

    term.send("go\r");
    wait_menu(&term);
    write_raw(&sb, "{bad"); // 選單出現後把檔案改寫成 {bad
    term.send("2");
    term.wait_done(1);
    assert_eq!(runs(&sb.path("proj")), 1, "按 2 執行一次");
    term.wait("未存檔的警告", |s| has(s, "未存檔"));
    assert_eq!(std::fs::read_to_string(settings_file(&sb)).unwrap(), "{bad", "原檔不得覆寫");
    term.send("again\r");
    term.wait_done(2);
    assert_eq!(runs(&sb.path("proj")), 2, "本次會話不再詢問");
    no_menu(&term);
}

/// AC-316-14：存檔保留其他欄位，規則只存一條。
#[test]
fn saving_keeps_other_fields_and_stores_the_rule_once() {
    let (sb, mut term, _stub) = start(|sb| {
        write_raw(sb, &json!({"other": 1, "permissions": {"allow": ["Bash(echo hi)"]}}).to_string());
        owned(&["./mytool x a"])
    });
    term.send("go\r");
    wait_menu(&term);
    term.send("2");
    term.wait_done(1);
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(settings_file(&sb)).unwrap()).unwrap();
    assert_eq!(saved["other"], 1, "其他欄位保留");
    let allow = saved["permissions"]["allow"].as_array().unwrap();
    assert!(allow.iter().any(|r| r == "Bash(echo hi)"), "既有規則保留：{allow:?}");
    assert_eq!(allow.iter().filter(|r| *r == "Bash(./mytool x *)").count(), 1, "規則只一條：{allow:?}");
}

/// 對照組與 cd：選第 2 項後，同一個外部目錄的 `cd <目錄> && ./mytool x` 不再詢問；另一個外部目錄仍詢問，拒絕後不執行。
#[test]
fn external_cd_rule_skips_only_that_directory() {
    let (sb, mut term, _stub) = start(|sb| {
        install_mytool(&sb.path("ext"));
        install_mytool(&sb.path("other"));
        let (ext, other) = (sb.path("ext"), sb.path("other"));
        vec![
            format!("cd {} && ./mytool x a", ext.display()),
            format!("cd {} && ./mytool x b", ext.display()),
            format!("cd {} && ./mytool x c", other.display()),
        ]
    });
    let (ext, other) = (sb.path("ext"), sb.path("other"));
    term.send("go\r");
    wait_menu(&term);
    assert!(has(&term.screen(), &format!("cd {}, ./mytool x *", ext.display())), "第 2 項應列出 cd 與規則");
    term.send("2");
    term.wait_done(1);
    assert_eq!(runs(&ext), 1);
    term.send("again\r");
    term.wait_done(2);
    assert_eq!(runs(&ext), 2, "同一外部目錄不再詢問");
    term.send("more\r");
    wait_menu(&term);
    term.send("\x04");
    term.wait_done(3);
    assert_eq!(runs(&other), 0, "拒絕後 other 不得執行");
}
