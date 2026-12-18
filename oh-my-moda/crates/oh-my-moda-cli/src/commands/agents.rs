use crate::*;

/// `ommd agents` — 列出所有背景會話（id、名稱、狀態、建立時間、工作目錄）
/// (REQ-104 FR-104-01；對標 `claude agents`)。
/// 導入只做分派，領域邏輯在 `commands::background`（REQ-062 持久化存放區）。
pub(crate) fn run() {
    let store = crate::commands::background::BackgroundSessionStore::with_default_dir();
    crate::commands::background::run(crate::commands::background::BackgroundCommands::Agents);
}
