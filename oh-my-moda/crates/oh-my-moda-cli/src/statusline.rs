//! REQ-076 statusLine 執行端（SA-096）。
//!
//! 互動模式下依 `statusLine` 設定執行使用者命令：會話狀態 JSON 經 stdin 傳入，
//! 消毒後的 stdout 顯示在固定底部區的狀態列（逐行輸出時在提示框上方）；沒設定時
//! 狀態列顯示 [`default_line`]。排程見 [`worker`]、單次執行見 [`exec`]、
//! 輸出消毒見 [`sanitize`]、JSON 欄位見 [`payload`]、畫面見 [`display`]。
//!
//! 觸發點：每次顯示提示框（會話開始＝第一次，立即執行；之後涵蓋新助手訊息、
//! `/compact`、權限模式變更等所有輸入處理完成的時機），`refreshInterval`
//! 到期，以及設定中的 `command` 變更（立即）。非互動模式（`-p`、非 TTY）不啟動。

pub mod default_line;
pub mod display;
pub mod exec;
pub mod git_info;
pub mod git_watch;
pub mod payload;
pub mod sanitize;
pub mod worker;

#[cfg(test)]
mod tests;

use oh_my_moda_agent::Agent;
use oh_my_moda_agent::tool::worktree_access::state;
use oh_my_moda_config::settings::statusline::StatusLineSettings;
use oh_my_moda_config::settings::Settings;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};

pub use payload::SessionInfo;

struct Runtime {
    tx: Sender<worker::Msg>,
    display: Arc<display::Display>,
    info: Mutex<SessionInfo>,
    cfg: Mutex<StatusLineSettings>,
    git: git_watch::GitWatch,
    reload: bool,
    started: AtomicBool,
}

static RUNTIME: OnceLock<Runtime> = OnceLock::new();

/// 互動會話啟動時呼叫一次。`reload=false`（safe mode）時不重讀設定檔。
pub fn init(info: SessionInfo, cfg: StatusLineSettings, reload: bool) {
    if !crate::render::interactive() {
        return;
    }
    let display = Arc::new(display::Display::default());
    display.set_padding(cfg.padding);
    let sink_display = display.clone();
    let tx = worker::spawn(
        cfg.clone(),
        worker::Timing::default(),
        Arc::new(display::term_size),
        Arc::new(move |out: String| sink_display.on_output(&out)),
    );
    let git = git_watch::GitWatch::spawn(tx.clone(), Arc::new(git_watch::query_git));
    let _ = RUNTIME.set(Runtime { tx, display, info: Mutex::new(info), cfg: Mutex::new(cfg), git, reload, started: AtomicBool::new(false) });
}

/// D-124：切換會話後呼叫；會話 id、名稱、transcript 與時長改為新會話，下次提示框立即更新。
pub fn switch_session(session: Option<uuid::Uuid>, name: Option<String>) {
    let Some(rt) = RUNTIME.get() else { return };
    let mut info = rt.info.lock().unwrap_or_else(|e| e.into_inner());
    let (project_dir, agent) = (info.project_dir.clone(), info.agent.clone());
    *info = SessionInfo { project_dir, agent, ..SessionInfo::new(session, &info.version, name) };
    rt.started.store(false, Ordering::SeqCst);
}

/// hook 的 `sessionTitle` 重新命名時呼叫；只改狀態列的會話名稱，不動其他欄位。
pub fn rename(name: &str) {
    let Some(rt) = RUNTIME.get() else { return };
    let mut info = rt.info.lock().unwrap_or_else(|e| e.into_inner());
    info.session_name = Some(name.to_string());
}

