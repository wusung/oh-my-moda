//! D-331：子代理在父代理的堆疊上執行，必要時擴充執行緒堆疊，避免深層巢狀溢位。
//!
//! 包住 `Pin<Box<F>>` 的 Future，`poll` 內以 `stacker::maybe_grow(1024 * 1024,
//! 4 * 1024 * 1024, ...)` 執行，讓巢狀子代理可在父代理的執行緒上遞迴而不耗盡
//! 預設 2 MB 堆疊。不可改用 `tokio::spawn`：task-local（深度、worktree 狀態、重試標記）會遺失。

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// 包住 `Pin<Box<F>>` 的 Future，`poll` 內以 `stacker::maybe_grow` 執行（D-331）。
pub struct DeepStack<F: Future> {
    inner: Pin<Box<F>>,
}

impl<F: Future> DeepStack<F> {
    pub fn new(inner: F) -> Self {
        Self { inner: Box::pin(inner) }
    }
}

impl<F: Future> Future for DeepStack<F> {
    type Output = F::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        stacker::maybe_grow(1024 * 1024, 4 * 1024 * 1024, || {
            // `inner` 是 `Pin<Box<F>>`，穩定不會 move；取 `Pin<&mut F>` 後 poll。
            unsafe {
                let p: &mut Pin<Box<F>> = &mut self.get_unchecked_mut().inner;
                Pin::new_unchecked(p).as_mut().poll(cx)
            }
        })
    }
}
