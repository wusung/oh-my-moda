//! 使用者輸入 `/<名稱>` 時執行技能的內嵌命令（SA-331；REQ-302 FR-302-06）。

use super::Agent;
use crate::skill_catalog::SkillEntry;
use uuid::Uuid;

impl Agent {
    /// 技能全文，內嵌命令已換成輸出；權限、沙箱與輸出上限和本會話的回合相同。`Err` 為中止的原因。
    pub(crate) async fn skill_prompt(&self, skill: &SkillEntry, args: &str) -> Result<String, String> {
        let session_id = self.session_id.unwrap_or_else(Uuid::new_v4).to_string();
        let loop_ = self.new_loop(&session_id, &self.scratchpad_for_run(&session_id)).await;
        self.with_output_context(loop_.skill_content(skill, args, "user")).await
    }
}
