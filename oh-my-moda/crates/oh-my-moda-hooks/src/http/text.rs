//! 會進入訊息與日誌的文字：網址顯示、機密遮蔽、控制字元過濾與截斷。
use url::{Position, Url};

/// 比這短的值不遮蔽：不足以當作憑證，遮蔽反而會破壞一般文字。
const MIN_SECRET: usize = 6;
const REDACTED: &str = "[redacted]";

/// 去除帳號密碼、查詢字串與片段的網址。`url` 已把控制字元與非 ASCII 字元編碼。
pub(super) fn display_url(url: &Url) -> String {
    let mut shown = url.clone();
    // 無法設定（例如 `mailto:`）時表示本來就沒有帳號密碼。
    let _ = shown.set_username("");
    let _ = shown.set_password(None);
    strip_controls(&shown[..Position::AfterPath])
}

/// 不得出現在任何輸出的值；伺服器可能把收到的標頭原樣送回。
#[derive(Default)]
pub(super) struct Secrets(Vec<String>);

impl Secrets {
    pub(super) fn add(&mut self, value: &str) {
        let value = strip_controls(value.trim());
        if value.chars().count() >= MIN_SECRET && !self.0.contains(&value) {
            self.0.push(value);
            // 較長的先換，避免較短的值先換掉其中一段而留下其餘部分。
            self.0.sort_by_key(|s| std::cmp::Reverse(s.len()));
        }
    }

    /// 加入網址中的帳號、密碼與查詢字串（原文與解碼後）。
    pub(super) fn add_url(&mut self, url: &Url) {
        let parts = [url.username(), url.password().unwrap_or_default(), url.query().unwrap_or_default()];
        for part in parts {
            self.add(part);
            self.add(&percent_decode(part));
        }
        for part in url.query().unwrap_or_default().split('&') {
            let value = part.split_once('=').map_or(part, |(_, v)| v);
            self.add(value);
            self.add(&percent_decode(value));
        }
    }

    /// 伺服器回傳的文字：先過濾控制字元（否則可用來切開機密），再遮蔽，最後截斷。
    pub(super) fn clean(&self, text: &str, max_chars: usize) -> String {
        let mut out = strip_controls(text);
        for secret in &self.0 {
            out = out.replace(secret.as_str(), REDACTED);
        }
        match out.char_indices().nth(max_chars) {
            Some((end, _)) => format!("{}… (truncated)", &out[..end]),
            None => out,
        }
    }
}

/// 移除終端控制字元與雙向控制字元，保留換行與 Tab。
/// 判斷範圍同 agent crate 的 `prompt_text::is_terminal_control`（D-181）；hooks 不能相依 agent。
pub(super) fn strip_controls(text: &str) -> String {
    let keep = |c: &char| match c {
        '\n' | '\t' => true,
        '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}' => false,
        c => !c.is_control(),
    };
    text.chars().filter(keep).collect()
}

/// 解碼一次 `%XX`；不完整的序列維持原樣。
pub(super) fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let (mut out, mut i) = (Vec::with_capacity(bytes.len()), 0);
    while i < bytes.len() {
        let hex = |at: usize| bytes.get(at).and_then(|b| (*b as char).to_digit(16));
        match (bytes[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(high), Some(low)) => {
                out.push((high * 16 + low) as u8);
                i += 3;
            }
            (byte, ..) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests;
