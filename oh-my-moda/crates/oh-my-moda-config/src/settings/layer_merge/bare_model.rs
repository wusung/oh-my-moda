//! D-146：較高層的 `model` 是字串時只改模型名稱，保留較低層物件的 endpoint 與金鑰。

use serde_json::{json, Map, Value};

/// 本層的 `model` 是字串、低層是物件時，改寫成只含 `name` 的物件，深合併後就會保留低層的其他欄位。
/// 低層不是物件時不改寫。回傳本層的 `model` 是否為字串；本層沒有寫 `model` 時回傳 `None`。
pub(super) fn keep_lower_fields(merged: &Map<String, Value>, layer: &mut Map<String, Value>) -> Option<bool> {
    let Value::String(name) = layer.get("model")? else { return Some(false) };
    let name = name.clone();
    if merged.get("model").is_some_and(Value::is_object) {
        layer.insert("model".to_string(), json!({ "name": name }));
    }
    Some(true)
}

#[cfg(test)]
mod tests;
