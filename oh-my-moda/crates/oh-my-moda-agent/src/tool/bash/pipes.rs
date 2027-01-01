//! SA-191 第 2 段：命令輸出的接收端（前景與背景共用）。
//!
//! 每個串流有一個 [`Slot`]。前景時 slot 裝 [`Sink::Memory`]；移入背景時由
//! [`switch_both`] 在兩把 slot 鎖內把兩個串流的記憶體內容寫入輸出檔，成功後才改為 [`Sink::File`]。
//! 讀取 task 的寫入與切換都在 slot 鎖內進行，因此內容不遺失、不重複、順序不變。
//! 鎖順序固定為 slot（stdout → stderr）→ 失敗旗標 → 輸出檔。

use super::capture::{Limits, Stream};
use super::proc_group;
use super::tasks::{self, StopReason};
use oh_my_moda_config::plugin_hint::Filter;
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
pub(crate) enum Sink {
    /// 前景：留在記憶體（超過門檻的部分由 [`Stream`] 寫入工作檔）。
    Memory(Stream),
    /// 背景：寫入輸出檔。
    File(SharedFile),
}

impl Default for Sink {
    fn default() -> Self {
        Sink::Memory(Stream::default())
    }
}

/// 串流接收端的共用指標；讀取 task 與切換都要先取得鎖。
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
    /// 前景失敗訊息（超過門檻或讀取錯誤）；於 slot 鎖內設定，`run` 結束後檢查。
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

    pub(crate) fn pgid(&self) -> u32 {
        self.pgid
    }

    /// 前景失敗訊息。
    pub(crate) fn failure(&self) -> Option<String> {
        self.failed.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn set_failed(&self, msg: String) {
        *self.failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(msg);
    }
}

/// 讀取 task 的守衛：未解除前被 drop 就 abort 全部（前景被取消時不留下讀取 task）。
pub(crate) struct Readers(Vec<JoinHandle<()>>);

impl Readers {
    pub(crate) fn new(handles: Vec<JoinHandle<()>>) -> Self {
        Self(handles)
    }

    /// 等全部讀取 task 結束（管線 EOF）。完成一個移除一個：逾時取消後再呼叫不會重複 poll 已完成的 handle。
    pub(crate) async fn join(&mut self) {
        while let Some(handle) = self.0.last_mut() {
            let _ = handle.await;
            self.0.pop();
        }
    }

    /// 解除守衛：讀取 task 繼續執行（移入背景）。
    pub(crate) fn release(mut self) {
        self.0.clear();
    }
}

impl Drop for Readers {
    fn drop(&mut self) {
        for handle in &self.0 {
            handle.abort();
        }
    }
}

/// 讀取 `pipe` 直到 EOF，寫入 `slot`。超過門檻或前景讀取錯誤時停止整個行程群組。
pub(crate) fn pump<S>(mut pipe: S, slot: Slot, shared: Arc<Shared>) -> JoinHandle<()>
where
    S: AsyncRead + Send + Unpin + 'static,
{
    tokio::spawn(async move {
        let mut buf = vec![0u8; 64 * 1024];
        // SA-444：提示行在寫入前移除；門檻仍按原始位元組計。
        let (mut filter, mut kept) = (Filter::default(), Vec::new());
        loop {
            let n = match pipe.read(&mut buf).await {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) => {
                    if read_error(&slot, &shared, &e) {
                        proc_group::stop_group(shared.pgid).await;
                    }
                    break;
                }
            };
            let total = shared.total.fetch_add(n as u64, Ordering::Relaxed) + n as u64;
            kept.clear();
            filter.push(&buf[..n], &mut kept);
            if let Some(over) = write_chunk(&slot, &kept, total, &shared) {
                over_limit(over, &shared).await;
                return;
            }
        }
        // 沒有換行的末行。
        kept.clear();
        filter.finish(&mut kept);
        if let Some(over) = write_chunk(&slot, &kept, shared.total.load(Ordering::Relaxed), &shared) {
            over_limit(over, &shared).await;
        }
    })
}

/// 超過門檻的種類。
#[derive(Clone, Copy)]
enum Over {
    /// 前景階段超過 `Limits::total`（失敗訊息已在鎖內設定）。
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
                shared.set_failed(format!("command output exceeded {} bytes; the command was terminated", shared.memory.total));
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

/// 前景讀取錯誤：在鎖內記為失敗（回傳 true 表示要停止群組）。背景維持現狀（不停止）。
fn read_error(slot: &Slot, shared: &Shared, e: &io::Error) -> bool {
    let sink = lock(slot);
    if matches!(&*sink, Sink::Memory(_)) {
        shared.set_failed(e.to_string());
        return true;
    }
    false
}

async fn over_limit(over: Over, shared: &Shared) {
    match over {
        Over::Memory => proc_group::stop_group(shared.pgid).await,
        Over::File => {
            tasks::mark_stopping(&shared.task_id, StopReason::OutputLimit);
            proc_group::stop_group(shared.pgid).await;
            tasks::mark_stopped(&shared.task_id, StopReason::OutputLimit);
        }
    }
}

/// 為子程序的 stdout／stderr 各啟動一個讀取 task，回傳守衛。
pub(crate) fn start_pumps(child: &mut Child, out: Slot, err: Slot, shared: &Arc<Shared>) -> Readers {
    let mut handles = Vec::new();
    if let Some(pipe) = child.stdout.take() {
        handles.push(pump(pipe, out, Arc::clone(shared)));
    }
    if let Some(pipe) = child.stderr.take() {
        handles.push(pump(pipe, err, Arc::clone(shared)));
    }
    Readers::new(handles)
}

/// 移入背景：兩個串流的記憶體內容依序（stdout、stderr）寫入輸出檔，成功後才同時改為寫檔。
/// 任一步失敗或已超過門檻時兩個串流都留在記憶體，回傳錯誤（呼叫端負責停止群組）。
pub(crate) fn switch_both(out: &Slot, err: &Slot, file: &SharedFile, shared: &Shared) -> io::Result<()> {
    let mut out_sink = lock(out);
    let mut err_sink = lock(err);
    if let Some(msg) = shared.failure() {
        return Err(io::Error::other(msg));
    }
    if let (Sink::Memory(stdout), Sink::Memory(stderr)) = (&mut *out_sink, &mut *err_sink) {
        let mut f = file.lock().unwrap_or_else(|e| e.into_inner());
        copy_stream(stdout, &mut *f)?;
        copy_stream(stderr, &mut *f)?;
        f.flush()?;
    } else {
        return Err(io::Error::other("輸出已切換"));
    }
    *out_sink = Sink::File(Arc::clone(file));
    *err_sink = Sink::File(Arc::clone(file));
    Ok(())
}

/// 寫出一個串流的保留內容；未寫出的差額（超過 `stored`）以一行 `[N bytes omitted]` 標示。
fn copy_stream(stream: &mut Stream, out: &mut dyn Write) -> io::Result<()> {
    let written = stream.copy_to(out, u64::MAX)?;
    let omitted = stream.bytes().saturating_sub(written);
    if omitted > 0 {
        out.write_all(format!("\n[{omitted} bytes omitted]\n").as_bytes())?;
    }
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

#[cfg(test)]
mod tests;
