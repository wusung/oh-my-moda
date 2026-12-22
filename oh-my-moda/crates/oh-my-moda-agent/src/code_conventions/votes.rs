//! 慣例偵測的計票（REQ-242）：多數不夠明確時不下結論（FR-242-03）。

use std::collections::HashMap;
use std::hash::Hash;

/// 各候選慣例的得票數。
#[derive(Debug)]
pub(super) struct Votes<K> {
    counts: HashMap<K, usize>,
}

impl<K> Default for Votes<K> {
    fn default() -> Self {
        Self {
            counts: HashMap::new(),
        }
    }
}

impl<K: Eq + Hash> Votes<K> {
    pub(super) fn add(&mut self, candidate: K) {
        *self.counts.entry(candidate).or_insert(0) += 1;
    }

    /// 沒有任何票時回傳 `None`；有候選取得至少三分之二的票時回傳該候選；
    /// 其餘（分歧、平手）回傳 `split`。
    pub(super) fn verdict(self, split: K) -> Option<K> {
        let total: usize = self.counts.values().sum();
        let (winner, count) = self.counts.into_iter().max_by_key(|(_, count)| *count)?;
        Some(if count * 3 >= total * 2 { winner } else { split })
    }
}
