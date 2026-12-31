//! D-230 / REQ-322：寫入目標與保護（獨立子模組，避免
//! `permission_rules/tests.rs` 超過 800 行上限）。

use super::*;
use std::os::unix::fs::{MetadataExt, PermissionsExt};

#[cfg(test)]
mod tests;
