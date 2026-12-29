//! REQ-285 AC-285-03（UTF-8 編輯）與 AC-285-09（未支援按鍵不污染輸入）。
#![cfg(unix)]

use super::d198_support::{last_user, text, Screen, Stub};

const SIZE: (u16, u16) = (100, 30);

/// AC-285-03：`你好a`、Backspace×2、`嗎`、Enter → 收到 `你嗎`；過程無 UTF-8 警告；對話區顯示 `❯ 你嗎`。
#[test]
fn req285_ac03_utf8_backspace_edits_whole_characters() {
    let stub = Stub::start(vec![text("ok")]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.wait_idle("");
    screen.typed("你好a");
    screen.wait_input("你好a");
    screen.key("BSpace");
    screen.wait_input("你好");
    screen.key("BSpace");
    screen.wait_input("你");
    screen.typed("嗎");
    screen.wait_input("你嗎");
    screen.key("Enter");
    stub.release(1);
    assert_eq!(last_user(&stub.request(1, &screen)), ["你嗎"]);
    let rows = screen.wait_idle("");
    let history = screen.history();
    assert!(!history.iter().any(|l| l.contains("not valid UTF-8")), "{}", history.join("\n"));
    assert_eq!(history.iter().filter(|l| l.as_str() == "❯ 你嗎").count(), 1, "{}", rows.join("\n"));
}

/// AC-285-09：`ab`、↑、Tab、Esc、`c`、Enter → 收到 `abc`，不含 `[A`、Tab 或 ESC。
#[test]
fn req285_ac09_unsupported_keys_do_not_enter_the_text() {
    let stub = Stub::start(vec![text("ok")]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.wait_idle("");
    screen.typed("ab");
    screen.wait_input("ab");
    screen.key("Up");
    screen.key("Tab");
    screen.key("Escape");
    screen.typed("c");
    screen.wait_input("abc");
    screen.key("Enter");
    stub.release(1);
    let body = last_user(&stub.request(1, &screen));
    assert_eq!(body, ["abc"]);
    let joined = body.concat();
    assert!(!joined.contains("[A") && !joined.contains('\t') && !joined.contains('\x1b'), "{joined:?}");
}

/// AC-285-09：貼上內容中的 Tab 要保留（自己打的 Tab 不算，見上一項）。
#[test]
fn req285_ac09_tab_inside_paste_is_kept() {
    let stub = Stub::start(vec![text("ok")]);
    let Some(screen) = Screen::start(&stub, SIZE, "") else { return };
    screen.wait_idle("");
    screen.paste("a\tb");
    // capture-pane 會把 Tab 畫成空白，只等 a 與 b 都進了輸入列。
    screen.wait("貼上進入輸入列", |r| r.iter().any(|l| l.starts_with("❯ a") && l.ends_with('b')));
    screen.key("Enter");
    stub.release(1);
    assert_eq!(last_user(&stub.request(1, &screen)), ["a\tb"]);
}
