//! SA-376（REQ-327 FR-327-11）：憑證驗證失敗時的 CA 提示。
//!
//! 沿 `source()` 找 `rustls::Error::InvalidCertificate(CertificateError::UnknownIssuer)`。
//! `io::Error` 的 `source()` 會跳過它包住的錯誤，所以每一層若是 `io::Error`，
//! 要另外用 `get_ref()` 往內找。

use std::error::Error as StdError;
use std::io;

use rustls::{CertificateError, Error};

/// 走訪錯誤鏈：沿 `source()` 走訪；`io::Error` 額外用 `get_ref()` 往內找。
pub(super) fn error_chain<'a>(
    error: &'a (dyn StdError + 'static),
) -> impl Iterator<Item = &'a (dyn StdError + 'static)> {
    std::iter::successors(Some(error), |&current| {
        // io::Error 的 source() 會跳過它包住的錯誤，須先用 get_ref() 往內找。
        match current.downcast_ref::<io::Error>().and_then(|e| e.get_ref()) {
            Some(inner) => Some(inner as &(dyn StdError + 'static)),
            None => current.source(),
        }
    })
}

/// 憑證驗證失敗時的 CA 提示；沒有提示時回傳 `None`。
pub fn ca_hint(error: &(dyn StdError + 'static)) -> Option<&'static str> {
    for current in error_chain(error) {
        if let Some(rustls_err) = current.downcast_ref::<Error>() {
            if let Error::InvalidCertificate(CertificateError::UnknownIssuer) = rustls_err {
                return Some(
                    "if this network uses a private CA, set NODE_EXTRA_CA_CERTS to its PEM file or add it to the system certificate store",
                );
            }
        }
    }
    None
}

#[cfg(test)]
mod tests;
