//! D-146：較高層把 `model` 寫成字串時只換模型名稱，較低層物件的 `endpoint`、`api_key` 與來源保留。

use crate::settings::ModelSettings;
use serde_json::{json, Map, Value};

/// 最後一個提供 `model` 的層是不是字串；`None`＝沒有任何層提供。
/// 改寫後合併結果是物件，但別名（`opus` 等）只有字串寫法才展開，所以另外記住。
#[derive(Default)]
pub(super) struct BareModel(Option<bool>);

impl BareModel {
    /// 合併 `layer` 之前呼叫（已移除解析失敗的欄位）：`model` 是字串而低層是物件時，改寫成只有 `name` 的物件。
    pub(super) fn prepare(&mut self, merged: &Map<String, Value>, layer: &mut Map<String, Value>) {
        let Some(model) = layer.get_mut("model") else { return };
        self.0 = Some(model.is_string());
        if model.is_string() && merged.get("model").is_some_and(Value::is_object) {
            *model = json!({ "name": model.take() });
        }
    }

    pub(super) fn restore(&self, model: &mut ModelSettings) {
        if let Some(bare) = self.0 {
            model.from_bare_string = bare;
        }
    }
}

#[cfg(test)]
mod tests;
