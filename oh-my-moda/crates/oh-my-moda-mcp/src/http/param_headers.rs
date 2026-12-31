//! 工具參數標頭 `Mcp-Param-<名稱>`（D-333；規格 `basic/transports/streamable-http` 的「Custom Headers from Tool Parameters」）。
//!
//! 伺服器在 `inputSchema` 以 `x-mcp-header` 標出要重複寫在標頭的參數。只用於新版 HTTP 連線。

use super::mirror;
use reqwest::header::{HeaderName, HeaderValue};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

const ANNOTATION: &str = "x-mcp-header";
/// JavaScript 能精確表示的最大整數（2^53 − 1）。
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    String,
    Integer,
    Boolean,
}

/// 一個要寫進標頭的參數。
#[derive(Debug, Clone, PartialEq)]
struct ParamHeader {
    name: HeaderName,
    /// 從 `arguments` 往下的屬性名稱。
    path: Vec<String>,
    kind: Kind,
}

impl ParamHeader {
    /// 沒有值、`null`、型別不符或整數超出安全範圍時回 `None`，不加標頭。
    fn value(&self, arguments: &Value) -> Option<HeaderValue> {
        let value = self.path.iter().try_fold(arguments, |value, key| value.get(key))?;
        match self.kind {
            Kind::String => value.as_str().map(mirror::encode),
            Kind::Boolean => value.as_bool().map(|b| mirror::encode(&b.to_string())),
            Kind::Integer => {
                let safe = value.as_i64().filter(|n| n.unsigned_abs() <= MAX_SAFE_INTEGER)?;
                Some(mirror::encode(&safe.to_string()))
            }
        }
    }
}

/// 各工具（或事件）要加的標頭，以名稱為鍵；內容來自最近一次 `tools/list`（或 `events/list`）。
#[derive(Default)]
pub(super) struct ToolHeaders(Mutex<HashMap<String, Vec<ParamHeader>>>);

impl ToolHeaders {
    /// 記下 `tools/list` 或 `events/list` 一頁的標註，並移除標註不合規格的項目；
    /// 回傳被移除項目的 (名稱, 原因)。其他頁的項目不受影響。
    pub(super) fn accept_page(&self, key: &str, page: &mut Value) -> Vec<(String, String)> {
        let mut rejected = Vec::new();
        let Some(items) = page.get_mut(key).and_then(Value::as_array_mut) else { return rejected };
        let mut known = self.0.lock().unwrap();
        items.retain(|item| {
            let Some(name) = item["name"].as_str() else { return true };
            known.remove(name);
            match annotations(&item["inputSchema"]) {
                Ok(headers) => {
                    if !headers.is_empty() {
                        known.insert(name.to_string(), headers);
                    }
                    true
                }
                Err(reason) => {
                    rejected.push((name.to_string(), reason));
                    false
                }
            }
        });
        rejected
    }

    /// 請求本文 `body` 要加的參數標頭；方法不是 `methods` 之一時沒有。
    pub(super) fn for_request(&self, methods: &[&str], body: &Value) -> Vec<(HeaderName, HeaderValue)> {
        if !body["method"].as_str().is_some_and(|method| methods.contains(&method)) {
            return Vec::new();
        }
        let params = &body["params"];
        let known = self.0.lock().unwrap();
        let Some(headers) = params["name"].as_str().and_then(|name| known.get(name)) else { return Vec::new() };
        headers.iter().filter_map(|h| Some((h.name.clone(), h.value(&params["arguments"])?))).collect()
    }
}

/// `inputSchema` 中的全部標註；任何一個不合規格就回原因。
fn annotations(schema: &Value) -> Result<Vec<ParamHeader>, String> {
    let mut found = Vec::new();
    if let Some(root) = schema.as_object() {
        visit(root, Some(&[]), &mut found)?;
    }
    let mut names = HashSet::new();
    match found.iter().find(|h: &&ParamHeader| !names.insert(&h.name)) {
        // `HeaderName` 一律小寫，所以比對不分大小寫。
        Some(h) => Err(format!("{ANNOTATION} is used twice for {}", h.name)),
        None => Ok(found),
    }
}

/// `path`：只經過 `properties` 到達的位置；其他位置為 `None`，那裡不能有標註。
fn visit(schema: &Map<String, Value>, path: Option<&[String]>, found: &mut Vec<ParamHeader>) -> Result<(), String> {
    if let Some(annotation) = schema.get(ANNOTATION) {
        found.push(param_header(annotation, schema.get("type"), path)?);
    }
    for (key, value) in schema {
        match (key.as_str(), value) {
            // 這些是資料，不是 schema。
            (ANNOTATION | "const" | "default" | "enum" | "examples", _) => {}
            ("properties", Value::Object(children)) => {
                for (name, child) in objects(children) {
                    let child_path = path.map(|p| [p, &[name.clone()]].concat());
                    visit(child, child_path.as_deref(), found)?;
                }
            }
            // 鍵是名稱，值才是 schema。
            ("$defs" | "definitions" | "dependentSchemas" | "patternProperties", Value::Object(children)) => {
                for (_, child) in objects(children) {
                    visit(child, None, found)?;
                }
            }
            (_, Value::Object(child)) => visit(child, None, found)?,
            (_, Value::Array(items)) => {
                for child in items.iter().filter_map(Value::as_object) {
                    visit(child, None, found)?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn objects(map: &Map<String, Value>) -> impl Iterator<Item = (&String, &Map<String, Value>)> {
    map.iter().filter_map(|(key, value)| Some((key, value.as_object()?)))
}

fn param_header(annotation: &Value, kind: Option<&Value>, path: Option<&[String]>) -> Result<ParamHeader, String> {
    let name = annotation.as_str().ok_or_else(|| format!("{ANNOTATION} is not a string"))?;
    if name.is_empty() || !name.bytes().all(is_tchar) {
        return Err(format!("{ANNOTATION} {name:?} is not a valid header name"));
    }
    let path = path
        .filter(|path| !path.is_empty())
        .ok_or_else(|| format!("{ANNOTATION} {name:?} is not on a property reached through 'properties' only"))?;
    let kind = primitive(kind)
        .ok_or_else(|| format!("{ANNOTATION} {name:?} is on a property that is not a string, integer or boolean"))?;
    let name = HeaderName::from_bytes(format!("mcp-param-{name}").as_bytes()).map_err(|e| e.to_string())?;
    Ok(ParamHeader { name, path: path.to_vec(), kind })
}

/// 可為 `null` 的寫法（`["string", "null"]`）也接受：值為 `null` 時本來就不加標頭。
fn primitive(kind: Option<&Value>) -> Option<Kind> {
    let kind = match kind? {
        Value::Array(kinds) => {
            let mut kinds = kinds.iter().filter(|kind| *kind != "null");
            let first = kinds.next()?;
            if kinds.next().is_some() {
                return None;
            }
            first
        }
        kind => kind,
    };
    match kind.as_str()? {
        "string" => Some(Kind::String),
        "integer" => Some(Kind::Integer),
        "boolean" => Some(Kind::Boolean),
        _ => None,
    }
}

/// RFC 9110 的 `tchar`。
fn is_tchar(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte)
}

#[cfg(test)]
mod tests;
