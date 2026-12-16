use serde::{Deserialize, Serialize};

/// 單條 auto mode 規則（對應 settings `autoMode.<category>[]` 中的項目）。
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct AutoModeRule {
    /// 規則標籤，用於識別與過濾（--label 前綴比對）。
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

/// Auto mode 設定區段（對應 settings 檔的 `autoMode` 鍵）。
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct AutoModeSettings {
    #[serde(default)]
    pub environment: Option<Vec<AutoModeRule>>,
    #[serde(default)]
    pub allow: Option<Vec<AutoModeRule>>,
    #[serde(default)]
    pub soft_deny: Option<Vec<AutoModeRule>>,
    #[serde(default)]
    pub hard_deny: Option<Vec<AutoModeRule>>,
}

/// 內建預設的 auto mode 規則（供 `auto-mode defaults` 與 `auto-mode config` 缺省填充）。
pub fn default_auto_mode_settings() -> AutoModeSettings {
    AutoModeSettings {
        environment: Some(vec![
            AutoModeRule {
                label: "env:workdir".to_string(),
                description: Some("限制操作於目前工作目錄內".to_string()),
                tool: "bash".to_string(),
                pattern: Some("pwd".to_string()),
            },
        ]),
        allow: Some(vec![
            AutoModeRule {
                label: "bash:read-only".to_string(),
                description: Some("允許唯讀 bash 命令".to_string()),
                tool: "bash".to_string(),
                pattern: Some("ls *".to_string()),
            },
            AutoModeRule {
                label: "fs:read".to_string(),
                description: Some("允許檔案讀取".to_string()),
                tool: "fs".to_string(),
                pattern: None,
            },
        ]),
        soft_deny: Some(vec![
            AutoModeRule {
                label: "bash:destructive".to_string(),
                description: Some("需確認的破壞性 bash 命令".to_string()),
                tool: "bash".to_string(),
                pattern: Some("rm *".to_string()),
            },
        ]),
        hard_deny: Some(vec![
            AutoModeRule {
                label: "bash:rm-rf".to_string(),
                description: Some("禁止遞迴刪除".to_string()),
                tool: "bash".to_string(),
                pattern: Some("rm -rf *".to_string()),
            },
        ]),
    }
}
