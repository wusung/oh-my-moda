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

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

impl Agent {
    /// D-124：清掉前一段對話的每會話狀態（對話紀錄、goal、工具綁定、scratchpad），
    /// 之後由呼叫方綁定新會話；不綁定則為不持久化的空對話。
    pub fn unbind_session(&mut self) {
        self.session_id = None;
        self.history_recorder = None;
        self.goal = None;
        self.scratchpad_dir = None;
        self.tool_results = Arc::new(ToolResults::private());
        // SAFETY: 與 `init_scratchpad` 的 set_var 相同，只在互動迴圈的回合之間呼叫。
        unsafe { std::env::remove_var("OMMD_SCRATCHPAD_DIR") };
        if self.tools.contains_key("todowrite") {
            self.replace_tool(Arc::new(TodoWrite::new()));
        }
        if self.tools.contains_key("bash") {
            self.replace_tool(Arc::new(BashTool::new()));
        }
    }

    /// 將 `session_id`（存放於 `sessions_dir`）綁到 `todowrite`、`bash` 與 hook payload。
    pub fn bind_session(&mut self, sessions_dir: PathBuf, session_id: &Uuid) {
        self.session_id = Some(*session_id);
        let id = session_id.to_string();
        self.tool_results = Arc::new(ToolResults::for_session(&sessions_dir, &id));
        // 輸出檔放在 `<sessions_dir>/<session_id>/tasks`（lead 督導 10），目錄 0700（點 11）。
        let task_dir = sessions_dir.join(&id).join("tasks");
        #[cfg(unix)]
        {
            let _ = std::fs::create_dir_all(&task_dir).and_then(|()| {
                std::fs::set_permissions(
                    &task_dir,
                    std::fs::Permissions::from_mode(0o700),
                )
            });
        }
        #[cfg(not(unix))]
        let _ = std::fs::create_dir_all(&task_dir);
        let dir = sessions_dir.clone();
        if self.tools.contains_key("todowrite") {
            let todo = TodoWrite::with_context(TodoContext { sessions_dir: dir.clone(), session_id: id.clone() });
            self.replace_tool(Arc::new(todo));
        }
        if self.tools.contains_key("bash") {
            // 綁定新會話時不得遺失 bare／unattended／text_prompt（lead 督導 12）。
            let (unattended, text_prompt, bare) = self
                .tools
                .get("bash")
                .and_then(|t| t.as_any().downcast_ref::<BashTool>())
                .map(|t| (t.unattended(), t.text_prompt(), t.bare()))
                .unwrap_or_default();
            let mut bt = BashTool::with_session_id(id.clone())
                .with_tasks_dir(task_dir)
                .with_unattended(unattended)
                .with_text_prompt(text_prompt);
            if bare {
                bt = bt.with_bare();
            }
            self.replace_tool(Arc::new(bt));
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

#[cfg(test)]
mod tests;