/// 附加目錄的實際位置，去除重複；啟動時已固定，這裡不重新解析。
fn added_dirs() -> Vec<String> {
    let mut dirs: Vec<String> = Vec::new();
    for dir in oh_my_moda_config::block::additional_directories(std::path::Path::new(&payload::current_dir())) {
        let dir = dir.real.to_string_lossy().into_owned();
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    dirs
}

/// 取樣會話狀態並組出 stdin JSON。
pub fn snapshot_payload(agent: &Agent, info: &SessionInfo) -> serde_json::Value {
    let (mut pricing, _warnings) = oh_my_moda_config::model_pricing::load_managed();
    pricing = pricing.with_providers(&agent.settings);
    let model_id = agent.model.model_name().unwrap_or_else(|| agent.settings.model_name());
    // 同步路徑只讀快取，不發請求；端點尚未回報時用假設值。
    let context_window_size = oh_my_moda_agent::context_command::known_context_window(agent)
        .unwrap_or(oh_my_moda_config::autocompact_window::ASSUMED_CONTEXT_WINDOW);
    let window_setting = oh_my_moda_agent::compact::auto::window_setting(&agent.settings.context.autocompact);
    let mut snap = payload::Snapshot {
        // 分母為有效視窗，不是觸發門檻（REQ-310 裁決 7）。
        compact_window: oh_my_moda_agent::compact::auto::effective_window(window_setting, context_window_size),
        model_id,
        output_style: agent.output_styles.selected.clone().unwrap_or_else(|| "default".to_string()),
        context_window_size,
        added_dirs: added_dirs(),
        thinking: agent.model.thinking_enabled(),
        ..Default::default()
    };
    if let Some(rec) = &agent.history_recorder {
        snap.compacted_at = rec.compacted_at();
        // 累計用全部原文；最近一次回應只看壓縮後的有效歷史（REQ-310 裁決 6）。
        snap.count_history(&rec.full_snapshot());
        // 本會話 Edit/Write 累計的增刪行數（會話檔 `line_changes` 行，不送模型）。
        let (lines_added, lines_removed) = rec.line_changes();
        snap.total_lines_added = lines_added;
        snap.total_lines_removed = lines_removed;
        snap.last_reply = payload::last_reply(&rec.snapshot(), snap.compacted_at);
        snap.add_compaction_usage(&rec.compaction_state().usages);
    }
    payload::build_payload(info, &snap, &pricing)
}

/// 顯示提示框前呼叫：重讀設定、觸發一次更新，並印出目前的狀態列。
pub fn before_prompt(agent: &Agent) {
    let Some(rt) = RUNTIME.get() else { return };
    let cfg = {
        let mut cur = rt.cfg.lock().unwrap_or_else(|e| e.into_inner());
        if rt.reload {
            if let Ok(fresh) = Settings::load() {
                if fresh.statusline != *cur {
                    *cur = fresh.statusline;
                    let _ = rt.tx.send(worker::Msg::Config(cur.clone()));
                }
            }
        }
        cur.clone()
    };
    rt.display.set_padding(cfg.padding);
    let configured = !cfg.command.trim().is_empty();
    if configured {
        let immediate = !rt.started.swap(true, Ordering::SeqCst);
        let payload = snapshot_payload(agent, &rt.info.lock().unwrap_or_else(|e| e.into_inner()));
        let target = git_info::Target {
            cwd: payload::current_dir().into(),
            worktree: state::current().map(|s| (s.worktree, s.original_dir)),
        };
        rt.git.submit(target, payload, immediate);
    }
    if crate::bottom_bar::active() && !configured {
        let payload = snapshot_payload(agent, &rt.info.lock().unwrap_or_else(|e| e.into_inner()));
        crate::bottom_bar::set_status(vec![default_line::default_line(&payload)]);
    } else {
        rt.display.print_block(configured);
    }
}

/// 提示框已印出時呼叫。
pub fn enter_prompt() {
    if let Some(rt) = RUNTIME.get() {
        rt.display.enter_prompt();
    }
}

/// 讀到輸入後呼叫（離開提示框）。
pub fn leave_prompt() {
    crate::bottom_bar::leave_prompt();
    if let Some(rt) = RUNTIME.get() {
        rt.display.leave_prompt();
    }
}

/// 逐行輸出時，提示框上方保留給狀態列的列數。
pub(crate) fn rows_above_prompt() -> usize {
    RUNTIME.get().map_or(0, |rt| rt.display.reserved())
}

/// drop 時呼叫 [`leave_prompt`]；放在讀取輸入的函式開頭，所有返回路徑都會離開提示框。
pub struct LeavePromptOnDrop;

impl Drop for LeavePromptOnDrop {
    fn drop(&mut self) {
        leave_prompt();
    }
}
