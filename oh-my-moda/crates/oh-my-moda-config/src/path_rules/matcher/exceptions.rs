//! `!` 例外（FR-298-09、CC C14）：重新開放 deny、ask 的相對規則所比對的檔案。
//!
//! 照 gitignore 由上而下逐層判定：某一層直接符合規則而沒有例外時，其下的檔案都不能重新開放。

use std::borrow::Cow;

use super::{below, Anchor, PathPattern, Roots, Segment};

impl PathPattern {
    /// 能被 `!` 排除的只有相對規則。
    pub(in crate::path_rules) fn can_be_excepted(&self) -> bool {
        self.anchor == Anchor::Roots
    }

    /// deny、ask 的相對規則符合 `names`，而且沒有被 `exceptions` 重新開放。
    /// 起點有多個時，只要在其中一個起點下仍被擋就算符合。
    pub(in crate::path_rules) fn matches_except(&self, exceptions: &[&PathPattern], names: &[Cow<str>], roots: &Roots) -> bool {
        let floating = self.any_depth || self.single_dir;
        std::iter::once(&roots.start).chain(&roots.extra).enumerate().any(|(i, root)| {
            let Some(rest) = below(names, root, true) else { return false };
            if !self.matches_names(rest, floating, true) {
                return false;
            }
            let open: Vec<usize> = exceptions.iter().flat_map(|e| e.reopened(rest, i == 0)).collect();
            let hits = self.levels(rest, floating, true);
            // 沒有直接符合的層：目標是 `secrets/**` 的 `secrets` 本身
            hits.is_empty() || hits.iter().any(|level| !open.contains(level))
        })
    }

    /// 例外重新開放的各層。範圍取較窄的一邊：單層目錄只看起點下，`/` 開頭只看會話起始目錄。
    fn reopened(&self, rest: &[Cow<str>], is_start: bool) -> Vec<usize> {
        match self.anchor {
            Anchor::Source if is_start => self.levels(rest, false, false),
            Anchor::Roots => self.levels(rest, self.any_depth, false),
            _ => Vec::new(),
        }
    }

    /// 直接符合規則的各層：`j` 表示前 `j` 層組成的路徑。`is_dir` 為最後一層是否當成目錄。
    fn levels(&self, names: &[Cow<str>], floating: bool, is_dir: bool) -> Vec<usize> {
        let Some(mut at) = self.reach(names, floating) else { return Vec::new() };
        if self.segments.last() == Some(&Segment::AnyDirs)
            && let Some(first) = at.iter().position(|a| *a)
        {
            at[first] = false; // `src/**` 不含 `src` 本身
        }
        if self.dir_only && !is_dir {
            at[names.len()] = false;
        }
        (1..=names.len()).filter(|j| at[*j]).collect()
    }
}
