use crate::Settings;

/// REQ-252 FR-252-01：`inferenceIdpOidc` 僅受管理層（managed settings）生效。
/// 非 managed 層若設定此鍵而 managed 層未設，回報警告；最終值以 managed 層為準（未設則 None）。
pub(crate) fn resolve_inference_idp_oidc(
    managed: Option<&Settings>,
    file_layer: Option<&Settings>,
    policy_warnings: &mut Vec<String>,
) -> Option<String> {
    let managed_idp = managed.and_then(|m| m.inference_idp_oidc.clone());
    if file_layer
        .map(|f| f.inference_idp_oidc.is_some())
        .unwrap_or(false)
        && managed_idp.is_none()
    {
        policy_warnings.push("inferenceIdpOidc 僅 managed settings 生效，非 managed 層設定已忽略".into());
    }
    managed_idp
}
