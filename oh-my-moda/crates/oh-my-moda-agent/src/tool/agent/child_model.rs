//! 子代理使用的模型（D-166；REQ-175 FR-175-11(a)、FR-175-16）。
//!
//! 優先序：Agent 工具的 `model` 參數 → 代理定義的 `model` → 啟動它的會話的模型。
//! 選出的模型不在允許範圍時改用會話的模型，照常啟動並印一行警告。

use oh_my_moda_config::model_policy::resolve_alias_str;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::Model;
use std::sync::Arc;

#[derive(Debug, PartialEq, Eq)]
enum Choice {
    /// 沿用會話的模型。
    Session,
    /// 使用這個模型（別名已解析）。
    Named(String),
    /// 這個模型不在允許範圍，改用會話的模型。
    Refused(String),
}

/// `session` 為會話模型的名稱；沒有名稱時視為與指定的模型不同。
fn choose(parameter: Option<&str>, defined: Option<&str>, session: Option<&str>, settings: &Settings) -> Choice {
    let defined = defined.filter(|name| !name.is_empty() && *name != "inherit");
    let Some(name) = parameter.or(defined) else { return Choice::Session };
    let resolved = resolve_alias_str(name);
    if session.is_some_and(|session| resolve_alias_str(session) == resolved) {
        return Choice::Session;
    }
    // 以原名稱檢查：允許與拒絕清單同時比對別名與解析後的名稱。
    if settings.model_allowed(name) { Choice::Named(resolved) } else { Choice::Refused(name.to_string()) }
}

/// 名稱可能來自專案的代理檔，跳脫控制字元，警告固定為一行。
fn warning(refused: &str, session: Option<&str>) -> String {
    let session = session.map_or_else(|| "the session model".to_string(), |name| format!("the session model '{}'", name.escape_debug()));
    format!("Subagent model '{}' is not allowed by availableModels or deniedModels; using {session} instead", refused.escape_debug())
}

/// `session` 直接沿用同一個物件，保留備援模型等設定。
pub(super) fn child_model(parameter: Option<&str>, defined: Option<&str>, session: Arc<dyn Model>, settings: &Settings) -> Arc<dyn Model> {
    let name = session.model_name().filter(|name| !name.is_empty());
    match choose(parameter, defined, name.as_deref(), settings) {
        Choice::Session => session,
        Choice::Named(model) => crate::model_access::model_for(settings, &model, |name| {
            Arc::new(crate::model_access::anthropic(settings, name))
        }),
        Choice::Refused(refused) => {
            eprintln!("{}", warning(&refused, name.as_deref()));
            session
        }
    }
}

#[cfg(test)]
mod tests;
