//! statusLine 輸出消毒與排版（REQ-076 FR-076-03、NFR-076-03）。
//!
//! 只放行 ANSI SGR（`ESC [ … m`）與 OSC 8 超連結；其他 CSI／OSC（含 OSC 52
//! 剪貼簿寫入）、其他 ESC 序列、C0（`\n` 除外）、DEL 與 C1 控制字元一律移除。

/// 消毒腳本輸出：保留文字、換行、SGR 與 OSC 8，其餘控制序列移除。
pub fn sanitize(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\x1b' {
            i = match chars.get(i + 1) {
                Some('[') => take_csi(&chars, i + 2, &mut out),
                Some(']') => take_osc(&chars, i + 2, &mut out),
                Some(_) => i + 2,
                None => i + 1,
            };
            continue;
        }
        match c {
            '\n' => out.push('\n'),
            '\t' => out.push(' '),
            c if c.is_control() => {}
            c => out.push(c),
        }
        i += 1;
    }
    out
}

/// CSI：參數位元組 0x20–0x3F、終止位元組 0x40–0x7E。只保留純數字參數的 SGR。
fn take_csi(chars: &[char], start: usize, out: &mut String) -> usize {
    let mut j = start;
    while j < chars.len() && ('\x20'..='\x3f').contains(&chars[j]) {
        j += 1;
    }
    if j >= chars.len() || !('\x40'..='\x7e').contains(&chars[j]) {
        return j;
    }
    let params: String = chars[start..j].iter().collect();
    if chars[j] == 'm' && params.chars().all(|p| p.is_ascii_digit() || p == ';' || p == ':') {
        out.push_str("\x1b[");
        out.push_str(&params);
        out.push('m');
    }
    j + 1
}

/// OSC：以 BEL、ST（`ESC \`）或 C1 ST 結束。只保留 `8;` 開頭的超連結。
/// 未結束的 OSC 吞掉到該行結尾為止。
fn take_osc(chars: &[char], start: usize, out: &mut String) -> usize {
    let mut j = start;
    while j < chars.len() {
        let (end, next) = match chars[j] {
            '\x07' | '\u{9c}' => (j, j + 1),
            '\x1b' if chars.get(j + 1) == Some(&'\\') => (j, j + 2),
            '\n' => return j,
            _ => {
                j += 1;
                continue;
            }
        };
        let body: String = chars[start..end].iter().collect();
        if body.starts_with("8;") && !body.chars().any(char::is_control) {
            out.push_str("\x1b]");
            out.push_str(&body);
            out.push_str("\x1b\\");
        }
        return next;
    }
    j
}

/// 把消毒後的輸出切成列：去掉尾端空列，每列加 `padding` 個空白並截斷到
/// 終端寬度減 1（避免自動換行打亂列數），超出以 `…` 結尾。
pub fn fit_rows(output: &str, padding: usize, cols: u16) -> Vec<String> {
    let trimmed = output.trim_end_matches('\n');
    if trimmed.trim().is_empty() {
        return Vec::new();
    }
    let width = (cols as usize).saturating_sub(1).max(1);
    trimmed
        .split('\n')
        .map(|line| {
            let padded = format!("{}{}", " ".repeat(padding), line);
            console::truncate_str(&padded, width, "…").into_owned()
        })
        .collect()
}
