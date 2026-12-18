//! REQ-091：`/goal` 指令與互動迴圈底部狀態列（從 `interactive.rs` 拆出，避免單檔超 800 行）。
//! 純介面層：對 live Agent 做 /goal 顯示／設定／清除；完成條件判斷邏輯在
//! `oh_my_moda_agent::goal`。`mod goal_command` 宣告在 `interactive.rs` 內，
//! 因為 `main.rs` 已達模組化基準行數，不再在此追加 `mod` 宣告。

use oh_my_moda_agent::Agent;
use oh_my_moda_agent::goal::{
    drop_goal, elapsed_seconds, goal_state, set_goal, GoalSetResult, GOAL_MAX_CONDITION_CHARS,
};
use oh_my_moda_cli::render;
use std::io::{self, Write};

/// REQ-091: handle `/goal` (set / show / clear) on the live agent.
///
/// - `/goal` (no args): show condition, status, elapsed, rounds, tokens, reason.
/// - `/goal clear|stop|off|reset|none|cancel`: clear the active goal.
/// - `/goal <condition>`: set a new goal (replaces any previous one).
pub fn handle_goal_command(input: &str, agent: &std::sync::Arc<std::sync::Mutex<Agent>>) -> bool {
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
        return true;
    }

    let sub = rest.split_whitespace().next().unwrap_or("");
    match sub {
        "clear" | "stop" | "off" | "reset" | "none" | "cancel" => {
            match drop_goal(&mut guard.goal) {
                Some(condition) => println!("Goal cleared: {condition}"),
                None => println!("No goal set."),
            }
        }
        _ => {
            let condition = rest.to_string();
            match set_goal(&mut guard.goal, condition.clone()) {
                GoalSetResult::Set => println!("Goal set: {condition}"),
                GoalSetResult::Empty => {
                    println!("Goal condition must not be empty.");
                }
                GoalSetResult::TooLong => {
                    println!(
                        "Goal condition too long (max {GOAL_MAX_CONDITION_CHARS} characters)."
                    );
                }
            }
        }
    }
    true
}

/// REQ-091-12: bottom status line goal segment (`◎ /goal active (...s, ... rounds)`).
pub fn goal_status(agent: &std::sync::Arc<std::sync::Mutex<Agent>>) -> Option<String> {
    goal_state(&agent.lock().unwrap().goal).map(|g| {
        format!(
            "◎ /goal active ({}s, {} rounds)",
            elapsed_seconds(g.started_at),
            g.rounds
        )
    })
}

/// REQ-207 FR-207-04：固定底部區的輸入提示符與狀態列（TTY 時每輪印一次；非 TTY 不印，回傳 None）。
/// 從 `interactive.rs` 拆出，同樣為了函式長度與單檔行數上限。
pub fn repl_bottom_prompt(agent: &std::sync::Arc<std::sync::Mutex<Agent>>, name: Option<&str>) -> Option<String> {
    if !render::interactive() {
        return None;
    }
    let agents = agent.lock().unwrap().subagent_manager.list_subagents().len();
    render::fixed_bottom_divider().ok();
    print!("{}", render::input_prompt(name));
    let _ = io::stdout().flush();
    let base = render::fixed_bottom_status(agents);
    match goal_status(agent) {
        Some(gs) => Some(format!("{base}  {gs}")),
        None => Some(base),
    }
}
