//! D-096：非 managed 設定層逐鍵深合併（對標 Claude Code）。
//!
//! 層級低→高：user（`~/.claude` → `~/.ommd`）→ project（`./.claude/settings.*` → `./ommd.*`）
//! → local（`./.claude/settings.local.json`）→ CLI（`OMMD_SETTINGS_FILE`／`--settings`）。
//! 每層先各自分段解析（壞欄位只丟該欄並警告），再深合併：物件遞迴、純量高層覆蓋、
//! 陣列串接去重（`fallbackModel` 例外：整體取代，REQ-174 FR-174-04）。
//! managed 層不在此合併，由 `merge_and_validate` 依既有規則處理。
use super::{FallbackParse, Settings, SettingsSource};
use anyhow::{Context, Result};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// 合併後的非 managed 層：(最高已載入層的 layer 標籤, 路徑, settings, fallback)。
pub(super) type FileLayer = (String, PathBuf, Settings, FallbackParse);

/// 頂層鍵中整體取代、不串接的陣列鍵。
const REPLACE_KEYS: &[&str] = &["fallbackModel"];

/// 深合併 `over` 進 `base`：物件遞迴、陣列串接去重（保留低層順序）、其餘高層覆蓋。
pub(crate) fn deep_merge(base: &mut Value, over: Value) {
    match (base, over) {
        (Value::Object(b), Value::Object(o)) => {
            for (k, v) in o {
                match b.get_mut(&k) {
                    Some(slot) => deep_merge(slot, v),
                    None => {
                        b.insert(k, v);
                    }
                }
            }
        }
        (Value::Array(b), Value::Array(o)) => {
            for v in o {
                if !b.contains(&v) {
                    b.push(v);
                }
            }
        }
        (slot, v) => *slot = v,
    }
}

/// 頂層合併：`REPLACE_KEYS` 整體取代，其餘走 [`deep_merge`]。
pub(crate) fn merge_layer(base: &mut Map<String, Value>, over: Map<String, Value>) {
    for (k, v) in over {
        match base.get_mut(&k) {
            Some(slot) if !REPLACE_KEYS.contains(&k.as_str()) => deep_merge(slot, v),
            _ => {
                base.insert(k, v);
            }
        }
    }
}

/// 將 managed 層「已設定」的欄位覆蓋進 file 層底座（managed 為最上層）。
/// 僅當 managed 欄位與預設值不等時才覆蓋，故 managed 未設的鍵仍取 file 層。
/// 權限三組、tools 3 組、pluginRedirects、policy 四鍵、fallbackModel 不在此處處理，
/// 由 `merge_and_validate` 依現行規則單獨合併（managed-only 鍵與權限驗證沿用現行）。
pub(crate) fn overlay_managed(base: &mut Settings, managed: &Settings) {
    let def = Settings::default();
    macro_rules! overlay {
        ($field:ident) => {
            if managed.$field != def.$field {
                base.$field = managed.$field.clone();
            }
        };
    }
    overlay!(model);
    overlay!(keybindings);
    overlay!(hooks);
    overlay!(skills);
    base.skill_overrides.extend(managed.skill_overrides.clone());
    overlay!(context);
    overlay!(worktree);
    overlay!(sandbox);
    overlay!(vim);
    overlay!(checkpoint);
    overlay!(statusline);
    overlay!(output_style);
    overlay!(auto_mode);
    overlay!(providers);
    overlay!(disable_auto_mode);
}

/// `Option<T>` 欄位的 managed/file 優先合併：managed 層若存在則取其值（`None`＝該層明確未設），
/// 否則取 file 層，兩者皆無則 `None`。行為與 `merge_and_validate` 對 tools 三組的舊 `if let`
/// 鏈完全相同，僅壓縮為單一表達式以不成長 settings.rs 與 merge_and_validate 的行數。
pub(crate) fn opt_managed_or_file<T: Clone>(
    managed: &Option<(String, PathBuf, Settings, FallbackParse)>,
    file_layer: &Option<(String, PathBuf, Settings, FallbackParse)>,
    get: impl Fn(&Settings) -> Option<T>,
) -> Option<T> {
    managed
        .as_ref()
        .and_then(|(_, _, m, _)| get(m))
        .or_else(|| file_layer.as_ref().and_then(|(_, _, f, _)| get(f)))
}

