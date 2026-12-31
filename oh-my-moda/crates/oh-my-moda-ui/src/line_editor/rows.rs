//! 折行與欄位計算：只看字串。

use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// 一個畫面列，都是 `text` 的位元組位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub start: usize,
    /// End 的目標。
    pub stop: usize,
    /// 下一列的開頭。
    pub next: usize,
}

/// 折成寬 `width` 欄的畫面列，至少一列。
pub fn wrap(text: &str, width: usize) -> Vec<Row> {
    let clusters: Vec<(usize, &str)> = text.grapheme_indices(true).collect();
    let (mut rows, mut first) = (Vec::new(), Some(0));
    while let Some(from) = first {
        let (row, next) = one_row(&clusters, from, width, text.len());
        rows.push(row);
        first = next;
    }
    rows
}

/// 從第 `first` 個 cluster 開始的一列，以及下一列的第一個 cluster。
///
/// 空白不觸發折行（放不下時留在本列，不顯示）；可折的位置是空白之後與全形字的前後，沒有才硬折。
fn one_row(clusters: &[(usize, &str)], first: usize, width: usize, end: usize) -> (Row, Option<usize>) {
    let at = |i: usize| clusters.get(i).map_or(end, |&(byte, _)| byte);
    let blank = |i: usize| matches!(clusters[i].1, " " | "\t");
    let start = at(first);
    let (mut used, mut j, mut chance) = (0usize, first, first);
    while j < clusters.len() && !clusters[j].1.ends_with('\n') {
        if blank(j) {
            used = used.saturating_add(1);
            j += 1;
            chance = j;
            continue;
        }
        let cells = cells(clusters[j].1);
        if cells == 2 && j > first {
            chance = j;
        }
        if used.saturating_add(cells) > width {
            break;
        }
        used += cells;
        j += 1;
        if cells == 2 {
            chance = j;
        }
    }
    if j == clusters.len() {
        return (Row { start, stop: end, next: end }, None);
    }
    if clusters[j].1.ends_with('\n') {
        return (Row { start, stop: at(j), next: at(j + 1) }, Some(j + 1));
    }
    // 一個字比整列還寬時自成一列，才有進展。
    let cut = if chance > first { chance } else { j.max(first + 1) };
    if cut == clusters.len() {
        return (Row { start, stop: end, next: end }, None);
    }
    let stop = if blank(cut - 1) { at(cut - 1) } else { at(cut) };
    (Row { start, stop, next: at(cut) }, Some(cut))
}

/// 游標（位元組位置）在第幾列、第幾欄；欄位以 `width` 為上限。
pub fn locate(text: &str, rows: &[Row], caret: usize, width: usize) -> (usize, usize) {
    let row = rows.partition_point(|row| row.start <= caret).saturating_sub(1);
    let start = rows.get(row).map_or(0, |row| row.start);
    (row, cells(&text[start..caret]).min(width))
}

/// 一列要畫出的文字：Tab 換成一個空白、略過控制字元。
pub fn visible(text: &str, row: &Row) -> String {
    text[row.start..row.next].chars().map(|ch| if ch == '\t' { ' ' } else { ch }).filter(|ch| !ch.is_control()).collect()
}

/// 佔幾欄：Tab 一欄，控制字元不佔欄，其餘每個 cluster 依 Unicode 寬度。
pub fn cells(text: &str) -> usize {
    text.graphemes(true)
        .map(|cluster| match cluster.chars().next() {
            Some('\t') => 1,
            Some(ch) if ch.is_control() => 0,
            _ => cluster.width(),
        })
        .sum()
}

#[cfg(test)]
mod tests;
