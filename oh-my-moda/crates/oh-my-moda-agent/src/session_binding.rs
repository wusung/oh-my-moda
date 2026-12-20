//! D-063：把目前會話綁到需要會話的工具。
//!
//! CLI 建立或載入會話後（互動、`-p`、resume／continue、`/teleport`）呼叫
//! [`Agent::bind_session`]：已登記的 `todowrite` 改以注入的 [`TodoContext`] 運作，
//! 已登記的 `bash` 在子程序環境帶 `OMMD_SESSION_ID`。只替換既有項目，不新增工具，
//! 工具清單仍以原登記處為準；不改本行程環境變數。

use crate::agent::Agent;
use crate::tool::{BashTool, TodoContext, TodoWrite, Tool};
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

impl Agent {
    /// 將 `session_id`（存放於 `sessions_dir`）綁到 `todowrite` 與 `bash`。
    pub fn bind_session(&mut self, sessions_dir: PathBuf, session_id: &Uuid) {
        let id = session_id.to_string();
        if self.tools.contains_key("todowrite") {
            let todo = TodoWrite::with_context(TodoContext { sessions_dir, session_id: id.clone() });
            self.replace_tool(Arc::new(todo));
        }
        if self.tools.contains_key("bash") {
            self.replace_tool(Arc::new(BashTool::with_session_id(id)));
        }
    }

    fn replace_tool(&mut self, tool: Arc<dyn Tool>) {
        self.tools.insert(tool.name().to_string(), tool);
    }
}
