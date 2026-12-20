//! D-064：Default 模型（未設 settings `model.name`）的唯一來源。
//!
//! 不再寫死任何預設名稱（舊值 `"moda"` 不存在於端點 `/v1/models`，會得到 HTTP 400）。
//! 未設定時回傳 `None`，由呼叫端列出可用模型並報錯（`-p` 非零結束；互動模式不送請求）。

/// `OMMD_MODEL`（含舊名與 `~/.claude/settings.json` `env` 後備，見 [`super::env_or_claude`]）
/// 解析後，再對裸字串別名（opus／sonnet／haiku）展開為對應的 `OMMD_DEFAULT_*_MODEL`
/// （語意同 `resolve_model_alias`：別名先展開、policy 再作用於展開後的值）。
/// 對應 env 未設時保留字面值。未設 `OMMD_MODEL` 或為空白時回傳 `None`。
pub fn resolve_model() -> Option<String> {
    super::env_or_claude("OMMD_MODEL")
        .filter(|v| !v.trim().is_empty())
        .map(|base| crate::model_policy::resolve_alias_str(&base))
}
