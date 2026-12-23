//! D-063：把目前會話綁到需要會話的工具。
//!
//! CLI 建立或載入會話後（互動、`-p`、resume／continue、`/teleport`）呼叫
//! [`Agent::bind_session`]：已登記的 `todowrite` 改以注入的 [`TodoContext`] 運作，
//! 已登記的 `bash` 在子程序環境帶 `OMMD_SESSION_ID`，過長的工具輸出存到該會話的目錄（SA-314）。只替換既有項目，不新增工具，
//! 工具清單仍以原登記處為準；不改本行程環境變數。

use crate::agent::Agent;
use crate::tool::output_limit::store::ToolResults;
use crate::tool::output_limit::{self, OutputContext};
use crate::tool::{BashTool, TodoContext, TodoWrite, Tool};
use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

impl Agent {
    /// 將 `session_id`（存放於 `sessions_dir`）綁到 `todowrite` 與 `bash`。
    pub fn bind_session(&mut self, sessions_dir: PathBuf, session_id: &Uuid) {
        let id = session_id.to_string();
        self.tool_results = Arc::new(ToolResults::for_session(&sessions_dir, &id));
        if self.tools.contains_key("todowrite") {
            let todo = TodoWrite::with_context(TodoContext { sessions_dir, session_id: id.clone() });
            self.replace_tool(Arc::new(todo));
        }
        if self.tools.contains_key("bash") {
            self.replace_tool(Arc::new(BashTool::with_session_id(id)));
        }
    }

    /// 在本 agent 的設定與存檔位置下執行 `run`（SA-314）。
    pub(crate) async fn with_output_context<F: Future>(&self, run: F) -> F::Output {
        let context = OutputContext { settings: Arc::clone(&self.settings), results: Arc::clone(&self.tool_results) };
        output_limit::scope(context, run).await
    }

    fn replace_tool(&mut self, tool: Arc<dyn Tool>) {
        self.tools.insert(tool.name().to_string(), tool);
    }
}
