//! HTTP 傳輸的錯誤與輸出遮蔽（REQ-319 FR-319-12）。
//! 所有 HTTP 相關訊息都經過 [`Sanitizer::clean`]，順序：換回 `${VAR}` → 遮蔽標頭的完整值 → 遮蔽 `user:pass@` → 移除控制字元。

use oh_my_moda_config::mcp_expand::Redactor;

/// 顯示上限（字元）。
pub(crate) const SHOWN_CHARS: usize = 500;
const REPLACEMENT: &str = "<redacted>";

/// 遮蔽器：持有本次展開的 [`Redactor`] 與設定標頭的展開值。
pub(crate) struct Sanitizer {
    redactor: Redactor,
    /// 設定 `headers` 的展開值（伺服器可能把收到的標頭回傳）；長的在前。
    secrets: Vec<String>,
}

impl Sanitizer {
    pub(crate) fn new<'a>(redactor: Redactor, header_values: impl Iterator<Item = &'a str>) -> Self {
        let mut secrets: Vec<String> = header_values.filter(|v| !v.is_empty()).map(str::to_string).collect();
        secrets.sort_by_key(|s| std::cmp::Reverse(s.len()));
        secrets.dedup();
        Self { redactor, secrets }
    }

    /// 換回 `${VAR}`、遮蔽標頭值與 `user:pass@`。用於 `isError` 結果與錯誤文字。
    pub(crate) fn redact(&self, text: &str) -> String {
        let mut out = self.redactor.redact(text);
        for secret in &self.secrets {
            out = out.replace(secret.as_str(), REPLACEMENT);
        }
        mask_userinfo(&out)
    }

    /// [`Self::redact`] 加上移除控制字元（ESC、CR、LF 等）。
    pub(crate) fn clean(&self, text: &str) -> String {
        self.redact(text).chars().filter(|c| !c.is_control()).collect()
    }

    /// 伺服器提供的文字：清理後標示來源，超過上限截斷。
    pub(crate) fn server_text(&self, text: &str) -> String {
        format!("server message: {}", truncate(&self.clean(text), SHOWN_CHARS))
    }
}

/// 超過 `max` 字元時截斷並加 `...`。
pub(crate) fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max).collect();
    out.push_str("...");
    out
}

/// 把 `scheme://user:pass@host` 的帳密部分換成 `***`。
fn mask_userinfo(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(pos) = rest.find("://") {
        let (head, tail) = rest.split_at(pos + 3);
        out.push_str(head);
        let end = tail.find(|c: char| c.is_whitespace() || matches!(c, '/' | '?' | '#' | '"')).unwrap_or(tail.len());
        match tail[..end].rfind('@') {
            Some(at) => {
                out.push_str("***");
                rest = &tail[at..];
            }
            None => rest = tail,
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests;
