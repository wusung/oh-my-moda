//! HTTP hook 的設定（SA-341；REQ-305）：handler 欄位 `url`、`headers`、`allowedEnvVars`，
//! 以及頂層的 `allowedHttpHookUrls`、`httpHookAllowedEnvVars`。
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fmt;
use super::redacted;

const URLS_KEY: &str = "allowedHttpHookUrls";
const ENV_VARS_KEY: &str = "httpHookAllowedEnvVars";

/// `type: "http"` 專用的欄位；其他類型有同名欄位時不影響載入。
#[derive(Clone, Default, PartialEq)]
pub struct HttpHookFields {
    pub url: String,
    /// 值可含 `$VAR`、`${VAR}`，送出時才展開。
    pub headers: BTreeMap<String, String>,
    /// 可在 `headers` 展開的環境變數。
    pub allowed_env_vars: Vec<String>,
}

/// 型別不符的值在這裡視為未設：http handler 已先由 [`invalid_fields`] 檢查並移除。
impl<'de> Deserialize<'de> for HttpHookFields {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let fields = Map::deserialize(deserializer)?;
        let get = |key: &str| fields.get(key).cloned().unwrap_or_default();
        Ok(Self {
            url: serde_json::from_value(get("url")).unwrap_or_default(),
            headers: serde_json::from_value(get("headers")).unwrap_or_default(),
            allowed_env_vars: serde_json::from_value(get("allowedEnvVars")).unwrap_or_default(),
        })
    }
}

impl fmt::Debug for HttpHookFields {
    // 標頭值與網址中的密碼是機密：Debug 只列標頭名稱，網址遮蔽帳號、
    // 密碼、查詢字串與片段，allowed_env_vars 是變數名稱，可以印出。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpHookFields")
            .field("url", &redacted::url(&self.url))
            .field("headers", &self.headers.keys().collect::<Vec<&String>>())
            .field("allowed_env_vars", &self.allowed_env_vars)
            .finish()
    }
}

/// http handler 不合法的欄位與原因；不回顯內容（NFR-153-06）。其他類型回傳空清單。
pub(super) fn invalid_fields(hook: &Value) -> Vec<(&'static str, &'static str)> {
    let mut out = Vec::new();
    if hook.get("type").and_then(Value::as_str) != Some("http") {
        return out;
    }
    if !hook.get("url").and_then(Value::as_str).is_some_and(|s| url::Url::parse(s).is_ok()) {
        out.push(("url", "Invalid http hook（url: Invalid URL）"));
    }
    if hook.get("headers").is_some_and(|v| !v.as_object().is_some_and(|m| m.values().all(Value::is_string))) {
        out.push(("headers", "Invalid http hook（headers 必須是值為字串的物件）"));
    }
    if hook.get("allowedEnvVars").is_some_and(|v| !is_string_array(v)) {
        out.push(("allowedEnvVars", "Invalid http hook（allowedEnvVars 必須是字串陣列）"));
    }
    out
}

fn is_string_array(value: &Value) -> bool {
    value.as_array().is_some_and(|list| list.iter().all(Value::is_string))
}

/// 合併前移除單一設定層中值為 `null` 的白名單（D-203）：等同該層沒有設定。
/// 留著會蓋掉低層的清單，專案設定的一行 `null` 就能取消使用者自己設的限制。
pub(super) fn drop_null_limits(obj: &mut Map<String, Value>) {
    for key in [URLS_KEY, ENV_VARS_KEY] {
        if obj.get(key).is_some_and(Value::is_null) {
            obj.remove(key);
        }
    }
}

/// 頂層的兩個白名單；`None`＝未設定，不限制。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HttpHookLimits {
    /// `allowedHttpHookUrls`
    pub urls: Option<Vec<String>>,
    /// `httpHookAllowedEnvVars`
    pub env_vars: Option<Vec<String>>,
}

impl HttpHookLimits {
    /// 型別不符時只保留陣列中的字串（沒有就是空清單，全部擋下），不得變成沒有限制。
    /// 警告刻意不用 `"鍵：原因"` 格式：那會使合併流程移除這個鍵，限制就消失了。
    pub(super) fn parse(obj: &Map<String, Value>, failures: &mut Vec<String>) -> Self {
        let mut read = |key: &str| {
            let value = obj.get(key).filter(|v| !v.is_null())?;
            if !is_string_array(value) {
                failures.push(format!("{key} 必須是字串陣列；不合法的部分視為不允許"));
            }
            let list = value.as_array().into_iter().flatten();
            Some(list.filter_map(Value::as_str).map(str::to_string).collect())
        };
        Self { urls: read(URLS_KEY), env_vars: read(ENV_VARS_KEY) }
    }

    /// 與 managed 層的陣列合併；任一層有設定就算有限制。
    pub(super) fn overlay(&mut self, managed: &Self) {
        let merge = |base: &mut Option<Vec<String>>, over: &Option<Vec<String>>| {
            for item in over.iter().flatten() {
                let list = base.get_or_insert_default();
                if !list.contains(item) {
                    list.push(item.clone());
                }
            }
            if over.is_some() {
                base.get_or_insert_default();
            }
        };
        merge(&mut self.urls, &managed.urls);
        merge(&mut self.env_vars, &managed.env_vars);
    }
}

#[cfg(test)]
mod tests;
