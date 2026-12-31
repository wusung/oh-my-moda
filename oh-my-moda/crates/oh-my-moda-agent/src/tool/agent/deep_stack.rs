//! D-331：子代理在父代理的堆疊上執行，堆疊不足時先擴充，避免深層巢狀溢位。
//!
//! 不可改用 `tokio::spawn`：task-local（深度、worktree 狀態、重試標記）會遺失。
//! 內層以 `BoxFuture` 抹去型別，外層的 `invoke` 才不必展開整個子代理流程來判斷 `Send`。

use futures::future::BoxFuture;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// 剩餘堆疊低於這個大小時擴充。
const RED_ZONE: usize = 1024 * 1024;
/// 每次擴充的大小。
const GROWTH: usize = 4 * 1024 * 1024;

/// 每次 `poll` 前確認堆疊足夠的 Future。
pub(super) struct DeepStack<'a, T>(BoxFuture<'a, T>);

/// 包住子代理的執行單元。
pub(super) fn deep_stack<'a, T>(inner: impl Future<Output = T> + Send + 'a) -> DeepStack<'a, T> {
    DeepStack(Box::pin(inner))
}

impl<T> Future for DeepStack<'_, T> {
    type Output = T;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        stacker::maybe_grow(RED_ZONE, GROWTH, || self.0.as_mut().poll(cx))
    }
}
