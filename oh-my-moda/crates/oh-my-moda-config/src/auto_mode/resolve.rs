//! D-192（REQ-067 FR-067-09～11）：`autoMode` 各來源的串接與 `$defaults` 展開。
//! `auto-mode config`、`auto-mode critique` 與分類器共用，讀取處不自行合併。
use super::{default_auto_mode_settings, AutoModeEntry, AutoModeSettings, CATEGORIES};

/// 代表該類別全部內建規則的元素；須完全相同（區分大小寫、不去空白）。
const DEFAULTS_MARKER: &str = "$defaults";

/// 一個類別的自訂規則，供 `critique` 使用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomRules {
    pub category: &'static str,
    /// 自訂規則，不含 `$defaults`。
    pub custom: Vec<String>,
    pub builtin: Vec<String>,
    /// true：自訂規則加入內建規則；false：取代。
    pub keeps_builtin: bool,
}

fn is_marker(entry: &AutoModeEntry) -> bool {
    matches!(entry, AutoModeEntry::Text(s) if s == DEFAULTS_MARKER)
}

fn expand(rules: &[AutoModeEntry], builtin: &[AutoModeEntry]) -> Vec<AutoModeEntry> {
    if rules.is_empty() {
        return builtin.to_vec();
    }
    let mut out = Vec::new();
    let mut expanded = false;
    for rule in rules {
        if !is_marker(rule) {
            out.push(rule.clone());
        } else if !expanded {
            out.extend_from_slice(builtin);
            expanded = true;
        }
    }
    out
}

impl AutoModeSettings {
    /// 把較高優先層的規則接在後面；不去重，也不取代。
    pub(crate) fn append(&mut self, higher: &Self) {
        for key in CATEGORIES {
            let more = higher.category(key);
            if !more.is_empty() {
                let slot = self.category_mut(key).expect("CATEGORIES 皆有對應欄位");
                slot.get_or_insert_with(Vec::new).extend_from_slice(more);
            }
        }
    }

    /// 生效規則：展開 `$defaults`；沒有規則的類別用內建規則。
    pub fn effective(&self) -> Self {
        let builtin = default_auto_mode_settings();
        let mut out = Self::default();
        for key in CATEGORIES {
            let rules = expand(self.category(key), builtin.category(key));
            *out.category_mut(key).expect("CATEGORIES 皆有對應欄位") = Some(rules);
        }
        out
    }

    /// 有自訂規則的類別；只有 `[]` 或 `$defaults` 的類別不列。
    pub fn custom_rules(&self) -> Vec<CustomRules> {
        let builtin = default_auto_mode_settings();
        let texts = |rules: &[AutoModeEntry]| -> Vec<String> {
            rules.iter().filter(|r| !is_marker(r)).map(AutoModeEntry::as_text).collect()
        };
        CATEGORIES
            .into_iter()
            .map(|category| CustomRules {
                category,
                custom: texts(self.category(category)),
                builtin: texts(builtin.category(category)),
                keeps_builtin: self.category(category).iter().any(is_marker),
            })
            .filter(|rules| !rules.custom.is_empty())
            .collect()
    }
}
