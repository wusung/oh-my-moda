//! managed 與 user/project 層的合併與規則驗證。

use std::path::PathBuf;
use super::fallback::{effective_chain, expand_fallback_defaults};
use super::policy_layers::{
    filter_reserved_denied, layer_ref, managed_enforce, resolve_available, resolve_enforce,
    resolve_managed_only_string_array, resolve_match_mode,
};
use super::{layer_merge, FallbackParse, Settings};
use crate::model_policy::ModelPolicy;
use crate::path_rules::is_read_rule;
use crate::permission_rules::{partition_rules, PermissionRuleIssue, RuleList};

/// 合併 managed 與 user/project 層並驗證規則（純函式，供測試）。
/// managed 規則排在前面（managed 優先）；無效規則從有效清單中剔除並回報。
/// 回傳 `(settings, 權限規則疑義, policy 警告)`。
pub(super) fn merge_and_validate(
    managed: Option<(String, PathBuf, Settings, FallbackParse)>,
    file_layer: Option<(String, PathBuf, Settings, FallbackParse)>,
) -> (Settings, Vec<PermissionRuleIssue>, Vec<String>) {
    let mut settings = match (&file_layer, &managed) {
        (Some((_, _, f, _)), Some((_, _, m, _))) => layer_merge::overlay_managed(f, m),
        (Some((_, _, f, _)), None) => f.clone(),
        (None, Some((_, _, m, _))) => layer_merge::managed_only(m), // SA-340：信任清單也要由 managed 自己填入
        (None, None) => Settings::default(),
    };
    let mut fallback_warnings = Vec::new();
    for layer in managed.iter().chain(file_layer.iter()) {
        fallback_warnings.extend(layer.3.warnings.iter().cloned());
    }
    let effective = managed
        .as_ref()
        .and_then(|m| effective_chain(&m.3))
        .or_else(|| file_layer.as_ref().and_then(|f| effective_chain(&f.3)))
        .map(|chain| expand_fallback_defaults(chain, &settings.model_name()));
    settings.fallback_model = effective;
    if managed.as_ref().is_some_and(|m| effective_chain(&m.3).is_some()) { settings.model_origins.fallback = None; } // 由 managed 提供
    let mut issues = Vec::new();
    let mut valid_allow = Vec::new();
    let mut valid_deny = Vec::new();
    let mut valid_ask = Vec::new();
    for (layer, path, s, _) in managed.iter().chain(file_layer.iter()) {
        let src = path.display().to_string();
        let (ok, mut bad) = partition_rules(&s.permissions.allow, RuleList::Allow, layer, &src);
        valid_allow.extend(ok);
        issues.append(&mut bad);
        let (ok, mut bad) = partition_rules(&s.permissions.deny, RuleList::Deny, layer, &src);
        valid_deny.extend(ok);
        issues.append(&mut bad);
        let (ok, mut bad) = partition_rules(&s.permissions.ask, RuleList::Ask, layer, &src);
        valid_ask.extend(ok);
        issues.append(&mut bad);
    }
    settings.permissions.allow = valid_allow;
    settings.permissions.deny = valid_deny;
    settings.permissions.ask = valid_ask;
    settings.permissions.unclear_read_rule = issues.iter().any(|i| i.list != RuleList::Allow && is_read_rule(&i.rule));
    // ===== REQ-175：policy 四鍵裁決（OQ-1 層序） =====
    let mut policy_warnings: Vec<String> = Vec::new();
    settings.model_policy =
        model_policy_decision(managed.as_ref(), file_layer.as_ref(), &mut policy_warnings);
    settings.tools = layer_merge::opt_managed_or_file(&managed, &file_layer, |s| s.tools.clone());
    settings.allowed_tools =
        layer_merge::opt_managed_or_file(&managed, &file_layer, |s| s.allowed_tools.clone());
    // D-239：任一層禁用就禁用（聯集），不再由 managed 整組取代。
    settings.disallowed_tools = layer_merge::merge_disallowed(
        managed.as_ref().and_then(|(_, _, m, _)| m.disallowed_tools.as_ref()),
        file_layer.as_ref().and_then(|(_, _, f, _)| f.disallowed_tools.as_ref()),
    );
    // REQ-267 FR-267-01：pluginRedirects 僅讀受管理層；使用者／專案層設定一律忽略（SA-273 Redo）。
    settings.plugin_redirects = managed.as_ref().map(|(_, _, m, _)| m.plugin_redirects.clone()).unwrap_or_default();
    settings.inference_idp_oidc = crate::idp::resolve_inference_idp_oidc(
        managed.as_ref().map(|(_, _, m, _)| m),
        file_layer.as_ref().map(|(_, _, f, _)| f),
        &mut policy_warnings,
    );
    // FR-174-13／FR-175-10：file/managed 鏈依模型政策過濾；移除後為空視同未設。
    if let Some(chain) = settings.fallback_model.take() {
        let (kept, removed) = settings.filter_fallbacks(&chain);
        if removed > 0 {
            policy_warnings.push(format!("fallbackModel：{removed} 個條目被模型政策移除"));
        }
        settings.fallback_model = if kept.is_empty() { None } else { Some(kept) };
    }
    // 聚合兩類警告：fallback 解析警告在前，policy 裁決警告在後。
    let mut merged_warnings = fallback_warnings;
    merged_warnings.extend(policy_warnings);
    (settings, issues, merged_warnings)
}

