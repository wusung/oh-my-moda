use super::super::*;
use super::*;

fn drawn_bar() -> Bar {
    let mut bar = Bar::new();
    bar.size = (100, 30);
    bar.drawn = Some(Layout { rows: vec!["─".repeat(100); 6], caret: (2, 2), asked: false });
    bar
}

/// 等待輸入但還沒重繪時，游標仍在對話區：不可往上清，否則會刪掉對話內容。
#[test]
fn detach_moves_up_only_from_the_input_row() {
    let mut bar = drawn_bar();
    let up = |out: &str| out.contains("\r\x1b[");
    assert!(!up(&bar.detach((100, 24), true)));
    bar.on_caret = true;
    assert!(bar.detach((100, 24), true).contains("\r\x1b[2A"));
    assert!(bar.detach((50, 24), true).contains("\r\x1b[4A"), "縮窄後每列折成兩列");
    assert!(!up(&bar.detach((100, 24), false)));
}

#[test]
fn rows_follow_the_terminal_width() {
    assert_eq!([rows("", 20), rows("❯ dr", 20), rows(&"x".repeat(20), 20), rows(&"x".repeat(21), 20)], [1, 1, 1, 2]);
    assert_eq!(rows("a\nb", 20), 2);
    assert_eq!(rows("中中中", 5), 2);
}

#[test]
fn clearing_starts_at_the_given_row() {
    assert_eq!(clear_from(0), format!("\r{CLEAR_BELOW}"));
    assert_eq!(clear_from(3), format!("\r\x1b[3A{CLEAR_BELOW}"));
}
