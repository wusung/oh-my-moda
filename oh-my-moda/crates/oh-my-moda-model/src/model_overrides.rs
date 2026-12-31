//! 模型名稱與送往端點的模型 ID 的對應（REQ-177 FR-177-02、03；SA-177）。

use std::collections::BTreeMap;
use std::sync::Arc;

/// 沒有對應的名稱原樣送出。內容不變，複製模型 client 時共用。
#[derive(Debug, Clone, Default)]
pub struct ModelOverrides {
    entries: Arc<BTreeMap<String, String>>,
    /// 請求改用其他 ID 時呼叫：（原名稱, 送出的 ID）。
    on_replace: Option<fn(&str, &str)>,
}

impl ModelOverrides {
    pub fn new(entries: BTreeMap<String, String>, on_replace: fn(&str, &str)) -> Self {
        Self { entries: Arc::new(entries), on_replace: Some(on_replace) }
    }

    /// 同 [`Self::wire`]，用於即將送出的請求；有對應時通知 `on_replace`。
    pub fn wire_for_request<'a>(&'a self, model: &'a str) -> &'a str {
        let wire = self.wire(model);
        if let Some(notify) = self.on_replace.filter(|_| wire != model) {
            notify(model, wire);
        }
        wire
    }

    /// `model` 送往端點時使用的 ID。
    pub fn wire<'a>(&'a self, model: &'a str) -> &'a str {
        self.entries.get(model).map_or(model, String::as_str)
    }
}
