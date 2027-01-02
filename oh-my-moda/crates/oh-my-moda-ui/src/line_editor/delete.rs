//! 刪除：回傳要刪掉的 Token 範圍；SA-398 的刪除紀錄從這裡接。

use super::{rows, words, Edit, Stops};
use std::ops::Range;

/// `edit` 要刪掉的範圍（游標移到起點）；不是刪除的按鍵時為 `None`。
pub(super) fn range(stops: &Stops, caret: usize, edit: Edit, width: usize) -> Option<Range<usize>> {
    Some(match edit {
        Edit::Backspace => stops.prev(caret)..caret,
        Edit::Delete => caret..stops.next(caret),
        Edit::DeleteBlankWord => blank_word(stops, caret)..caret,
        Edit::DeleteWordLeft => words::left(stops, caret)..caret,
        Edit::DeleteWordRight => caret..words::right(stops, caret),
        Edit::DeleteToRowStart => to_row_start(stops, caret, width)..caret,
        Edit::DeleteToRowEnd => caret..to_row_end(stops, caret, width),
        _ => return None,
    })
}

/// Ctrl+W：先刪空白（含換行），再刪到前一個空白。整塊內容不是空白。
fn blank_word(stops: &Stops, caret: usize) -> usize {
    let blank = |index: usize| !stops.block[index] && stops.text[stops.byte[index]..].starts_with(char::is_whitespace);
    let mut start = caret;
    while start > 0 && blank(stops.prev(start)) {
        start = stops.prev(start);
    }
    while start > 0 && !blank(stops.prev(start)) {
        start = stops.prev(start);
    }
    start
}

/// 到畫面列開頭；已在開頭時刪前面的換行，沒有換行（折行處）就刪上一整列。
fn to_row_start(stops: &Stops, caret: usize, width: usize) -> usize {
    let byte = stops.byte[caret];
    let rows = rows::wrap(&stops.text, width);
    let (row, _) = rows::locate(&stops.text, &rows, byte, width);
    if byte > rows[row].start {
        return stops.left_of(rows[row].start);
    }
    let previous = stops.prev(caret);
    if stops.text[stops.byte[previous]..byte].ends_with('\n') {
        previous
    } else {
        stops.left_of(rows[row.saturating_sub(1)].start)
    }
}

/// 到畫面列結尾；已在結尾時刪下一個 cluster。
fn to_row_end(stops: &Stops, caret: usize, width: usize) -> usize {
    let byte = stops.byte[caret];
    let rows = rows::wrap(&stops.text, width);
    let (row, _) = rows::locate(&stops.text, &rows, byte, width);
    if byte < rows[row].stop { stops.right_of(rows[row].stop) } else { stops.next(caret) }
}
