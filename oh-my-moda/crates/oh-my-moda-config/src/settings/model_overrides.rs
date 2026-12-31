//! `modelOverrides`：模型名稱 → 送往端點的模型 ID（REQ-177；SA-177）。
//!
//! 只影響請求送出的 ID；顯示、模型政策與 fallback 鏈仍用原本的名稱。
//! file 各層逐鍵合併；managed 有設定時整組以 managed 為準（FR-177-11）。

use super::Settings;
use serde_json::{Map, Value};

const KEY: &str = "modelOverrides";
/// 條目上限（NFR-177-02）。
const MAX_ENTRIES: usize = 256;

impl Settings {
    /// `model` 送往 moda 端點時使用的 ID；沒有對應時為原名稱。
    /// `model` 須已展開別名並去掉 `moda/` 前綴；自訂供應商的模型不適用。
    pub fn wire_model<'a>(&'a self, model: &'a str) -> &'a str {
        self.model_overrides.get(model).map_or(model, String::as_str)
    }
}

/// 移除 `modelOverrides` 中無效的部分，回傳每一項的原因（只含名稱，不含值）。
/// 原因開頭的 `modelOverrides[名稱]` 不是欄位路徑，合併時不會連帶移除其他條目。
pub(super) fn drop_invalid(obj: &mut Map<String, Value>) -> Vec<String> {
    let mut problems = Vec::new();
    match obj.get_mut(KEY) {
        None => return problems,
        Some(Value::Object(entries)) => {
            entries.retain(|name, id| {
                let valid = !name.is_empty() && id.as_str().is_some_and(|id| !id.is_empty());
                if !valid {
                    problems.push(format!("{KEY}[{name}]：名稱與模型 ID 都必須是非空字串，已略過"));
                }
                valid
            });
            let extra: Vec<String> = entries.keys().skip(MAX_ENTRIES).cloned().collect();
            for name in &extra {
                entries.remove(name);
            }
            if !extra.is_empty() {
                problems.push(format!("{KEY}[]：超過 {MAX_ENTRIES} 個條目，已略過 {} 個", extra.len()));
            }
            return problems;
        }
        Some(_) => problems.push(format!("{KEY}：必須是 JSON 物件")),
    }
    obj.remove(KEY);
    problems
}

#[cfg(test)]
mod tests;
