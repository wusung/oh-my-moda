//! REQ-285 AC-285-13（A.7、D-173）：大小在 80×24 與 80×9 之間來回改變時，沒送出的內容不得遺失或重複。
#![cfg(unix)]

use super::d198_support::{last_user, text, Screen, Stub};

const BIG: (u16, u16) = (80, 24);
const SMALL: (u16, u16) = (80, 9);

/// 80×9 逐行輸入：底部區已移除。
fn wait_small(screen: &Screen, what: &str) {
    screen.wait(what, |r| r.len() == 9 && !r.iter().any(|l| l.contains("shift+tab")));
}

/// 80×9 下輸入列（逐行提示符）以 `text` 結尾。
fn wait_small_input(screen: &Screen, text_: &str) {
    screen.wait(&format!("逐行輸入列含 {text_:?}"), |r| r.iter().any(|l| l.ends_with(text_)));
}

/// (a)：80×24 `ab` → 80×9 `cd` → 80×24 `ef` Enter → 只一次請求，內容 `abcdef`；改回後、`ef` 前已顯示 `abcd`。
#[test]
fn req285_a7_a_big_small_big_keeps_all_text() {
    run_a("ab", "cd", "ef", "abcdef");
}

/// (e)：同 (a)，以 `你好` 取代 `ab`；內容完整，沒有 UTF-8 警告。
#[test]
fn req285_a7_e_multibyte_text_survives_resizes() {
    run_a("你好", "cd", "ef", "你好cdef");
}

fn run_a(first: &str, small: &str, last: &str, expect: &str) {
    let stub = Stub::start(vec![text("ok")]);
    let Some(screen) = Screen::start(&stub, BIG, "") else { return };
    screen.wait_idle("");
    screen.typed(first);
    screen.wait_input(first);
    screen.resize(SMALL.0, SMALL.1);
    wait_small(&screen, "縮到 80×9");
    screen.typed(small);
    wait_small_input(&screen, &format!("{first}{small}"));
    screen.resize(BIG.0, BIG.1);
    let rows = screen.wait_input(&format!("{first}{small}"));
    assert!(!rows.iter().any(|l| l.contains("not valid UTF-8")), "{}", rows.join("\n"));
    screen.typed(last);
    screen.wait_input(expect);
    screen.key("Enter");
    stub.release(1);
    assert_eq!(last_user(&stub.request(1, &screen)), [expect]);
    screen.wait_idle("");
    assert_eq!(stub.count(), 1, "只應有一次請求");
}

/// (b)：80×9 `ab` → 80×24 `c`、Backspace、`d` Enter → 收到 `abd`；`d` 在 Enter 前已顯示。
#[test]
fn req285_a7_b_small_then_big_backspace_keeps_order() {
    let stub = Stub::start(vec![text("ok")]);
    let Some(screen) = Screen::start(&stub, SMALL, "") else { return };
    screen.typed("ab");
    wait_small_input(&screen, "ab");
    screen.resize(BIG.0, BIG.1);
    screen.wait_input("ab");
    screen.typed("c");
    screen.wait_input("abc");
    screen.key("BSpace");
    screen.typed("d");
    screen.wait_input("abd");
    screen.key("Enter");
    stub.release(1);
    assert_eq!(last_user(&stub.request(1, &screen)), ["abd"]);
}

/// (c)：80×24 `ab` → 80×9 直接 Enter → 收到 `ab`。
#[test]
fn req285_a7_c_big_then_small_enter_sends_text() {
    let stub = Stub::start(vec![text("ok")]);
    let Some(screen) = Screen::start(&stub, BIG, "") else { return };
    screen.wait_idle("");
    screen.typed("ab");
    screen.wait_input("ab");
    screen.resize(SMALL.0, SMALL.1);
    wait_small(&screen, "縮到 80×9");
    screen.key("Enter");
    stub.release(1);
    assert_eq!(last_user(&stub.request(1, &screen)), ["ab"]);
}

/// (d)：模型回應期間重做 (a)：回合結束後的下一次請求為 `abcdef`，沒有遺失或重複。
#[test]
fn req285_a7_d_resizes_during_response_keep_queued_text() {
    let stub = Stub::start(vec![text("first"), text("second")]);
    let Some(screen) = Screen::start(&stub, BIG, "") else { return };
    screen.go(&stub);
    screen.typed("ab");
    screen.wait_input("ab");
    screen.resize(SMALL.0, SMALL.1);
    wait_small(&screen, "回應中縮到 80×9");
    screen.typed("cd");
    wait_small_input(&screen, "abcd");
    screen.resize(BIG.0, BIG.1);
    screen.wait_input("abcd");
    screen.typed("ef");
    screen.wait_input("abcdef");
    screen.key("Enter");
    stub.release(2);
    assert_eq!(last_user(&stub.request(2, &screen)), ["abcdef"]);
    screen.wait_idle("");
    assert_eq!(stub.count(), 2, "只應有 go 與一次排隊的請求");
}