/// REQ-175：policy 四鍵裁決（OQ-1 層序）。
/// D-168：managed 層存在但未設 enforce（視為 false）時，file 層 `availableModels`
/// 不限制（僅受 deniedModels）；managed 層 `availableModels` 由 managed 直接裁決。
fn model_policy_decision(
    managed: Option<&(String, PathBuf, Settings, FallbackParse)>,
    file_layer: Option<&(String, PathBuf, Settings, FallbackParse)>,
    policy_warnings: &mut Vec<String>,
) -> ModelPolicy {
    let m_denied = layer_ref(managed, |r| &r.denied_models);
    let f_denied = layer_ref(file_layer, |r| &r.denied_models);
    let denied = filter_reserved_denied(
        resolve_managed_only_string_array("deniedModels", m_denied, f_denied, policy_warnings),
        policy_warnings,
    );
    let match_mode = resolve_match_mode(
        layer_ref(managed, |r| &r.available_models_match),
        layer_ref(file_layer, |r| &r.available_models_match),
        policy_warnings,
    );
    let enforce = resolve_enforce(
        managed_enforce(managed),
        layer_ref(file_layer, |r| &r.enforce_available_models),
        policy_warnings,
    );
    let m_available = layer_ref(managed, |r| &r.available_models);
    let f_available = layer_ref(file_layer, |r| &r.available_models);
    let f_enforce = layer_ref(file_layer, |r| &r.enforce_available_models);
    // D-168：managed 層存在（有鍵）但未設 enforce（視為 false），且 file 層同時設了
    // availableModels 與 enforceAvailableModels → file 的 enforce 被 ignored，連帶 file 的
    // availableModels 也不限制（僅受 deniedModels，送出預設模型不被攔截）。
    // managed 層的 availableModels 由 managed 直接裁決，不受此限制（D-415）。
    let available_from_file_ignored =
        f_available.as_ref().map(|(_, r)| r.is_some()).unwrap_or(false)
        && m_available.as_ref().map(|(_, r)| r.is_none()).unwrap_or(true)
        && f_enforce.as_ref().map(|(_, r)| r.is_some()).unwrap_or(false)
        && !enforce;
    let mut available = resolve_available(m_available, f_available, policy_warnings);
    if available_from_file_ignored {
        available = None;
    }
    ModelPolicy {
        available,
        denied,
        match_mode,
        enforce,
    }
}
