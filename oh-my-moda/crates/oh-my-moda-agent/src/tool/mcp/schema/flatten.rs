//! `inputSchema` 的攤平（flatten）與不合規偵測（REQ-287 FR-287-12～13，SA-417）。
//!
//! 伺服器給的 `inputSchema` 若根層是 `allOf`/`anyOf`/`oneOf`，或根不是 `type: object`，
//! Anthropic API 會以 400 拒絕整個模型請求。此模組把合規的組合字攤平成平面的
//! `properties`/`required`；不合規的則回傳 `Err`，讓呼叫者將該工具從註冊清單移除，
//! 而不拖垮同伺服器的其他工具。

use serde_json::{json, Value};

/// 根層 `allOf` 攤平後加在 `description` 前的前置句（CC 對齊）。
pub(super) const ALL_OF_PREFIX: &str =
    "Input constraint: all listed parameters apply together (flattened from a JSON Schema allOf).";
/// 根層 `anyOf` 攤平後的前置句。
pub(super) const ANY_OF_PREFIX: &str =
    "Input constraint: Provide parameters for at least one of: (a) or (b).";
/// 根層 `oneOf` 攤平後的前置句。
pub(super) const ONE_OF_PREFIX: &str =
    "Input constraint: Provide exactly one of: (a) or (b).";
/// 任何分支非物件時（`anyOf`/`oneOf`）的前置句（CC 對齊）。
pub(super) const NON_OBJECT_BRANCH_PREFIX: &str =
    "at least one of the documented parameter groups (flattened from a JSON Schema anyOf).";

/// JSON Schema 2020-12 的 `$schema` 識別碼。
const DRAFT_2020_12: &str = "https://json-schema.org/draft/2020-12/schema";

/// 頂層屬性名允許的長度與字元（REQ-287 與 Claude Code 對齊）。
const PROP_NAME_MIN_LEN: usize = 1;
const PROP_NAME_MAX_LEN: usize = 64;

/// $ref 遞解深度上限，防止循環引用。
const MAX_REF_DEPTH: usize = 8;

/// 第三方資料（伺服器給的工具名稱、排除原因）進入模型內容或終端機前的中和：
/// 去掉控制字元、跳脫 `<`、限長。（加引號由呼叫站在格式字串中補上，見 D4、FR-287-14。）
pub(super) fn sanitize_third_party(text: &str) -> String {
    let text = crate::terminal_text::strip_terminal_controls(text);
    let text: String = text.chars().filter(|c| !c.is_control()).collect();
    let text = text.replace('<', "\\<");
    if text.chars().count() > 200 {
        let truncated: String = text.chars().take(200).collect();
        return format!("{truncated}…");
    }
    text
}

/// 把一個工具的整個 definition（含 `inputSchema`）調成能安全送給模型端點的形狀。
/// 失敗時回傳原因，呼叫者應將該工具從註冊清單中移除。
pub(super) fn adapt(definition: &mut Value) -> Result<(), String> {
    let schema = definition
        .get_mut("inputSchema")
        .cloned()
        .unwrap_or_else(|| json!({"type": "object", "properties": {}}));
    let mut owned = schema;
    adapt_root(&mut owned)?;
    definition["inputSchema"] = owned;
    Ok(())
}

fn adapt_root(schema: &mut Value) -> Result<(), String> {
    let Value::Object(ref mut obj) = schema else {
        return Err("根不是 JSON 物件".to_string());
    };

    let declared = obj.get("$schema").and_then(Value::as_str);
    let needs_meta = declared.is_none() || declared == Some(DRAFT_2020_12);
    if needs_meta {
        jsonschema::draft202012::meta::validate(schema)
            .map_err(|e| format!("不符 JSON Schema 2020-12 meta-schema: {e}"))?;
        if obj.get("type").and_then(Value::as_str).is_some_and(|t| t != "object") {
            return Err("根 type 必須是 object".to_string());
        }
    }

    let flattened = flatten(obj)?;
    if flattened.is_some() {
        validate_property_names(obj)?;
        obj.insert("additionalProperties".to_string(), json!(true));
        if let Some(prefix) = flattened {
            prepend_description(obj, &prefix);
        }
        jsonschema::draft202012::meta::validate(schema)
            .map_err(|e| format!("攤平後仍不符 JSON Schema 2020-12 meta-schema: {e}"))?;
    } else {
        validate_property_names(obj)?;
    }
    Ok(())
}

/// 若根層有 `allOf`/`anyOf`/`oneOf`，將各分支的 `properties` 與 `required`
/// 合併到根層並移除組合字；回傳要加在 `description` 前的前置句。
fn flatten(obj: &mut serde_json::Map<String, Value>) -> Result<Option<String>, String> {
    let keyword = ["allOf", "anyOf", "oneOf"]
        .into_iter()
        .find(|k| obj.contains_key(*k));
    let Some(keyword) = keyword else {
        return Ok(None);
    };
    let raw = obj.remove(keyword).unwrap();
    let Value::Array(branches) = raw else {
        return Err(format!("{keyword} 必須是陣列"));
    };
    if branches.is_empty() {
        return Ok(None);
    }
    let root_required: Vec<String> = obj
        .get("required")
        .and_then(Value::as_array)
        .map_or(Vec::new(), |arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        });
    let (prefix, properties, required) = merge_branches(&branches, obj, &root_required, keyword)?;
    obj.insert("properties".to_string(), Value::Object(properties));
    obj.insert(
        "required".to_string(),
        Value::Array(required.into_iter().map(Value::from).collect()),
    );
    Ok(Some(prefix))
}

