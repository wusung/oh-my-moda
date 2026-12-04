use oh_my_omda_cli::mcp::config::Completion;
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_completions_empty() {
    let dir = tempdir().unwrap();
    let settings_path = dir.path().join(".claude/settings.json");
    fs::write(
        &settings_path,
        r#"{
            "model": "sonnet",
            "theme": "dark",
            "permissions": {
                "bash": "allow"
            }
        }"#,
    )
    .unwrap();

    let content = fs::read_to_string(&settings_path).unwrap();
    let value: Value = serde_json::from_str(&content).unwrap();
    let mut flattened = HashMap::new();
    if let Value::Object(map) = value {
        for (k, v) in map {
            match v {
                Value::Object(nested) => {
                    for (nk, nv) in nested {
                        flattened.insert(format!("{}.{}", k, nk), nv);
                    }
                }
                Value::Array(arr) => {
                    for (i, nv) in arr.iter().enumerate() {
                        flattened.insert(format!("{}.{}", k, i), nv.clone());
                    }
                }
                _ => {
                    flattened.insert(k.clone(), v.clone());
                }
            }
        }
    }

    let mut completions = Vec::new();
    for (key, _) in flattened {
        completions.push(Completion {
            key: key.clone(),
            value: String::new(),
            description: String::new(),
        });
    }
    assert!(completions.len() >= 3);
    assert!(completions.iter().any(|c| c.key == "model"));
    assert!(completions.iter().any(|c| c.key == "theme"));
    assert!(completions.iter().any(|c| c.key == "permissions.bash"));
}

#[test]
fn test_completions_key_prefix() {
    let dir = tempdir().unwrap();
    let settings_path = dir.path().join(".claude/settings.json");
    fs::write(
        &settings_path,
        r#"{
            "model": "sonnet",
            "theme": "dark"
        }"#,
    )
    .unwrap();

    let content = fs::read_to_string(&settings_path).unwrap();
    let value: Value = serde_json::from_str(&content).unwrap();
    let mut flattened = HashMap::new();
    if let Value::Object(map) = value {
        for (k, v) in map {
            match v {
                Value::Object(nested) => {
                    for (nk, nv) in nested {
                        flattened.insert(format!("{}.{}", k, nk), nv);
                    }
                }
                Value::Array(arr) => {
                    for (i, nv) in arr.iter().enumerate() {
                        flattened.insert(format!("{}.{}", k, i), nv.clone());
                    }
                }
                _ => {
                    flattened.insert(k.clone(), v.clone());
                }
            }
        }
    }

    let mut completions = Vec::new();
    for (key, _) in flattened {
        if key.starts_with("m") {
            completions.push(Completion {
                key: key.clone(),
                value: String::new(),
                description: String::new(),
            });
        }
    }
    assert_eq!(completions.len(), 1);
    assert_eq!(completions[0].key, "model");
}

#[test]
fn test_completions_key_values() {
    let dir = tempdir().unwrap();
    let settings_path = dir.path().join(".claude/settings.json");
    fs::write(
        &settings_path,
        r#"{
            "model": "sonnet",
            "theme": ["dark", "light"]
        }"#,
    )
    .unwrap();

    let content = fs::read_to_string(&settings_path).unwrap();
    let value: Value = serde_json::from_str(&content).unwrap();
    let mut flattened = HashMap::new();
    if let Value::Object(map) = value {
        for (k, v) in map {
            match v {
                Value::Object(nested) => {
                    for (nk, nv) in nested {
                        flattened.insert(format!("{}.{}", k, nk), nv);
                    }
                }
                Value::Array(arr) => {
                    for (i, nv) in arr.iter().enumerate() {
                        flattened.insert(format!("{}.{}", k, i), nv.clone());
                    }
                }
                _ => {
                    flattened.insert(k.clone(), v.clone());
                }
            }
        }
    }

    let mut completions = Vec::new();
    if let Some(value) = flattened.get("theme") {
        if let Some(values) = value.as_array() {
            for v in values {
                if let Some(s) = v.as_str() {
                    completions.push(Completion {
                        key: "theme".to_string(),
                        value: s.to_string(),
                        description: String::new(),
                    });
                }
            }
        } else if let Some(s) = value.as_str() {
            completions.push(Completion {
                key: "theme".to_string(),
                value: s.to_string(),
                description: String::new(),
            });
        }
    }
    assert_eq!(completions.len(), 2);
    assert!(completions.iter().any(|c| c.value == "dark"));
    assert!(completions.iter().any(|c| c.value == "light"));
}

#[test]
fn test_completions_value_prefix() {
    let dir = tempdir().unwrap();
    let settings_path = dir.path().join(".claude/settings.json");
    fs::write(
        &settings_path,
        r#"{
            "theme": ["dark", "light"]
        }"#,
    )
    .unwrap();

    let content = fs::read_to_string(&settings_path).unwrap();
    let value: Value = serde_json::from_str(&content).unwrap();
    let mut flattened = HashMap::new();
    if let Value::Object(map) = value {
        for (k, v) in map {
            match v {
                Value::Object(nested) => {
                    for (nk, nv) in nested {
                        flattened.insert(format!("{}.{}", k, nk), nv);
                    }
                }
                Value::Array(arr) => {
                    for (i, nv) in arr.iter().enumerate() {
                        flattened.insert(format!("{}.{}", k, i), nv.clone());
                    }
                }
                _ => {
                    flattened.insert(k.clone(), v.clone());
                }
            }
        }
    }

    let mut completions = Vec::new();
    if let Some(value) = flattened.get("theme") {
        if let Some(values) = value.as_array() {
            for v in values {
                if let Some(s) = v.as_str() {
                    if s.starts_with("l") {
                        completions.push(Completion {
                            key: "theme".to_string(),
                            value: s.to_string(),
                            description: String::new(),
                        });
                    }
                }
            }
        } else if let Some(s) = value.as_str() {
            if s.starts_with("l") {
                completions.push(Completion {
                    key: "theme".to_string(),
                    value: s.to_string(),
                    description: String::new(),
                });
            }
        }
    }
    assert_eq!(completions.len(), 1);
    assert_eq!(completions[0].value, "light");
}