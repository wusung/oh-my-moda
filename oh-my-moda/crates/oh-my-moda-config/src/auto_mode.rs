use serde::{Deserialize, Serialize};
use serde_json::Value;

mod entry;
pub use entry::{AutoModeEntry, AutoModeRule};

mod resolve;
pub use resolve::CustomRules;

/// Auto mode 設定區段（對應 settings 檔的 `autoMode` 鍵）。
///
/// 各分類為 Claude Code 格式的自然語言字串陣列；舊版 struct 元素相容讀入（D-044）。
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct AutoModeSettings {
    #[serde(default)]
    pub environment: Option<Vec<AutoModeEntry>>,
    #[serde(default)]
    pub allow: Option<Vec<AutoModeEntry>>,
    #[serde(default)]
    pub soft_deny: Option<Vec<AutoModeEntry>>,
    #[serde(default)]
    pub hard_deny: Option<Vec<AutoModeEntry>>,
}

/// 四個分類的鍵名（settings JSON 與 `AutoModeSettings` 欄位同名）。
pub const CATEGORIES: [&str; 4] = ["environment", "allow", "soft_deny", "hard_deny"];

impl AutoModeSettings {
    /// 依鍵名取分類的規則；沒設定時為空。
    pub fn category(&self, key: &str) -> &[AutoModeEntry] {
        let slot = match key {
            "environment" => &self.environment,
            "allow" => &self.allow,
            "soft_deny" => &self.soft_deny,
            "hard_deny" => &self.hard_deny,
            _ => return &[],
        };
        slot.as_deref().unwrap_or_default()
    }

    /// 依鍵名取分類的可變參照。
    fn category_mut(&mut self, key: &str) -> Option<&mut Option<Vec<AutoModeEntry>>> {
        match key {
            "environment" => Some(&mut self.environment),
            "allow" => Some(&mut self.allow),
            "soft_deny" => Some(&mut self.soft_deny),
            "hard_deny" => Some(&mut self.hard_deny),
            _ => None,
        }
    }

    /// 對每個分類套用 `f`（保留 `None` 分類）。
    pub fn map_categories(&self, f: impl Fn(&[AutoModeEntry]) -> Vec<AutoModeEntry>) -> Self {
        AutoModeSettings {
            environment: self.environment.as_deref().map(&f),
            allow: self.allow.as_deref().map(&f),
            soft_deny: self.soft_deny.as_deref().map(&f),
            hard_deny: self.hard_deny.as_deref().map(&f),
        }
    }
}

/// 寬鬆解析 settings 的 `autoMode` 值：壞元素只略過該元素並記一筆失敗（指出分類與索引），
/// 其餘規則照常生效，不因單一壞元素丟掉整段（D-044）。失敗訊息不含設定內容。
pub fn parse_section(value: Option<&Value>, failures: &mut Vec<String>) -> AutoModeSettings {
    let mut out = AutoModeSettings::default();
    let obj = match value {
        None | Some(Value::Null) => return out,
        Some(Value::Object(m)) => m,
        Some(_) => {
            failures.push("autoMode：必須是 JSON 物件，已略過".to_string());
            return out;
        }
    };
    for key in CATEGORIES {
        let slot = out.category_mut(key).expect("CATEGORIES 皆有對應欄位");
        match obj.get(key) {
            None | Some(Value::Null) => {}
            Some(Value::Array(items)) => {
                let mut kept = Vec::with_capacity(items.len());
                for (i, item) in items.iter().enumerate() {
                    match serde_json::from_value::<AutoModeEntry>(item.clone()) {
                        Ok(e) => kept.push(e),
                        Err(_) => failures.push(format!(
                            "autoMode.{key}[{i}]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素"
                        )),
                    }
                }
                *slot = Some(kept);
            }
            Some(_) => failures.push(format!("autoMode.{key}：必須是字串陣列，已略過此分類")),
        }
    }
    out
}

/// 內建預設的 auto mode 規則（供 `auto-mode defaults` 與 `auto-mode config` 缺省填充）。
pub fn default_auto_mode_settings() -> AutoModeSettings {
    let rules = |v: &[&str]| Some(v.iter().map(|s| AutoModeEntry::from(*s)).collect());
    AutoModeSettings {
        environment: rules(&["目前工作目錄（含子目錄）是受信任的工作區；範圍外的路徑不受信任"]),
        allow: rules(&[
            "唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）",
            "讀取工作目錄內的檔案",
        ]),
        soft_deny: rules(&["會刪除或覆寫檔案的破壞性 shell 命令（例如 rm）需先確認"]),
        hard_deny: rules(&["禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史"]),
    }
}

#[cfg(test)]
mod tests;
