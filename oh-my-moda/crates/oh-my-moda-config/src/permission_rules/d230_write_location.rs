//! D-230 / REQ-322：寫入目標與保護（獨立子模組，避免
//! `permission_rules/tests.rs` 超過 800 行上限）。
//!
//! `#[cfg(all(test, unix))]` 門控由 `permission_rules.rs` 的 `pub mod` 加註，
//! 讓 `std::os::unix::fs` 僅在 unix 測試組建中出現（Windows 組建不碰此檔）。

use super::*;

#[cfg(test)]
mod tests;
