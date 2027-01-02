//! 移動。

use super::rows::{self, Row};
use super::{words, Edit, Stops};

/// `edit` 之後游標的位置；不是移動的按鍵時不動。
pub(super) fn target(stops: &Stops, caret: usize, edit: Edit, width: usize, goal: &mut Option<usize>) -> usize {
    let (text, byte) = (stops.text.as_str(), stops.byte[caret]);
    match edit {
        Edit::Left => stops.prev(caret),
        Edit::Right => stops.next(caret),
        Edit::LineStart => stops.right_of(text[..byte].rfind('\n').map_or(0, |i| i + 1)),
        Edit::LineEnd => stops.left_of(text[byte..].find('\n').map_or(text.len(), |i| byte + i)),
        Edit::WordLeft => words::left(stops, caret),
        Edit::WordRight => words::right(stops, caret),
        Edit::RowStart | Edit::RowEnd | Edit::Up | Edit::Down => {
            let rows = rows::wrap(text, width);
            let (row, column) = rows::locate(text, &rows, byte, width);
            match edit {
                // 已在列首（列尾）時到上一列的列首（下一列的列尾）。
                Edit::RowStart => {
                    let row = if byte > rows[row].start { row } else { row.saturating_sub(1) };
                    stops.left_of(rows[row].start)
                }
                Edit::RowEnd => {
                    let row = if byte < rows[row].stop { row } else { (row + 1).min(rows.len() - 1) };
                    stops.right_of(rows[row].stop)
                }
                _ => {
                    let goal = *goal.get_or_insert(column);
                    vertical(stops, &rows, row, goal, edit == Edit::Up).unwrap_or(caret)
                }
            }
        }
        _ => caret,
    }
}

/// 相鄰列中欄位不超過 `goal` 的最右邊位置；該列沒有可停的位置就再往前找。
fn vertical(stops: &Stops, rows: &[Row], mut row: usize, goal: usize, up: bool) -> Option<usize> {
    loop {
        row = if up { row.checked_sub(1)? } else { Some(row + 1).filter(|&next| next < rows.len())? };
        let end = rows.get(row + 1).map_or(usize::MAX, |next| next.start);
        let first = stops.at.partition_point(|&s| stops.byte[s] < rows[row].start);
        let (mut column, mut from, mut best) = (0, rows[row].start, None);
        for &stop in &stops.at[first..] {
            let byte = stops.byte[stop];
            if byte >= end {
                break;
            }
            column += rows::cells(&stops.text[from..byte]);
            from = byte;
            if column > goal {
                break;
            }
            best = Some(stop);
        }
        if best.is_some() {
            return best;
        }
    }
}
