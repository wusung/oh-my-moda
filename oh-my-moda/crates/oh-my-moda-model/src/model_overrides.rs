//! 模型名稱與送往端點的模型 ID 的對應（REQ-177 FR-177-02、03；SA-177）。

use std::collections::BTreeMap;
use std::sync::Arc;

/// 沒有對應的名稱原樣送出。內容不變，複製模型 client 時共用。
#[derive(Debug, Clone, Default)]
pub struct ModelOverrides(Arc<BTreeMap<String, String>>);

impl ModelOverrides {
    /// `model` 送往端點時使用的 ID。
    pub fn wire<'a>(&'a self, model: &'a str) -> &'a str {
        self.0.get(model).map_or(model, String::as_str)
    }
}

impl From<BTreeMap<String, String>> for ModelOverrides {
    fn from(entries: BTreeMap<String, String>) -> Self {
        Self(Arc::new(entries))
    }
}
