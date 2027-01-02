//! MCP 工具 `inputSchema` 的攤平與不合規排除（REQ-287 FR-287-12～15，SA-417）。
//!
//! 伺服器給的 `inputSchema` 若根層是 `allOf`/`anyOf`/`oneOf`，或根不是 `type: object`，
//! Anthropic API 會以 400 拒絕整個模型請求。`adapt` 把合規的組合字攤平成平面的
//! `properties`/`required`；根非物件、`type` 非 `object`、不符 2020-12 meta-schema、
//! 頂層屬性名不合規、或攤平後仍不合規的工具回傳 `Err`，由目錄層將該工具排除，
//! 而不讓整個模型請求失敗（壞工具不拖垮同伺服器的其他工具）。

use serde_json::Value;

mod flatten;

pub(super) use flatten::{adapt, sanitize_third_party};

#[cfg(test)]
mod tests;
