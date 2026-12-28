//! HTTP 傳輸的錯誤與輸出遮蔽（REQ-319 FR-319-12）。
//! 所有 HTTP 相關訊息都經過 [`Sanitizer::clean`]，順序：換回 `${VAR}` → 遮蔽秘密（標頭值、session id）→ 遮蔽 `user:pass@` → 移除控制字元。

use oh_my_moda_config::mcp_expand::Redactor;
use std::cmp::Reverse;
use std::sync::Mutex as StdMutex;

/// 顯示上限（字元）。
pub(crate) const SHOWN_CHARS: usize = 500;
const REPLACEMENT: &str = "<redacted>";
/// 不含敏感名稱的標頭值，長度至少要這麼長才遮蔽（避免 `X-Mode: 1` 把所有 `1` 改掉）。
const MIN_UNNAMED_LEN: usize = 8;
/// 標頭名稱含以下字樣時，任何長度的值都遮蔽。
const SENSITIVE_NAMES: [&str; 6] = ["auth", "key", "token", "secret", "cookie", "password"];
pub(crate) const OUTCOME_UNKNOWN: &str = "The outcome is unknown: the tool may have run. Check before calling it again.";

/// 遮蔽器：持有本次展開的 [`Redactor`] 與秘密清單。
pub(crate) struct Sanitizer {
    redactor: Redactor,
    /// 設定標頭的值（含一個字加空格後的內容）與連線後收到的 session id；長的在前。
    secrets: StdMutex<Vec<String>>,
}

impl Sanitizer {
    /// `headers` 為設定中的 (名稱, 展開值)。
    pub(crate) fn new<'a>(redactor: Redactor, headers: impl Iterator<Item = (&'a str, &'a str)>) -> Self {
        let mut secrets = Vec::new();
        for (name, value) in headers {
            let lower = name.to_ascii_lowercase();
            let sensitive = SENSITIVE_NAMES.iter().any(|s| lower.contains(s));
            let mut candidates = vec![value.trim()];
            if let Some((scheme, rest)) = value.trim().split_once(' ') {
                if !scheme.is_empty() {
                    candidates.push(rest.trim());
                }
            }
            for candidate in candidates {
                if !candidate.is_empty() && (sensitive || candidate.chars().count() >= MIN_UNNAMED_LEN) {
                    secrets.push(candidate.to_string());
                }
            }
        }
        sort_longest_first(&mut secrets);
        Self { redactor, secrets: StdMutex::new(secrets) }
    }

    /// 新增秘密（連線後收到的 session id；之後所有輸出都遮蔽，包含重新初始化前的舊值）。
    pub(crate) fn add_secret(&self, value: &str) {
        let mut secrets = self.secrets.lock().unwrap();
        if !value.is_empty() && !secrets.iter().any(|s| s == value) {
            secrets.push(value.to_string());
            sort_longest_first(&mut secrets);
        }
    }

    /// 換回 `${VAR}`、遮蔽秘密與 `user:pass@`。用於 `isError` 結果與錯誤文字。
    pub(crate) fn redact(&self, text: &str) -> String {
        let mut out = self.redactor.redact(text);
        for secret in self.secrets.lock().unwrap().iter() {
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

fn sort_longest_first(values: &mut Vec<String>) {
    values.sort_by_key(|s| Reverse(s.len()));
    values.dedup();
}

/// 結果不明的說明：只有 `tools/call` 可能已經執行。其他方法回空字串。
pub(crate) fn outcome_note(method: &str) -> &'static str {
    if method == "tools/call" {
        OUTCOME_UNKNOWN
    } else {
        ""
    }
}

/// 在訊息後加上 [`outcome_note`]（有的話）。
pub(crate) fn with_outcome(mut msg: String, method: &str) -> String {
    let note = outcome_note(method);
    if !note.is_empty() {
        msg.push(' ');
        msg.push_str(note);
    }
    msg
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
