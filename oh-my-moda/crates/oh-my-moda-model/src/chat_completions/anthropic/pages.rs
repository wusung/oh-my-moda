//! 模型清單分頁（FR-326-13）。

use serde_json::Value;

/// 單次清單最多讀的頁數。
const MAX_PAGES: usize = 20;

/// 下一頁的 `after_id`。`previous` 是本頁請求用的值，`pages_read` 含本頁。
pub(crate) fn next_after_id(body: &Value, previous: Option<&str>, pages_read: usize) -> Option<String> {
    if body["has_more"] != true || pages_read >= MAX_PAGES {
        return None;
    }
    let last = body["last_id"].as_str().filter(|id| !id.is_empty() && Some(*id) != previous)?;
    Some(last.to_string())
}

#[cfg(test)]
mod tests;
