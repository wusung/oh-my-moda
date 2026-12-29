//! SSE 串流解析（純函式，無 I/O；REQ-319 FR-319-02）。
//! CRLF、CR、LF 都可作為行結尾；多行 `data` 以 `\n` 連接；註解行（`:` 開頭）忽略。

/// 單一事件（`data` 合計）與單一行的上限（REQ-319 FR-319-11）。
pub(crate) const MAX_EVENT_BYTES: usize = 16 * 1024 * 1024;

/// 一個已完成的事件。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Event {
    pub(crate) data: String,
    /// 到這個事件為止最近一次的 `id` 欄位（接續用）；空字串視為沒有。
    pub(crate) id: Option<String>,
    /// 最近一次 `retry` 欄位（毫秒）。
    pub(crate) retry: Option<u64>,
}

/// 增量解析器：呼叫 [`Parser::feed`] 餵入任意切段的位元組。
#[derive(Default)]
pub(crate) struct Parser {
    line: Vec<u8>,
    /// 上一個結尾是 CR；下一個 LF 屬於同一個 CRLF，要略過。
    skip_lf: bool,
    data: Vec<String>,
    data_bytes: usize,
    /// 目前事件已有 `data`、`id` 或 `retry`，遇到空行就要派送。
    pending: bool,
    id: Option<String>,
    retry: Option<u64>,
}

impl Parser {
    /// 餵入一段位元組，回傳這段新完成的事件。單一事件或單一行超過上限時回 `Err`。
    pub(crate) fn feed(&mut self, bytes: &[u8]) -> Result<Vec<Event>, String> {
        let mut out = Vec::new();
        for &byte in bytes {
            let after_cr = std::mem::take(&mut self.skip_lf);
            match byte {
                b'\n' if after_cr => {}
                b'\r' => {
                    self.end_line(&mut out)?;
                    self.skip_lf = true;
                }
                b'\n' => self.end_line(&mut out)?,
                _ => {
                    self.line.push(byte);
                    if self.line.len() > MAX_EVENT_BYTES {
                        return Err(format!("SSE line exceeds {MAX_EVENT_BYTES} bytes"));
                    }
                }
            }
        }
        Ok(out)
    }

    fn end_line(&mut self, out: &mut Vec<Event>) -> Result<(), String> {
        let line = std::mem::take(&mut self.line);
        if line.is_empty() {
            if self.pending {
                out.push(self.dispatch());
            }
            return Ok(());
        }
        if line[0] == b':' {
            return Ok(());
        }
        let (field, value): (&[u8], &[u8]) = match line.iter().position(|&b| b == b':') {
            Some(i) => (&line[..i], &line[i + 1..]),
            None => (&line[..], &[]),
        };
        let value = value.strip_prefix(b" ").unwrap_or(value);
        let value = String::from_utf8_lossy(value).into_owned();
        match field {
            b"data" => {
                self.data_bytes += value.len() + 1;
                if self.data_bytes > MAX_EVENT_BYTES {
                    return Err(format!("SSE event exceeds {MAX_EVENT_BYTES} bytes"));
                }
                self.data.push(value);
                self.pending = true;
            }
            b"id" if !value.contains('\0') => {
                self.id = Some(value).filter(|id| !id.is_empty());
                self.pending = true;
            }
            b"retry" => {
                if let Ok(ms) = value.parse::<u64>() {
                    self.retry = Some(ms);
                    self.pending = true;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn dispatch(&mut self) -> Event {
        let data = self.data.join("\n");
        self.data.clear();
        self.data_bytes = 0;
        self.pending = false;
        Event { data, id: self.id.clone(), retry: self.retry.take() }
    }
}

#[cfg(test)]
mod tests;
