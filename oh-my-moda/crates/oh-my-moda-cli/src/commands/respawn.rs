use crate::*;

/// `ommd respawn [id]` — 重新生成指定的背景會話；未指定 id 則重新生成
/// 最後一個會話 (REQ-104 FR-104-06；對標 `claude respawn [id]`)。
/// 導入只做分派，領域邏輯在 `commands::background`。
pub(crate) fn run(id: Option<String>) {
    let store = crate::commands::background::BackgroundSessionStore::with_default_dir();
    crate::commands::background::run(crate::commands::background::BackgroundCommands::Respawn {
        id,
        all: false,
    });
}
