//! 逐行差異：找出兩份內容不同的行。不依賴其他套件。

use std::collections::HashMap;
use std::ops::Range;

/// 比對步數的上限；超過時整段視為先刪除、後新增，結果仍然正確，只是較長。
/// 400 萬步在 debug build 約 0.1 秒、最多用 16 MB，足以處理約 2,800 處增刪（NFR-307-01）。
const MAX_STEPS: usize = 4_000_000;

/// 一段改變：刪除舊內容的 `old` 行，換成新內容的 `new` 行（從 0 起算）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Change {
    pub old: Range<usize>,
    pub new: Range<usize>,
}

/// `old` 與 `new` 之間的所有改變，依序排列；相鄰的改變合為一段。
pub(super) fn changes(old: &[&str], new: &[&str]) -> Vec<Change> {
    changes_within(old, new, MAX_STEPS)
}

fn changes_within(old: &[&str], new: &[&str], max_steps: usize) -> Vec<Change> {
    let start = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let (old, new) = (&old[start..], &new[start..]);
    let same_end = old.iter().rev().zip(new.iter().rev()).take_while(|(a, b)| a == b).count();
    let (old, new) = (&old[..old.len() - same_end], &new[..new.len() - same_end]);
    if old.is_empty() && new.is_empty() {
        return Vec::new();
    }
    // 之後只比較編號，不重複比較整行文字。
    let mut ids = HashMap::new();
    let (a, b) = (number(&mut ids, old), number(&mut ids, new));
    // 頭尾各補一個空的相同段落，兩兩之間就是改變。
    let mut same = vec![(0, 0)];
    same.extend(common_lines(&a, &b, max_steps).unwrap_or_default().into_iter().map(|(x, y)| (x + 1, y + 1)));
    same.push((a.len() + 1, b.len() + 1));
    let between = same.windows(2).map(|pair| {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        Change { old: start + x0..start + x1 - 1, new: start + y0..start + y1 - 1 }
    });
    between.filter(|c| !c.old.is_empty() || !c.new.is_empty()).collect()
}

/// 每一行的編號；相同的行編號相同。
fn number<'a>(ids: &mut HashMap<&'a str, usize>, lines: &[&'a str]) -> Vec<usize> {
    let mut id = |line: &&'a str| {
        let next = ids.len();
        *ids.entry(*line).or_insert(next)
    };
    lines.iter().map(&mut id).collect()
}

/// 最長共同子序列（Myers 的 O(ND) 演算法），以（舊, 新）位置表示。超過 `max_steps` 步時回 `None`。
fn common_lines(a: &[usize], b: &[usize], max_steps: usize) -> Option<Vec<(usize, usize)>> {
    // `reached[d][i]`：用 d 次增刪，在對角線 k = 2i - d（k = x - y）上最遠到達的 x。
    let mut reached: Vec<Vec<u32>> = Vec::new();
    let mut steps = 0;
    for d in 0..=a.len() + b.len() {
        let mut row = Vec::with_capacity(d + 1);
        for i in 0..=d {
            let mut x = match reached.last() {
                None => 0,
                Some(last) => first_x(last, i).0,
            };
            let mut y = x + d - 2 * i;
            while x < a.len() && y < b.len() && a[x] == b[y] {
                (x, y, steps) = (x + 1, y + 1, steps + 1);
            }
            row.push(x as u32);
            if x >= a.len() && y >= b.len() {
                reached.push(row);
                return Some(walk_back(&reached, i, x));
            }
        }
        steps += d + 1;
        if steps > max_steps {
            return None;
        }
        reached.push(row);
    }
    None
}

/// 由前一輪 `last` 走到這一輪第 `i` 條對角線的起點 x，以及來源在 `last` 的位置。
fn first_x(last: &[u32], i: usize) -> (usize, usize) {
    // 新增一行：來自 k + 1，x 不變；刪除一行：來自 k - 1，x 加一。
    let inserted = last.get(i).map(|x| *x as usize);
    let deleted = i.checked_sub(1).map(|j| (last[j] as usize + 1, j));
    match (inserted, deleted) {
        (Some(x), Some((del, _))) if x >= del => (x, i),
        (_, Some(from)) => from,
        (Some(x), None) => (x, i),
        (None, None) => unreachable!("對角線超出範圍"),
    }
}

fn walk_back(reached: &[Vec<u32>], mut i: usize, mut x: usize) -> Vec<(usize, usize)> {
    let mut same = Vec::new();
    for d in (0..reached.len()).rev() {
        let (from, next) = if d == 0 { (0, 0) } else { first_x(&reached[d - 1], i) };
        while x > from {
            x -= 1;
            same.push((x, x + d - 2 * i));
        }
        if d > 0 {
            (i, x) = (next, reached[d - 1][next] as usize);
        }
    }
    same.reverse();
    same
}

#[cfg(test)]
mod tests;
