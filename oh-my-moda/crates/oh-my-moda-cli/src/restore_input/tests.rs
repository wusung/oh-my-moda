use super::encode;
use crate::bottom_bar::edit::{plain_text, Editor, Fed};

/// 放回後按 Enter 送出的內容；放回本身不得完成一行。
fn resent(text: &str) -> String {
    let mut editor = Editor::default();
    assert_eq!(editor.feed(&encode(text)), Fed::Pending, "{text:?} 不得自動送出");
    let Fed::Line(line) = editor.feed(b"\n") else { panic!("Enter 要送出") };
    assert!(line.rest.is_empty() && !line.invalid);
    plain_text(&line.items)
}

#[test]
fn restored_text_is_resent_unchanged() {
    let long = "很長的一行\n".repeat(400);
    for text in ["/compact FOO", "中文 與 emoji 🙂", "一\n二\n\n四", "a\tb", "\n開頭換行", "x\u{4}y", long.as_str()] {
        assert_eq!(resent(text), text);
    }
}

/// 對照：不經編碼的換行會送出。
#[test]
fn raw_newline_submits() {
    assert!(matches!(Editor::default().feed("一\n二".as_bytes()), Fed::Line(_)));
}

/// Backspace 一次只刪一個字，換行也是；過長的內容整段折疊、整段刪除。
#[test]
fn restored_text_can_be_edited() {
    let after = |text: &str, keys: &[u8]| {
        let mut editor = Editor::default();
        editor.feed(&encode(text));
        editor.feed(keys);
        editor.display().text
    };
    assert_eq!(after("一\n二", b"\x7f"), "一\n");
    assert_eq!(after("一\n二", b"\x7f\x7f"), "一");
    let long = "x\n".repeat(400);
    assert!(after(&long, b"").starts_with("[Pasted text #"));
    assert_eq!(after(&long, b"\x7f"), "");
}
