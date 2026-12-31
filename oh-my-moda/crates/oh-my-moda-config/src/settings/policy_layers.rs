//! 模型政策四鍵的單層原始值與跨層裁決（REQ-175）。

use std::path::PathBuf;
use super::{FallbackParse, Settings};

/// REQ-175：單一 settings 層中 policy 四鍵的原始解析結果。
/// `None` = 該層未出現此鍵；`Some(Err(()))` = 型別錯誤（視同未設＋警告）；`Some(Ok(v))` = 有效值。
#[derive(Debug, Clone, Default)]
pub struct PolicyRaw {
    pub available_models: Option<Result<Vec<String>, ()>>,
    pub denied_models: Option<Result<Vec<String>, ()>>,
    pub available_models_match: Option<Result<String, ()>>,
    pub enforce_available_models: Option<Result<bool, ()>>,
    /// `env.OMMD_MODEL`；只有 managed 層的值算管理者提供的預設模型（D-414）。
    pub env_model: Option<String>,
    /// 該層是否載入了至少一個頂層鍵；`{}` 或不存在均為 false，供 `resolve_enforce` 判定「managed 層存在」。
    pub has_keys: bool,
}
/// 從 settings 檔頂層 JSON object 抽出 policy 四鍵（未知鍵照舊忽略）。
/// 型別錯誤不造成該層整體失敗（FR-175-15），僅就該鍵視同未設。
pub(super) fn take_policy_keys(obj: &serde_json::Map<String, serde_json::Value>) -> PolicyRaw {
    fn get<T: serde::de::DeserializeOwned>(
        obj: &serde_json::Map<String, serde_json::Value>,
        key: &str,
    ) -> Option<Result<T, ()>> {
        obj.get(key)
            .map(|v| serde_json::from_value::<T>(v.clone()).map_err(|_| ()))
    }
    PolicyRaw {
        available_models: get(obj, "availableModels"),
        denied_models: get(obj, "deniedModels"),
        available_models_match: get(obj, "availableModelsMatch"),
        enforce_available_models: get(obj, "enforceAvailableModels"),
        env_model: obj.get("env").and_then(|env| env.get("OMMD_MODEL")).and_then(|v| v.as_str()).map(String::from),
        has_keys: !obj.is_empty(),
    }
}

/// managed 指定的預設模型（`model.name`、`env.OMMD_MODEL`），別名已展開（D-414）。
pub(super) fn admin_default_models(managed: Option<&(String, PathBuf, Settings, FallbackParse)>) -> Vec<String> {
    managed
        .iter()
        .flat_map(|(_, _, m, _)| [Some(m.model.name.clone()), m.model_policy_raw.env_model.clone()])
        .flatten()
        .filter(|name| !name.is_empty())
        .map(|name| crate::model_policy::resolve_alias_str(&name))
        .collect()
}

/// policy 鍵的單層解析結果（`src` = 非機密來源路徑描述；值引用自 PolicyRaw）。
pub(super) type PolicyLayerRef<'a, T> = Option<(String, &'a Option<Result<T, ()>>)>;

pub(super) fn layer_ref<'a, T>(
    layer: Option<&'a (String, PathBuf, Settings, FallbackParse)>,
    pick: fn(&'a PolicyRaw) -> &'a Option<Result<T, ()>>,
) -> PolicyLayerRef<'a, T> {
    layer.map(|(_, p, s, _)| (p.display().to_string(), pick(&s.model_policy_raw)))
}

