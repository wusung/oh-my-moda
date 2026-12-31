//! 進行中 turn 的中斷與 `Interrupt` hook（SA-118／REQ-109 FR-109-02～07）。
//!
//! turn 執行期間同時監看三類中斷來源，任一發生即中止 turn（丟棄 turn future，
//! 進行中的工具子程序由其 drop guard 終止），再以對應來源呼叫
//! [`Hooks::run_interrupt`]：
//! - `user`：TTY 上按 Esc 或 SIGINT／Ctrl+C；
//! - `session`：另一個 session 以 `ommd stop <id>` 送出中斷要求（要求方取自
//!   `OMMD_SESSION_ID`，不可得時視為 `user`）；
//! - `system`：turn 逾時（`OMMD_TURN_TIMEOUT_SECS`）。
//!
//! ommd 結束中不執行 hook（FR-109-10）：SIGTERM、SIGHUP 清理 turn 後以原訊號結束行程；
//! `-p` 收到 SIGINT 只中止 turn。
//!
//! 正常完成的 turn 不觸發（`select!` 以 turn 優先）；hook 結果一律不改變中斷（FR-109-07）。

#[cfg(unix)]
mod background;
mod between;
mod esc_watch;
mod signals;
mod stop_request;

use oh_my_moda_agent::Agent;
use oh_my_moda_hooks::{Hooks, InterruptSource};
use std::future::Future;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub use between::Between;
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
    /// `-p`：SIGINT 之後行程就結束，不執行 `Interrupt` hook。
    pub print: bool,
}

