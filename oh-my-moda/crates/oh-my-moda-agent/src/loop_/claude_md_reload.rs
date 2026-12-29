//! 壓縮後重新載入專案指示檔（REQ-310 FR-310-17、裁決 12）。
//!
//! 只換指示檔那一段：寫入共用儲存（之後的回合讀到新內容），並以保留的分段重組本迴圈的系統提示。
//! 呼叫端必須只在壓縮成功 commit 之後呼叫；壓縮失敗不重新載入。

use super::AgenticLoop;
use crate::agent::claude_md_load::load_session_block;
use crate::agent::system_prompt_parts::write_claude_md;

impl AgenticLoop {
    /// 重新讀取指示檔並重組系統提示。沒有分段來源（例如直接以字串建立的迴圈）時不做任何事。
    pub(crate) fn reload_claude_md(&mut self) {
        let Some(source) = &self.system_prompt_source else { return };
        let block = load_session_block(source.bare, &self.settings);
        write_claude_md(&source.claude_md, block.clone());
        let rendered = source.parts.render(block.as_deref());
        self.system_prompt = rendered;
    }

    /// 測試用：目前迴圈的系統提示文字。
    #[cfg(test)]
    pub(crate) fn system_prompt_text(&self) -> Option<&str> {
        self.system_prompt.as_deref()
    }
}
