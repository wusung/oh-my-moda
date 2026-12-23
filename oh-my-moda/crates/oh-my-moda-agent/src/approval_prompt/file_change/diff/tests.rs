use super::*;

/// 以動態規劃算出最長共同子序列的長度，作為對照。
fn longest_common(a: &[&str], b: &[&str]) -> usize {
    let mut table = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..a.len() {
        for j in 0..b.len() {
            table[i + 1][j + 1] = if a[i] == b[j] { table[i][j] + 1 } else { table[i][j + 1].max(table[i + 1][j]) };
        }
    }
    table[a.len()][b.len()]
}

/// 把改變套用到 `old`，順便檢查改變以外的行真的相同；回傳相同的行數。
fn check(old: &[&str], new: &[&str], changes: &[Change]) -> usize {
    let (mut x, mut y, mut same) = (0, 0, 0);
    let end = Change { old: old.len()..old.len(), new: new.len()..new.len() };
    for change in changes.iter().chain([&end]) {
        assert_eq!(old[x..change.old.start], new[y..change.new.start], "{old:?} {new:?} {changes:?}");
        same += change.old.start - x;
        (x, y) = (change.old.end, change.new.end);
    }
    same
}

#[test]
fn random_inputs_match_the_longest_common_subsequence() {
    let mut seed = 7u32;
    let mut next = |n: u32| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (seed >> 16) % n
    };
    for _ in 0..3000 {
        let (n, m, letters) = (next(12), next(12), 1 + next(5));
        let mut lines = |n| (0..n).map(|_| ["a", "b", "c", "d", "e"][next(letters) as usize]).collect::<Vec<_>>();
        let (old, new) = (lines(n), lines(m));
        let found = changes(&old, &new);
        assert_eq!(check(&old, &new, &found), longest_common(&old, &new), "{old:?} {new:?} {found:?}");
    }
}

#[test]
fn too_many_steps_replace_the_whole_middle() {
    let (old, new) = (["s", "a", "x", "b", "e"], ["s", "c", "x", "d", "e"]);
    assert_eq!(changes(&old, &new), [Change { old: 1..2, new: 1..2 }, Change { old: 3..4, new: 3..4 }]);
    let whole = changes_within(&old, &new, 1);
    assert_eq!(whole, [Change { old: 1..4, new: 1..4 }]);
    check(&old, &new, &whole);
}

/// 大檔案頭尾各改一行時，不會整份列出。
#[test]
fn distant_changes_in_a_large_file_stay_separate() {
    let lines: Vec<String> = (0..50_000).map(|i| i.to_string()).collect();
    let old: Vec<&str> = lines.iter().map(String::as_str).collect();
    let mut new = old.clone();
    (new[1], new[49_998]) = ("x", "y");
    assert_eq!(changes(&old, &new), [Change { old: 1..2, new: 1..2 }, Change { old: 49_998..49_999, new: 49_998..49_999 }]);
}
