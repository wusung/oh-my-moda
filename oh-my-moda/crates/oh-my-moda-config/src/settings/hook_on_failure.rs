//! hook handler 的 `onFailure` 欄位（SA-311；REQ-145 FR-145-01、FR-145-07，對標 Claude Code）。
//!
//! 非法值要在逐檔解析時、各層合併之前處理：只有這時才知道 hook 來自哪個檔，
//! 也才能只略過同一個檔的 `permissions`。matcher 群組層的同名欄位不看也不驗證。
use super::{hook_events, hook_policy, hook_shape, hook_types, http_hook};
use serde::Deserialize;
use serde_json::{Map, Value};

/// hook 失敗（無法啟動、逾時、exit code 非 0／2、輸出不合 schema）時的處理。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HookOnFailure {
    /// 不阻擋，動作照常進行（未設時的預設）。
    #[default]
    Continue,
    /// 阻擋觸發 hook 的動作，效果同 exit 2。
    Block,
}

/// 失敗時可能放行工具呼叫的事件：這類 hook 無法載入時，同檔 `permissions` 一併不套用。
const GUARD_EVENT: &str = "PreToolUse";

/// 從單一設定檔的頂層物件移除 `onFailure`、`type` 或 HTTP 欄位（SA-341）不合法的 hook，回傳解析失敗清單（`"欄位路徑：原因"`）。
///
/// 移除的 hook 屬於 PreToolUse 且該檔有 `permissions` 時，連同 `permissions` 移除並回報
/// `permissions：…`，由既有流程標記 fail-closed：同檔的 deny／ask 也讀不到，不可視為放行。
/// 對已清理過的物件呼叫不會再有失敗（`disableAllHooks` 由 `strip_failed` 移除）。
pub(super) fn drop_invalid(obj: &mut Map<String, Value>) -> Vec<String> {
    // D-177：只移除 hooks，`permissions` 照常採用；與下方欄位不合法的處理不同。
    let mut failures = Vec::from_iter(hook_policy::drop_unusable(obj, GUARD_EVENT));
    let mut guard = None;
    if let Some(Value::Object(events)) = obj.get_mut("hooks") {
        events.retain(|event, groups| {
            let mut found = Vec::new();
            let keep = clean_event(event, groups, &mut found);
            if event == GUARD_EVENT && let Some((path, _)) = found.first() {
                guard = Some(path.clone());
            }
            failures.extend(found.into_iter().map(|(path, reason)| format!("{path}：{reason}")));
            keep
        });
    }
    // 以下 guard 與 permissions 的處理維持原樣
    if let Some(path) = guard
        && obj.get("permissions").is_some_and(has_content)
    {
        obj.remove("permissions");
        failures.push(format!("permissions：{path} 不合法，同檔的 permissions 不套用"));
    }
    failures
}

/// 移除一個事件中有錯的群組與 hook，把（位置, 原因）加入 `found`。回傳是否保留這個事件。
fn clean_event(event: &str, groups: &mut Value, found: &mut Vec<(String, String)>) -> bool {
    let base = format!("hooks.{}", hook_events::display_name(event));
    if let Some(reason) = hook_shape::event_error(groups) {
        found.push((base, format!("{reason}，此事件的 hook 不載入")));
        return false;
    }
    let mut index = 0..;
    groups.as_array_mut().into_iter().for_each(|groups| groups.retain_mut(|group| {
        let g: usize = index.next().unwrap_or_default();
        if let Some(reason) = hook_shape::group_error(group) {
            found.push((format!("{base}.{g}"), format!("{reason}，此群組的 hook 不載入")));
            return false;
        }
        let Some(Value::Array(hooks)) = group.get_mut("hooks") else { return true };
        let mut index = 0..;
        hooks.retain(|hook| {
            let h: usize = index.next().unwrap_or_default();
            let mut errors = hook_errors(hook);
            if errors.is_empty() {
                errors.extend(hook_shape::hook_error(hook));
            }
            for (field, reason) in &errors {
                let dot = if field.is_empty() { "" } else { "." };
                found.push((format!("{base}.{g}.hooks.{h}{dot}{field}"), format!("{reason}，此 hook 不載入")));
            }
            errors.is_empty()
        });
        true
    }));
    true
}

/// 單一 hook 的 `type`、`onFailure` 與 HTTP 欄位錯誤，依此順序：`(欄位, 原因)`。空清單表示合法。
/// 原因只描述型別或欄位，不回顯設定值（NFR-153-06）；`drop_invalid` 與外掛檢查共用。
pub fn hook_errors(hook: &Value) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    if let Some(got) = hook_types::unknown_type(hook) {
        out.push(("type", format!("Unknown hook type（{got}）")));
    }
    if let Some(got) = hook.get("onFailure").and_then(invalid_kind) {
        out.push(("onFailure", format!("必須是 \"continue\"|\"block\"（得到 {got}）")));
    }
    out.extend(http_hook::invalid_fields(hook).into_iter().map(|(field, reason)| (field, reason.to_string())));
    out
}

fn has_content(permissions: &Value) -> bool {
    !permissions.is_null() && permissions.as_object().is_none_or(|m| !m.is_empty())
}

/// 合法值回 `None`；不合法時回型別描述，不回顯內容（NFR-153-06）。
fn invalid_kind(value: &Value) -> Option<&'static str> {
    match value {
        Value::String(s) if s == "continue" || s == "block" => None,
        other => Some(hook_types::describe(other)),
    }
}

#[cfg(test)]
mod tests;
