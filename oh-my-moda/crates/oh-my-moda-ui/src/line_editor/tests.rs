use super::*;

const WIDE: usize = usize::MAX;

fn buffer(text: &str) -> Buffer<char> {
    Buffer::new(text.chars().collect())
}

/// U2：每個案例的最後一個字元是一個 cluster；移動與退格不留下半個字元。
#[test]
fn moves_and_deletes_whole_clusters() {
    for (text, head, last) in [
        ("你好嗎", "你好", "嗎"),
        ("ae\u{301}", "a", "e\u{301}"),
        ("a👨\u{200d}👩\u{200d}👧", "a", "👨\u{200d}👩\u{200d}👧"),
        ("a👍🏽", "a", "👍🏽"),
        ("a❤\u{fe0f}", "a", "❤\u{fe0f}"),
        ("🇹🇼🇯🇵", "🇹🇼", "🇯🇵"),
    ] {
        let mut left = buffer(text);
        assert!(left.apply(Edit::Left, WIDE));
        left.insert(vec!['X']);
        assert_eq!(left.text(), format!("{head}X{last}"));
        let mut back = buffer(text);
        assert!(back.apply(Edit::Backspace, WIDE));
        assert_eq!(back.text(), head);
    }
}

/// 插入不對齊；之後的移動與刪除先把游標移到 cluster 結尾。
#[test]
fn caret_inside_a_cluster_moves_to_its_end() {
    let mut b = buffer("\u{301}");
    b.apply(Edit::LineStart, WIDE);
    b.insert(vec!['e']);
    assert_eq!(b.caret_byte(), 1);
    assert!(b.apply(Edit::Backspace, WIDE));
    assert_eq!(b.text(), "");
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Char(char),
    Block,
}

impl Token for Part {
    fn as_char(&self) -> Option<char> {
        match self {
            Part::Char(c) => Some(*c),
            Part::Block => None,
        }
    }

    fn shown(&self) -> Cow<'_, str> {
        match self {
            Part::Char(c) => Cow::Owned(c.to_string()),
            Part::Block => Cow::Borrowed("[Pasted text #1 +9 lines]"),
        }
    }
}

/// 整塊內容是一個單位；折行落在它中間時，往左移取它之前、往右移取它之後。
#[test]
fn a_block_is_one_unit() {
    let items = vec![Part::Char('a'), Part::Block, Part::Char('b')];
    for edit in [Edit::Left, Edit::WordLeft, Edit::Backspace, Edit::DeleteWordLeft] {
        let mut b = Buffer::new(items.clone());
        b.apply(Edit::Left, WIDE);
        b.apply(edit, WIDE);
        assert_eq!(b.caret_byte(), 1, "{edit:?}");
        assert_eq!(b.items().len(), if matches!(edit, Edit::Left | Edit::WordLeft) { 3 } else { 2 }, "{edit:?}");
    }
    let end = 1 + Part::Block.shown().len();
    let mut b = Buffer::new(items);
    b.apply(Edit::LineStart, 10);
    b.apply(Edit::RowEnd, 10);
    assert!(b.caret_byte() == 1 || b.caret_byte() == end, "{}", b.caret_byte());
    b.apply(Edit::RowEnd, 10);
    assert!(b.caret_byte() >= end, "{}", b.caret_byte());
    b.apply(Edit::RowStart, 10);
    assert!(b.caret_byte() <= 1 || b.caret_byte() == end, "{}", b.caret_byte());
}

/// `apply` 回報有沒有變化；↑↓ 保持欄位，其他按鍵清除。
#[test]
fn reports_changes_and_keeps_the_column() {
    let mut b = buffer("abcd\nx\nabcd");
    assert!(!b.apply(Edit::Right, WIDE) && !b.apply(Edit::Delete, WIDE) && !b.apply(Edit::Down, WIDE));
    assert!(b.apply(Edit::Up, WIDE) && b.apply(Edit::Up, WIDE));
    assert_eq!(b.caret_byte(), 4);
    assert!(!b.apply(Edit::Up, WIDE), "已在第一列");
    assert_eq!(b.mark(), Some((7, 5)));
    b.apply(Edit::Left, WIDE);
    assert_eq!(b.mark(), Some((8, 0)));
}

#[test]
fn mark_round_trips_and_clamps() {
    let mut b = buffer("abc");
    assert_eq!(b.mark(), None);
    b.restore(2, 8);
    assert_eq!((b.caret_byte(), b.mark()), (1, Some((2, 8))));
    b.restore(usize::MAX, usize::MAX);
    assert_eq!(b.caret_byte(), 0);
    b.prepend(vec!['z']);
    assert_eq!((b.text().as_str(), b.caret_byte()), ("zabc", 1));
    assert_eq!(b.take().len(), 4);
    assert_eq!((b.caret_byte(), b.mark()), (0, None));
}

#[test]
fn blank_word_and_word_deletes() {
    let after = |text: &str, edit| {
        let mut b = buffer(text);
        b.apply(edit, WIDE);
        b.text()
    };
    assert_eq!(after("請修正 登入，頁面", Edit::DeleteBlankWord), "請修正 ");
    assert_eq!(after("foo bar.baz \n", Edit::DeleteBlankWord), "foo ");
    assert_eq!(after("src/utils/foo.ts", Edit::DeleteWordLeft), "src/utils/foo.");
    let mut b = buffer("foo bar baz");
    b.apply(Edit::LineStart, WIDE);
    b.apply(Edit::DeleteWordRight, WIDE);
    assert_eq!(b.text(), " bar baz");
}
