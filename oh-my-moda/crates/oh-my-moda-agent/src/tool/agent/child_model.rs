//! 子代理使用的模型（D-166；REQ-175 FR-175-11(a)、FR-175-16、FR-175-17、FR-175-18）。
//!
//! 優先序：Agent 工具的 `model` 參數 → 代理定義的 `model` → 子代理模型環境變數（CLAUDE_CODE_SUBAGENT_MODEL / OMMD_SUBAGENT_MODEL） → 啟動它的會話的模型。
//! 選出的模型不在允許範圍時改用會話的模型，照常啟動並印一行警告。
//!
//! 換供應商（FR-323-09）只能由使用者決定：repo 內代理檔的 `model` 不能換；`model` 參數由模型填寫，
//! 只有使用者把該別名指向其他供應商時才能換。

use oh_my_moda_config::model_policy::resolve_alias_str;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::settings_env;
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
    /// 這個模型屬於其他供應商，而來源不能換供應商；改用會話的模型。
    OtherProvider(String),
}

/// 代理定義的 `model`。
#[derive(Clone, Copy, Default)]
pub(super) struct Defined<'a> {
    pub model: Option<&'a str>,
    /// 由 repo 內的代理檔定義。
    pub from_repo: bool,
}

/// 子代理模型環境變數值：OMMD_* 優先於 CLAUDE_CODE_*（OQ-10 核准）。
fn subagent_model_env_value() -> Option<String> {
    settings_env::effective_var("OMMD_SUBAGENT_MODEL")
        .or_else(|| settings_env::effective_var("CLAUDE_CODE_SUBAGENT_MODEL"))
}

/// `session` 為會話模型的名稱；沒有名稱時視為與指定的模型不同。
/// `agent_type_name`：代理類型名稱，內建 explorer/plan 不受環境變數單獨影響（FR-175-17）。
/// `force`：_FORCE 啟用時略過 explorer/plan 例外，所有非 fork 子代理皆用環境變數（FR-175-18）。
fn choose(parameter: Option<&str>, defined: Defined, session: Option<&str>, settings: &Settings, agent_type_name: Option<&str>, force: bool) -> Choice {
    let model = defined.model.filter(|name| !name.is_empty() && *name != "inherit");
    if let Some(name) = parameter.or(model) {
        let resolved = resolve_alias_str(name);
        if session.is_some_and(|session| resolve_alias_str(session) == resolved) {
            return Choice::Session;
        }
        let user_chose = if parameter.is_some() { resolved != name } else { !defined.from_repo };
        if !user_chose && settings.changes_provider(&resolved, &resolve_alias_str(session.unwrap_or_default())) {
            return Choice::OtherProvider(name.to_string());
        }
        // 以原名稱檢查：允許與拒絕清單同時比對別名與解析後的名稱。
        if settings.model_allowed(name) { return Choice::Named(resolved) } else { return Choice::Refused(name.to_string()) }
    }

    // FR-175-17：定義已有 model（含 "inherit"）時，環境變數後援層不生效，採用定義／會話模型（AC-175-19）。
    if defined.model.filter(|name| !name.is_empty()).is_some() {
        return Choice::Session;
    }

    // FR-175-17：CLAUDE_CODE_SUBAGENT_MODEL / OMMD_SUBAGENT_MODEL 作為後援層
    // 僅在 Agent 工具未給 model 且定義沒有 model（含 inherit）時生效。
    // 內建 explorer、plan 不受此變數單獨影響（非 _FORCE 時）。
    if let Some(env_val) = subagent_model_env_value() {
        if !env_val.is_empty() && env_val != "inherit" {
            if force || !matches!(agent_type_name, Some("explorer") | Some("plan")) {
                return env_model_choice(&env_val, session, settings);
            }
        }
    }

    Choice::Session
}

/// 環境變數選出的模型：檢查允許／封鎖清單，來源為設定檔時不得換供應商（PM 2027-01-01）。
fn env_model_choice(env_val: &str, session: Option<&str>, settings: &Settings) -> Choice {
    let resolved = resolve_alias_str(env_val);
    if session.is_some_and(|s| resolve_alias_str(s) == resolved) {
        return Choice::Session;
    }
    // PM 裁決：值來自專案層或 local 層 settings 的 env 時，限制比照 repo 內的代理定義：不得換供應商。
    let from_settings = settings_env::source("OMMD_SUBAGENT_MODEL").is_some()
        || settings_env::source("CLAUDE_CODE_SUBAGENT_MODEL").is_some();
    if from_settings && session.is_some() {
        let current = resolve_alias_str(session.unwrap_or_default());
        if settings.changes_provider(&resolved, &current) {
            return Choice::OtherProvider(env_val.to_string());
        }
    }
    if settings.model_allowed(env_val) { Choice::Named(resolved) } else { Choice::Refused(env_val.to_string()) }
}

/// 名稱可能來自專案的代理檔，跳脫控制字元，警告固定為一行。
fn warning(refused: &str, reason: &str, session: Option<&str>) -> String {
    let session = session.map_or_else(|| "the session model".to_string(), |name| format!("the session model '{}'", name.escape_debug()));
    format!("Subagent model '{}' {reason}; using {session} instead", refused.escape_debug())
}

/// `session` 直接沿用同一個物件，保留備援模型等設定。
pub(super) fn child_model(parameter: Option<&str>, defined: Defined, session: Arc<dyn Model>, settings: &Settings, agent_type_name: Option<&str>, force: bool) -> Arc<dyn Model> {
    let name = session.model_name().filter(|name| !name.is_empty());
    let (refused, reason) = match choose(parameter, defined, name.as_deref(), settings, agent_type_name, force) {
        Choice::Session => return session,
        Choice::Named(model) => {
            return crate::model_access::model_for(settings, &model, |name| Arc::new(crate::model_access::anthropic(settings, name)));
        }
        Choice::Refused(refused) => (refused, "is not allowed by availableModels or deniedModels"),
        Choice::OtherProvider(refused) => (refused, "belongs to another provider"),
    };
    oh_my_moda_config::terminal_output::print(|| eprintln!("{}", warning(&refused, reason, name.as_deref())));
    session
}

#[cfg(test)]
mod tests;
