//! 進行中 turn 的中斷與 `Interrupt` hook（SA-118／REQ-109 FR-109-02～07）。
//!
//! turn 執行期間同時監看三類中斷來源，任一發生即中止 turn（丟棄 turn future，
//! 進行中的工具子程序由其 drop guard 終止），再以對應來源呼叫
//! [`Hooks::run_interrupt`]：
//! - `person`：TTY 上按 Esc（`channel: "keyboard"`）或 SIGINT／Ctrl+C（`channel: "signal"`）；
//! - `session`：另一個 session 以 `ommd stop <id>` 送出中斷要求（`source_session`
//!   取自要求方的 `OMMD_SESSION_ID`，不可得時為 `"unknown"`）；
//! - `system`：turn 逾時（`OMMD_TURN_TIMEOUT_SECS`，`reason: "timeout"`）或
//!   SIGTERM（`reason: "shutdown"`）。
//!
//! REQ-285：互動 TTY 會話中 stdin 由 raw-mode 行編輯器獨佔，ISIG 關閉（Ctrl+C 不產生
//! SIGINT）；此時不啟動 Esc 監看器，改由行編輯器的讀鍵執行緒回報按鍵：Ctrl+C →
//! `channel: "signal"`（與 SIGINT 同義）、單獨 Esc → `channel: "keyboard"`。
//!
//! 正常完成的 turn 不觸發（`select!` 以 turn 優先）；hook 結果一律不改變中斷（FR-109-07）。

mod esc_watch;
mod signals;
mod stop_request;

use oh_my_moda_agent::Agent;
use oh_my_moda_hooks::{Hooks, InterruptSource};
use std::future::Future;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub use stop_request::{default_dir as default_stop_dir, request_stop};

/// turn 逾時（秒，可帶小數）；未設或 ≤0 表示不限。用於 AC-109-03 的系統中斷。
pub const TURN_TIMEOUT_ENV: &str = "OMMD_TURN_TIMEOUT_SECS";

/// 一次可中斷 turn 的設定。
#[derive(Debug, Clone)]
pub struct TurnInterruptConfig {
    /// 本 session 識別：hook payload 的 `session_id`，也是 `ommd stop <id>` 的對象。
    pub session_id: String,
    pub cwd: String,
    /// 是否在 TTY 上監看 Esc（只有互動模式）。
    pub watch_keyboard: bool,
    pub timeout: Option<Duration>,
    /// 跨 session 中斷要求的目錄（`<id>.running`／`<id>.stop`）。
    pub stop_dir: PathBuf,
    pub scratchpad_dir: Option<PathBuf>,
}

impl TurnInterruptConfig {
    pub fn for_session(session_id: String, watch_keyboard: bool) -> Self {
        Self {
            session_id,
            cwd: std::env::current_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
            watch_keyboard,
            timeout: turn_timeout_from_env(),
            stop_dir: stop_request::default_dir(),
            scratchpad_dir: None,
        }
    }
}

/// 讀 `OMMD_TURN_TIMEOUT_SECS`；無效值或 ≤0 視為不限。
pub fn turn_timeout_from_env() -> Option<Duration> {
    let raw = oh_my_moda_config::env::lookup_env(TURN_TIMEOUT_ENV)?;
    let secs: f64 = raw.trim().parse().ok()?;
    (secs.is_finite() && secs > 0.0).then(|| Duration::from_secs_f64(secs))
}

/// turn 結果：完成，或被某來源中斷。
#[derive(Debug)]
pub enum TurnOutcome<T> {
    Completed(T),
    Interrupted(InterruptSource),
}

/// turn 被中斷的錯誤（`run_agent_turn` 以 `anyhow::Error` 回傳，呼叫方以 `is::<TurnInterrupted>()` 辨識）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnInterrupted(pub InterruptSource);

impl std::fmt::Display for TurnInterrupted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&describe(&self.0))
    }
}

impl std::error::Error for TurnInterrupted {}

/// 中斷提示文字（顯示給使用者）。
pub fn describe(source: &InterruptSource) -> String {
    match source {
        InterruptSource::Person { channel } => match channel {
            Some(c) => format!("Interrupted · by user ({c})"),
            None => "Interrupted · by user".to_string(),
        },
        InterruptSource::Session { source_session } => {
            format!("Interrupted · stopped by another session ({source_session})")
        }
        InterruptSource::System { reason } => format!("Interrupted · by system ({reason})"),
    }
}

