//! `/compact [指示]`（REQ-310 FR-310-01、裁決 10）：直接在 live agent 上處理，不走 slash handler（它操作暫時的 agent 複本）。
//! 沒有對話 → `Error: No messages to compact`；成功 → `Compacted` 並重新讀取專案指示檔；
//! 失敗或中止 → 顯示原因，對話與紀錄不變，可直接繼續對話；中止時命令放回輸入列（FR-310-25）。

use oh_my_moda_agent::{compact::CompactError, Agent};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// 回傳 `true`：處理完成後回到輸入迴圈。
pub(crate) async fn command(input: &str, agent: &Arc<Mutex<Agent>>, active_session: Option<Uuid>) -> bool {
    let rest = input["/compact".len()..].trim();
    let instructions = (!rest.is_empty()).then_some(rest);
    if crate::setup::model_unset::block_unset_turn(agent).await {
        return true; // D-064：未設模型不送請求
    }
    let result = {
        let guard = agent.lock().unwrap_or_else(|e| e.into_inner());
        if !oh_my_moda_cli::bottom_bar::active() {
            println!("· Compacting conversation…"); // 使用底部區時由進度列顯示
        }
        let session = oh_my_moda_cli::turn_interrupt::session_key(active_session);
        oh_my_moda_cli::compact_run::run(&guard, instructions, session, oh_my_moda_cli::render::interactive()).await
    };
    match result {
        Ok(_) => {
            agent.lock().unwrap_or_else(|e| e.into_inner()).reload_claude_md();
            println!("{}", super::compact_summary::done_line());
        }
        Err(e) => {
            println!("{e}");
            if matches!(e, CompactError::Interrupted) {
                oh_my_moda_cli::restore_input::put_back(input);
            }
        }
    }
    true
}
