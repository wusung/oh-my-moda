//! 執行 `rm` 時攔截家目錄與系統目錄（D-256，REQ-328）。

#[cfg(unix)]
pub mod judge;
