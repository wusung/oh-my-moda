//! D-422：系統提示裡要執行 git 的部分（環境段落、程式碼慣例）。

use super::Agent;

#[derive(Default)]
pub(super) struct PromptProbe {
    pub(super) env: String,
    pub(super) conventions: Option<String>,
}

impl PromptProbe {
    pub(super) fn blocking() -> Self {
        let env = crate::environment_injection::render(&crate::environment_injection::capture_environment());
        Self { env, conventions: crate::code_conventions::prompt::system_prompt_segment() }
    }
}

impl Agent {
    /// 先以非同步方式取得；不會用到時（裸模式、取代系統提示）不執行 git。
    pub(super) async fn prompt_probe(&self) -> PromptProbe {
        if self.bare || self.system_prompt_replace.is_some() {
            return PromptProbe::default();
        }
        let env = crate::environment_injection::probe::environment_block().await;
        PromptProbe { env, conventions: crate::code_conventions::prompt::system_prompt_segment_async().await }
    }
}
