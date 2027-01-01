use super::*;
use crate::theme::ColorDepth;
use std::time::{Duration, Instant};
use unicode_width::UnicodeWidthStr;

const PLAIN: ColorDepth = ColorDepth::None;

fn item(label: &str) -> Item {
    Item { label: label.to_string(), enabled: true, ..Item::default() }
}

fn items(n: usize) -> Vec<Item> {
    (1..=n).map(|i| item(&format!("m{i}"))).collect()
}

fn screen(n: usize) -> Screen {
    Screen::new("Title".into(), List::new(items(n)), "esc to close".into())
}

fn press(screen: &mut Screen, bytes: &[u8]) -> Vec<Event> {
    let now = Instant::now();
    keys(bytes).into_iter().filter_map(|key| screen.press(key, now)).collect()
}

/// T1：循環；停用的項目被跳過。方向鍵與 `Ctrl+P`／`Ctrl+N` 相同。
#[test]
fn moving_wraps_and_skips_disabled() {
    for (up, down) in [(&b"\x1b[A"[..], &b"\x1b[B"[..]), (b"\x10", b"\x0e"), (b"\x1bOA", b"\x1bOB")] {
        let mut s = screen(5);
        press(&mut s, up);
        assert_eq!(s.list.cursor, Some(4));
        press(&mut s, down);
        assert_eq!(s.list.cursor, Some(0));
    }
    let mut entries = items(3);
    entries[2].enabled = false;
    let mut list = List::new(entries);
    list.step(false);
    assert_eq!(list.cursor, Some(1));
    list.step(true);
    assert_eq!(list.cursor, Some(0));
}

#[test]
fn cursor_starts_on_current_and_replace_resets_it() {
    let mut entries = items(3);
    entries[2].current = true;
    let mut list = List::new(entries);
    assert_eq!(list.cursor, Some(2));
    assert_eq!(list.rows(20, 10, PLAIN)[2], "❯ m3 ✔");
    list.replace(items(2));
    assert_eq!(list.cursor, Some(0));
}

#[test]
fn ctrl_c_needs_two_presses_within_the_limit_and_esc_needs_one() {
    let start = Instant::now();
    let later = |ms| start + Duration::from_millis(ms);
    let mut s = screen(2);
    assert_eq!(s.press(Key::Interrupt, start), None);
    assert_eq!(s.rows(40, 10, PLAIN).last().unwrap(), "ctrl+c again to close");
    assert_eq!(s.press(Key::Interrupt, later(799)), Some(Event::Close));

    assert_eq!(s.press(Key::Interrupt, start), None);
    assert_eq!(s.press(Key::Interrupt, later(800)), None, "超過時限重新計");
    assert!(!s.expire(later(801)) && s.expire(later(1600)));
    assert_eq!(s.rows(40, 10, PLAIN).last().unwrap(), "esc to close");

    assert_eq!(s.press(Key::Interrupt, start), None);
    s.press(Key::Down, start);
    assert_eq!(s.press(Key::Interrupt, start), None, "中間按了別的鍵");
    assert_eq!(press(&mut screen(2), b"\x1b"), [Event::Close]);
}

#[test]
fn empty_list_picks_nothing_and_still_closes() {
    let mut s = screen(0);
    s.hotkeys = &['s'];
    s.numbered = true;
    assert_eq!(press(&mut s, b"\x1b[A\x1b[B\r1s"), []);
    assert_eq!(s.rows(40, 10, PLAIN), ["Title", "esc to close"]);
    assert_eq!(press(&mut s, b"\x1b"), [Event::Close]);
}

