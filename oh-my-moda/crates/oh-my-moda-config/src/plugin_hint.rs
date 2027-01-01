//! SA-444（REQ-412 FR-412-02、04）：移除子行程輸出中整行的 `<claude-code-hint … />`。

const TAG: &[u8] = b"<claude-code-hint";
/// 暫存一行的上限；超過視為一般文字。
const LIMIT: usize = 64 * 1024;

/// 串流過濾器，一個輸出串流一個。只暫存仍可能是提示行的內容，其他位元組立即送出。
#[derive(Debug, Default)]
pub struct Filter {
    held: Vec<u8>,
    /// 目前這一行已確定不是提示行。
    passing: bool,
}

impl Filter {
    /// 處理一段輸出，可送出的部分附加到 `out`。
    pub fn push(&mut self, chunk: &[u8], out: &mut Vec<u8>) {
        for piece in chunk.split_inclusive(|&b| b == b'\n') {
            let ends = piece.ends_with(b"\n");
            if self.passing {
                out.extend_from_slice(piece);
                self.passing = !ends;
                continue;
            }
            self.held.extend_from_slice(piece);
            if ends {
                self.finish(out);
            } else if self.held.len() > LIMIT || !may_be_hint(&self.held) {
                out.append(&mut self.held);
                self.passing = true;
            }
        }
    }

    /// 判定暫存的一行（換行或串流結束時）。
    pub fn finish(&mut self, out: &mut Vec<u8>) {
        if self.held.len() > LIMIT || !is_hint(&self.held) {
            out.append(&mut self.held);
        }
        self.held.clear();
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
    line.strip_prefix(TAG)
        .filter(|after| delimited(after))
        .and_then(|after| after.strip_suffix(b"/>"))
        .is_some_and(|attributes| !attributes.contains(&b'>'))
}

#[cfg(test)]
mod tests;
