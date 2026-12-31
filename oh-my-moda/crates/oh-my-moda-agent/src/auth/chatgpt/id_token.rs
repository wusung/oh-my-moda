//! ID token 驗證（REQ-324 FR-324-09）。
//!
//! 以 OpenAI 公開的 JWKS 驗證簽章，再檢查發行者、受眾、到期時間與 nonce。
//! 簽章通過後才解析內容；錯誤不含 token 內容。

use crate::auth::chatgpt::ISSUER;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use ring::signature::{RsaPublicKeyComponents, RSA_PKCS1_2048_8192_SHA256};
use serde_json::Value;
use std::fmt;

/// 已驗證的使用者身分。
#[derive(Debug)]
pub struct Identity {
    pub subject: String,
    pub email: Option<String>,
}

/// 驗證 ID token 時的預期值。
pub struct Expected<'a> {
    pub client_id: &'a str,
    pub nonce: &'a str,
    pub now: i64,
}

#[derive(Debug)]
pub enum IdTokenError {
    InvalidFormat,
    UnsupportedAlgorithm,
    KeyNotFound,
    SignatureInvalid,
    InvalidIssuer,
    InvalidAudience,
    TokenExpired,
    InvalidNonce,
    MissingSubject,
}

/// `token` 是 `jwks` 金鑰簽發、對 `expected` 客戶端的有效 ID token 時回傳身分。
pub fn verify(token: &str, jwks: &Value, expected: &Expected<'_>) -> Result<Identity, IdTokenError> {
    let segments: Vec<&str> = token.split('.').collect();
    if segments.len() != 3 {
        return Err(IdTokenError::InvalidFormat);
    }
    let [header_segment, payload_segment, signature_segment] = segments[..] else {
        return Err(IdTokenError::InvalidFormat); // unreachable，同上保險
    };

    // 解析標頭。
    let header: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(header_segment).map_err(|_| IdTokenError::InvalidFormat)?)
        .map_err(|_| IdTokenError::InvalidFormat)?;
    let alg = header.get("alg").and_then(Value::as_str).unwrap_or("");
    if alg != "RS256" {
        // `none` 與其他所有非 RS256 的值都拒絕。
        return Err(IdTokenError::UnsupportedAlgorithm);
    }

    // 以 kid 找 kty 為 RSA 的金鑰；找不到就拒絕，不可改用其他金鑰。
    let kid = header.get("kid").and_then(Value::as_str).unwrap_or("");
    let keys = jwks.get("keys").and_then(Value::as_array).ok_or(IdTokenError::KeyNotFound)?;
    let key = keys.iter().find(|k| {
        k.get("kty").and_then(Value::as_str) == Some("RSA")
            && k.get("kid").and_then(Value::as_str) == Some(kid)
    }).ok_or(IdTokenError::KeyNotFound)?;
    let n = base64url_bytes(key, "n")?;
    let e = base64url_bytes(key, "e")?;

    // 簽章通過後才解析內容。
    let signing_input = format!("{header_segment}.{payload_segment}");
    let signature = URL_SAFE_NO_PAD.decode(signature_segment).map_err(|_| IdTokenError::InvalidFormat)?;
    RsaPublicKeyComponents { n: &n, e: &e }
        .verify(&RSA_PKCS1_2048_8192_SHA256, signing_input.as_bytes(), &signature)
        .map_err(|_| IdTokenError::SignatureInvalid)?;

    let claims: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload_segment).map_err(|_| IdTokenError::InvalidFormat)?)
        .map_err(|_| IdTokenError::InvalidFormat)?;

    // 發行者。
    if claims.get("iss").and_then(Value::as_str) != Some(ISSUER) {
        return Err(IdTokenError::InvalidIssuer);
    }

    // 受眾：字串等於 client_id，或只有一個元素且等於 client_id 的陣列；多個元素拒絕。
    let aud_ok = match claims.get("aud") {
        Some(Value::String(s)) => s == expected.client_id,
        Some(Value::Array(arr)) => arr.len() == 1 && arr[0].as_str() == Some(expected.client_id),
        _ => false,
    };
    if !aud_ok {
        return Err(IdTokenError::InvalidAudience);
    }

    // 到期時間：exp + 60 > now（容許 60 秒時鐘差）。
    let exp = claims.get("exp").and_then(Value::as_i64).ok_or(IdTokenError::TokenExpired)?;
    if exp.saturating_add(60) <= expected.now {
        return Err(IdTokenError::TokenExpired);
    }

    // nonce 完全相同。
    if claims.get("nonce").and_then(Value::as_str) != Some(expected.nonce) {
        return Err(IdTokenError::InvalidNonce);
    }

    // sub 是非空字串；email 可以沒有。
    let subject = claims.get("sub").and_then(Value::as_str).ok_or(IdTokenError::MissingSubject)?;
    if subject.is_empty() {
        return Err(IdTokenError::MissingSubject);
    }
    let email = claims.get("email").and_then(Value::as_str).map(|s| s.to_string());

    Ok(Identity {
        subject: subject.to_string(),
        email,
    })
}

fn base64url_bytes(key: &Value, field: &str) -> Result<Vec<u8>, IdTokenError> {
    let s = key.get(field).and_then(Value::as_str).ok_or(IdTokenError::KeyNotFound)?;
    URL_SAFE_NO_PAD.decode(s).map_err(|_| IdTokenError::KeyNotFound)
}

impl fmt::Display for IdTokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdTokenError::InvalidFormat => write!(f, "ID token 格式不正確（應為 header.payload.signature）"),
            IdTokenError::UnsupportedAlgorithm => write!(f, "ID token 的 alg 必須是 RS256"),
            IdTokenError::KeyNotFound => write!(f, "JWKS 中找不到對應的 RSA 金鑰"),
            IdTokenError::SignatureInvalid => write!(f, "ID token 簽章驗證失敗"),
            IdTokenError::InvalidIssuer => write!(f, "ID token 的發行者不符"),
            IdTokenError::InvalidAudience => write!(f, "ID token 的受眾不符"),
            IdTokenError::TokenExpired => write!(f, "ID token 已到期"),
            IdTokenError::InvalidNonce => write!(f, "ID token 的 nonce 不符"),
            IdTokenError::MissingSubject => write!(f, "ID token 缺少 sub"),
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
