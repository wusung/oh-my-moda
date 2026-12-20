//! statusLine 背景排程（REQ-076 FR-076-04/06、NFR-076-04）。
//!
//! - 一般事件以 300ms debounce 合併：第一個事件決定執行時間，期間後續事件併入。
//! - 會話開始與 `command` 變更立即執行（跳過 debounce）。
//! - 腳本執行中再收到事件：終止目前的執行，改排新的一次。
//! - `refreshInterval` > 0：自上次開始執行起每 N 秒重跑（最小 1 秒）。
//! - 逾時／失敗保留上一次輸出；只有正常結束才回報新輸出。
//!
//! 腳本在本 worker 執行緒執行，不在請求路徑上阻塞 UI 或 API 呼叫。

use super::exec::{run_command, ExecLimits, ExecOutcome};
use oh_my_moda_config::settings::statusline::StatusLineSettings;
use serde_json::Value;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// 送給 worker 的訊息。
#[derive(Debug, Clone)]
pub enum Msg {
    /// 觸發一次更新；`immediate` 跳過 debounce。
    Trigger { payload: Value, immediate: bool },
    /// 設定變更；`command` 不同時立即執行。
    Config(StatusLineSettings),
}

/// 排程參數（測試可縮短）。
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    pub debounce: Duration,
    pub limits: ExecLimits,
}

impl Default for Timing {
    fn default() -> Self {
        Self { debounce: Duration::from_millis(300), limits: ExecLimits::default() }
    }
}

/// 新輸出（原始 stdout）的接收端。
pub type Sink = Arc<dyn Fn(String) + Send + Sync>;
/// 終端大小（COLUMNS, LINES）的來源，每次執行時取樣（FR-076-07）。
pub type SizeFn = Arc<dyn Fn() -> (u16, u16) + Send + Sync>;

/// 啟動 worker 執行緒，回傳訊息通道；通道關閉時 worker 結束。
pub fn spawn(cfg: StatusLineSettings, timing: Timing, size: SizeFn, sink: Sink) -> Sender<Msg> {
    let (tx, rx) = mpsc::channel();
    thread::Builder::new()
        .name("ommd-statusline".into())
        .spawn(move || Worker { cfg, timing, payload: None, due: None, tick: None }.run(rx, size, sink))
        .expect("spawn statusline worker");
    tx
}

/// `refreshInterval` 對應的重跑間隔；0（未設定）表示只靠事件觸發。
fn interval(cfg: &StatusLineSettings) -> Option<Duration> {
    (cfg.refresh_interval > 0).then(|| Duration::from_secs(cfg.effective_refresh_interval()))
}

struct Worker {
    cfg: StatusLineSettings,
    timing: Timing,
    payload: Option<Value>,
    due: Option<Instant>,
    tick: Option<Instant>,
}

impl Worker {
    fn run(mut self, rx: Receiver<Msg>, size: SizeFn, sink: Sink) {
        loop {
            let now = Instant::now();
            let wake = [self.due, self.tick].into_iter().flatten().min();
            let msg = match wake {
                Some(w) if w <= now => None,
                Some(w) => match rx.recv_timeout(w - now) {
                    Ok(m) => Some(m),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                },
                None => match rx.recv() {
                    Ok(m) => Some(m),
                    Err(_) => return,
                },
            };
            if let Some(m) = msg {
                self.apply(m);
                continue;
            }
            if !self.fire_due() {
                continue;
            }
            let Some(payload) = self.payload.clone() else { continue };
            let started = Instant::now();
            let mut pending: Option<Msg> = None;
            let mut closed = false;
            let mut cancel = || match rx.try_recv() {
                Ok(m) => {
                    pending = Some(m);
                    true
                }
                Err(TryRecvError::Empty) => false,
                Err(TryRecvError::Disconnected) => {
                    closed = true;
                    true
                }
            };
            let outcome =
                run_command(&self.cfg.command, &payload.to_string(), size(), self.timing.limits, &mut cancel);
            if let ExecOutcome::Output(out) = outcome {
                sink(out);
            }
            if closed {
                return;
            }
            self.tick = interval(&self.cfg).map(|i| started + i);
            if let Some(m) = pending {
                self.apply(m);
            }
        }
    }

    /// 到期的 debounce／refresh 是否該執行；清除已到期的 debounce。
    fn fire_due(&mut self) -> bool {
        let now = Instant::now();
        let due = self.due.is_some_and(|d| d <= now);
        let tick = self.tick.is_some_and(|t| t <= now);
        if due {
            self.due = None;
        }
        if !(due || tick) {
            return false;
        }
        if self.cfg.command.trim().is_empty() || self.payload.is_none() {
            self.tick = None;
            return false;
        }
        true
    }

    fn apply(&mut self, msg: Msg) {
        let now = Instant::now();
        match msg {
            Msg::Trigger { payload, immediate } => {
                self.payload = Some(payload);
                let at = if immediate { now } else { now + self.timing.debounce };
                self.due = Some(self.due.map_or(at, |d| d.min(at)));
                if self.tick.is_none() {
                    self.tick = interval(&self.cfg).map(|i| now + i);
                }
            }
            Msg::Config(cfg) => {
                if cfg.command != self.cfg.command && self.payload.is_some() {
                    self.due = Some(now);
                }
                self.tick = interval(&cfg).map(|i| now + i);
                self.cfg = cfg;
            }
        }
    }
}
