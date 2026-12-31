//! 單字邊界：連續的非全形字母數字是一個單字；每個漢字、假名各一個；整塊內容一個；其餘是分隔。
//! SA-398 換成詞典時只改這個檔。

use super::Stops;
use unicode_width::UnicodeWidthChar;

#[derive(PartialEq, Eq)]
enum Class {
    Gap,
    Run,
    Single,
}

/// 從 `index` 開始的 cluster 屬於哪一類。
fn class(stops: &Stops, index: usize) -> Class {
    if stops.block[index] {
        return Class::Single;
    }
    match stops.text[stops.byte[index]..].chars().next() {
        // 半形片假名也是假名。
        Some(ch) if ch.is_alphanumeric() && (ch.width() == Some(2) || ('\u{ff66}'..='\u{ff9f}').contains(&ch)) => Class::Single,
        Some(ch) if ch.is_alphanumeric() => Class::Run,
        _ => Class::Gap,
    }
}

/// 前一個單字的開頭。
pub(super) fn left(stops: &Stops, mut index: usize) -> usize {
    while index > 0 && class(stops, stops.prev(index)) == Class::Gap {
        index = stops.prev(index);
    }
    if index == 0 {
        return 0;
    }
    index = stops.prev(index);
    if class(stops, index) == Class::Run {
        while index > 0 && class(stops, stops.prev(index)) == Class::Run {
            index = stops.prev(index);
        }
    }
    index
}

/// 目前或下一個單字的結尾。
pub(super) fn right(stops: &Stops, mut index: usize) -> usize {
    while index < stops.len() && class(stops, index) == Class::Gap {
        index = stops.next(index);
    }
    if index == stops.len() {
        return index;
    }
    let run = class(stops, index) == Class::Run;
    index = stops.next(index);
    while run && index < stops.len() && class(stops, index) == Class::Run {
        index = stops.next(index);
    }
    index
}

#[cfg(test)]
mod tests;