/// T2：游標可見，上下的數字正確；項目放得下時不顯示。
#[test]
fn scrolling_keeps_the_cursor_visible() {
    let mut list = List::new(items(50));
    for n in 0..120 {
        let rows = list.rows(20, 8, PLAIN);
        let cursor = list.cursor.unwrap();
        assert!(rows.len() == 8 && rows.contains(&format!("❯ m{}", cursor + 1)), "{n}: {rows:?}");
        let count = |mark: char| {
            rows.iter().find_map(|r| r.trim().strip_prefix(mark)?.split_whitespace().next()?.parse::<usize>().ok()).unwrap_or(0)
        };
        let shown = rows.iter().filter(|r| !r.ends_with("more")).count();
        assert_eq!(count('↑') + shown + count('↓'), 50, "{rows:?}");
        list.step(n < 70);
    }
    let rows = List::new(items(5)).rows(20, 8, PLAIN);
    assert!(rows.len() == 5 && rows.iter().all(|r| !r.contains("more")), "{rows:?}");
    for height in 1..3 {
        assert_eq!(List::new(items(5)).rows(20, height, PLAIN).len(), height);
    }
}

#[test]
fn screen_never_exceeds_the_height() {
    let mut s = screen(30);
    s.lead = vec!["a".into(), "b".into()];
    s.tabs = Some(Tabs { labels: vec!["x".into()], active: 0 });
    for height in 0..12 {
        let rows = s.rows(20, height, PLAIN);
        assert!(rows.len() <= height, "{height}: {rows:?}");
        assert!(height < 4 || rows.iter().any(|r| r.contains('❯')), "{height}: {rows:?}");
    }
}

/// T3：控制字元與換行不進畫面；中文依欄寬截斷。
#[test]
fn rows_are_single_line_and_fit_the_width() {
    let mut entry = item("模型\x1b[2J\r\n名稱很長很長很長很長");
    entry.note = "說明\u{202e}\x07很長很長很長".into();
    let mut s = Screen::new("標題\n很長很長很長很長很長".into(), List::new(vec![entry, item("短")]), "頁尾".repeat(20));
    s.lead = vec!["\x1b]0;x\x07".into()];
    for width in 0..30 {
        for row in s.rows(width, 10, PLAIN) {
            assert!(row.width() <= width, "{width}: {row:?}");
            assert!(!row.chars().any(|c| c.is_control() || c == '\u{202e}'), "{row:?}");
        }
    }
    assert_eq!(List::new(vec![item("中文中文")]).rows(8, 3, PLAIN), ["❯ 中文…"]);
}

/// T4：一次送達 `↓↓Enter` → 選到第 3 項；貼上的換行不選定。
#[test]
fn keys_in_one_read_are_handled_in_order() {
    assert_eq!(press(&mut screen(5), b"\x1b[B\x1b[B\r"), [Event::Pick(2)]);
    assert_eq!(press(&mut screen(5), b"\x1b[200~\rabc\r\x1b[201~"), []);
    assert_eq!(keys(b"\x1b\x1b"), [Key::Esc, Key::Esc]);
    assert_eq!(keys("中".as_bytes()), [Key::Char('中')]);
    assert_eq!(keys(b"\x1b[1;5A\x1b[3~"), [Key::Other, Key::Other]);
}

#[test]
fn hotkeys_numbers_adjust_and_tabs() {
    let mut s = screen(3);
    assert_eq!(press(&mut s, b"s2\x1b[C"), [], "未宣告的功能不作用");
    s.hotkeys = &['s'];
    s.numbered = true;
    s.adjust = true;
    s.tabs = Some(Tabs { labels: vec!["a".into(), "b".into()], active: 0 });
    assert_eq!(press(&mut s, b"S2\x1b[C\x1b[D"), [Event::Hot('s', 0), Event::Pick(1), Event::Adjust(1, 1), Event::Adjust(1, -1)]);
    assert_eq!(press(&mut s, b"\t\t\x1b[Z"), [Event::Tab(1), Event::Tab(0), Event::Tab(1)]);
    assert_eq!(press(&mut s, b"09"), []);
    s.adjust = false;
    assert_eq!(press(&mut s, b"\x1b[C\x1b[D"), [Event::Tab(0), Event::Tab(1)]);
}
