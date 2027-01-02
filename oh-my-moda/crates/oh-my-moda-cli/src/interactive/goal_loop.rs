//! REQ-091：`/goal` 自動回合迴圈（介面層）。
//!
//! 每個回合結束：
//! 1. 背景工作（subagent）仍在跑 → 跳過評估；等待到期則送 check-in（FR-091-07）。
//! 2. 否則送「條件＋完整對話」給評估器（FR-091-02）。
//! 3. Not yet met → 卡死保護未觸發時，以評估理由為指引自動開下一回合
//!    （FR-091-08）；Met／Impossible → 結束（FR-091-03）。
//!
//! 回合失敗依 `goal::errors` 分類：清除／暫停／自動重試（FR-091-09）。
//! 有排隊訊息時（D-198）先把控制交還主迴圈處理，之後由 [`resume`] 決定是否接續。
//! 判斷邏輯都在 `oh_my_moda_agent::goal`，本檔只負責驅動與輸出。

use oh_my_moda_agent::goal::transcript::{self, GoalEvent};
use oh_my_moda_agent::goal::{self, checkin, errors, stall};
use oh_my_moda_agent::subagent::SubAgentStatus;
use oh_my_moda_agent::Agent;
use oh_my_moda_cli::{bottom_bar, dialogue, input_queue, render, turn_status};
use oh_my_moda_cli::turn_interrupt::{self, TurnInterrupted, TurnOutcome};
use super::submission::{self, Origin, Submission};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// SA-118：本互動 session 的識別（`ommd stop <id>` 與 Interrupt payload 用）。
static SESSION: Mutex<Option<Uuid>> = Mutex::new(None);

/// D-124：會話切換後，後續回合（含 `/goal` 直接開始的）改用新的識別。
pub fn set_session(id: Option<Uuid>) {
    *SESSION.lock().unwrap_or_else(|e| e.into_inner()) = id;
}

/// 為了先處理排隊訊息而延後的工作；期間有新的回合時作廢，由該回合重新評估。
static DEFERRED: Mutex<Option<Deferred>> = Mutex::new(None);

enum Deferred {
    /// 回合已完成，還沒評估目標。
    Evaluate { said: String, answer: String },
    /// 已決定開下一回合；`typed` 見 [`turn`]。
    Run { prompts: Vec<String>, typed: bool },
}

fn take_deferred() -> Option<Deferred> {
    DEFERRED.lock().unwrap_or_else(|e| e.into_inner()).take()
}

fn defer(work: Deferred) {
    *DEFERRED.lock().unwrap_or_else(|e| e.into_inner()) = Some(work);
}

/// 切換會話時放棄延後的工作。
pub fn forget_deferred() {
    take_deferred();
}

/// 一次模型回合之後的動作。
enum Next {
    /// 自動開下一回合（`/goal` 續行或 check-in）。
    Continue(String),
    /// 以同一組訊息重試。
    Retry,
    /// 使用者這次送出的工作正常完成。
    Done,
    /// 中斷或失敗：交還控制，不印完成列。
    Stopped,
}

/// 開始使用者送出的一個回合，以可中斷方式執行（Esc／Ctrl+C／`ommd stop`／逾時，REQ-109）。
/// `original` 為使用者在輸入列打的內容，開始前就中斷時放回輸入列（FR-310-25）。
pub async fn run_turn(agent: &Arc<Mutex<Agent>>, prompts: Vec<String>, original: &str, active: Option<Uuid>) -> anyhow::Result<String> {
    if active.is_some() {
        *SESSION.lock().unwrap_or_else(|e| e.into_inner()) = active;
    }
    turn_status::begin();
    let guard = agent.lock().unwrap();
    let session = *SESSION.lock().unwrap_or_else(|e| e.into_inner());
    let _status = super::status_view::during_turn(&guard, session);
    turn_interrupt::run_restorable_turn(&guard, prompts, true, session_key(), render::interactive(), Some(original)).await
}

/// `typed` 為否表示提示由評估模型產生，不展開其中的 `@路徑`（FR-301-09）。
async fn turn(agent: &Arc<Mutex<Agent>>, prompts: Vec<String>, typed: bool) -> anyhow::Result<String> {
    if typed {
        oh_my_moda_cli::resume_hint::sent(); // SA-170：`/goal` 的條件是使用者打的
    }
    let guard = agent.lock().unwrap();
    let session = *SESSION.lock().unwrap_or_else(|e| e.into_inner());
    let _status = super::status_view::during_turn(&guard, session);
    turn_interrupt::run_agent_turn(&guard, prompts, typed, session_key(), render::interactive()).await
}

fn session_key() -> String {
    turn_interrupt::session_key(*SESSION.lock().unwrap_or_else(|e| e.into_inner()))
}

