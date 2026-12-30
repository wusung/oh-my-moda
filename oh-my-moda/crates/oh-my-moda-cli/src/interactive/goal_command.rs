//! REQ-091：`/goal` 指令與互動迴圈底部狀態列（從 `interactive.rs` 拆出，避免單檔超 800 行）。
//! 純介面層：對 live Agent 做 /goal 顯示／設定／清除；完成條件判斷邏輯在
//! `oh_my_moda_agent::goal`。`mod goal_command` 宣告在 `interactive.rs` 內，
//! 因為 `main.rs` 已達模組化基準行數，不再在此追加 `mod` 宣告。

use oh_my_moda_agent::Agent;
use oh_my_moda_agent::goal::transcript::{self, GoalEvent};
use oh_my_moda_agent::goal::{
    drop_goal, elapsed_seconds, goal_state, is_active, set_goal, GoalSetResult,
    GOAL_MAX_CONDITION_CHARS,
};
use oh_my_moda_agent::terminal_text::for_stdout;
use oh_my_moda_cli::{bottom_bar, input_queue, render, statusline};

/// 判斷 `/goal <input>` 是否會設定新目標（參數非空、不是 clear/stop/off/reset/none/cancel、
/// 且沒有 session_hooks_blocked），供 `UserPromptSubmit` hook 決定是否執行。
pub fn sets_goal(input: &str, agent: &std::sync::Arc<std::sync::Mutex<Agent>>) -> bool {
    let guard = match agent.lock() {
        Ok(g) => g,
        Err(_) => return false,
    };
    let rest = input["/goal".len()..].trim();
    if rest.is_empty() {
        return false;
    }
    let sub = rest.split_whitespace().next().unwrap_or("");
    if matches!(sub, "clear" | "stop" | "off" | "reset" | "none" | "cancel") {
        return false;
    }
    guard.settings.hook_policy.session_hooks_blocked().is_none()
}

/// REQ-091: handle `/goal` (set / show / clear) on the live agent.
///
/// - `/goal` (no args): show condition, status, elapsed, rounds, tokens, reason.
/// - `/goal clear|stop|off|reset|none|cancel`: clear the active goal.
/// - `/goal <condition>`: set a new goal (replaces any previous one).
///
/// Returns the prompt for the first goal round when a goal was just set
/// (FR-091-01: the condition itself is the instruction), otherwise None.
pub fn handle_goal_command(input: &str, agent: &std::sync::Arc<std::sync::Mutex<Agent>>) -> Option<String> {
    let mut guard = agent.lock().expect("agent lock poisoned");
    let rest = input["/goal".len()..].trim();

    if rest.is_empty() {
        match goal_state(&guard.goal) {
            Some(g) => {
                println!("Goal: {}", g.condition);
                println!("Status: {:?}", g.status);
                println!(
                    "Elapsed: {}s",
                    elapsed_seconds(g.started_at)
                );
                println!("Rounds: {}", g.rounds);
                println!("Tokens: {}", g.tokens);
                if let Some(r) = &g.last_reason {
                    println!("Last reason: {}", for_stdout(r));
                }
                if let Some(o) = &g.outcome {
                    println!(
                        "Outcome: {:?} after {} rounds ({}s){}",
                        o.status,
                        o.rounds,
                        o.elapsed_seconds,
                        o.reason
                            .as_deref()
                            .map(|r| format!(" — {}", for_stdout(r)))
                            .unwrap_or_default()
                    );
                }
            }
            None => println!("No goal set."),
        }
        return None;
    }

    let sub = rest.split_whitespace().next().unwrap_or("");
    if matches!(sub, "clear" | "stop" | "off" | "reset" | "none" | "cancel") {
        match drop_goal(&mut guard.goal) {
            Some(condition) => {
                transcript::record(guard.history_recorder.as_ref(), GoalEvent::Cleared, &condition, None, &None);
                println!("Goal cleared: {condition}");
            }
            None => println!("No goal set."),
        }
        return None;
    }
    // FR-091-13 / AC-091-07：disableAllHooks／allowManagedHooksOnly 時不可用。
    if let Some(reason) = guard.settings.hook_policy.session_hooks_blocked() {
        println!("/goal is unavailable: {reason}.");
        return None;
    }
    let condition = rest.to_string();
    let replaced = is_active(&guard.goal);
    match set_goal(&mut guard.goal, condition.clone()) {
        GoalSetResult::Set => {
            transcript::record(guard.history_recorder.as_ref(), GoalEvent::Set, &condition, None, &guard.goal);
            if replaced {
                println!("Previous goal replaced.");
            }
            println!("Goal set: {condition}");
            Some(condition)
        }
        GoalSetResult::Empty => {
            println!("Goal condition must not be empty.");
            None
        }
        GoalSetResult::TooLong => {
            println!("Goal condition too long (max {GOAL_MAX_CONDITION_CHARS} characters).");
            None
        }
    }
}

/// FR-091-06：`/clear` 開新對話時一併移除 goal。
pub fn clear_on_new_conversation(agent: &std::sync::Arc<std::sync::Mutex<Agent>>) {
    let mut guard = agent.lock().unwrap();
    if let Some(condition) = drop_goal(&mut guard.goal) {
        transcript::record(guard.history_recorder.as_ref(), GoalEvent::Cleared, &condition, None, &None);
    }
}

/// REQ-091-12: bottom status line goal segment (`◎ /goal active (...s, ... rounds)`).
/// Shown only while the goal is active (AC-091-01: disappears once resolved).
pub fn goal_status(agent: &std::sync::Arc<std::sync::Mutex<Agent>>) -> Option<String> {
    goal_state(&agent.lock().unwrap().goal).filter(|g| g.is_active()).map(|g| {
        format!(
            "◎ /goal active ({}s, {} rounds)",
            elapsed_seconds(g.started_at),
            g.rounds
        )
    })
}

/// REQ-207 FR-207-04/14：顯示提示框（固定底部區，放不下時逐行輸出）；非 TTY 不印。
/// `name` 是目前會話的名稱。有排隊訊息要先處理時（D-198）只更新底部區，不顯示閒置提示框；
/// `initial`：命令列的初始 prompt 還沒送出，照常顯示。從 `interactive.rs` 拆出，同樣為了函式長度與單檔行數上限。
pub fn repl_bottom_prompt(agent: &std::sync::Arc<std::sync::Mutex<Agent>>, name: Option<&str>, initial: bool) {
    if !render::interactive() {
        return;
    }
    if bottom_bar::prepare() {
        super::bar_input::keep_typed_ahead();
        bottom_bar::quiet_idle();
    }
    input_queue::absorb_typed_ahead();
    let idle = initial || input_queue::is_empty();
    if !idle && !bottom_bar::active() {
        return;
    }
    let (agents, mode) = { let g = agent.lock().unwrap(); (g.subagent_manager.clone(), g.plan_mode.clone()) };
    // REQ-076（SA-096）：觸發 statusLine 命令執行，並更新狀態列。
    statusline::before_prompt(&agent.lock().unwrap());
    if idle {
        statusline::enter_prompt();
    }
    let status = bottom_bar::mode_line::track(mode, agents, goal_status(agent));
    if idle {
        bottom_bar::show_prompt(render::input_prompt(), name, status);
    } else {
        bottom_bar::show_between_turns(render::input_prompt(), name, status);
    }
}
