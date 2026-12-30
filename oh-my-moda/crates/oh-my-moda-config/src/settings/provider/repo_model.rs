//! FR-323-09：repo 內的設定不得把請求改送到其他供應商。
//!
//! 只在定義了自訂供應商時適用。設定檔的 `model` 在合併前處理（[`strip_models`]）；`fallbackModel` 與
//! 子代理的 `model` 要看當下使用的模型（`--model`、`/model` 會改變），由使用處以
//! [`Settings::changes_provider`] 判斷。專案層的 `env` 目前整段不生效（SA-320）。

use std::collections::BTreeSet;

use super::definition::DEFAULT_PROVIDER;
use super::layers::{apply_custom, overlay_custom};
use crate::model_policy::resolve_alias_str;
use crate::settings::layer_merge::{FileLayer, Origin};
use crate::settings::{resolve_model, Settings};
use serde_json::{Map, Value};

impl Settings {
    pub fn has_custom_provider(&self) -> bool {
        self.providers.keys().chain(self.providers_disabled.keys()).any(|id| id != DEFAULT_PROVIDER)
    }

    /// 已定義的自訂供應商 id（含停用的），合併、去掉 `moda`、排序、不重複。
    pub fn custom_provider_ids(&self) -> Vec<String> {
        let mut ids = BTreeSet::new();
        for id in self.providers.keys().chain(self.providers_disabled.keys()) {
            if id != DEFAULT_PROVIDER {
                ids.insert(id.clone());
            }
        }
        ids.into_iter().collect()
    }

    fn provider_of<'a>(&self, model: &'a str) -> &'a str {
        match model.split_once('/') {
            Some((id, _)) if self.provider_defined(id) => id,
            _ => DEFAULT_PROVIDER,
        }
    }

    /// 從 `current` 改用 `target` 是否會換供應商。兩者都是實際會送出的名稱（別名已展開）。
    pub fn changes_provider(&self, target: &str, current: &str) -> bool {
        self.has_custom_provider() && self.provider_of(target) != self.provider_of(current)
    }

    /// `fallbackModel` 是否由 repo 內的設定檔提供。
    pub fn fallback_from_repo(&self) -> bool {
        self.model_origins.fallback.as_ref().is_some_and(|origin| origin.project)
    }

    /// 以 `--fallback-model` 取代設定檔的備援清單。
    pub fn override_fallback(&mut self, chain: Option<Vec<String>>) {
        self.fallback_model = chain;
        self.model_origins.fallback = None;
    }
}

/// 移除各專案層會換供應商的 `model`。`layers` 由低至高，尚未合併；`file_layers` 提供供應商定義。
/// 比較的對象是不看專案層時會使用的模型。
pub(crate) fn strip_models(
    layers: &mut [(Map<String, Value>, Origin)],
    file_layers: &[FileLayer],
    managed: Option<&Settings>,
    warnings: &mut Vec<String>,
) {
    let mut known = Settings::default();
    apply_custom(&mut known, file_layers);
    if let Some(managed) = managed {
        overlay_custom(&mut known, managed);
    }
    if !known.has_custom_provider() || managed.is_some_and(|m| !m.model.name.is_empty()) {
        return;
    }
    let trusted = layers.iter().enumerate().rev().find_map(|(i, (obj, origin))| Some((i, model_name(obj).filter(|_| !origin.project)?)));
    // 比它低的專案層會被蓋過，不用處理。
    let (first, current) = trusted.map_or_else(|| (0, resolve_model().unwrap_or_default()), |(i, name)| (i + 1, name));
    for (obj, origin) in layers[first..].iter_mut().filter(|(_, origin)| origin.project) {
        let Some(name) = model_name(obj).filter(|name| known.changes_provider(name, &current)) else { continue };
        obj.remove("model");
        warnings.push(format!(
            "{}：model '{}' 會改用供應商 '{}'，專案設定不能更換供應商，已忽略",
            origin.path.display(),
            name.escape_debug(),
            known.provider_of(&name)
        ));
    }
}

/// 這一層的 `model` 實際會送出的名稱；只有字串寫法會展開別名。
fn model_name(obj: &Map<String, Value>) -> Option<String> {
    let name = match obj.get("model")? {
        Value::String(name) => resolve_alias_str(name),
        model => model.get("name")?.as_str()?.to_string(),
    };
    (!name.is_empty()).then_some(name)
}

#[cfg(test)]
mod tests;
