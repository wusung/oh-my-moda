//! D-242（REQ-184 FR-184-08、09）：Anthropic 與 moda 的金鑰只送往對應的端點。
//!
//! 全部執行建置出的 `ommd`：隔離 HOME、清空環境、假金鑰、本機 stub。
//! AC-184-15 與決策函式的列舉測試在 `oh-my-moda-config` 的 `key_policy/tests.rs`。
#![cfg(target_os = "linux")]

#[path = "common/pty.rs"]
mod pty;
#[path = "d242_key_endpoint/support.rs"]
mod support;

#[path = "d242_key_endpoint/anthropic_key.rs"]
mod anthropic_key;
#[path = "d242_key_endpoint/interactive.rs"]
mod interactive;
#[path = "d242_key_endpoint/moda_key.rs"]
mod moda_key;
#[path = "d242_key_endpoint/netns.rs"]
mod netns;
#[path = "d242_key_endpoint/request_paths.rs"]
mod request_paths;
#[path = "d242_key_endpoint/single_reader.rs"]
mod single_reader;
