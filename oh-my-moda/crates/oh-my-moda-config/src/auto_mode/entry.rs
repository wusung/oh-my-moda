use serde::{Deserialize, Serialize, Serializer};

/// 舊版 auto mode 規則結構（label／tool／pattern）。D-044 起只供相容讀入，不再寫出。
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct AutoModeRule {
    /// 規則標籤。
    pub label: String,
    /// 人類可讀的說明。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 適用的工具名稱（如 bash、read、write）。
    pub tool: String,
    /// 可選的參數 pattern（Tool(pattern) 語法）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
}

/// `autoMode.<category>[]` 的單一元素。
///
/// Claude Code 的規則是自然語言字串（`Text`，主格式）；舊版 struct（`Legacy`）相容讀入，
/// 序列化一律輸出字串（`as_text`），下游只用字串規則。
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum AutoModeEntry {
    Text(String),
    Legacy(AutoModeRule),
}

impl AutoModeEntry {
    /// 規則的自然語言字串；舊格式轉成 `"<label>: <description>（tool=<tool>, pattern=<pattern>）"`。
    pub fn as_text(&self) -> String {
        match self {
            AutoModeEntry::Text(s) => s.clone(),
            AutoModeEntry::Legacy(r) => {
                let mut s = r.label.clone();
                if let Some(d) = r.description.as_deref().filter(|d| !d.is_empty()) {
                    s.push_str(": ");
                    s.push_str(d);
                }
                s.push_str("（tool=");
                s.push_str(&r.tool);
                if let Some(p) = &r.pattern {
                    s.push_str(", pattern=");
                    s.push_str(p);
                }
                s.push('）');
                s
            }
        }
    }
}

impl Serialize for AutoModeEntry {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.as_text())
    }
}

impl From<&str> for AutoModeEntry {
    fn from(s: &str) -> Self {
        AutoModeEntry::Text(s.to_string())
    }
}

impl From<AutoModeRule> for AutoModeEntry {
    fn from(r: AutoModeRule) -> Self {
        AutoModeEntry::Legacy(r)
    }
}
