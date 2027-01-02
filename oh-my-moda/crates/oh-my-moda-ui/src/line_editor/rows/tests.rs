//! U3：期望的列、欄與各列文字取自 `docs/architecture/SA-396/cc-2.1.357/`（CC 實測；欄位扣掉提示符的 2 欄）。

use super::super::{Buffer, Edit};
use super::*;

const SOLID: &str = "abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const WORDS: &str = "aaaa bbbb cccc dddd eeee ffff gggg hhhh";
const A26: &str = "abcdefghijklmnopqrstuvwxyz";
const N26: &str = "0123456789ABCDEFGHIJKLMNOP";
const TAIL: &str = "QRSTUVWXYZ";
/// 終端 30 欄與 40 欄時的文字寬度。
const W30: usize = 26;
const W40: usize = 36;

#[derive(Clone, Copy, Debug)]
enum Key {
    Do(Edit),
    Type(char),
}

use Edit::{DeleteToRowEnd as CtrlK, DeleteToRowStart as CtrlU, Down, Left, LineStart as CtrlA, RowEnd as End, RowStart as Home, Up};
use Key::{Do, Type};

/// 一步：按鍵、之後的游標（列，欄），以及有變動時畫面上的各列。
type Step = (Key, (usize, usize), Option<&'static [&'static str]>);

fn replay(case: &str, width: usize, initial: &str, start: (usize, usize), steps: &[Step]) {
    let mut buffer: Buffer<char> = Buffer::new(initial.chars().collect());
    let seen = |buffer: &Buffer<char>| {
        let text = buffer.text();
        let rows = wrap(&text, width);
        let shown: Vec<String> = rows.iter().map(|row| visible(&text, row).trim_end().to_string()).collect();
        (locate(&text, &rows, buffer.caret_byte(), width), shown)
    };
    let (at, mut shown) = seen(&buffer);
    assert_eq!(at, start, "{case} 開始");
    for (n, &(key, at, rows)) in steps.iter().enumerate() {
        match key {
            Do(edit) => {
                buffer.apply(edit, width);
            }
            Type(ch) => buffer.insert(vec![ch]),
        }
        if let Some(rows) = rows {
            shown = rows.iter().map(|row| row.to_string()).collect();
        }
        assert_eq!(seen(&buffer), (at, shown.clone()), "{case} 第 {n} 步 {key:?}");
    }
}

#[test]
fn home_and_end_repeat() {
    replay("home-repeat", W30, SOLID, (2, 10), &[(Do(Home), (2, 0), None), (Do(Home), (1, 0), None), (Do(Home), (0, 0), None), (Do(Home), (0, 0), None)]);
    replay(
        "end-repeat",
        W30,
        SOLID,
        (2, 10),
        &[
            (Do(CtrlA), (0, 0), None),
            (Do(End), (1, 0), None),
            (Do(End), (2, 0), None),
            (Do(End), (2, 10), None),
            (Type('X'), (2, 11), Some(&[A26, N26, "QRSTUVWXYZX"])),
        ],
    );
}

#[test]
fn ctrl_k() {
    replay(
        "ctrl-k-at-soft-end",
        W30,
        SOLID,
        (2, 10),
        &[(Do(CtrlA), (0, 0), None), (Do(End), (1, 0), None), (Do(CtrlK), (1, 0), Some(&[A26, TAIL])), (Type('X'), (1, 1), Some(&[A26, "XQRSTUVWXYZ"]))],
    );
    replay(
        "ctrl-k-hard",
        W40,
        "abc\ndef\nghi",
        (2, 3),
        &[
            (Do(Home), (2, 0), None),
            (Do(Home), (1, 0), None),
            (Do(Home), (0, 0), None),
            (Do(CtrlK), (0, 0), Some(&["", "def", "ghi"])),
            (Do(CtrlK), (0, 0), Some(&["def", "ghi"])),
            (Do(CtrlK), (0, 0), Some(&["", "ghi"])),
        ],
    );
    replay(
        "ctrl-k-soft",
        W30,
        SOLID,
        (2, 10),
        &[
            (Do(CtrlA), (0, 0), None),
            (Do(CtrlK), (0, 0), Some(&[N26, TAIL])),
            (Do(CtrlK), (0, 0), Some(&[TAIL])),
            (Do(CtrlK), (0, 0), Some(&[""])),
        ],
    );
    replay(
        "ctrl-k-words",
        W30,
        WORDS,
        (1, 14),
        &[(Do(CtrlA), (0, 0), None), (Do(End), (0, 24), None), (Do(CtrlK), (1, 4), Some(&["aaaa bbbb cccc dddd", "eeeeffff gggg hhhh"]))],
    );
}

