use crate::*;

/// `ommd logs <id|name>` — 顯示指定背景會話的日誌輸出
/// (REQ-104 FR-104-03；對標 `claude logs <id|name>`)。
/// 導入只做分派，領域邏輯在 `commands::background`。
pub(crate) fn run(id: String) {
    let store = crate::commands::background::BackgroundSessionStore::with_default_dir();
    crate::commands::background::run(crate::commands::background::BackgroundCommands::Logs { id });
}
