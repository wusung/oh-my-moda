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
use oh_my_moda_config::hooks_gate::HooksGate;
use oh_my_moda_cli::render;
use std::io::{self, Write};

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
                    println!("Last reason: {r}");
                }
                if let Some(o) = &g.outcome {
                    println!(
                        "Outcome: {:?} after {} rounds ({}s){}",
                        o.status,
                        o.rounds,
                        o.elapsed_seconds,
                        o.reason
                            .as_deref()
                            .map(|r| format!(" — {r}"))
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
    if let Some(reason) = HooksGate::load().session_hooks_blocked() {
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

/// REQ-207 FR-207-04/14：固定底部區的輸入提示符與狀態列（TTY 時每輪印一次；非 TTY 不印，回傳 None）。
/// 由上到下：進度列、上分隔線、輸入列 `> `、下分隔線、底部狀態列；游標停在輸入列提示符後。
/// 從 `interactive.rs` 拆出，同樣為了函式長度與單檔行數上限。
pub fn repl_bottom_prompt(agent: &std::sync::Arc<std::sync::Mutex<Agent>>, name: Option<&str>) -> Option<String> {
    if !render::interactive() {
        return None;
    }
    let (agents, mode) = { let g = agent.lock().unwrap(); (g.subagent_manager.list_subagents().len(), g.plan_mode.get()) };
    // REQ-076（SA-096）：觸發 statusLine 命令執行，並把最近一次輸出印在分隔線上方；不干擾輸入列。
    oh_my_moda_cli::statusline::before_prompt(&agent.lock().unwrap());
    oh_my_moda_cli::statusline::enter_prompt();
    let base = render::fixed_bottom_status(mode, agents);
    let status = match goal_status(agent) {
        Some(gs) => format!("{base}  {gs}"),
        None => base,
    };
    let cols = crossterm::terminal::size()
        .ok()
        .map(|(c, _)| c)
        .filter(|c| *c > 0)
        .unwrap_or(80)
        .max(20) as usize;
    let divider = "─".repeat(cols);
    let prompt = render::input_prompt(name);
    // 固定底部區（REQ-207 FR-207-14）：進度列（idle 空行）+ 上分隔線 + 輸入列。
    // 下分隔線與狀態列由 interactive.rs 在讀到輸入後補印，避免游標/換行錯位。
    print!("\r\x1b[2K\n\r\x1b[2K\n{divider}\n{prompt}");
    let _ = io::stdout().flush();
    Some(status)
}
