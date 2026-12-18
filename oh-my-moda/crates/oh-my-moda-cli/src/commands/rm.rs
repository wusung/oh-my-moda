use crate::*;

/// `ommd rm <id>` — 移除指定的背景會話（僅在停止後允許；會話內容保留）
/// (REQ-104 FR-104-05；對標 `claude rm <id>`)。
/// 導入只做分派，領域邏輯在 `commands::background`。
pub(crate) fn run(id: String) {
    let store = crate::commands::background::BackgroundSessionStore::with_default_dir();
    crate::commands::background::run(crate::commands::background::BackgroundCommands::Rm { id });
}
