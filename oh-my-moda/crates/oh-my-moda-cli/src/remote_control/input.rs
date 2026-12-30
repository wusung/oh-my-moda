//! 用戶端送來的行。回合進行中也能讀取，才能在斷線時立刻中止等待核准的工具。

use anyhow::{Context, Result};
use log::info;
use std::collections::VecDeque;
use tokio::io::{AsyncBufRead, AsyncBufReadExt};

/// 回合進行中最多先收幾行；超過視為不正常的用戶端。
const MAX_WAITING: usize = 64;

pub(super) struct Input<R> {
    reader: R,
    /// 讀到一半的行；`read_until` 被取消時已讀的內容留在這裡。
    partial: Vec<u8>,
    waiting: VecDeque<String>,
}

impl<R: AsyncBufRead + Unpin> Input<R> {
    pub(super) fn new(reader: R) -> Self {
        Self { reader, partial: Vec::new(), waiting: VecDeque::new() }
    }

    /// 下一行；斷線時為 `None`。
    pub(super) async fn next(&mut self) -> Result<Option<String>> {
        match self.waiting.pop_front() {
            Some(line) => Ok(Some(line)),
            None => self.read().await,
        }
    }

    /// 等到用戶端斷線，期間收到的行留給 [`Self::next`]。
    pub(super) async fn closed(&mut self) {
        while self.waiting.len() < MAX_WAITING {
            match self.read().await {
                Ok(Some(line)) => self.waiting.push_back(line),
                Ok(None) | Err(_) => return,
            }
        }
        info!("Client sent too many messages during one reply");
    }

    async fn read(&mut self) -> Result<Option<String>> {
        self.reader.read_until(b'\n', &mut self.partial).await.context("reading from client")?;
        if self.partial.is_empty() {
            info!("Client disconnected");
            return Ok(None);
        }
        let line = std::mem::take(&mut self.partial);
        String::from_utf8(line).map(Some).context("reading from client")
    }
}

#[cfg(test)]
mod tests;
