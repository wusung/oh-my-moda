//! `ommd purge --all -i`: ask about each `~/.claude.json` project entry (D-170).

use super::{claude_json, prompt_yes_no, show_item, PurgeResult, ENTRY_CATEGORY};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Ask once per entry in `keys`, then remove the approved ones in a single update.
/// Returns one result per entry and the backup, if one was made.
pub(super) fn purge_interactively(claude_json_path: &Path, keys: &[String]) -> (Vec<PurgeResult>, Option<PathBuf>) {
    let mut approved: BTreeSet<&str> = BTreeSet::new();
    for key in keys {
        if prompt_yes_no(&format!("Delete {ENTRY_CATEGORY} for {key}? [y/N] ")) {
            approved.insert(key);
        } else {
            show_item("Skipped: ", format!("{ENTRY_CATEGORY} for {key}"));
        }
    }
    let (backup, error) = if approved.is_empty() {
        (None, None)
    } else {
        match claude_json::remove_keys(claude_json_path, &approved) {
            Ok(backup) => (backup, None),
            Err(e) => (None, Some(e)),
        }
    };
    let results = keys.iter().map(|key| {
        let asked = approved.contains(key.as_str());
        PurgeResult {
            category: ENTRY_CATEGORY,
            path: claude_json_path.to_path_buf(),
            deleted: asked && error.is_none(),
            error: error.clone().filter(|_| asked),
        }
    });
    (results.collect(), backup)
}
