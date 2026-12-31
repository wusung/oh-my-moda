//! D-206：終端標題不得原樣輸出含控制序列的會話名稱。
//! 驗收：`--name`、`/clear`、`/resume` 選單三條路徑，標題與畫面都不得殘留原始控制序列。
#![cfg(target_os = "linux")]

use crate::d217_support::{BAR, Sandbox, Tui};
use crate::d217_support::stub::Stub;

/// 含 ESC、BEL、ST（ESC + `\`）、C1、\u{202e}、\u{200b}、換行的會話名稱。
const NAME: &str = "測試\u{1b}[97;98H\u{7}\u{1b}\\\u{9b}97;98H尾";
/// 過濾後的終端標題（明文常數，不得呼叫產品函式產生）。
const FILTERED_TITLE: &str = "\x1b]0;測試 [97;98H  \\ 97;98H尾\x1b\\";
/// 原始攻擊序列，斷言不得出現在終端輸出。
const RAW_CSI: &str = "\x1b[97;98H";
const C1: char = '\u{9b}';

fn assert_title_filtered(tui: &Tui, what: &str) {
    let raw = tui.raw();
    assert!(
        raw.contains(FILTERED_TITLE),
        "{what}：過濾後的標題未出現：{raw:?}"
    );
    assert!(!raw.contains(RAW_CSI), "{what}：原始 CSI 送到終端：{raw:?}");
    assert!(!raw.contains(C1), "{what}：C1 送到終端：{raw:?}");
}

/// `--name`：標題在啟動時即出現，且控制序列被過濾。
#[test]
fn d206_title_name_flag() {
    let (_stub, port) = Stub::start(vec![]);
    let sb = Sandbox::new();
    let tui = Tui::start(&sb, port, BAR, &["--name", NAME]);
    tui.wait_count(FILTERED_TITLE, 1);
    assert_title_filtered(&tui, "--name");
}

/// `/clear done`：新會話沒有名稱，標題改為 `ommd`；全程不得送出原始控制序列。
/// （不帶名稱的 `/clear` 沿用原名稱，不會重新輸出標題。）
#[test]
fn d206_title_clear() {
    let (_stub, port) = Stub::start(vec![]);
    let sb = Sandbox::new();
    let mut tui = Tui::start(&sb, port, BAR, &["--name", NAME]);
    tui.wait_count(FILTERED_TITLE, 1);
    tui.send("/clear done\r");
    tui.wait_count("\x1b]0;ommd\x1b\\", 1);
    assert_title_filtered(&tui, "/clear done");
}

/// 選單中名稱為 [`NAME`] 那一列的編號；這次啟動的新會話也在清單內，順序不固定。
fn menu_number(tui: &Tui) -> String {
    let raw = tui.raw();
    let menu = raw.rsplit("Resume which session?").next().unwrap();
    let line = menu.lines().find(|line| line.contains("測試")).unwrap_or_else(|| panic!("選單沒有該會話：{menu:?}"));
    let (_, rest) = line.split_once("  [").unwrap();
    rest.split_once(']').unwrap().0.to_string()
}

/// `/resume` 選單：先以該名稱建立會話並結束，再啟動不帶 `--name`，從選單選它，標題出現。
#[test]
fn d206_title_resume_menu() {
    let (_stub, port) = Stub::start(vec![]);
    let sb = Sandbox::new();
    let mut tui = Tui::start(&sb, port, BAR, &["--name", NAME]);
    tui.wait_count(FILTERED_TITLE, 1);
    assert_title_filtered(&tui, "--name");
    tui.send("/exit\r");
    tui.wait_exit();

    let mut tui = Tui::start(&sb, port, BAR, &[]);
    tui.send("/resume\r");
    tui.wait_count("Enter number", 1);
    let number = menu_number(&tui);
    tui.send(&format!("{number}\r"));
    tui.wait_count(FILTERED_TITLE, 1);
    assert_title_filtered(&tui, "/resume");
}

/// 對照：純中文名稱的標題逐字相同，不被誤殺。
#[test]
fn d206_title_plain_name_verbatim() {
    let (_stub, port) = Stub::start(vec![]);
    let sb = Sandbox::new();
    let tui = Tui::start(&sb, port, BAR, &["--name", "測試名稱"]);
    tui.wait_count("\x1b]0;測試名稱\x1b\\", 1);
    let raw = tui.raw();
    assert!(raw.contains("\x1b]0;測試名稱\x1b\\"), "{raw:?}");
}
