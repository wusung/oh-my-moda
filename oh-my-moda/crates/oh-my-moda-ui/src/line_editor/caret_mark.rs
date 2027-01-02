//! 游標標記 `ESC[?<游標後的 Token 數>;<欄位 + 1，沒有為 0>D`：草稿以位元組跨週期保存時帶著游標。
//! 終端不會送出這個序列。

/// [`Buffer::mark`](super::Buffer::mark) 的值寫成標記。
pub fn encode(after: usize, goal: usize) -> Vec<u8> {
    format!("\x1b[?{after};{goal}D").into_bytes()
}

/// `seq` 是完整的標記時回傳兩個值；超出範圍的數值取最大值。
pub fn parse(seq: &[u8]) -> Option<(usize, usize)> {
    let body = seq.strip_prefix(b"\x1b[?")?.strip_suffix(b"D")?;
    let mut parts = body.split(|&b| b == b';');
    let marked = (number(parts.next()?)?, number(parts.next()?)?);
    parts.next().is_none().then_some(marked)
}

fn number(digits: &[u8]) -> Option<usize> {
    let all = !digits.is_empty() && digits.iter().all(u8::is_ascii_digit);
    all.then(|| digits.iter().fold(0usize, |n, &d| n.saturating_mul(10).saturating_add(usize::from(d - b'0'))))
}

#[cfg(test)]
mod tests;
