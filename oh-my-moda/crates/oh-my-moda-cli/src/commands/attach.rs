use crate::*;

/// `ommd attach <id|name>` — 附加至指定的背景會話
/// (REQ-104 FR-104-02；對標 `claude attach <id|name>`)。
/// 導入只做分派，領域邏輯在 `commands::background`。
pub(crate) fn run(id: String) {
    let store = crate::commands::background::BackgroundSessionStore::with_default_dir();
    crate::commands::background::run(crate::commands::background::BackgroundCommands::Attach { id });
}
