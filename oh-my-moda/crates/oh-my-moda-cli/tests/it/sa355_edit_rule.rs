//! SA-355（REQ-316 FR-316-12）：核准選單的 Bash 規則可在存檔前修改。在 PTY 上執行真正的 ommd，模型是本機 stub。
//!
//! 以 `./mytool`（把參數寫入 `runs.txt`）做為 Bash 目標，以標記檔判斷命令有沒有執行，以設定檔判斷規則有沒有存入。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::{flat, is_divider, Term};
use crate::d217_support::stub::{bash, text, Reply, Stub};
use crate::d217_support::{Sandbox, ESC, STEP};
use serde_json::{json, Value};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command as Process;
use std::sync::Arc;
use std::time::{Duration, Instant};

const SIZE: (u16, u16) = (100, 40);
const DOWN: &str = "\x1b[B";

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

/// 等到畫面出現「不再詢問」的儲存規則選項。
fn wait_save_rule(term: &Term) {
    term.wait("儲存規則選項", |s| {
        s.lines().iter().any(|l| l.contains("don't ask again for:"))
    });
}

/// 向下移動游標到儲存規則項，並打一個可見字元開始編輯。
fn start_edit_rule(term: &mut Term) {
    term.send(DOWN);
    term.wait("游標移到儲存規則項", |s| {
        s.lines().iter().any(|l| l.contains("❯ 2."))
    });
    term.send("x");
    term.wait("編輯中", |s| {
        s.lines().last().cloned().unwrap_or_default().contains("enter to submit")
    });
}

/// 退格清空輸入欄，再輸入新文字。
fn clear_and_type(term: &mut Term, text: &str) {
    for _ in 0..60 {
        term.send("\x7f");
    }
    term.send(text);
    term.wait("文字已輸入", |s| {
        s.lines().last().cloned().unwrap_or_default().contains("enter to submit")
    });
}

/// 開啟 PTY，停在第一個選單（有儲存規則選項）。
fn open(sb: &Sandbox, replies: Vec<Reply>) -> (Term, Arc<Stub>) {
    let (stub, port) = Stub::start(replies);
    let mut term = Term::start(sb, port, SIZE, &[]);
    term.send("go\r");
    wait_save_rule(&term);
    (term, stub)
}

/// 等第 `n` 個回合完成（出現 `· done `）。
fn wait_done(term: &Term, n: usize) {
    term.wait(&format!("第 {n} 個回合完成"), |s| {
        s.all().iter().filter(|l| l.contains(" · done ")).count() >= n
    });
}

/// #8：`./mytool x` 的規則 `Bash(./mytool x *)` 改為 `./mytool x`，存檔為 `Bash(./mytool x)`；
/// 之後 `./mytool x` 不詢問，`./mytool x b` 仍詢問。
#[test]
fn edit_rule_skips_exact_command_only() {
    let sb = Sandbox::new();
    install_mytool(&sb.path("proj"));
    let dir = sb.path("proj");

    let (mut term, stub) = open(&sb, vec![
        Reply::Json(vec![bash("b1", "./mytool x")]),
        Reply::Json(vec![text("done1")]),
        Reply::Json(vec![bash("b2", "./mytool x")]),
        Reply::Json(vec![text("done2")]),
        Reply::Json(vec![bash("b3", "./mytool x b")]),
        Reply::Json(vec![text("done3")]),
    ]);

    // Turn 1：編輯規則並送出
    start_edit_rule(&mut term);
    clear_and_type(&mut term, "./mytool x");
    term.send("\r");
    wait_done(&term, 1);
    assert_eq!(runs(&dir), 1, "規則修改後仍執行本次命令");
    let saved = std::fs::read_to_string(settings_file(&sb)).unwrap();
    assert!(saved.contains("Bash(./mytool x)"), "設定檔應存入 Bash(./mytool x)：{saved}");
    assert!(!saved.contains("./mytool x *"), "不應存入舊的 Bash(./mytool x *)：{saved}");

    // 對照：同一命令不再詢問
    term.send("again\r");
    wait_done(&term, 2);
    assert_eq!(runs(&dir), 2, "`./mytool x` 符合規則，不應詢問");

    // 對照：不同命令仍詢問
    term.send("again\r");
    wait_save_rule(&term);
    assert_eq!(runs(&dir), 2, "`./mytool x b` 選單出現前未執行");
    term.send("\x04"); // Ctrl+D 拒絕
    wait_done(&term, 3);
    assert_eq!(runs(&dir), 2, "拒絕後 `./mytool x b` 未執行");
}

/// #9：規則清空後 Enter，只核准這一次，不存檔；下一次相同命令仍詢問。
#[test]
fn empty_rule_runs_once_and_does_not_save() {
    let sb = Sandbox::new();
    install_mytool(&sb.path("proj"));
    let dir = sb.path("proj");

    let (mut term, stub) = open(&sb, vec![
        Reply::Json(vec![bash("b1", "./mytool x")]),
        Reply::Json(vec![text("done1")]),
        Reply::Json(vec![bash("b2", "./mytool x")]),
        Reply::Json(vec![text("done2")]),
    ]);

    // Turn 1：清空規則後送出
    start_edit_rule(&mut term);
    clear_and_type(&mut term, "");
    term.send("\r");
    wait_done(&term, 1);
    assert_eq!(runs(&dir), 1, "清空規則後仍執行本次命令");
    let saved = std::fs::read_to_string(settings_file(&sb)).unwrap();
    assert!(!saved.contains("Bash(./mytool"), "設定檔不應有新規則：{saved}");

    // 對照：下一次相同命令仍詢問
    term.send("again\r");
    wait_save_rule(&term);
    assert_eq!(runs(&dir), 1, "下一次 `./mytool x` 仍應詢問");
}