/// `/goal` 指令：處理設定／查詢／清除；設定成功時立即開始第一回合（FR-091-01）。
pub async fn command(input: &str, agent: &Arc<Mutex<Agent>>) -> bool {
    let mut sub = Submission::new(Origin::Typed, Vec::new());
    if super::goal_command::sets_goal(input, agent) {
        let session = *SESSION.lock().unwrap_or_else(|e| e.into_inner());
        if submission::check(input, &mut sub, agent, session).await.is_err() {
            return true; // SA-346：hook 擋下時不設定目標
        }
    }
    if let Some(prompt) = super::goal_command::handle_goal_command(input, agent) {
        agent.lock().unwrap().hold_prompt_contexts(sub.contexts);
        turn_status::begin();
        let result = turn(agent, vec![prompt.clone()], true).await;
        drive(agent, vec![prompt], result).await;
    }
    true
}

/// 處理一個回合的結果，並在 goal active 時持續自動開回合，直到達成、
/// 不可能、卡死、暫停或背景等待。無 active goal 時只輸出結果。
/// 自動接續的回合都屬於使用者的同一次送出：正常完成時只印一列完成列（FR-207-06）。
pub async fn drive(agent: &Arc<Mutex<Agent>>, prompts: Vec<String>, result: anyhow::Result<String>) {
    forget_deferred();
    let next = settle(agent, &prompts, result).await;
    advance(agent, prompts, true, next).await;
}

/// 排隊訊息都處理完後，接續先前延後的 goal（D-198）；沒有延後的工作時不做任何事。
pub async fn resume(agent: &Arc<Mutex<Agent>>) {
    if !input_queue::is_empty() {
        return;
    }
    let Some(work) = take_deferred().filter(|_| goal::is_active(&agent.lock().unwrap().goal)) else { return };
    turn_status::begin();
    let (prompts, typed, next) = match work {
        Deferred::Evaluate { said, answer } => (Vec::new(), false, after_success(agent, &said, &answer).await),
        Deferred::Run { prompts, typed } => (prompts, typed, Next::Retry),
    };
    // 該回合的完成列已印過；評估後不再接續時沒有新的回合可以摘要。
    if !matches!(next, Next::Done) {
        advance(agent, prompts, typed, next).await;
    }
}

/// 印出一個回合的結果，決定下一步。
async fn settle(agent: &Arc<Mutex<Agent>>, prompts: &[String], result: anyhow::Result<String>) -> Next {
    match result {
        Ok(answer) => {
            let _ = render::assistant_block(&answer);
            after_success(agent, &prompts.join("\n\n"), &answer).await
        }
        // SA-118：中斷不是失敗：顯示中斷來源，交還控制，不重試也不續行 goal。
        Err(e) if e.is::<TurnInterrupted>() => {
            super::network_consent::close(agent); // SA-336：中斷等同拒絕
            dialogue::show_interrupted(&e.to_string());
            Next::Stopped
        }
        Err(e) => {
            let shown = super::turn_error::report(&e);
            after_error(agent, &oh_my_moda_model::retry::original_message(&e), shown.as_deref())
        }
    }
}

/// 依 `next` 自動開回合，直到不再接續；有排隊訊息時先延後。
async fn advance(agent: &Arc<Mutex<Agent>>, mut prompts: Vec<String>, mut typed: bool, mut next: Next) {
    loop {
        let retry = matches!(next, Next::Retry);
        match next {
            Next::Continue(p) => (prompts, typed) = (vec![p], false),
            Next::Retry => {}
            Next::Done => return turn_status::complete(),
            Next::Stopped => return,
        }
        if !input_queue::is_empty() {
            defer(Deferred::Run { prompts, typed });
            if !retry {
                turn_status::complete();
            }
            return;
        }
        let result = turn(agent, prompts.clone(), typed).await;
        next = settle(agent, &prompts, result).await;
    }
}

