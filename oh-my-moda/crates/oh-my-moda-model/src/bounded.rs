//! D-438：供應商回應的大小上限。
//!
//! 超過上限即以 [`TooLarge`] 結束；呼叫端丟棄回應，連線隨之關閉。它不是傳輸錯誤，所以不重試。
//! 訊息只有上限的種類與數值，不含回應內容。以實際收到的位元組計，不看 `Content-Length`。

use reqwest::Response;

/// SSE 單行（不含換行）。
pub(crate) const SSE_LINE_LIMIT: usize = 8 << 20;
/// 單次串流合計。
pub(crate) const SSE_TOTAL_LIMIT: usize = 256 << 20;
/// 整份 JSON 本文，含模型清單。
pub(crate) const BODY_LIMIT: usize = 32 << 20;
/// 錯誤本文；超過時截斷，不另外回錯。
pub(crate) const ERROR_BODY_LIMIT: usize = 1 << 20;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct TooLarge {
    what: &'static str,
    limit: usize,
}

impl std::fmt::Display for TooLarge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "模型回應超過大小上限（{} {} 位元組），已停止讀取", self.what, self.limit)
    }
}

impl std::error::Error for TooLarge {}

/// SSE 的逐行緩衝。
pub(crate) struct Lines {
    buf: Vec<u8>,
    /// `buf` 開頭已確認沒有換行的長度；找換行只掃之後的部分。
    scanned: usize,
    total: usize,
    line_limit: usize,
    total_limit: usize,
}

impl Default for Lines {
    fn default() -> Self {
        Self::with_limits(SSE_LINE_LIMIT, SSE_TOTAL_LIMIT)
    }
}

impl Lines {
    fn with_limits(line_limit: usize, total_limit: usize) -> Self {
        Self { buf: Vec::with_capacity(16 * 1024), scanned: 0, total: 0, line_limit, total_limit }
    }

    pub fn push(&mut self, bytes: &[u8]) -> Result<(), TooLarge> {
        self.total = self.total.saturating_add(bytes.len());
        if self.total > self.total_limit {
            return Err(TooLarge { what: "單次串流合計", limit: self.total_limit });
        }
        self.buf.extend_from_slice(bytes);
        Ok(())
    }

    /// 下一個完整的行（含結尾的 `\n`）；還沒收到換行時回 `None`。
    pub fn next_line(&mut self) -> Result<Option<Vec<u8>>, TooLarge> {
        let end = self.buf[self.scanned..].iter().position(|b| *b == b'\n').map(|pos| self.scanned + pos);
        if end.unwrap_or(self.buf.len()) > self.line_limit {
            return Err(TooLarge { what: "SSE 單行", limit: self.line_limit });
        }
        let Some(end) = end else {
            self.scanned = self.buf.len();
            return Ok(None);
        };
        self.scanned = 0;
        Ok(Some(self.buf.drain(..=end).collect()))
    }

    /// 還沒有換行的剩餘內容。
    pub fn rest(&self) -> &[u8] {
        &self.buf
    }
}

/// 把 `chunk` 接到 `body`；超過 `limit` 時只接到上限並回 `false`。
fn append(body: &mut Vec<u8>, chunk: &[u8], limit: usize) -> bool {
    let room = limit - body.len();
    body.extend_from_slice(&chunk[..chunk.len().min(room)]);
    chunk.len() <= room
}

/// 整份本文，上限 [`BODY_LIMIT`]。
#[derive(Default)]
pub(crate) struct Body(pub Vec<u8>);

impl Body {
    pub fn push(&mut self, chunk: &[u8]) -> Result<(), TooLarge> {
        append(&mut self.0, chunk, BODY_LIMIT).then_some(()).ok_or(TooLarge { what: "回應本文", limit: BODY_LIMIT })
    }
}

/// 讀完整份本文（上限 [`BODY_LIMIT`]）。外層錯誤是讀取失敗，內層是超過上限。
pub(crate) async fn body(mut response: Response) -> Result<Result<Vec<u8>, TooLarge>, reqwest::Error> {
    let mut body = Body::default();
    while let Some(chunk) = response.chunk().await? {
        if let Err(too_large) = body.push(&chunk) {
            return Ok(Err(too_large));
        }
    }
    Ok(Ok(body.0))
}

/// 錯誤本文：最多讀 [`ERROR_BODY_LIMIT`]，超過就截斷並停止讀取。
pub(crate) async fn error_text(mut response: Response) -> Result<String, reqwest::Error> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if !append(&mut body, &chunk, ERROR_BODY_LIMIT) {
            break;
        }
    }
    Ok(String::from_utf8_lossy(&body).into_owned())
}

#[cfg(test)]
mod tests;
