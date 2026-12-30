//! Chat Completions 協定的標頭（REQ-323 FR-323-40、41）。
//!
//! `ExtraHeaders` 只加在送往自訂供應商的請求；`User-Agent: ommd/<版本>` 一律帶入。
//! 禁用的標頭名稱、無效名稱與含換行的名稱/值一律拒絕；錯誤訊息與 `Debug`
//! 不含標頭值（NFR-323-01）。

use reqwest::header::{HeaderName, HeaderValue};
use reqwest::RequestBuilder;

/// 禁用的標頭名稱（小寫），送往自訂供應商時一律不得設定（FR-323-40）。
const FORBIDDEN_HEADERS: &[&str] = &[
    "authorization",
    "host",
    "content-length",
    "transfer-encoding",
    "connection",
    "content-type",
    "user-agent",
];

/// 被拒絕的標頭：訊息只含名稱與原因，不含值；`Debug` 也不得印出值。
#[derive(Clone, PartialEq, Eq)]
pub struct HeaderRejected {
    pub name: String,
    pub reason: &'static str,
}

impl std::fmt::Debug for HeaderRejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "HeaderRejected {{ name: {:?}, reason: {:?} }}",
            self.name, self.reason
        )
    }
}

impl std::fmt::Display for HeaderRejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "rejected header {}: {}", self.name, self.reason)
    }
}

impl std::error::Error for HeaderRejected {}

/// 只送給單一供應商的額外標頭，與 `User-Agent`。
///
/// `Debug` 只列名稱，不列值（NFR-323-01）。
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ExtraHeaders {
    /// 小寫名稱 → 值（已驗證過）。
    inner: Vec<(String, String)>,
}

impl std::fmt::Debug for ExtraHeaders {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set()
            .entries(self.inner.iter().map(|(name, _)| name.as_str()))
            .finish()
    }
}

impl ExtraHeaders {
    /// 建立空的標頭集。
    pub fn new() -> Self {
        Self { inner: Vec::new() }
    }

    /// 解析單一名稱與值；禁用的名稱、無效名稱或含換行的名稱/值回 `Err`。
    pub fn parse(name: &str, value: &str) -> Result<Self, HeaderRejected> {
        let mut this = Self::new();
        this.insert(name, value)?;
        Ok(this)
    }

    /// 加入一組標頭（名稱小寫化後儲存）。同名標頭（不分大小寫）以後加入的值取代。
    pub fn insert(&mut self, name: &str, value: &str) -> Result<(), HeaderRejected> {
        check_header(name, value)?;
        let lower = name.to_ascii_lowercase();
        if let Some(entry) = self.inner.iter_mut().find(|(n, _)| *n == lower) {
            entry.1 = value.to_string();
        } else {
            self.inner.push((lower, value.to_string()));
        }
        Ok(())
    }

    /// 加上所有標頭與 `User-Agent: ommd/<版本>`。
    pub fn apply(&self, request: RequestBuilder, version: &str) -> RequestBuilder {
        let mut request = request.header("User-Agent", format!("ommd/{version}"));
        for (name, value) in &self.inner {
            request = request.header(name, value);
        }
        request
    }
}

/// 檢查標頭名稱與值；違規回 `Err`，訊息只含名稱與原因。
fn check_header(name: &str, value: &str) -> Result<(), HeaderRejected> {
    if name.contains('\n') || name.contains('\r') {
        return Err(HeaderRejected {
            name: name.to_string(),
            reason: "header name contains newline",
        });
    }
    if value.contains('\n') || value.contains('\r') {
        return Err(HeaderRejected {
            name: name.to_string(),
            reason: "header value contains newline",
        });
    }
    let lower = name.to_ascii_lowercase();
    if FORBIDDEN_HEADERS.iter().any(|&forbidden| forbidden == lower) {
        return Err(HeaderRejected {
            name: name.to_string(),
            reason: "forbidden header name",
        });
    }
    HeaderName::from_bytes(name.as_bytes())
        .map_err(|_| HeaderRejected {
            name: name.to_string(),
            reason: "invalid header name",
        })?;
    HeaderValue::from_str(value)
        .map_err(|_| HeaderRejected {
            name: name.to_string(),
            reason: "invalid header value",
        })?;
    Ok(())
}

#[cfg(test)]
mod tests;