/// #10：語法無效的內容以及 `a), Read(/**` 都不執行、不存檔、詢問仍在；改正後可以送出。
#[test]
fn invalid_rule_stays_in_query() {
    let sb = Sandbox::new();
    install_mytool(&sb.path("proj"));
    let dir = sb.path("proj");

    let (mut term, stub) = open(&sb, vec![
        Reply::Json(vec![bash("b1", "./mytool x")]),
        Reply::Json(vec![text("done1")]),
    ]);

    // 輸入語法無效的內容
    start_edit_rule(&mut term);
    clear_and_type(&mut term, "a), Read(/**");
    term.send("\r");
    // 詢問仍在，沒有執行
    assert!(!sb.ran("x"), "無效規則不應執行");
    assert_eq!(runs(&dir), 0, "無效規則不應執行命令");
    // 畫面應有錯誤通知（notice）
    term.wait("錯誤通知", |s| {
        s.lines().iter().any(|l| l.contains("括號") || l.contains("無法解析"))
    });

    // 改正後可以送出
    clear_and_type(&mut term, "./mytool x");
    term.send("\r");
    wait_done(&term, 1);
    assert_eq!(runs(&dir), 1, "改正後應執行");
    let saved = std::fs::read_to_string(settings_file(&sb)).unwrap();
    assert!(saved.contains("Bash(./mytool x)"), "改正後應存入規則：{saved}");
}

/// #11：規則項打 `1`、`y` 變成規則文字，沒有選定；對照：游標在 `Yes` 時 `1` 立即選定。
#[test]
fn rule_item_typing_does_not_select() {
    let sb = Sandbox::new();
    install_mytool(&sb.path("proj"));
    let dir = sb.path("proj");

    let (mut term, stub) = open(&sb, vec![
        Reply::Json(vec![bash("b1", "./mytool x")]),
        Reply::Json(vec![text("done1")]),
    ]);

    // 規則項：打 `1` 應變成規則文字，不選定
    start_edit_rule(&mut term);
    term.send("1");
    term.wait("1 變成規則文字", |s| {
        s.lines().iter().any(|l| l.contains("./mytool x *1"))
    });
    // 沒有選定，選單仍在
    assert_eq!(stub.received(), 1, "打字不應送出選單");
    term.send("\x04"); // Ctrl+D 拒絕
    wait_done(&term, 1);
    assert_eq!(runs(&dir), 0, "拒絕後不應執行");

    // 對照：Yes 項打 `1` 立即選定
    let (mut term2, stub2) = open(&sb, vec![
        Reply::Json(vec![bash("b2", "./mytool x")]),
        Reply::Json(vec![text("done2")]),
    ]);
    term2.send("1");
    wait_done(&mut term2, 1);
    assert_eq!(runs(&dir), 1, "Yes 項打 1 應立即選定並執行");
    let _ = stub2;
}

/// #12：多條規則的命令，在該項打字，規則不變。
#[test]
fn multiple_rules_typing_does_not_change() {
    let sb = Sandbox::new();
    install_mytool(&sb.path("proj"));
    let dir = sb.path("proj");

    let (mut term, stub) = open(&sb, vec![
        Reply::Json(vec![bash("b1", "./mytool x && ./mytool y")]),
        Reply::Json(vec![text("done1")]),
    ]);

    // 選單應有兩條規則
    term.wait("兩條規則", |s| {
        s.lines().iter().any(|l| l.contains("./mytool x *, ./mytool y *"))
    });

    // 在儲存規則項打字，規則不變
    start_edit_rule(&mut term);
    term.send("a");
    term.wait("打字後規則不變", |s| {
        s.lines().iter().any(|l| l.contains("./mytool x *, ./mytool y *"))
    });
    assert_eq!(stub.received(), 1, "多條規則時打字不應送出");

    // 直接 Enter，應存入原規則
    term.send("\r");
    wait_done(&term, 1);
    assert_eq!(runs(&dir), 1, "多條規則應執行並存入");
    let saved = std::fs::read_to_string(settings_file(&sb)).unwrap();
    assert!(saved.contains("Bash(./mytool x *)"), "應存入 Bash(./mytool x *)：{saved}");
    assert!(saved.contains("Bash(./mytool y *)"), "應存入 Bash(./mytool y *)：{saved}");
    let _ = stub;
}

/// #13：開始編輯前貼上 `1`、一次送達 `1 more thing`，進草稿，沒有執行（AC-316-17 不退步）。
#[test]
fn paste_before_editing_goes_to_draft() {
    let sb = Sandbox::new();
    install_mytool(&sb.path("proj"));
    let dir = sb.path("proj");

    let (mut term, stub) = open(&sb, vec![
        Reply::Json(vec![bash("b1", "./mytool x")]),
        Reply::Json(vec![text("done1")]),
    ]);

    // 開始編輯前貼上 `1`
    term.send("\x1b[200~1\x1b[201~");
    term.wait("草稿提示", |s| {
        s.lines().last().cloned().unwrap_or_default().contains("Send or clear your message to answer")
    });
    assert_eq!(stub.received(), 1, "貼上前不應有新請求");
    assert_eq!(runs(&dir), 0, "貼上前不應執行");

    // 一次送達 `1 more thing`
    term.send("1 more thing");
    term.wait("草稿中", |s| {
        s.lines().last().cloned().unwrap_or_default().contains("Send or clear your message to answer")
    });
    assert_eq!(stub.received(), 1, "草稿中不應有新請求");
    assert_eq!(runs(&dir), 0, "草稿中不應執行");

    // Ctrl+D 拒絕
    term.send("\x04");
    wait_done(&term, 1);
    assert_eq!(runs(&dir), 0, "拒絕後不應執行");
    let _ = stub;
}
