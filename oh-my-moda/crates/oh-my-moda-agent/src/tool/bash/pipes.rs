//! SA-191 第 2 段：命令輸出的接收端（前景與背景共用）。
//!
//! 每個串流有一個 [`Slot`]。前景時 slot 裝 [`Sink::Memory`]；移入背景時在同一把
//! slot 鎖內把記憶體內容寫入輸出檔並改為 [`Sink::File`]，之後的讀取寫到檔案。
//! 讀取 task 寫入與移入改寫都在 slot 鎖內進行，因此內容不遺失、不重複、順序不變。
//! 鎖順序固定為 slot → 輸出檔。

use super::capture::{Limits, Stream};
use super::proc_group;
use super::tasks::{self, StopReason};
use std::fs::File;
use std::io::{self, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Child;
use tokio::task::JoinHandle;

/// 輸出檔（stdout 與 stderr 共用）。
pub(crate) type SharedFile = Arc<Mutex<File>>;

/// 一個串流的接收端。
#[derive(Default)]
pub(crate) enum Sink {
    /// 前景：留在記憶體（超過門檻的部分由 [`Stream`] 寫入工作檔）。
    #[default]
    Memory(Stream),
    /// 背景：寫入輸出檔。
    File(SharedFile),
}

/// 串流接收端的共用指標；讀取 task 與移入背景都要先取得鎖。
pub(crate) type Slot = Arc<Mutex<Sink>>;

pub(crate) fn slot(sink: Sink) -> Slot {
    Arc::new(Mutex::new(sink))
}

fn lock(slot: &Slot) -> MutexGuard<'_, Sink> {
    slot.lock().unwrap_or_else(|e| e.into_inner())
}

/// 一個行程群組的讀取狀態（兩個串流共用）。
pub(crate) struct Shared {
    /// 兩個串流合計讀取量。
    total: AtomicU64,
    /// 前景超過記憶體門檻時寫入的錯誤訊息；`run` 結束後檢查。
    failed: Mutex<Option<String>>,
    pgid: u32,
    task_id: String,
    /// 前景階段的門檻（兩串流合計，超過即終止命令）。
    memory: Limits,
    /// 背景階段的輸出上限（bytes，超過即以 `OutputLimit` 停止）。
    output_limit: u64,
}

impl Shared {
    pub(crate) fn new(pgid: u32, task_id: String, memory: Limits, output_limit: u64) -> Arc<Self> {
        Arc::new(Self { total: AtomicU64::new(0), failed: Mutex::new(None), pgid, task_id, memory, output_limit })
    }

    pub(crate) fn task_id(&self) -> &str {
        &self.task_id
    }

    /// 前景超過記憶體門檻時的錯誤訊息。
    pub(crate) fn failure(&self) -> Option<String> {
        self.failed.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

/// 讀取 `pipe` 直到 EOF，寫入 `slot`。超過門檻時停止整個行程群組。
pub(crate) fn pump<S>(mut pipe: S, slot: Slot, shared: Arc<Shared>) -> JoinHandle<()>
where
    S: AsyncRead + Send + Unpin + 'static,
{
    tokio::spawn(async move {
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = match pipe.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            let total = shared.total.fetch_add(n as u64, Ordering::Relaxed) + n as u64;
            match write_chunk(&slot, &buf[..n], total, &shared) {
                None => {}
                Some(over) => {
                    over_limit(over, &shared).await;
                    break;
                }
            }
        }
    })
}

/// 超過門檻的種類。
#[derive(Clone, Copy)]
enum Over {
    /// 前景階段超過 `Limits::total`。
    Memory,
    /// 背景階段超過 `output_limit`。
    File,
}

/// 在 slot 鎖內寫入一段輸出；超過門檻時回傳種類（該段不寫入）。
fn write_chunk(slot: &Slot, chunk: &[u8], total: u64, shared: &Shared) -> Option<Over> {
    let mut sink = lock(slot);
    match &mut *sink {
        Sink::Memory(stream) => {
            if total > shared.memory.total {
                return Some(Over::Memory);
            }
            stream.push(chunk, &shared.memory);
            None
        }
        Sink::File(file) => {
            let mut f = file.lock().unwrap_or_else(|e| e.into_inner());
            let _ = f.write_all(chunk);
            let _ = f.flush();
            (total > shared.output_limit).then_some(Over::File)
        }
    }
}

async fn over_limit(over: Over, shared: &Shared) {
    match over {
        Over::Memory => {
            *shared.failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(format!(
                "command output exceeded {} bytes; the command was terminated",
                shared.memory.total
            ));
            proc_group::stop_group(shared.pgid).await;
        }
        Over::File => {
            tasks::mark_stopping(&shared.task_id, StopReason::OutputLimit);
            proc_group::stop_group(shared.pgid).await;
            tasks::mark_stopped(&shared.task_id, StopReason::OutputLimit);
        }
    }
}

/// 為子程序的 stdout／stderr 各啟動一個讀取 task；回傳 task 清單（不需等待）。
pub(crate) fn start_pumps(child: &mut Child, out: Slot, err: Slot, shared: &Arc<Shared>) -> Vec<JoinHandle<()>> {
    let mut handles = Vec::new();
    if let Some(pipe) = child.stdout.take() {
        handles.push(pump(pipe, out, Arc::clone(shared)));
    }
    if let Some(pipe) = child.stderr.take() {
        handles.push(pump(pipe, err, Arc::clone(shared)));
    }
    handles
}

/// 移入背景：把記憶體內容寫入輸出檔，並在同一把鎖內改為寫檔。寫入失敗時回傳錯誤（呼叫端負責停止命令）。
pub(crate) fn switch_to_file(slot: &Slot, file: &SharedFile) -> io::Result<()> {
    let mut sink = lock(slot);
    if let Sink::Memory(stream) = &mut *sink {
        let mut f = file.lock().unwrap_or_else(|e| e.into_inner());
        stream.copy_to(&mut *f, u64::MAX)?;
        f.flush()?;
    }
    *sink = Sink::File(Arc::clone(file));
    Ok(())
}

/// 取出前景的記憶體輸出（命令正常結束時使用）。
pub(crate) fn take_stream(slot: &Slot) -> Stream {
    match std::mem::take(&mut *lock(slot)) {
        Sink::Memory(stream) => stream,
        Sink::File(_) => Stream::default(),
    }
}

/// 前景記憶體輸出的開頭（最多 `max` bytes），供逾時錯誤訊息附上。
pub(crate) fn head_text(slot: &Slot, max: usize) -> String {
    match &*lock(slot) {
        Sink::Memory(stream) => {
            let head = stream.head();
            String::from_utf8_lossy(&head[..head.len().min(max)]).into_owned()
        }
        Sink::File(_) => String::new(),
    }
}
