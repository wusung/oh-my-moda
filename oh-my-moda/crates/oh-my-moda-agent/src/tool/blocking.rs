//! 同步讀取工具（read／glob／grep）在阻塞執行緒執行（SA-327），使 Esc 能在搜尋大目錄時生效。
//!
//! tokio `task_local`（`read_fence` 的圍欄、`output_limit` 的上限）不會隨工作移到阻塞執行緒，
//! 因此 `run` 在呼叫端先取出兩個執行範圍，再於阻塞執行緒內以 thread_local 還原。
//!
//! `run` 回傳的 future 被丟棄時 `Cancelled` 會變為真；`work` 逐檔（或逐項）檢查後提早結束。
//! 注意：`spawn_blocking` 的工作本身不會被立即停止，旗標只供工作內部逐項檢查使用。

use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};

use crate::tool::output_limit;
use crate::tool::read_fence;

/// 執行被取消的旗標。
pub(super) struct Cancelled(Arc<AtomicBool>);

impl Cancelled {
    pub(super) fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// `run` 回傳的 future。`Drop` 時設定 `Cancelled` 並 `abort` 執行緒工作。
struct BlockingFuture<T>(Option<tokio::task::JoinHandle<anyhow::Result<T>>>, Arc<AtomicBool>);

impl<T: Send + 'static> Future for BlockingFuture<T> {
    type Output = anyhow::Result<T>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        let Some(handle) = this.0.as_mut() else {
            return Poll::Ready(Err(anyhow::anyhow!("blocking tool call was cancelled")));
        };
        match Pin::new(handle).poll(cx) {
            Poll::Ready(r) => match r {
                Ok(inner) => Poll::Ready(inner.map_err(|e| anyhow::anyhow!("{e:#}"))),
                Err(e) => Poll::Ready(Err(anyhow::anyhow!("blocking task join error: {e:#}"))),
            },
            Poll::Pending => Poll::Pending,
        }
    }
}

impl<T> Drop for BlockingFuture<T> {
    fn drop(&mut self) {
        if let Some(handle) = self.0.take() {
            handle.abort();
            self.1.store(true, Ordering::Relaxed);
        }
    }
}

/// 在阻塞執行緒執行 `work`。future 被丟棄時 `Cancelled` 變為真；`work` 逐檔檢查後提早結束。
/// `read_fence` 的圍欄與 `output_limit` 的上限在呼叫端先取值，再於阻塞執行緒內還原。
/// 工作 panic 時回傳工具錯誤，不結束行程；錯誤文字不帶出檔案內容。
pub(super) async fn run<T: Send + 'static>(
    work: impl FnOnce(&Cancelled) -> anyhow::Result<T> + Send + 'static,
) -> anyhow::Result<T> {
    let fence = read_fence::current();
    let limit = output_limit::current();
    let cancelled = Arc::new(AtomicBool::new(false));
    let work_cancelled = cancelled.clone();

    let handle = tokio::task::spawn_blocking(move || {
        let _fence = read_fence::enter_blocking(fence);
        let _limit = output_limit::enter_blocking(limit);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            work(&Cancelled(work_cancelled))
        }));
        match result {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(error)) => Err(error),
            Err(_panic) => Err(anyhow::anyhow!(
                "tool panicked during execution; its output was lost"
            )),
        }
    });

    BlockingFuture(Some(handle), cancelled).await
}

#[cfg(test)]
mod tests;