/// managed-only 的字串陣列鍵（deniedModels）：file 層出現即忽略＋一條警告；
/// managed 型別錯誤 → 視同未設＋警告（FR-175-01／OQ-1）。
pub(super) fn resolve_managed_only_string_array(
    key: &str,
    managed: PolicyLayerRef<'_, Vec<String>>,
    file: PolicyLayerRef<'_, Vec<String>>,
    warnings: &mut Vec<String>,
) -> Vec<String> {
    if let Some((src, Some(_))) = &file {
        warnings.push(format!("{key} 僅 managed settings 生效，已忽略 {src} 的設定"));
    }
    match managed {
        Some((_, Some(Ok(v)))) => v.clone(),
        Some((src, Some(Err(())))) => {
            warnings.push(format!("{key} 型別錯誤（應為 string 陣列），視同未設：{src}"));
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// enforceAvailableModels：managed 層存在（設定檔載入且含至少一個鍵）則僅讀 managed，
/// 否則讀 file；managed 未設該鍵視為 `false`；型別錯誤 → `false`＋警告。
/// file 出現且 managed 生效時忽略 file＋一條警告（OQ-1）。
/// `managed` 已由呼叫端依 `has_keys` 判定是否存在；`{}` 與不存在皆視為不存在，於是讀 file 層。
/// 警告文字（AC-175-16）：
/// - managed 有出現 enforceAvailableModels 鍵（含型別錯誤）且 file 也有設 → 「enforceAvailableModels 已由 managed settings 設定，已忽略 {src} 的設定」
/// - managed 存在但未出現 enforceAvailableModels 鍵且 file 也有設 → 「managed settings 存在但未設 enforceAvailableModels，視為 false；已忽略 {src} 的設定」
pub(super) fn resolve_enforce(
    managed: PolicyLayerRef<'_, bool>,
    file: PolicyLayerRef<'_, bool>,
    warnings: &mut Vec<String>,
) -> bool {
    let managed_present = managed.is_some();
    let file_present = file.as_ref().map(|(_, r)| r.is_some()).unwrap_or(false);
    if managed_present && file_present {
        let src = file.as_ref().map(|(s, _)| s.as_str()).unwrap_or("file settings");
        match managed {
            Some((_, Some(_))) => {
                warnings.push(format!(
                    "enforceAvailableModels 已由 managed settings 設定，已忽略 {src} 的設定"
                ));
            }
            _ => {
                warnings.push(format!(
                    "managed settings 存在但未設 enforceAvailableModels，視為 false；已忽略 {src} 的設定"
                ));
            }
        }
    }
    let chosen = if managed_present { managed } else { file };
    match chosen {
        Some((_, Some(Ok(v)))) => *v,
        Some((src, Some(Err(())))) => {
            warnings.push(format!(
                "enforceAvailableModels 型別錯誤（應為 boolean），視同未設：{src}"
            ));
            false
        }
        _ => false,
    }
}

/// 從 managed 層取出 enforce_available_models 的引用；`has_keys` 為 false（`{}` 或不存在）時回 `None`，
/// 否則等同 `layer_ref(layer, |r| &r.enforce_available_models)`。
pub(super) fn managed_enforce(
    layer: Option<&(String, PathBuf, Settings, FallbackParse)>,
) -> PolicyLayerRef<'_, bool> {
    let Some((_, _, s, _)) = layer else {
        return None;
    };
    if !s.model_policy_raw.has_keys {
        return None;
    }
    layer_ref(layer, |r| &r.enforce_available_models)
}

/// availableModels：managed 存在（含無效值）時 managed 勝出、file 同鍵忽略＋一條警告；
/// 型別錯誤 → 視同未設＋警告；空陣列 → 視同未設＋一條警告（OQ-2）。
pub(super) fn resolve_available(
    managed: PolicyLayerRef<'_, Vec<String>>,
    file: PolicyLayerRef<'_, Vec<String>>,
    warnings: &mut Vec<String>,
) -> Option<Vec<String>> {
    let managed_present = managed.as_ref().map(|(_, r)| r.is_some()).unwrap_or(false);
    let file_present = file.as_ref().map(|(_, r)| r.is_some()).unwrap_or(false);
    if managed_present && file_present {
        let src = file.as_ref().map(|(s, _)| s.as_str()).unwrap_or("file settings");
        warnings.push(format!(
            "availableModels 已由 managed settings 設定，已忽略 {src} 的設定"
        ));
    }
    let chosen = if managed_present { &managed } else { &file };
    let chosen_src = chosen.as_ref().map(|(s, _)| s.clone());
    match chosen {
        Some((_, Some(Ok(v)))) => {
            if v.is_empty() {
                let src = chosen_src.unwrap_or_default();
                // D-414：managed 的空清單是「只剩預設模型」，不是未設。
                if managed_present {
                    warnings.push(format!("availableModels 為空陣列，只允許預設模型：{src}"));
                    return Some(Vec::new());
                }
                warnings.push(format!("availableModels 為空陣列，視同未設：{src}"));
                return None;
            }
            // FR-175-04：best/opusplan/default 保留字一律忽略（過濾後為空 → 視同未設）
            let (reserved, kept): (Vec<&String>, Vec<&String>) = v
                .iter()
                .partition(|e| crate::model_policy::is_reserved_entry(e));
            if !reserved.is_empty() {
                let list = reserved
                    .iter()
                    .map(|s| format!("\"{s}\""))
                    .collect::<Vec<_>>()
                    .join("、");
                warnings.push(format!(
                    "availableModels 中的保留字條目 {list} 已忽略（best/opusplan/default）"
                ));
            }
            if kept.is_empty() {
                let src = chosen_src.unwrap_or_default();
                if managed_present {
                    warnings.push(format!("availableModels 過濾保留字後為空，只允許預設模型：{src}"));
                    return Some(Vec::new());
                }
                warnings.push(format!(
                    "availableModels 過濾保留字後為空，視同未設：{src}"
                ));
                None
            } else {
                Some(kept.into_iter().cloned().collect())
            }
        }
        Some((src, Some(Err(())))) => {
            warnings.push(format!(
                "availableModels 型別錯誤（應為 string 陣列），視同未設：{src}"
            ));
            None
        }
        _ => None,
    }
}

/// availableModelsMatch：僅 managed 生效；非 "prefix"/"exact" 或型別錯誤 → "prefix"＋一條警告。
pub(super) fn resolve_match_mode(
    managed: PolicyLayerRef<'_, String>,
    file: PolicyLayerRef<'_, String>,
    warnings: &mut Vec<String>,
) -> crate::model_policy::MatchMode {
    use crate::model_policy::MatchMode;
    if let Some((src, Some(_))) = &file {
        warnings.push(format!(
            "availableModelsMatch 僅 managed settings 生效，已忽略 {src} 的設定"
        ));
    }
    match managed {
        Some((_, Some(Ok(v)))) => match v.as_str() {
            "exact" => MatchMode::Exact,
            "prefix" => MatchMode::Prefix,
            other => {
                warnings.push(format!(
                    "availableModelsMatch \"{other}\" 無效，視為 \"prefix\""
                ));
                MatchMode::Prefix
            }
        },
        Some((src, Some(Err(())))) => {
            warnings.push(format!(
                "availableModelsMatch 型別錯誤（應為 \"prefix\" 或 \"exact\"），視為 \"prefix\"：{src}"
            ));
            MatchMode::Prefix
        }
        _ => MatchMode::Prefix,
    }
}

/// 從 deniedModels 剔除保留字（best/opusplan/default，REQ-175 OQ-4/FR-175-05）。
pub(super) fn filter_reserved_denied(denied: Vec<String>, warnings: &mut Vec<String>) -> Vec<String> {
    denied
        .into_iter()
        .filter(|e| {
            if crate::model_policy::is_reserved_entry(e) {
                warnings.push(format!(
                    "deniedModels 中的保留字條目 \"{e}\" 已忽略（best/opusplan/default）"
                ));
                false
            } else {
                true
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
