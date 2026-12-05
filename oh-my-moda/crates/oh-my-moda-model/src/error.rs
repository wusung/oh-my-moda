//! HTTP status classification shared with the fallback-model chain (REQ-174).
//!
//! Two error shapes carry an HTTP status:
//!
//! - [`HttpStatusError`]: emitted by implementations that inspect the status
//!   themselves (AnthropicMessages path). `Display` reproduces the historical
//!   error text byte-for-byte so callers that only format the error see no
//!   change.
//! - `reqwest::Error`: produced by `error_for_status()`; the status is read
//!   via [`reqwest::Error::status`].

/// An HTTP error response from a model endpoint.
#[derive(Debug)]
pub struct HttpStatusError {
    /// Host portion of the endpoint (never credentials).
    pub host: String,
    /// HTTP status code returned by the endpoint.
    pub status: u16,
    /// First ~200 chars of the response body (no credentials are attached to
    /// requests, so the body is not expected to carry secrets; it is still
    /// only for diagnostics and is never forwarded into fallback notices).
    pub snippet: String,
}

impl std::fmt::Display for HttpStatusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "model endpoint {} returned HTTP {}: {}",
            self.host, self.status, self.snippet
        )
    }
}

impl std::error::Error for HttpStatusError {}

/// Extract the HTTP status from an error returned by a model call, if any.
///
/// Returns `Some(status)` only for HTTP responses (any status code);
/// transport-level failures (DNS, connect, timeout, reset) return `None`
/// and never trigger the fallback chain (REQ-174 / OQ-3).
pub fn http_status_of(err: &anyhow::Error) -> Option<u16> {
    if let Some(e) = err.downcast_ref::<HttpStatusError>() {
        return Some(e.status);
    }
    if let Some(e) = err.downcast_ref::<reqwest::Error>() {
        return e.status().map(|s| s.as_u16());
    }
    None
}