#[test]
fn ctrl_u() {
    replay(
        "ctrl-u-at-soft-start",
        W30,
        SOLID,
        (2, 10),
        &[(Do(Home), (2, 0), None), (Do(CtrlU), (1, 0), Some(&[A26, TAIL])), (Type('X'), (1, 1), Some(&[A26, "XQRSTUVWXYZ"]))],
    );
    replay(
        "ctrl-u-soft",
        W30,
        SOLID,
        (2, 10),
        &[(Do(CtrlU), (1, 26), Some(&[A26, N26])), (Do(CtrlU), (0, 26), Some(&[A26])), (Do(CtrlU), (0, 0), Some(&[""])), (Do(CtrlU), (0, 0), None)],
    );
    replay("ctrl-u-words", W30, WORDS, (1, 14), &[(Do(Home), (1, 0), None), (Do(CtrlU), (0, 0), Some(&["ffff gggg hhhh"]))]);
}

#[test]
fn words_wrap_at_blanks() {
    replay(
        "words-home-end",
        W30,
        WORDS,
        (1, 14),
        &[
            (Do(Home), (1, 0), None),
            (Do(Home), (0, 0), None),
            (Do(CtrlA), (0, 0), None),
            (Do(End), (0, 24), None),
            (Do(End), (1, 14), None),
            (Do(CtrlK), (1, 14), None),
        ],
    );
    replay("word-wrap-cjk", W30, "ab 你好嗎你好嗎你好嗎你好嗎你好嗎", (1, 8), &[(Do(Home), (1, 0), None), (Do(End), (1, 8), None)]);
}

#[test]
fn up_and_down_keep_the_column() {
    replay(
        "updown-soft",
        W30,
        SOLID,
        (2, 10),
        &[(Do(Up), (1, 10), None), (Do(Up), (0, 10), None), (Do(Up), (0, 10), None), (Do(Down), (1, 10), None), (Do(Down), (2, 10), None), (Do(Down), (2, 10), None)],
    );
    replay(
        "updown-column",
        W40,
        "abcdefgh\nab\nabcdefgh",
        (2, 8),
        &[(Do(Left), (2, 7), None), (Do(Left), (2, 6), None), (Do(Up), (1, 2), None), (Do(Up), (0, 6), None), (Do(Down), (1, 2), None), (Do(Down), (2, 6), None)],
    );
    replay(
        "updown-wide",
        W40,
        "a你好嗎\nabcd\nabcd",
        (2, 4),
        &[(Do(Left), (2, 3), None), (Do(Up), (1, 3), None), (Do(Up), (0, 3), None), (Type('X'), (0, 4), Some(&["a你X好嗎", "abcd", "abcd"]))],
    );
}

/// 剛好填滿時游標留在第 `width` 欄；比整列寬的字仍有進展。
#[test]
fn edges() {
    assert_eq!(wrap("", 26), [Row { start: 0, stop: 0, next: 0 }]);
    assert_eq!(locate(A26, &wrap(A26, 26), 26, 26), (0, 26));
    assert_eq!(wrap("a\n", 26).len(), 2);
    assert_eq!(wrap("你好", 1).len(), 2);
    let spaced = "ab   ";
    assert_eq!(locate(spaced, &wrap(spaced, 2), 5, 2), (0, 2), "空白不觸發折行");
    assert_eq!(visible("a\tb\u{7}\n", &Row { start: 0, stop: 4, next: 5 }), "a b");
}
