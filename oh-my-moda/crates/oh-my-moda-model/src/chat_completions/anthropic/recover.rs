//! thinking 區塊綁定對話的 400（FR-326-09）。

/// 端點拒收屬於另一段對話的 thinking。`detail` 須是完整錯誤字串，不可用 200 字的摘要。
pub(crate) fn is_bound_rejection(status: u16, detail: &str) -> bool {
    status == 400 && detail.contains("The block is bound to a different conversation")
}

#[cfg(test)]
mod tests;