impl TurnInterruptConfig {
    pub fn for_session(session_id: String, watch_keyboard: bool) -> Self {
        Self {
            session_id,
            cwd: oh_my_moda_agent::exec_cwd::current()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
            watch_keyboard,
            timeout: turn_timeout_from_env(),
            stop_dir: stop_request::default_dir(),
            scratchpad_dir: None,
            print: false,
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

/// 停止 turn 的原因。
enum Stopped {
    By(InterruptSource),
    /// 要求 ommd 結束的訊號。
    Exit(i32),
}

/// 使用者中斷；正在等權限決定時等於拒絕這次操作。
fn by_user(channel: &str) -> InterruptSource {
    let channel = Some(channel.to_string());
    if oh_my_moda_ui::stdin_gate::permission::asking() {
        InterruptSource::PermissionDenied { channel }
    } else {
        InterruptSource::Person { channel }
    }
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
        InterruptSource::Person { channel } | InterruptSource::PermissionDenied { channel } => match channel {
            Some(c) => format!("Interrupted · by user ({c})"),
            None => "Interrupted · by user".to_string(),
        },
        InterruptSource::Session { .. } if source.kind() == "user" => "Interrupted · by user (ommd stop)".to_string(),
        InterruptSource::Session { source_session } => {
            format!("Interrupted · stopped by another session ({source_session})")
        }
        InterruptSource::System { reason } => format!("Interrupted · by system ({reason})"),
    }
}

/// 執行 `fut`，期間監看中斷來源；中斷時先丟棄 `fut`（資源清理）再跑 `Interrupt` hook。
pub async fn run<F: Future>(fut: F, hooks: &Hooks, cfg: &TurnInterruptConfig) -> TurnOutcome<F::Output> {
    run_then(fut, hooks, cfg, |_| {}).await
}

/// 同 [`run`]；中斷時在丟棄 `fut` 之後、`Interrupt` hook 之前執行一次 `settle`，不論中斷來源（D-217）。
/// 引數表示 ommd 即將結束：之後的程式不會執行，要保存的內容必須在這裡寫完。
async fn run_then<F: Future>(
    fut: F,
    hooks: &Hooks,
    cfg: &TurnInterruptConfig,
    settle: impl FnOnce(bool),
) -> TurnOutcome<F::Output> {
    let watch = if cfg.watch_keyboard { esc_watch::EscWatch::start } else { || None };
    run_watched(fut, hooks, cfg, watch, settle).await
}

/// [`run_then`] 的本體；`watch` 啟動 Esc 監看（測試可換成不檢查 TTY 的版本）。
async fn run_watched<F: Future>(
    fut: F,
    hooks: &Hooks,
    cfg: &TurnInterruptConfig,
    watch: fn() -> Option<esc_watch::EscWatch>,
    settle: impl FnOnce(bool),
) -> TurnOutcome<F::Output> {
    // 接管到 hook 結束為止，中間不還原：清理 turn 時到達的第二個訊號才不會遺失（D-156）。
    let signals = signals::SignalTrap::install();
    let first = {
        let _registration = stop_request::Registration::new(&cfg.stop_dir, &cfg.session_id);
        let esc = watch();
        let first = {
            tokio::pin!(fut);
            tokio::select! {
                biased;
                out = &mut fut => Ok(out),
                stopped = wait_stopped(cfg, esc.as_ref()) => Err(stopped),
            }
            // turn future 在此 drop（子程序終止）。
        };
        if let Err(stopped) = &first {
            let ending = matches!(stopped, Stopped::Exit(_));
            if ending {
                signals::detach_closed_terminal();
            }
            settle(ending); // 仍接管訊號時寫完會話檔
            if let Some(esc) = esc {
                esc.stop_interrupted();
            }
        }
        first
        // 離開區塊：（正常完成時）停 Esc 監看、移除登記。
    };
    match first {
        Ok(out) => TurnOutcome::Completed(out),
        Err(Stopped::Exit(sig)) => {
            oh_my_moda_ui::stdin_gate::cancel_prompts();
            let source = InterruptSource::System { reason: "shutdown".to_string() };
            log_interrupt(cfg, &source);
            drop(signals); // 先還原處置，重送後由原處置結束行程
            signals::raise(sig);
            TurnOutcome::Interrupted(source)
        }
        Err(Stopped::By(source)) => {
            // 被丟棄的 turn 可能還有 y/n 提示在讀 stdin。
            oh_my_moda_ui::stdin_gate::cancel_prompts();
            log_interrupt(cfg, &source);
            // FR-109-07：hook 失敗只記錄（run_interrupt 內），中斷照常成立。
            run_interrupt_hooks(hooks, cfg, &source, signals).await;
            TurnOutcome::Interrupted(source)
        }
    }
}

/// 執行 `Interrupt` hook。hook 在自己的 session 執行，終端機的 Ctrl+C 只送到 ommd（D-112）：
/// 取出第一個中斷來源之後再收到接管的訊號，就先終止 hook 子程序樹，再重送訊號結束行程。
async fn run_interrupt_hooks(
    hooks: &Hooks,
    cfg: &TurnInterruptConfig,
    source: &InterruptSource,
    trap: Option<signals::SignalTrap>,
) {
    // FR-109-13：互動模式的 hook 在背景執行，下一句不必等它。
    #[cfg(unix)]
    if cfg.watch_keyboard && !cfg.print {
        drop(trap);
        match signals::take_signal() {
            Some(sig) => signals::raise(sig),
            None => background::spawn(hooks, cfg, source),
        }
        return;
    }
    // `-p` 只有 SIGINT 會成為使用者中斷；行程隨即結束，不執行 hook。
    let ending = cfg.print && matches!(source, InterruptSource::Person { .. } | InterruptSource::PermissionDenied { .. });
    let run_hooks = async {
        if !ending {
            hooks.run_interrupt(&cfg.session_id, &cfg.cwd, source.clone(), cfg.scratchpad_dir.as_deref()).await;
        }
    };
    let signal = tokio::select! {
        biased;
        _ = run_hooks => None,
        sig = signals::wait() => Some(sig),
    };
    // 此時 hook future 已 drop（子程序樹終止）。先還原處置再檢查旗標：
    // 還原前到達的訊號（含 hook 剛完成時）留在旗標，還原後到達的由原處置處理。
    drop(trap);
    if let Some(sig) = signal.or_else(signals::take_signal) {
        signals::raise(sig);
    }
}

/// 以可中斷方式執行一次 agent turn（`prompts` 為這個回合的使用者訊息）；中斷時回傳 `TurnInterrupted` 錯誤。
/// `typed` 表示訊息由使用者寫成；只有這種訊息會展開 `@路徑`。
pub async fn run_agent_turn(
    agent: &Agent,
    prompts: Vec<String>,
    typed: bool,
    session_id: String,
    watch_keyboard: bool,
) -> anyhow::Result<String> {
    run_restorable_turn(agent, prompts, typed, session_id, watch_keyboard, None).await
}

/// 同 [`run_agent_turn`]。`original` 為使用者在輸入列打的內容：在回合開始的自動壓縮中被使用者中斷時，
/// 訊息還沒送出，放回輸入列且不寫入紀錄（REQ-310 FR-310-25）；不能放回時照常寫入紀錄。
pub async fn run_restorable_turn(
    agent: &Agent,
    prompts: Vec<String>,
    typed: bool,
    session_id: String,
    watch_keyboard: bool,
    original: Option<&str>,
) -> anyhow::Result<String> {
    let (hooks, cfg) = agent_interrupt_config(agent, session_id, watch_keyboard);
    run_turn(agent, prompts, typed, &hooks, &cfg, original).await
}

/// `-p` 的 turn：SIGINT 之後行程就結束，不執行 `Interrupt` hook（FR-109-10）。
pub async fn run_print_turn(agent: &Agent, prompts: Vec<String>, session_id: String) -> anyhow::Result<String> {
    let (hooks, mut cfg) = agent_interrupt_config(agent, session_id, false);
    cfg.print = true;
    run_turn(agent, prompts, true, &hooks, &cfg, None).await
}

async fn run_turn(
    agent: &Agent,
    prompts: Vec<String>,
    typed: bool,
    hooks: &Hooks,
    cfg: &TurnInterruptConfig,
    original: Option<&str>,
) -> anyhow::Result<String> {
    // SA-210：turn 期間的固定底部區；`run` 返回（監看執行緒已結束）後才恢復 ECHO。
    let _bar = if cfg.watch_keyboard { crate::bottom_bar::begin_turn() } else { None };
    let recorder = agent.history_recorder.as_ref();
    if let Some(recorder) = recorder {
        recorder.begin_turn(&prompts);
    }
    let settle = |ending: bool| {
        crate::live_reply::settle(); // 已收到的文字留在畫面（FR-315-07）
        // 可能放回輸入列的回合，等監看鍵盤的執行緒結束後再處理；ommd 即將結束時沒有之後，直接寫入。
        recorder.filter(|r| ending || original.is_none() || !r.compacting_at_start()).into_iter().for_each(|r| r.finish_interrupted());
    };
    match run_then(agent.run_prompts(prompts, None, typed), hooks, cfg, settle).await {
        TurnOutcome::Completed(result) => result,
        TurnOutcome::Interrupted(source) => {
            if let Some(recorder) = recorder.filter(|r| r.compacting_at_start()) {
                let by_user = matches!(source, InterruptSource::Person { .. });
                if by_user && original.is_some_and(crate::restore_input::put_back) {
                    recorder.discard_turn();
                } else {
                    recorder.finish_interrupted();
                }
            }
            Err(TurnInterrupted(source).into())
        }
    }
}

/// 依 agent 設定組出 [`run`] 所需的 hooks 與中斷設定。
pub fn agent_interrupt_config(agent: &Agent, session_id: String, watch_keyboard: bool) -> (Hooks, TurnInterruptConfig) {
    let mut cfg = TurnInterruptConfig::for_session(session_id, watch_keyboard);
    cfg.scratchpad_dir = agent.scratchpad_dir.clone();
    // SA-348：與 AgenticLoop 用同一函式取得外掛 hook（Stop／Interrupt 也執行外掛 hook）。
    // SA-392：代理定義的 hooks 與設定檔／外掛 hook 同一執行端。
    (
        Hooks::new(agent.settings.as_ref().clone())
            .with_plugins(agent.plugin_hooks())
            .with_agent(agent.agent_hooks()),
        cfg,
    )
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

/// 等到 turn 該停止。每 50ms 檢查訊號、Esc、逾時；每 200ms 檢查跨 session 要求。
async fn wait_stopped(cfg: &TurnInterruptConfig, esc: Option<&esc_watch::EscWatch>) -> Stopped {
    let deadline = cfg.timeout.map(|d| Instant::now() + d);
    let mut tick: u32 = 0;
    loop {
        if let Some(stopped) = signals::take() {
            return stopped;
        }
        if esc.is_some_and(|e| e.pressed()) {
            return Stopped::By(by_user("keyboard"));
        }
        if tick % 4 == 0 {
            if let Some(source_session) = stop_request::take(&cfg.stop_dir, &cfg.session_id) {
                return Stopped::By(InterruptSource::Session { source_session });
            }
        }
        if deadline.is_some_and(|d| Instant::now() >= d) {
            return Stopped::By(InterruptSource::System { reason: "timeout".to_string() });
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

#[cfg(all(test, unix))]
mod race_tests;
#[cfg(all(test, unix))]
mod second_signal_tests;
#[cfg(test)]
mod tests;