/// 依分段解析失敗清單（`"key：原因"` 或 `"key.sub：原因"`）移除該層的壞欄位，
/// 避免壞值在合併時覆蓋低層的正確值。
pub(crate) fn strip_failed(obj: &mut Map<String, Value>, failures: &[String]) {
    for f in failures {
        let key = f.split('：').next().unwrap_or_default();
        remove_path(obj, &key.split('.').collect::<Vec<_>>());
    }
}

fn remove_path(obj: &mut Map<String, Value>, parts: &[&str]) {
    match parts {
        [] => {}
        [last] => {
            obj.remove(*last);
        }
        [head, rest @ ..] => {
            if let Some(Value::Object(m)) = obj.get_mut(*head) {
                remove_path(m, rest);
            }
        }
    }
}

/// 讀取 JSON／YAML 設定檔為頂層物件；不存在、語法錯誤或頂層非物件 → `Err`。
pub(super) fn read_obj(path: &Path) -> Result<Map<String, Value>> {
    if !path.exists() {
        anyhow::bail!("File does not exist: {}", path.display());
    }
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read settings file: {}", path.display()))?;
    let is_yaml = matches!(path.extension().and_then(|s| s.to_str()), Some("yaml") | Some("yml"));
    let value: Value = if is_yaml {
        let y: serde_yaml::Value = serde_yaml::from_str(&content)
            .with_context(|| format!("Failed to parse YAML settings file: {}", path.display()))?;
        serde_json::to_value(&y)
            .with_context(|| format!("Failed to convert YAML settings file: {}", path.display()))?
    } else {
        serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse JSON settings file: {}", path.display()))?
    };
    match value {
        Value::Object(m) => Ok(m),
        _ => anyhow::bail!("settings 檔頂層必須是 JSON 物件：{}", path.display()),
    }
}

/// 載入並深合併所有非 managed 層。回傳 (合併層, fail-closed 來源)。
/// 層級低→高：user → project → local → custom（`OMMD_SETTINGS_FILE`／`--settings`）；
/// `custom` 層已含於 `candidate_settings_paths`，經 `merge_paths` 低→高反轉後合併，
/// 故壓在檔案層頂端（managed 層不在此合併，由 `merge_and_validate` 依現行規則處理）。
/// 整檔無法解析的層：標記 fail-closed、略過該層，其餘層照常合併（權限呼叫因 fail-closed 一律拒絕）。
pub(super) fn load_file_layers(
    warnings: &mut Vec<String>,
    sources: &mut Vec<SettingsSource>,
) -> (Option<FileLayer>, Option<String>) {
    merge_paths(super::candidate_settings_paths(), warnings, sources)
}

/// 依候選清單（高→低，同 `candidate_settings_paths`）載入並深合併；不存在的路徑略過。
pub(super) fn merge_paths(
    candidates: Vec<(String, PathBuf)>,
    warnings: &mut Vec<String>,
    sources: &mut Vec<SettingsSource>,
) -> (Option<FileLayer>, Option<String>) {
    let mut merged = Map::new();
    let mut top: Option<(String, PathBuf)> = None;
    let mut fail_src: Option<String> = None;
    // candidate_settings_paths 為高→低（其他模組依此取第一個命中層）；合併需低→高。
    for (layer, path) in candidates.into_iter().rev() {
        if !path.exists() {
            continue;
        }
        if super::is_user_claude_settings(&path) {
            crate::env::warn_claude_settings_once();
        }
        let obj = match read_obj(&path) {
            Ok(obj) => crate::permission_mode::normalize_default_mode(obj),
            Err(e) => {
                fail_src = Some(path.display().to_string());
                warnings.push(format!(
                    "settings 檔無法解析（fail-closed）：{}：{e:#}；settings 權限規則可能包含未知的 deny，權限相關呼叫將被拒絕",
                    path.display()
                ));
                continue;
            }
        };
        let parsed = Settings::from_obj(obj.clone(), &path);
        for f in &parsed.failures {
            warnings.push(format!(
                "settings 區段無法解析（fail-closed: {}）：{}：{}",
                if parsed.fail_closed { "是" } else { "否" },
                path.display(),
                f
            ));
        }
        if parsed.fail_closed {
            fail_src = Some(path.display().to_string());
        }
        let mut obj = obj;
        strip_failed(&mut obj, &parsed.failures);
        merge_layer(&mut merged, obj);
        sources.push(SettingsSource { layer: layer.clone(), path: path.clone() });
        top = Some((layer, path));
    }
    let layer = top.map(|(layer, path)| {
        let parsed = Settings::from_obj(merged, &path);
        (layer, path, parsed.settings, parsed.fallback)
    });
    (layer, fail_src)
}

#[cfg(test)]
mod tests;
