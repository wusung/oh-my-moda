//! D-258（REQ-221 NFR-221-01）：輸入金鑰的提示出現之前，終端回顯必須已關閉；
//! 沒有成功儲存就結束時，剩下的輸入不得流到下一則訊息或 shell。
//!
//! 全部在真實 PTY 執行建置出的 `ommd`：隔離 HOME、清空環境、假金鑰、本機 stub。
#![cfg(target_os = "linux")]

#[path = "common/pty.rs"]
mod pty;
#[allow(dead_code)]
#[path = "d242_key_endpoint/support.rs"]
mod support;

#[path = "d258_secret_echo/commands.rs"]
mod commands;
#[path = "d258_secret_echo/session.rs"]
mod session;
#[path = "d258_secret_echo/term.rs"]
mod term;
