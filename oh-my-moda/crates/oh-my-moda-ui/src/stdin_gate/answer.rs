//! D-283：詢問答案只取可見字元。
//!
//! 詢問中按方向鍵、功能鍵或 Alt 組合鍵，終端會送出 ESC 開頭的控制序列。這些序列不是答案的一部分，
//! 必須在答案比對前去除，否則之後的 `n` 會被判為無效（REQ-316 FR-316-02／03、AC-316-04）。
//! 不完整的尾端 ESC 不在此處刪除，交給 [`super::prompt`] 既有的 Esc 流程處理。
//! 括號貼上標記 `ESC [200~`／`ESC [201~` 原樣保留，貼上內容的處理不變。

use super::ESC;

const PASTE_START: &[u8] = b"\x1b[200~";
const PASTE_END: &[u8] = b"\x1b[201~";

/// 去除答案中的終端控制序列，回傳其餘位元組。
///
/// - CSI：`ESC [` 後接參數／中間位元組（0x20–0x3F），以 0x40–0x7E 結束（例：`ESC [ A`、`ESC [ 1 ; 5 C`）。
///   未結束即遇到其他位元組或行尾時，視為不完整，原樣保留。
/// - SS3：`ESC O` 加一個可列印位元組（例：`ESC O A`）；缺少該位元組時視為不完整，原樣保留。
/// - Alt 組合：`ESC` 加一個可列印位元組（0x20–0x7E，例：`ESC x`）。
/// - 括號貼上（`ESC [200~` 至 `ESC [201~` 之間）原樣保留，不做去除。
/// - 其餘（含結尾的單獨 ESC、`ESC` 後接 ESC 或控制字元）原樣保留。
pub(super) fn strip_sequences(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    let mut in_paste = false;
    while i < bytes.len() {
        if in_paste {
            if bytes[i..].starts_with(PASTE_END) {
                in_paste = false;
                out.extend_from_slice(PASTE_END);
                i += PASTE_END.len();
            } else {
                out.push(bytes[i]);
                i += 1;
            }
            continue;
        }
        if bytes[i] != ESC {
            out.push(bytes[i]);
            i += 1;
            continue;
        }
        if bytes[i..].starts_with(PASTE_START) {
            in_paste = true;
            out.extend_from_slice(PASTE_START);
            i += PASTE_START.len();
            continue;
        }
        let skip = match bytes.get(i + 1) {
            Some(b'[') => csi_end(bytes, i + 2).map(|end| end - i),
            Some(b'O') => bytes.get(i + 2).filter(|&&b| printable(b)).map(|_| 3),
            Some(&b) if printable(b) => Some(2),
            _ => None,
        };
        match skip {
            Some(n) => i += n,
            None => {
                out.push(ESC);
                i += 1;
            }
        }
    }
    out
}

/// CSI 參數起點 `from` 起，回傳結束位元組之後的位置；不完整為 `None`。
fn csi_end(bytes: &[u8], from: usize) -> Option<usize> {
    let body = bytes[from..].iter().position(|b| !(0x20..=0x3f).contains(b))?;
    let fin = bytes[from + body];
    (0x40..=0x7e).contains(&fin).then_some(from + body + 1)
}

fn printable(b: u8) -> bool {
    (0x20..=0x7e).contains(&b)
}

#[cfg(test)]
mod tests;
