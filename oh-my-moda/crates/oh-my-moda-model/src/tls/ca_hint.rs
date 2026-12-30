//! SA-376（REQ-327 FR-327-11）：憑證驗證失敗時的 CA 提示。
//!
//! 沿 `source()` 找 `rustls::Error::InvalidCertificate(CertificateError::UnknownIssuer)`。
//! `io::Error` 的 `source()` 會跳過它包住的錯誤，所以每一層若是 `io::Error`，
//! 要另外用 `get_ref()` 往內找。

use std::error::Error as StdError;
use std::io;

use rustls::{CertificateError, Error};

/// 憑證驗證失敗時的 CA 提示；沒有提示時回傳 `None`。
pub fn ca_hint(error: &(dyn StdError + 'static)) -> Option<&'static str> {
    let mut current: &dyn StdError = error;
    loop {
        if let Some(rustls_err) = current.downcast_ref::<Error>() {
            if let Error::InvalidCertificate(CertificateError::UnknownIssuer) = rustls_err {
                return Some(
                    "if this network uses a private CA, set NODE_EXTRA_CA_CERTS to its PEM file or add it to the system certificate store",
                );
            }
        }
        // io::Error 的 source() 會跳過它包住的錯誤，須額外用 get_ref() 往內找。
        if let Some(io_err) = current.downcast_ref::<io::Error>() {
            if let Some(inner) = io_err.get_ref() {
                current = inner;
                continue;
            }
        }
        match current.source() {
            Some(next) => current = next,
            None => break,
        }
    }
    None
}

#[cfg(test)]
mod tests;
