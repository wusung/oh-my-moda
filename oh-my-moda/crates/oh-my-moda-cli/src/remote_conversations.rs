//! `--remote-control` 伺服器上的對話（REQ-395 FR-395-02、FR-395-06）：只存在記憶體，以對話代號接回。
//!
//! 代號是 128 位元亂數，只交給開啟對話的用戶端，不寫入檔案、log 或錯誤訊息。
//! 斷線的對話保留 [`KEEP`]，最多 [`MAX_PARKED`] 段。同一段對話同一時刻只有一條連線能使用：
//! 帶有效代號的新連線會接管，舊連線放手（[`Lease`] 結束）之後新連線才拿到對話。

use oh_my_moda_agent::history::HistoryRecorder;
use rand::{rngs::OsRng, RngCore};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tokio::sync::Notify;

pub mod greeting;

use greeting::Origin;

/// 斷線的對話保留多久。
const KEEP: Duration = Duration::from_secs(10 * 60);
/// 最多保留幾段斷線的對話，超過時先丟最早斷線的。
const MAX_PARKED: usize = 8;

/// 一條連線目前的對話；`/clear` 換成新的，代號不變。
#[derive(Clone)]
pub struct Slot(Arc<Mutex<HistoryRecorder>>);

impl Slot {
    /// 沒有內容的對話。
    pub fn empty() -> Self {
        Self(Arc::new(Mutex::new(HistoryRecorder::in_memory())))
    }

    pub fn recorder(&self) -> HistoryRecorder {
        lock(&self.0).clone()
    }

    pub fn clear(&self) {
        *lock(&self.0) = HistoryRecorder::in_memory();
    }
}

struct Parked {
    code: String,
    slot: Slot,
    since: Instant,
}

#[derive(Default)]
struct State {
    /// 使用中的對話；值用來通知該連線放手。
    active: HashMap<String, Arc<Notify>>,
    /// 依斷線時間排序。
    parked: Vec<Parked>,
}

impl State {
    fn drop_expired(&mut self, now: Instant) {
        self.parked.retain(|p| now.saturating_duration_since(p.since) < KEEP);
    }

    fn park(&mut self, code: String, slot: Slot, now: Instant) {
        self.drop_expired(now);
        self.parked.push(Parked { code, slot, since: now });
        if self.parked.len() > MAX_PARKED {
            self.parked.remove(0);
        }
    }
}

/// 一個伺服器的全部對話。
#[derive(Default)]
pub struct Conversations {
    state: Mutex<State>,
    /// 有連線放手時通知等著接管的連線。
    released: Notify,
}

enum Claim {
    Resumed(Lease),
    /// 另一條連線還在使用；已通知它放手。
    Busy,
    Unknown,
}

impl Conversations {
    /// 開新對話，或以 `code` 接回原對話；代號無效時開新對話，[`Lease::origin`] 為 [`Origin::Lost`]。
    pub async fn open(self: &Arc<Self>, code: Option<&str>) -> Lease {
        let Some(code) = code else { return self.start(Origin::New) };
        loop {
            // 先登記再查詢，才不會漏掉兩者之間的通知。
            let released = self.released.notified();
            tokio::pin!(released);
            released.as_mut().enable();
            match self.claim(code, Instant::now()) {
                Claim::Resumed(lease) => return lease,
                Claim::Unknown => return self.start(Origin::Lost),
                Claim::Busy => released.await,
            }
        }
    }

    /// 丟棄過期的對話；伺服器定時呼叫，沒有新連線時內容也不會留在記憶體。
    pub fn sweep(&self) {
        lock(&self.state).drop_expired(Instant::now());
    }

    fn claim(self: &Arc<Self>, code: &str, now: Instant) -> Claim {
        let mut state = lock(&self.state);
        if let Some(holder) = state.active.get(code) {
            holder.notify_one();
            return Claim::Busy;
        }
        state.drop_expired(now);
        let Some(index) = state.parked.iter().position(|p| p.code == code) else { return Claim::Unknown };
        let Parked { code, slot, .. } = state.parked.remove(index);
        Claim::Resumed(self.lease(&mut state, code, slot, Origin::Resumed))
    }

    fn start(self: &Arc<Self>, origin: Origin) -> Lease {
        let code = format!("{:016x}{:016x}", OsRng.next_u64(), OsRng.next_u64());
        self.lease(&mut lock(&self.state), code, Slot::empty(), origin)
    }

    fn lease(self: &Arc<Self>, state: &mut State, code: String, slot: Slot, origin: Origin) -> Lease {
        let stop = Arc::new(Notify::new());
        state.active.insert(code.clone(), Arc::clone(&stop));
        Lease { owner: Arc::clone(self), code, slot, stop, origin }
    }
}

/// 一條連線對一段對話的使用權。結束時對話轉為斷線保留。
/// 刻意不實作 `Debug`，代號才不會隨錯誤訊息或 log 輸出。
pub struct Lease {
    owner: Arc<Conversations>,
    code: String,
    slot: Slot,
    stop: Arc<Notify>,
    origin: Origin,
}

impl Lease {
    /// 交給用戶端的代號。
    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn origin(&self) -> Origin {
        self.origin
    }

    pub fn slot(&self) -> &Slot {
        &self.slot
    }

    /// 等到另一條連線接管這段對話。
    pub async fn taken_over(&self) {
        self.stop.notified().await;
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        let mut state = lock(&self.owner.state);
        state.active.remove(&self.code);
        state.park(std::mem::take(&mut self.code), self.slot.clone(), Instant::now());
        drop(state);
        self.owner.released.notify_waiters();
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
