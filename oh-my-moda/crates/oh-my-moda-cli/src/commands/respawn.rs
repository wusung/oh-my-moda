use crate::*;

/// `ommd respawn [id]` — 重新生成指定的背景會話；未指定 id 則重新生成
/// 最後一個會話 (REQ-104 FR-104-06；對標 `claude respawn [id]`)。
/// `--all` 重新生成所有執行中的會話（REQ-062 FR-062-06，D-127）。
/// 導入只做分派，領域邏輯在 `commands::background`。
pub(crate) fn run(id: Option<String>, all: bool) {
    crate::commands::background::run(crate::commands::background::BackgroundCommands::Respawn { id, all });
}
