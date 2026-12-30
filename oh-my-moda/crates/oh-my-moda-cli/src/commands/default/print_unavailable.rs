//! `-p` 下不可用的斜線指令（REQ-296 FR-296-03、06；REQ-027 FR-027-04）。
//!
//! 處理兩種情況：
//! - `disabled`：`--disable-slash-commands`。`safe_mode` 時不看使用者的技能與命令。
//! - 沒有 `disabled`：`PrintKind::Unavailable`，或「尚未支援的名稱」且沒有同名自訂。
//!
//! 自訂命令、技能、未知名稱與審查指令不在此處理，原文送給模型。

use oh_my_moda_agent::slash_commands::registry::{self, PrintKind};
use oh_my_moda_agent::slash_commands::is_user_defined;
use registry::unsupported;

/// prompt 是不可用的斜線指令時回傳說明文字；否則回傳 `None`。
/// `name` 含開頭的 `/`（例如 `/help`）。
pub(super) fn answer(prompt: &str, disabled: bool, safe_mode: bool, agent: &Agent) -> Option<String> {
    let name = registry::prompt_name(prompt)?;
    let in_registry = registry::find(name).map_or(false, |c| c.print != PrintKind::ForegroundReview);
    let in_unsupported_cmds = unsupported::COMMANDS.iter().any(|&n| n == name);
    let in_unsupported_skills = unsupported::SKILLS.iter().any(|&n| n == name);

    if disabled {
        // REQ-027：內建命令不執行、不送模型；審查指令與非內建名稱（含 unsupported::SKILLS）原文送模型。
        if in_registry || in_unsupported_cmds {
            return Some(format!("{name} isn't available in this environment."));
        }
        return None;
    }

    // 沒有 `--disable-slash-commands`。
    if let Some(cmd) = registry::find(name) {
        if cmd.print == PrintKind::Unavailable {
            return Some(format!("{name} isn't available in this environment."));
        }
    }
    // 「尚未支援的名稱」可能被同名自訂蓋過：safe_mode 或沒有同名自訂時不可用；
    // 有同名自訂時維持現狀（原文送模型），展開是第 3 批。
    if in_unsupported_cmds || in_unsupported_skills {
        let skill_name = name.strip_prefix('/').unwrap_or(name);
        if !safe_mode && is_user_defined(agent, skill_name) {
            return None;
        }
        return Some(format!("{name} isn't available in this environment."));
    }
    None
}
