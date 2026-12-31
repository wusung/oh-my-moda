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
        if let Some(io_err) = current.downcast_ref::<io::Error>() {
            io_err.get_ref().map(|e| e as &(dyn StdError + 'static))
        } else {
            current.source()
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