/// 合併所有分支的 `properties` 與 `required`，回傳 (前置句, 屬性, 必填)。
fn merge_branches(
    branches: &[Value],
    root: &serde_json::Map<String, Value>,
    root_required: &[String],
    keyword: &str,
) -> Result<(String, serde_json::Map<String, Value>, Vec<String>), String> {
    let mut properties: serde_json::Map<String, Value> = serde_json::Map::new();
    if let Some(existing) = root.get("properties").and_then(Value::as_object) {
        for (name, value) in existing {
            properties.insert(name.clone(), value.clone());
        }
    }
    let mut branch_required: Vec<Vec<String>> = Vec::new();
    let mut had_non_object = false;

    for branch in branches {
        let branch = resolve_ref(branch, root, MAX_REF_DEPTH)?;
        let Value::Object(branch) = branch else {
            had_non_object = true;
            continue;
        };
        if let Some(props) = branch.get("properties").and_then(Value::as_object) {
            for (name, value) in props {
                match properties.get(name) {
                    None => {
                        properties.insert(name.clone(), value.clone());
                    }
                    Some(old) if old == value => {}
                    Some(_) => {
                        properties.insert(
                            name.clone(),
                            json!({"anyOf": [old.clone(), value.clone()]}),
                        );
                    }
                }
            }
        }
        if let Some(req) = branch.get("required").and_then(Value::as_array) {
            branch_required.push(
                req.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect(),
            );
        }
    }

    let prefix = match keyword {
        "allOf" => ALL_OF_PREFIX.to_string(),
        "anyOf" => {
            if had_non_object {
                NON_OBJECT_BRANCH_PREFIX.to_string()
            } else {
                ANY_OF_PREFIX.to_string()
            }
        }
        "oneOf" => ONE_OF_PREFIX.to_string(),
        _ => unreachable!(),
    };

    let required: Vec<String> = match keyword {
        "allOf" => {
            let mut out = root_required.clone();
            for req in &branch_required {
                for name in req {
                    if !out.contains(name) {
                        out.push(name.clone());
                    }
                }
            }
            out
        }
        "anyOf" | "oneOf" => {
            let mut intersect: Option<Vec<String>> = None;
            for req in &branch_required {
                intersect = Some(match intersect {
                    None => req.clone(),
                    Some(prev) => prev
                        .into_iter()
                        .filter(|name| req.contains(name))
                        .collect(),
                });
            }
            let mut out = root_required.clone();
            if let Some(intersect) = intersect {
                for name in intersect {
                    if !out.contains(&name) {
                        out.push(name);
                    }
                }
            }
            out
        }
        _ => unreachable!(),
    };
    Ok((prefix, properties, required))
}

/// 把本地 `$ref`（`#/...` 指向本文件內）遞解成內嵌內容，保留 `$defs`。
fn resolve_ref(branch: &Value, root: &serde_json::Map<String, Value>, depth: usize) -> Result<Value, String> {
    let is_only_ref = branch.as_object().is_some_and(|m| m.len() == 1);
    let Some(ptr) = is_only_ref.then(|| branch.get("$ref")).flatten().and_then(Value::as_str) else {
        return Ok(branch.clone());
    };
    if depth == 0 {
        return Err(format!("$ref 遞解超過最大深度（可能循環）：{ptr}"));
    }
    let rest = ptr.strip_prefix('#').unwrap_or(ptr);
    let resolved =
        resolve_pointer_root(root, rest).ok_or_else(|| format!("無法解析的 $ref：{ptr}"))?;
    resolve_ref(&resolved, root, depth - 1)
}

/// 依 JSON Pointer（簡易版，支援 `~0`/`~1`）從根文件取值。
fn resolve_pointer_root(root: &serde_json::Map<String, Value>, pointer: &str) -> Option<Value> {
    let mut cur: Option<&Value> = None;
    for (i, raw) in pointer.split('/').enumerate() {
        if i == 0 {
            continue;
        }
        let key = raw.replace("~1", "/").replace("~0", "~");
        cur = match cur {
            None => root.get(&key),
            Some(Value::Object(m)) => m.get(&key),
            Some(Value::Array(a)) => key.parse::<usize>().ok().and_then(|i| a.get(i)),
            Some(_) => return None,
        };
    }
    cur.cloned()
}

/// 檢查根層每個屬性名是否符合 `^[a-zA-Z0-9_.-]{1,64}$`。
fn validate_property_names(obj: &serde_json::Map<String, Value>) -> Result<(), String> {
    for name in obj.keys() {
        if name.len() < PROP_NAME_MIN_LEN || name.len() > PROP_NAME_MAX_LEN {
            return Err(format!("屬性名長度不合規：{name}"));
        }
        if !name
            .bytes()
            .all(|b| matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.'))
        {
            return Err(format!("屬性名字元不合規：{name}"));
        }
    }
    Ok(())
}

/// 把 `prefix` 前置到根層 `description`（有既有說明時中間加空行）。
fn prepend_description(obj: &mut serde_json::Map<String, Value>, prefix: &str) {
    let desc = obj
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("");
    let combined = if desc.is_empty() {
        prefix.to_string()
    } else {
        format!("{prefix}\n\n{desc}")
    };
    obj.insert("description".to_string(), json!(combined));
}

#[cfg(test)]
mod tests;
