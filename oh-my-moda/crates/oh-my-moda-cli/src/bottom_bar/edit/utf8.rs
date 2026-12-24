//! UTF-8 解碼（D-185／REQ-285 FR-285-03）：一次一個位元組。
//!
//! 合法字元即時送出；確定不合法的位元組成為 [`Item::Invalid`]，其餘位元組照常解碼；
//! 只是還沒收完的序列留在 `partial` 等待後續位元組。

use super::Item;

/// 收進一個 ≥ 0x80 的位元組。
pub(super) fn push_byte(partial: &mut Vec<u8>, items: &mut Vec<Item>, b: u8) {
    partial.push(b);
    let bytes = std::mem::take(partial);
    let mut rest = bytes.as_slice();
    loop {
        match std::str::from_utf8(rest) {
            Ok(s) => {
                items.extend(s.chars().map(Item::Char));
                return;
            }
            Err(e) => {
                let (ok, after) = rest.split_at(e.valid_up_to());
                items.extend(std::str::from_utf8(ok).unwrap_or("").chars().map(Item::Char));
                match e.error_len() {
                    Some(n) => {
                        items.push(Item::Invalid(after[..n].to_vec()));
                        rest = &after[n..];
                    }
                    None => {
                        *partial = after.to_vec();
                        return;
                    }
                }
            }
        }
    }
}

/// 未完成的序列遇到 ASCII、控制鍵或 Enter 時，確定為不合法。
pub(super) fn flush(partial: &mut Vec<u8>, items: &mut Vec<Item>) {
    if !partial.is_empty() {
        items.push(Item::Invalid(std::mem::take(partial)));
    }
}
