//! `$'…'` 的內容（D-225）：bash 會先換成實際的字元，`$'\x74ouch'` 就是 `touch`。

/// `raw` 是整段 `$'…'`；不是這種寫法時回傳 `None`。
pub(crate) fn ansi(raw: &str) -> Option<String> {
    let body = raw.strip_prefix("$'")?.strip_suffix('\'')?;
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars().peekable();
    // 讀最多 `max` 個數字
    let number = |chars: &mut std::iter::Peekable<std::str::Chars>, radix: u32, max: usize| {
        let mut value = None;
        for _ in 0..max {
            let Some(digit) = chars.peek().and_then(|c| c.to_digit(radix)) else { break };
            value = Some(value.unwrap_or(0u32).wrapping_mul(radix).wrapping_add(digit));
            chars.next();
        }
        value
    };
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let Some(escape) = chars.next() else { break };
        let code = match escape {
            'a' => Some(7),
            'b' => Some(8),
            'e' | 'E' => Some(27),
            'f' => Some(12),
            'n' => Some(10),
            'r' => Some(13),
            't' => Some(9),
            'v' => Some(11),
            '\\' | '\'' | '"' | '?' => Some(u32::from(escape)),
            'c' => chars.next().map(|c| u32::from(c) & 0x1f),
            'x' => {
                let braced = chars.next_if_eq(&'{').is_some();
                let value = number(&mut chars, 16, if braced { 8 } else { 2 });
                if braced {
                    chars.next_if_eq(&'}');
                }
                value
            }
            'u' => number(&mut chars, 16, 4),
            'U' => number(&mut chars, 16, 8),
            '0'..='7' => {
                let first = u32::from(escape) - u32::from('0');
                let mut value = first;
                for _ in 0..2 {
                    let Some(digit) = number(&mut chars, 8, 1) else { break };
                    value = value * 8 + digit;
                }
                Some(value & 0xff)
            }
            _ => None,
        };
        match code.and_then(char::from_u32) {
            Some('\0') => break, // 之後的內容會被丟棄
            Some(c) => out.push(c),
            None => out.extend(['\\', escape]),
        }
    }
    Some(out)
}

/// 把文字中的每一段 `$'…'` 換成實際字元，不看外層的引號；沒有這種寫法時回傳 `None`。
pub(super) fn decoded(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let (mut rest, mut found) = (text, false);
    while let Some(at) = rest.find("$'") {
        let mut escaped = false;
        let end = rest[at + 2..].find(|c| {
            let closes = c == '\'' && !escaped;
            escaped = c == '\\' && !escaped;
            closes
        });
        let Some(end) = end.map(|n| at + 2 + n + 1) else { break };
        out.push_str(&rest[..at]);
        out.push_str(&ansi(&rest[at..end])?);
        (rest, found) = (&rest[end..], true);
    }
    out.push_str(rest);
    found.then_some(out)
}

#[cfg(test)]
mod tests;