/// 成功回合之後：有 active goal 時評估，決定是否續行。
async fn after_success(agent: &Arc<Mutex<Agent>>, input: &str, answer: &str) -> Next {
    let mut guard = agent.lock().unwrap();
    if !goal::is_active(&guard.goal) {
        return Next::Done;
    }
    errors::reset_retries(&mut guard.goal);
    if !input_queue::is_empty() {
        defer(Deferred::Evaluate { said: input.to_string(), answer: answer.to_string() });
        return Next::Done;
    }
    if let Some(reason) = guard.settings.hook_policy.session_hooks_blocked() {
        // AC-091-07：閘關閉時不送任何評估請求。
        println!("/goal is unavailable ({reason}); evaluation skipped.");
        return Next::Done;
    }
    let running = running_tasks(&guard);
    let Some(g) = guard.goal.as_mut() else { return Next::Done };
    if !running.is_empty() {
        println!("Goal evaluation skipped: background work still running ({} task(s)).", running.len());
        return checkin::on_background_wait(g, goal::now_unix(), &running).map_or(Next::Done, Next::Continue);
    }
    g.waiting_since = None;
    let (condition, rounds) = (g.condition.clone(), g.rounds);
    let (conversation, tool_calls) = match &guard.history_recorder {
        Some(rec) => {
            (goal::format_conversation(&rec.snapshot()), Some(stall::count_tool_calls(&rec.full_snapshot())))
        }
        None => (format!("使用者：{input}\n助手：{answer}\n"), None),
    };
    let model = guard.model.clone();
    let settings = guard.settings.clone();
    // D-106：評估請求也會等待重試，須與回合一樣可中斷（中斷時 goal 保留）。
    let (hooks, cfg) = turn_interrupt::agent_interrupt_config(&guard, session_key(), render::interactive());
    let evaluation = goal::evaluate(&mut guard.goal, &conversation, &settings, &model);
    let bar = if render::interactive() { bottom_bar::begin_turn() } else { None }; // 評估期間進度列保留
    let outcome = turn_interrupt::run(evaluation, &hooks, &cfg).await;
    drop(bar);
    let msg = match outcome {
        TurnOutcome::Completed(Some(msg)) => msg,
        TurnOutcome::Completed(None) => return Next::Done,
        TurnOutcome::Interrupted(source) => {
            dialogue::show_interrupted(&turn_interrupt::describe(&source));
            return Next::Stopped;
        }
    };
    println!("{}", oh_my_moda_agent::terminal_text::for_stdout(&msg)); // 含評估器理由（D-181）
    record_evaluation(&guard, &condition, rounds);
    let Some(g) = guard.goal.as_mut().filter(|g| g.is_active()) else { return Next::Done };
    if stall::note_round(g, tool_calls) {
        println!("{}", stall::stall_warning());
        return Next::Done;
    }
    // 評估失敗（NFR-091-04）時 last_reason 不更新；以條件本身續行。
    let reason = g.last_reason.clone().unwrap_or_default();
    Next::Continue(continuation_prompt(&g.condition, &reason))
}

/// 失敗回合之後：依錯誤原文 `message` 分類，決定清除／暫停／重試；說明中的原文換成 `shown`。
fn after_error(agent: &Arc<Mutex<Agent>>, message: &str, shown: Option<&str>) -> Next {
    let mut guard = agent.lock().unwrap();
    let condition = guard.goal.as_ref().map(|g| g.condition.clone()).unwrap_or_default();
    let Some(action) = errors::handle_round_error(&mut guard.goal, message) else { return Next::Stopped };
    let explain = |m: String| shown.map_or(m.clone(), |shown| m.replace(message, shown));
    match action {
        errors::GoalErrorAction::Cleared(m) => {
            let m = explain(m);
            transcript::record(guard.history_recorder.as_ref(), GoalEvent::Cleared, &condition, Some(m.clone()), &None);
            println!("{m}");
            Next::Stopped
        }
        errors::GoalErrorAction::Paused(m) => {
            println!("{}", explain(m));
            Next::Stopped
        }
        errors::GoalErrorAction::Retry(m) => {
            println!("{}", explain(m));
            Next::Retry
        }
    }
}

/// 評估成功（回合數有增加）時把結果寫入 transcript（achieved／failed／not yet met）。
fn record_evaluation(agent: &Agent, condition: &str, rounds_before: u64) {
    let Some(g) = agent.goal.as_ref().filter(|g| g.rounds > rounds_before) else { return };
    if let Some(event) = transcript::event_after_evaluation(&agent.goal) {
        transcript::record(agent.history_recorder.as_ref(), event, condition, g.last_reason.clone(), &agent.goal);
    }
}

/// 運行中的背景 subagent（名稱＋狀態），供跳過評估與 check-in 列表。
fn running_tasks(agent: &Agent) -> Vec<String> {
    agent
        .subagent_manager
        .list_subagents()
        .into_iter()
        .filter(|s| s.status == SubAgentStatus::Running)
        .map(|s| format!("subagent {} {} ({})", s.agent_type, s.id, s.status))
        .collect()
}

/// Not yet met 時下一回合的提示：條件＋評估理由作為指引。
fn continuation_prompt(condition: &str, reason: &str) -> String {
    format!(
        "[/goal] 目標尚未達成：{condition}\n評估器理由：{reason}\n\
         請繼續朝目標前進，並在輸出中提供可證明條件達成的證據（例如執行驗證指令並貼出結果）。"
    )
}
