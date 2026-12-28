//! 邊讀邊存的命令輸出（SA-314；REQ-294 NFR-294-02）。
//!
//! 每個串流先留在記憶體，超過 [`Limits::memory`] 後寫入工作檔。工作檔建立後立即 unlink（`tempfile::tempfile`），
//! 任何結束方式都不會殘留；只保留前 [`Limits::stored`]，其餘只計數，另留結尾一小段供存檔失敗時摘錄。

use super::limits::MAX_READ_BACK;
use crate::tool::output_limit::excerpt::EXCERPT_SIDE;
use std::fs::File;
use std::io::{self, Read, Seek, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::io::AsyncRead;

/// 一個字元最多 4 bytes。
const MAX_CHAR_BYTES: usize = 4;
const TAIL_BYTES: usize = EXCERPT_SIDE * MAX_CHAR_BYTES;

/// 收集輸出的門檻（bytes）；測試可注入較小的值。
#[derive(Debug, Clone, Copy)]
pub(crate) struct Limits {
    /// 每個串流留在記憶體的開頭；至少要放得下最大的讀回範圍。
    pub memory: usize,
    /// 存檔保留的量。
    pub stored: u64,
    /// 兩個串流合計；超過就終止命令。
    pub total: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self { memory: MAX_READ_BACK * MAX_CHAR_BYTES, stored: 64 << 20, total: 5 << 30 }
    }
}

#[derive(Debug, Default)]
enum Spill {
    /// 全部都在記憶體。
    #[default]
    None,
    File(File),
    Failed(io::Error),
}

/// 一個串流的輸出。
#[derive(Debug, Default)]
pub(crate) struct Stream {
    head: Vec<u8>,
    tail: Vec<u8>,
    spill: Spill,
    bytes: u64,
    chars: u64,
}

impl Stream {
    pub(super) fn push(&mut self, chunk: &[u8], limits: &Limits) {
        // UTF-8 的字元數等於非延續位元組數；不是 UTF-8 的輸出為近似值，只用於標示。
        self.chars += chunk.iter().filter(|b| **b & 0xC0 != 0x80).count() as u64;
        let (fits, rest) = chunk.split_at(chunk.len().min(limits.memory - self.head.len()));
        self.head.extend_from_slice(fits);
        self.bytes += fits.len() as u64;
        if rest.is_empty() {
            return;
        }
        if matches!(self.spill, Spill::None) {
            self.spill = match tempfile::tempfile().and_then(|mut f| f.write_all(&self.head).map(|()| f)) {
                Ok(file) => Spill::File(file),
                Err(e) => Spill::Failed(e),
            };
        }
        let room = usize::try_from(limits.stored.saturating_sub(self.bytes)).unwrap_or(usize::MAX);
        if let Spill::File(file) = &mut self.spill {
            if let Err(e) = file.write_all(&rest[..rest.len().min(room)]) {
                self.spill = Spill::Failed(e);
            }
        }
        self.bytes += rest.len() as u64;
        self.tail.extend_from_slice(rest);
        if self.tail.len() > 2 * TAIL_BYTES {
            self.tail.drain(..self.tail.len() - TAIL_BYTES);
        }
    }

    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    pub fn is_empty(&self) -> bool {
        self.bytes == 0
    }

    /// 全部輸出；放不進記憶體時為 `None`。
    pub fn complete(&self) -> Option<&[u8]> {
        matches!(self.spill, Spill::None).then_some(&self.head)
    }

    /// 輸出的開頭，至少涵蓋最大的讀回範圍。
    pub fn head(&self) -> &[u8] {
        &self.head
    }

    /// 輸出的結尾，從完整字元開始。
    pub fn tail(&self) -> Vec<u8> {
        let mut tail = self.head[self.head.len().saturating_sub(TAIL_BYTES)..].to_vec();
        tail.extend_from_slice(&self.tail);
        tail.drain(..tail.len().saturating_sub(TAIL_BYTES));
        if (tail.len() as u64) < self.bytes {
            let partial = tail.iter().take(MAX_CHAR_BYTES - 1).take_while(|b| **b & 0xC0 == 0x80).count();
            tail.drain(..partial);
        }
        tail
    }

    pub fn char_count(&self) -> u64 {
        self.chars
    }

    /// 把保留的輸出寫入 `out`，最多 `max` bytes；回傳寫入量。工作檔曾寫入失敗時報錯。
    pub fn copy_to(&mut self, out: &mut dyn Write, max: u64) -> io::Result<u64> {
        match &mut self.spill {
            Spill::None => io::copy(&mut self.head.as_slice().take(max), out),
            Spill::File(file) => {
                file.rewind()?;
                io::copy(&mut file.take(max), out)
            }
            Spill::Failed(e) => Err(io::Error::new(e.kind(), e.to_string())),
        }
    }
}

/// 讀到 EOF。`total` 是兩個串流合計的讀取量，超過上限時報錯，由呼叫端終止行程群組。
pub(super) async fn read_all(pipe: &mut Option<impl AsyncRead + Unpin>, total: &AtomicU64, limits: &Limits) -> io::Result<Stream> {
    let mut stream = Stream::default();
    let Some(pipe) = pipe else { return Ok(stream) };
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = tokio::io::AsyncReadExt::read(pipe, &mut buf).await?;
        if n == 0 {
            return Ok(stream);
        }
        if total.fetch_add(n as u64, Ordering::Relaxed) + n as u64 > limits.total {
            return Err(io::Error::other(format!("command output exceeded {} bytes; the command was terminated", limits.total)));
        }
        stream.push(&buf[..n], limits);
    }
}

#[cfg(test)]
mod tests;
