//! REQ-285 AC-285-16（不合法 UTF-8，D-185）與 V5（D-185 三例與 IUTF8 開／關）。
//! 位元組以 `tmux send-keys -H` 送出；IUTF8 由 shell 在 ommd 啟動前以 `stty` 設定。
#![cfg(unix)]

use super::d198_support::{last_user, text, Screen, Stub};
use std::time::Duration;

const SIZE: (u16, u16) = (100, 30);
const WARNING: &str = "not valid UTF-8";
const BIG5_DELETE_TEST: &[&str] = &["a7", "52", "b0", "a3", "b4", "fa", "b8", "d5"];

fn start(stub: &Stub, iutf8: bool) -> Option<Screen> {
    let pre = if iutf8 { "stty iutf8; " } else { "stty -iutf8; " };
    Screen::start_with_pre(stub, SIZE, "", pre)
}

fn send_hex(screen: &Screen, bytes: &[&str]) {
    let mut args = vec!["send-keys", "-H"];
    args.extend_from_slice(bytes);
    screen.tmux(&args);
}

fn warnings(screen: &Screen) -> usize {
    screen.history().iter().filter(|l| l.contains(WARNING)).count()
}

/// (a)：送出不合法位元組後接 `中文測試`，Enter 前輸入列完整顯示 `中文測試`；Enter → 警告一次、0 次請求；
/// 接著 `ok` Enter → 只一次請求，內容 `ok`。
fn invalid_then_text_is_discarded(iutf8: bool, bad: &[&str], tag: &str) {
    let stub = Stub::start(vec![text("ok")]);
    let Some(screen) = start(&stub, iutf8) else { return };
    screen.wait_idle("");
    send_hex(&screen, bad);
    screen.typed("中文測試");
    screen.wait_input("\u{FFFD}中文測試");
    screen.key("Enter");
    screen.wait("警告", |_| warnings(&screen) == 1);
    screen.wait_idle("");
    assert_eq!(stub.count(), 0, "{tag}：不合法的一行不得送出（iutf8={iutf8}）");
    screen.typed("ok");
    screen.wait_input("ok");
    screen.key("Enter");
    stub.release(1);
    assert_eq!(last_user(&stub.request(1, &screen)), ["ok"], "{tag}：iutf8={iutf8}");
    screen.wait_idle("");
    assert_eq!(stub.count(), 1, "{tag}：只應一次請求（iutf8={iutf8}）");
}

#[test]
fn req285_ac16_a_truncated_sequence_then_text_discarded() {
    for iutf8 in [true, false] {
        invalid_then_text_is_discarded(iutf8, &["e4", "b8"], "e4 b8＋中文測試");
    }
}

#[test]
fn req285_ac16_a_lone_ff_then_text_discarded() {
    for iutf8 in [true, false] {
        invalid_then_text_is_discarded(iutf8, &["ff"], "ff＋中文測試");
    }
}

/// V5 三例之 Big5：`刪除測試 ok` 的 Big5 位元組後 Enter → 警告、0 次請求。
#[test]
fn req285_v5_big5_line_discarded() {
    for iutf8 in [true, false] {
        let stub = Stub::start(vec![text("ok")]);
        let Some(screen) = start(&stub, iutf8) else { return };
        screen.wait_idle("");
        send_hex(&screen, BIG5_DELETE_TEST);
        screen.typed(" ok");
        screen.key("Enter");
        screen.wait("警告", |_| warnings(&screen) == 1);
        screen.wait_idle("");
        assert_eq!(stub.count(), 0, "Big5 的一行不得送出（iutf8={iutf8}）");
    }
}

/// (c)：`中` 的 3 個位元組分 3 次送出，每次間隔 200 毫秒，再 Enter → 收到 `中`，沒有警告。
#[test]
fn req285_ac16_c_split_character_is_kept() {
    for iutf8 in [true, false] {
        let stub = Stub::start(vec![text("ok")]);
        let Some(screen) = start(&stub, iutf8) else { return };
        screen.wait_idle("");
        for (n, byte) in ["e4", "b8", "ad"].iter().enumerate() {
            if n > 0 {
                std::thread::sleep(Duration::from_millis(200));
            }
            send_hex(&screen, &[byte]);
        }
        screen.wait_input("中");
        screen.key("Enter");
        stub.release(1);
        assert_eq!(last_user(&stub.request(1, &screen)), ["中"], "iutf8={iutf8}");
        assert_eq!(warnings(&screen), 0, "沒有警告（iutf8={iutf8}）");
    }
}

/// (d)：送出 `ff` ＋ `ab`，Ctrl+C 清空，再 `ok` Enter → 收到 `ok`，沒有警告。
#[test]
fn req285_ac16_d_ctrl_c_clears_invalid_line() {
    for iutf8 in [true, false] {
        let stub = Stub::start(vec![text("ok")]);
        let Some(screen) = start(&stub, iutf8) else { return };
        screen.wait_idle("");
        send_hex(&screen, &["ff"]);
        screen.typed("ab");
        screen.wait_input("\u{FFFD}ab");
        screen.key("C-c");
        screen.wait_input("");
        screen.typed("ok");
        screen.wait_input("ok");
        screen.key("Enter");
        stub.release(1);
        assert_eq!(last_user(&stub.request(1, &screen)), ["ok"], "iutf8={iutf8}");
        assert_eq!(warnings(&screen), 0, "沒有警告（iutf8={iutf8}）");
    }
}

/// (b)：以貼上送出 `ff`＋「中文測試」後按 Enter → 警告一次、0 次請求；之後 `ok` Enter → 只一次請求，內容 `ok`。
#[test]
fn req285_ac16_b_pasted_invalid_line_discarded() {
    for iutf8 in [true, false] {
        let stub = Stub::start(vec![text("ok")]);
        let Some(screen) = start(&stub, iutf8) else { return };
        screen.wait_idle("");
        let file = screen.home.path().join("paste.bin");
        let mut bytes = vec![0xffu8];
        bytes.extend_from_slice("中文測試".as_bytes());
        std::fs::write(&file, &bytes).unwrap();
        screen.tmux(&["load-buffer", file.to_str().unwrap()]);
        screen.tmux(&["paste-buffer", "-p"]);
        // 整段貼上是一個不合法項目，輸入列只顯示一個 �（D-185 做法 5）。
        screen.wait_input("\u{FFFD}");
        screen.key("Enter");
        screen.wait("警告", |_| warnings(&screen) == 1);
        screen.wait_idle("");
        assert_eq!(stub.count(), 0, "貼上的不合法一行不得送出（iutf8={iutf8}）");
        screen.typed("ok");
        screen.wait_input("ok");
        screen.key("Enter");
        stub.release(1);
        assert_eq!(last_user(&stub.request(1, &screen)), ["ok"], "iutf8={iutf8}");
        screen.wait_idle("");
        assert_eq!(stub.count(), 1, "只應一次請求（iutf8={iutf8}）");
    }
}
