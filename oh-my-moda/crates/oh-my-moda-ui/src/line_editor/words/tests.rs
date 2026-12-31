use super::super::{Buffer, Edit};

/// 依序按 `edit`，每次之後游標的位元組位置。
fn stops(mut buffer: Buffer<char>, edit: Edit, times: usize) -> Vec<usize> {
    (0..times)
        .map(|_| {
            buffer.apply(edit, usize::MAX);
            buffer.caret_byte()
        })
        .collect()
}

fn buffer(text: &str) -> Buffer<char> {
    Buffer::new(text.chars().collect())
}

/// U4。
#[test]
fn punctuation_separates_words() {
    assert_eq!(stops(buffer("src/utils/foo.ts"), Edit::WordLeft, 5), [14, 10, 4, 0, 0]);
    let mut forward = buffer("foo  bar_baz");
    forward.apply(Edit::LineStart, usize::MAX);
    assert_eq!(stops(forward, Edit::WordRight, 4), [3, 8, 12, 12]);
}

/// 中日文詞典屬 SA-398：此時每個漢字、假名各一個單字。
#[test]
fn each_wide_letter_is_a_word() {
    assert_eq!(stops(buffer("ab修か，ｱｲ"), Edit::WordLeft, 5), [14, 11, 5, 2, 0]);
}
