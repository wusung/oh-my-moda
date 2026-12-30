//! `ommd purge --all -i`: ask about each project entry (D-170) and trusted folder.

use super::stores::{Backup, Store, Which};
use super::{prompt_yes_no, show_item, PurgeResult};
use std::collections::BTreeSet;
use std::ffi::OsStr;

/// Ask once per entry of `store`, then remove the approved ones in a single update.
/// Returns one result per entry and the backup, if one was made.
pub(super) fn purge_interactively(store: &Store) -> (Vec<PurgeResult>, Option<Backup>) {
    let category = store.kind.category();
    let mut approved: BTreeSet<&OsStr> = BTreeSet::new();
    for key in &store.keys {
        let shown = key.to_string_lossy();
        if prompt_yes_no(&format!("Delete {category} for {shown}? [y/N] ")) {
            approved.insert(key);
        } else {
            show_item("Skipped: ", format!("{category} for {shown}"));
        }
    }
    let (backup, error) = if approved.is_empty() {
        (None, None)
    } else {
        match store.remove(Which::Keys(&approved)) {
            Ok(backup) => (backup, None),
            Err(e) => (None, Some(e)),
        }
    };
    let results = store.keys.iter().map(|key| {
        let asked = approved.contains(key.as_os_str());
        PurgeResult {
            category,
            path: store.path.clone(),
            deleted: asked && error.is_none(),
            error: error.clone().filter(|_| asked),
        }
    });
    (results.collect(), backup)
}