/// 執行 `fut`，期間監看中斷來源；中斷時先丟棄 `fut`（資源清理）再跑 `Interrupt` hook。
pub async fn run<F: Future>(fut: F, hooks: &Hooks, cfg: &TurnInterruptConfig) -> TurnOutcome<F::Output> {
    let first = {
        let _registration = stop_request::Registration::new(&cfg.stop_dir, &cfg.session_id);
        let _signals = signals::SignalTrap::install();
        let keys = crate::line_editor::arm_turn_keys();
        let esc = if cfg.watch_keyboard && keys.is_none() { esc_watch::EscWatch::start() } else { None };
        tokio::pin!(fut);
        tokio::select! {
            biased;
            out = &mut fut => Ok(out),
            source = wait_source(cfg, esc.as_ref(), keys.as_ref()) => Err(source),
        }
        // 離開區塊：turn future 先 drop（子程序終止），再停 Esc 監看、還原訊號、移除登記。
    };
    match first {
        Ok(out) => TurnOutcome::Completed(out),
        Err(source) => {
            log_interrupt(cfg, &source);
            // FR-109-07：hook 失敗只記錄（run_interrupt 內），中斷照常成立。
            let _ = hooks
                .run_interrupt(&cfg.session_id, &cfg.cwd, source.clone(), cfg.scratchpad_dir.as_deref())
                .await;
            TurnOutcome::Interrupted(source)
        }
    }
}

/// 以可中斷方式執行一次 agent turn；中斷時回傳 `TurnInterrupted` 錯誤。
pub async fn run_agent_turn(
    agent: &Agent,
    prompt: String,
    session_id: String,
    watch_keyboard: bool,
) -> anyhow::Result<String> {
    let hooks = Hooks::new(agent.settings.as_ref().clone());
    let mut cfg = TurnInterruptConfig::for_session(session_id, watch_keyboard);
    cfg.scratchpad_dir = agent.scratchpad_dir.clone();
    match run(agent.run(prompt, None), &hooks, &cfg).await {
        TurnOutcome::Completed(result) => result,
        TurnOutcome::Interrupted(source) => Err(TurnInterrupted(source).into()),
    }
}

/// 中斷要求所用的 session 識別：有持久化 session 用其 UUID，否則用本行程固定的 UUID。
pub fn session_key(active: Option<uuid::Uuid>) -> String {
    static FALLBACK: OnceLock<String> = OnceLock::new();
    match active {
        Some(id) => id.to_string(),
        None => FALLBACK.get_or_init(|| uuid::Uuid::new_v4().to_string()).clone(),
    }
}

const POLL: Duration = Duration::from_millis(50);

/// 等待第一個中斷來源。每 50ms 檢查訊號、Esc、逾時；每 200ms 檢查跨 session 要求。
async fn wait_source(
    cfg: &TurnInterruptConfig,
    esc: Option<&esc_watch::EscWatch>,
    keys: Option<&crate::line_editor::TurnKeys>,
) -> InterruptSource {
    use crate::line_editor::TurnKey;
    let deadline = cfg.timeout.map(|d| Instant::now() + d);
    let mut tick: u32 = 0;
    loop {
        if let Some(source) = signals::take() {
            return source;
        }
        if let Some(key) = keys.and_then(|k| k.take()) {
            let channel = match key {
                TurnKey::CtrlC => "signal",
                TurnKey::Esc => "keyboard",
            };
            return InterruptSource::Person { channel: Some(channel.to_string()) };
        }
        if esc.is_some_and(|e| e.pressed()) {
            return InterruptSource::Person { channel: Some("keyboard".to_string()) };
        }
        if tick % 4 == 0 {
            if let Some(source_session) = stop_request::take(&cfg.stop_dir, &cfg.session_id) {
                return InterruptSource::Session { source_session };
            }
        }
        if deadline.is_some_and(|d| Instant::now() >= d) {
            return InterruptSource::System { reason: "timeout".to_string() };
        }
        tick = tick.wrapping_add(1);
        tokio::time::sleep(POLL).await;
    }
}

/// NFR-109-04：debug log 以單一事件類別 `[Interrupt]` 檢索。
fn log_interrupt(cfg: &TurnInterruptConfig, source: &InterruptSource) {
    if oh_my_moda_config::env::lookup_env("OMMD_DEBUG").as_deref() == Some("1") {
        eprintln!(
            "ommd: [Interrupt] session={} source={}",
            cfg.session_id,
            source.to_json_value()
        );
    }
}

#[cfg(test)]
mod tests;
