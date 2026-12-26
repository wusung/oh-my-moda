//! `$'…'` 的跳脫。

/// `$'…'` 的內容。
pub(crate) fn ansi(raw: &str) -> Option<String> {
    let mut chars = raw.strip_prefix("$'")?.strip_suffix('\'')?.chars().peekable();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let escape = chars.next()?;
        let mut number = |first: Option<u32>, radix: u32, max: usize| {
            let mut value = first;
            for _ in 0..max {
                let Some(digit) = chars.peek().and_then(|c| c.to_digit(radix)) else { break };
                value = Some(value.unwrap_or(0) * radix + digit);
                chars.next();
            }
            value
        };
        let code = match escape {
            'n' => Some(10),
            't' => Some(9),
            'r' => Some(13),
            'a' | 'b' | 'e' | 'E' | 'f' | 'v' => Some(7), // 只要是控制字元，不影響找出命令
            '\\' | '\'' | '"' | '?' => Some(u32::from(escape)),
            'x' => number(None, 16, 2),
            'u' => number(None, 16, 4),
            'U' => number(None, 16, 8),
            '0'..='7' => number(escape.to_digit(8), 8, 2),
            _ => None,
        };
        match code {
            Some(0) => break, // bash 到 NUL 為止
            Some(code) => out.push(char::from_u32(code).unwrap_or('?')),
            None => out.extend(['\\', escape]), // 不認得的跳脫照原樣保留
        }
    }
    Some(out)
}
