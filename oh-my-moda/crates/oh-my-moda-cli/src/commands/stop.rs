use crate::*;

/// `ommd stop <id>` — 停止指定的背景會話（保留會話，稍後可再 attach）
/// (REQ-104 FR-104-04；對標 `claude stop <id>`)。
/// 導入只做分派，領域邏輯在 `commands::background`。
pub(crate) fn run(id: String) {
    let store = crate::commands::background::BackgroundSessionStore::with_default_dir();
    crate::commands::background::run(crate::commands::background::BackgroundCommands::Stop { id });
}
