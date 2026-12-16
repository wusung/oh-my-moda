use crate::settings::Settings;

impl Settings {
    /// REQ-180：解析分類器模型名稱。
    ///
    /// 解析優先序：shell 環境變數 `CLAUDE_CODE_AUTO_MODE_MODEL` ＞ 未設定（使用 session 主模型，見 [`model_name`]）。
    /// 值為空字串或純空白時視為未設定（落回主模型）；忽略原因可用
    /// [`classifier_model_ignored_reason`] 取得，並在 debug log 記錄。
    ///
    /// 指定的模型名稱原樣回傳，不做 alias 展開、不做 Claude 模型對應（FR-180-04）。
    pub fn classifier_model(&self) -> Option<String> {
        // shell 環境變數優先（FR-180-03：shell ＞ settings env 區塊）。
        if let Ok(v) = std::env::var("CLAUDE_CODE_AUTO_MODE_MODEL") {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
            // 空字串 / 純空白：視為未設定，忽略原因由 classifier_model_ignored_reason 回報。
            return None;
        }
        None
    }

    /// REQ-180：回傳 `CLAUDE_CODE_AUTO_MODE_MODEL` 被忽略的原因（空字串時），否則 None。
    /// 供 debug log 與 `/status` 顯示忽略原因（對齊 CC 的 `ignoring CLAUDE_CODE_AUTO_MODE_MODEL`）。
    pub fn classifier_model_ignored_reason(&self) -> Option<String> {
        if let Ok(v) = std::env::var("CLAUDE_CODE_AUTO_MODE_MODEL") {
            if !v.is_empty() && v.trim().is_empty() {
                return Some(
                    "CLAUDE_CODE_AUTO_MODE_MODEL is empty (only whitespace); falling back to the session's primary model"
                        .to_string(),
                );
            }
        }
        None
    }
}
