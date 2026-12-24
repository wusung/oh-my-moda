//! D-239（SA-317）：`disallowedTools` 各層合併。任一層禁用就禁用；managed 的空陣列不清除下層。
//!
//! 舊行為是 managed 有寫時整組取代（`opt_managed_or_file`），使用者與專案的禁用會消失。
//! `allowedTools`、`tools` 維持原合併方式，不在此處理。

/// 清單聯集去重，保留 `base` 的順序，再加入 `over` 中未出現的項目。
pub(super) fn union_into<T: Clone + PartialEq>(base: &mut Vec<T>, over: &[T]) {
    for v in over {
        if !base.contains(v) {
            base.push(v.clone());
        }
    }
}

