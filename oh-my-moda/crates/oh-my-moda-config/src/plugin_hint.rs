//! SA-444（REQ-412 FR-412-02、04）：移除子行程輸出中整行的 `<claude-code-hint … />`。

const TAG: &[u8] = b"<claude-code-hint";
/// 暫存一行的上限；超過視為一般文字。
const LIMIT: usize = 64 * 1024;

/// 串流過濾器，一個輸出串流一個。只暫存仍可能是提示行的內容，其他位元組立即送出。
#[derive(Debug, Default)]
pub struct Filter {
    held: Vec<u8>,
    /// 目前這一行已確定不是提示行，其餘位元組直接通過。
    passing: bool,
}

impl Filter {
    /// 處理一段輸出，可送出的部分附加到 `out`。
    ///
    /// `held` 內可能殘留上一段輸出的未完行；這裡會先把 `held` 內已換行的完整行
    /// 逐一判斷，避免標誌行被切到兩段輸出內而因「整段不像標誌行」而誤通過。
    pub fn push(&mut self, chunk: &[u8], out: &mut Vec<u8>) {
        self.held.extend_from_slice(chunk);
        loop {
            let Some(nl) = self.held.iter().position(|&b| b == b'\n') else { break };
            if !is_hint(&self.held[..=nl]) {
                out.extend_from_slice(&self.held[..=nl]);
            }
            self.held.drain(..=nl);
            self.passing = false;
        }
        if self.held.is_empty() {
            return;
        }
        if self.passing {
            out.append(&mut self.held);
            return;
        }
        if self.held.len() > LIMIT || !may_be_hint(&self.held) {
            out.append(&mut self.held);
            self.passing = true;
        }
        // 否則繼續暫存未完的可能標誌行，等下一個換行或串流結束。
    }

    /// 判定暫存的一行（換行或串流結束時）。
    pub fn finish(&mut self, out: &mut Vec<u8>) {
        if self.held.is_empty() {
            return;
        }
        if self.passing || !is_hint(&self.held) {
            out.append(&mut self.held);
        }
        self.held.clear();
        self.passing = false;
    }
}

/// 移除完整輸出中的提示行。
pub fn strip(output: &[u8]) -> Vec<u8> {
    let mut filter = Filter::default();
    let mut out = Vec::with_capacity(output.len());
    filter.push(output, &mut out);
    filter.finish(&mut out);
    out
}

/// 標籤名稱之後須是空白或 `/`。
fn delimited(after: &[u8]) -> bool {
    after.first().is_none_or(|&b| b.is_ascii_whitespace() || b == b'/')
}

/// 尚未結束的一行是否還可能是提示行。
fn may_be_hint(line: &[u8]) -> bool {
    let line = line.trim_ascii_start();
    match line.strip_prefix(TAG) {
        Some(after) => delimited(after),
        None => TAG.starts_with(line),
    }
}

fn is_hint(line: &[u8]) -> bool {
    let line = line.trim_ascii();
    // 超過暫存上限的長行視為一般文字，不當提示行移除（LIMIT 的註記與 sa444_long_lines_pass_through）。
    line.len() <= LIMIT &&
    line.strip_prefix(TAG)
        .filter(|after| delimited(after))
        .and_then(|after| after.strip_suffix(b"/>"))
        .is_some_and(|attributes| !attributes.contains(&b'>'))
}

#[cfg(test)]
mod tests;
