//! D-241：managed 的 `skills`、`context`、`checkpoint` 逐鍵合併，保留下層其他鍵。
//!
//! [`overlay`]：managed 只覆寫它「寫出」的單一鍵（依原始鍵存在與否，見 [`LayerKeys`]）；
//! `skills.paths` 清單各層聯集去重，managed 的空陣列不清除下層。
//!
//! 其他區段（keybindings、statusLine、vim、worktree 等）不在此處理。

use super::disallowed::union_into;
use super::{LayerKeys, Settings};

/// managed 逐鍵覆寫 file 層的 `skills`、`context`、`checkpoint`。`keys` 為 managed 原始設定的鍵集合。
pub(super) fn overlay(base: &mut Settings, managed: &Settings) {
    let keys = &managed.layer_keys;

    // skills：`auto_load` 逐鍵覆寫；`paths` 各層聯集去重，managed 的空陣列不清除下層。
    if keys.has("skills.auto_load") {
        base.skills.auto_load = managed.skills.auto_load;
    }
    union_into(&mut base.skills.paths, &managed.skills.paths);

    // context：單一值鍵以 managed 為準。
    if keys.has("context.autocompact") {
        base.context.autocompact = managed.context.autocompact.clone();
    }
    if keys.has("context.autoCompactWindow") {
        base.context.auto_compact_window = managed.context.auto_compact_window.clone();
    }
    if keys.has("context.summary_length") {
        base.context.summary_length = managed.context.summary_length;
    }
    if keys.has("context.preserve_remember") {
        base.context.preserve_remember = managed.context.preserve_remember;
    }

    // checkpoint：單一值鍵以 managed 為準。
    if keys.has("checkpoint.enabled") {
        base.checkpoint.enabled = managed.checkpoint.enabled;
    }
    if keys.has("checkpoint.max_checkpoints") {
        base.checkpoint.max_checkpoints = managed.checkpoint.max_checkpoints;
    }
    if keys.has("checkpoint.cleanup_period_days") {
        base.checkpoint.cleanup_period_days = managed.checkpoint.cleanup_period_days;
    }
}

#[cfg(test)]
mod tests;
