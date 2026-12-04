use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use dirs::home_dir;
use std::path::PathBuf as _;

/// 設定補全項目
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Completion {
    pub key: String,
    pub value: String,
    pub description: String,
}

/// 讀取設定檔並攤平巢狀結構
pub fn load_settings(path: &str) -> Option<HashMap<String, Value>> {
    let path = std::path::Path::new(path);
    let content = fs::read_to_string(path).ok()?;
    let value: Value = serde_json::from_str(&content).ok()?;
    let mut flattened = HashMap::new();
    flatten_json(&value, "", &mut flattened);
    Some(flattened)
}

/// 遞迴攤平 JSON
pub fn flatten_json(value: &Value, prefix: &str, output: &mut HashMap<String, Value>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                let new_prefix = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{}.{}", prefix, k)
                };
                flatten_json(v, &new_prefix, output);
            }
        }
        Value::Array(arr) => {
            for (i, v) in arr.iter().enumerate() {
                let new_prefix = format!("{}.{}", prefix, i);
                flatten_json(v, &new_prefix, output);
            }
        }
        _ => {
            output.insert(prefix.to_string(), value.clone());
        }
    }
}

/// 取得專案與使用者設定檔路徑
fn get_settings_paths() -> (Option<PathBuf>, Option<PathBuf>) {
    let project_path = std::env::current_dir()
        .ok()
        .map(|p| p.join(".claude/settings.json"))
        .and_then(|path| if path.exists() { Some(path) } else { None });

    let user_path = dirs::home_dir().map(|p| p.join(".claude/settings.json"));
    (project_path, user_path)
}

/// 產生補全清單
pub fn completions(input: &str) -> Vec<Completion> {
    let (project_path, user_path) = get_settings_paths();
    let mut completions = Vec::new();

    // 優先順序：專案設定 > 使用者設定
    let settings = project_path
        .and_then(|p| p.to_str().and_then(|s| load_settings(s)))
        .or_else(|| user_path.and_then(|p| p.to_str().and_then(|s| load_settings(s))))
        .unwrap_or_default();

    let parts: Vec<&str> = input.split_whitespace().collect();
    match parts.len() {
        0 => {
            // 列出所有 key
            for (key, _) in settings {
                completions.push(Completion {
                    key: key.clone(),
                    value: String::new(),
                    description: String::new(),
                });
            }
        }
        1 => {
            let prefix = parts[0];
            if settings.contains_key(prefix) {
                // 列出該 key 的所有可能值
                if let Some(value) = settings.get(prefix) {
                    if let Some(values) = value.as_array() {
                        for v in values {
                            if let Some(s) = v.as_str() {
                                completions.push(Completion {
                                    key: prefix.to_string(),
                                    value: s.to_string(),
                                    description: String::new(),
                                });
                            }
                        }
                    } else if let Some(s) = value.as_str() {
                        completions.push(Completion {
                            key: prefix.to_string(),
                            value: s.to_string(),
                            description: String::new(),
                        });
                    }
                }
            } else {
                // 列出所有以 prefix 開頭的 key
                for (key, _) in settings {
                    if key.starts_with(prefix) {
                        completions.push(Completion {
                            key: key.clone(),
                            value: String::new(),
                            description: String::new(),
                        });
                    }
                }
            }
        }
        _ => {
            let key = parts[0];
            let value_prefix = parts[1..].join(" ");
            if settings.contains_key(key) {
                if let Some(value) = settings.get(key) {
                    if let Some(values) = value.as_array() {
                        for v in values {
                            if let Some(s) = v.as_str() {
                                if s.starts_with(&value_prefix) {
                                    completions.push(Completion {
                                        key: key.to_string(),
                                        value: s.to_string(),
                                        description: String::new(),
                                    });
                                }
                            }
                        }
                    } else if let Some(s) = value.as_str() {
                        if s.starts_with(&value_prefix) {
                            completions.push(Completion {
                                key: key.to_string(),
                                value: s.to_string(),
                                description: String::new(),
                            });
                        }
                    }
                }
            }
        }
    }

    completions
}